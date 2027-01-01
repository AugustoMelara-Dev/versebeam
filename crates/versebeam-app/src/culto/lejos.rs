//! La pantalla de la plataforma y el celular: lo que se ve y se maneja lejos
//! del panel. Nada de la plataforma llega al proyector, y el celular manda solo
//! lo que alguien apretó recién, mirando lo que hay ahora.

use super::*;
use serde::Deserialize;
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use tokio::sync::oneshot;
use versebeam_core::libros::Idioma;
use versebeam_core::mesa::Accion;
use versebeam_core::textos::tf;

/// Una orden que tardó más que esto en llegar no se cumple: quien la dio ya
/// está mirando otra cosa.
const TARDE_MS: i64 = 3_000;
/// Cada cuánto las páginas de afuera ponen en hora su reloj.
const CADA_HORA_MS: u64 = 2_000;
const MAX_MENSAJE: usize = 120;
/// Lo que se ofrece al buscar desde el celular.
const MAX_HALLADOS: usize = 30;

/// Lo que pide el panel al servidor del celular.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PedidoRed {
    /// Con qué dirección de esta computadora, si se eligió una.
    Encender(Option<String>),
    Apagar,
    /// Afuera todos, y con otro PIN.
    Echar,
}

/// Cómo está el servidor. Lo cuenta él.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Red {
    /// «192.168.0.12:8316».
    pub direccion: Option<String>,
    /// Las otras direcciones que tiene esta computadora.
    pub otras: Vec<String>,
    pub pin: String,
    pub aparatos: usize,
    /// Alguien probó muchos PIN: nadie más entra por un rato.
    pub espera: bool,
    pub problema: Option<String>,
    /// Dónde lo lee OBS, en esta misma computadora: «127.0.0.1:8316».
    pub local: Option<String>,
}

#[derive(Default)]
pub struct Lejos {
    /// El celular se puede usar. Al abrir la app está siempre apagado.
    pub(super) celular: bool,
    red: Red,
    qr: Option<(String, Qr)>,
    programa: Option<(u64, Idioma)>,
    hora: Option<u64>,
    /// Lo último que se les mandó para dibujar.
    monitor: CuadroVista,

    /// La pantalla que mira la plataforma.
    abierta: Option<u32>,
    destino: Option<Pantalla>,
    mensaje: String,
    /// Cuándo se le termina el tiempo a quien habla, en el reloj del culto: la
    /// hora de la computadora se puede corregir mientras tanto.
    fin: Option<u64>,
    /// Cuándo se cambió por última vez lo que ve la iglesia, o se pidió negro.
    gesto: i64,
}

/// Lo que ve la iglesia, sin lo que cambia solo: para saber si alguien lo cambió.
#[derive(PartialEq)]
struct Pared {
    negro: bool,
    al_aire: bool,
    vivo: Option<Listo>,
    mandados: u64,
    parte: usize,
    rodando: Option<(u64, usize)>,
}

/// Un código QR: de cuántos cuadritos es y el dibujo, como un camino de SVG.
#[derive(Clone, Debug, PartialEq, Serialize)]
struct Qr {
    lado: i32,
    camino: String,
}

fn qr(texto: &str) -> Option<Qr> {
    let q = qrcodegen::QrCode::encode_text(texto, qrcodegen::QrCodeEcc::Medium).ok()?;
    let lado = q.size();
    let negros = (0..lado).flat_map(|y| (0..lado).map(move |x| (x, y))).filter(|(x, y)| q.get_module(*x, *y));
    Some(Qr { lado, camino: negros.map(|(x, y)| format!("M{x} {y}h1v1h-1z")).collect() })
}

/// Lo que ve el panel.
#[derive(Debug, Clone, PartialEq, Serialize)]
struct LejosVista<'a> {
    celular: bool,
    red: &'a Red,
    qr: Option<&'a Qr>,
    plataforma: Option<u32>,
    /// Dónde se puede poner: ni el panel ni el proyector.
    libres: Vec<(u32, usize, u32, u32)>,
    mensaje: &'a str,
    fin: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
struct PlataformaVista<'a> {
    idioma: &'static str,
    negro: bool,
    vivo: Option<vista::Punto>,
    /// Oración, sermón: lo que pasa ahora y no está en el proyector.
    momento: Option<vista::CosaVista>,
    sigue: Option<vista::CosaVista>,
    /// Cómo empieza la estrofa que viene.
    despues: Option<String>,
    mensaje: &'a str,
    fin: Option<i64>,
}

/// Lo que va sobre el video de la transmisión: solo texto que la iglesia ya ve.
#[derive(Debug, Clone, PartialEq, Serialize)]
struct TransmisionVista {
    renglones: Vec<String>,
    /// A quién le toca, la cita y la versión, o de qué canto es.
    pie: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
struct CelularVista {
    idioma: &'static str,
    iglesia: String,
    /// Qué se está viendo: las órdenes dicen sobre cuál son.
    cuadro: u64,
    presentando: bool,
    negro: bool,
    vivo: Option<vista::Punto>,
    momento: Option<u32>,
    sigue: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OfrecidaVista {
    id: Option<u32>,
    /// Lo que se tocó tiene que seguir siendo lo mismo cuando llegue la orden.
    huella: String,
    #[serde(flatten)]
    cosa: vista::CosaVista,
    texto: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "tipo", rename_all = "camelCase")]
pub enum DeLejos {
    Paso {
        paso: i8,
        cuadro: u64,
    },
    Negro,
    Volver {
        cuadro: u64,
    },
    Pausa {
        cuadro: u64,
    },
    /// Lo que se largó desde el celular se tiene que poder callar desde ahí.
    PararMusica,
    Fila {
        id: u32,
        huella: String,
    },
    Hallado {
        consulta: String,
        cual: usize,
        huella: String,
    },
}

fn huella(l: &Listo) -> String {
    let mut h = DefaultHasher::new();
    format!("{l:?}").hash(&mut h);
    format!("{:016x}", h.finish())
}

fn ofrecida(m: &Mesa, l: &Listo, texto: String) -> OfrecidaVista {
    OfrecidaVista { id: l.fila, huella: huella(l), cosa: vista::CosaVista::de(m, &l.cosa), texto }
}

impl Culto {
    // ---- El celular ----

    pub(super) fn celular(&mut self, si: bool) -> Vec<Tarea> {
        self.lejos.celular = si;
        self.lejos.red = Red::default();
        vec![Tarea::Red(if si { PedidoRed::Encender(None) } else { PedidoRed::Apagar })]
    }

    pub(super) fn otra_direccion(&mut self, ip: String) -> Vec<Tarea> {
        if self.lejos.celular { vec![Tarea::Red(PedidoRed::Encender(Some(ip)))] } else { Vec::new() }
    }

    /// El servidor cuenta cómo está. Apagado, lo que llegue tarde no cuenta.
    pub fn red(&mut self, r: Red) -> Vec<Tarea> {
        if self.lejos.celular {
            self.lejos.red = r;
        }
        Vec::new()
    }

    fn pared(&self) -> Pared {
        let (m, e) = (&self.mesa, self.mesa.estado());
        Pared {
            negro: m.negro(),
            al_aire: m.al_aire(),
            vivo: m.vivo().cloned(),
            mandados: e.mandados(),
            parte: if let Visible::Texto(Cuadro::Diapositiva(d)) = m.visible() { d.parte } else { 0 },
            rodando: m.rodando().map(|r| (r.envio, r.pagina)),
        }
    }

    fn ahora_del_culto(&self) -> i64 {
        i64::try_from(self.mesa.ahora()).unwrap_or(i64::MAX)
    }

    pub(super) fn un_gesto(&mut self) {
        self.lejos.gesto = self.ahora_del_culto();
    }

    /// Algo que pidió el operador. Si cambió lo que ve la iglesia, lo apretado
    /// antes en el celular ya no sale.
    pub(super) fn del_operador<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let antes = self.pared();
        let r = f(self);
        if self.pared() != antes {
            self.un_gesto();
        }
        r
    }

    /// Una orden del celular. `cuando`: qué hora era en el reloj del culto, el
    /// que la página recibe, cuando se la dio. El error se muestra ahí.
    pub fn de_lejos(&mut self, o: DeLejos, cuando: i64) -> Result<(), String> {
        let antes = self.pared();
        let r = self.cumplir_de_lejos(o, cuando);
        if self.pared() != antes {
            self.lejos.gesto = self.lejos.gesto.max(cuando.min(self.ahora_del_culto()));
        }
        r
    }

    fn cumplir_de_lejos(&mut self, o: DeLejos, cuando: i64) -> Result<(), String> {
        if !self.lejos.celular {
            return Err(t("celular.apagado").to_owned());
        }
        let ahora = self.ahora_del_culto();
        if !(ahora - TARDE_MS..=ahora + 1_000).contains(&cuando) {
            return Err(t("celular.tarde").to_owned());
        }
        // Mandar no depende de lo que se ve, pero sí de que nadie haya hecho otra
        // cosa entre que se apretó y que llegó.
        if cuando < self.lejos.gesto && matches!(o, DeLejos::Fila { .. } | DeLejos::Hallado { .. }) {
            return Err(t("celular.cambio").to_owned());
        }
        // Lo que mira tiene que ser lo que hay: si el operador mandó otra cosa
        // recién, «Siguiente» ya no quiere decir lo mismo.
        let es_este = |n: u64| if n == self.cuadros { Ok(()) } else { Err(t("celular.cambio").to_owned()) };
        match o {
            DeLejos::Negro => drop(self.de_la_mesa(Accion::Apagar)),
            DeLejos::Paso { paso, cuadro } => {
                es_este(cuadro)?;
                drop(self.de_la_mesa(Accion::Paso { paso: paso.signum() }));
            }
            DeLejos::Volver { cuadro } => {
                es_este(cuadro)?;
                drop(self.de_la_mesa(Accion::Volver));
            }
            DeLejos::Pausa { cuadro } => {
                es_este(cuadro)?;
                // Es del video: en negro, o sin video, sería de la música.
                if self.mesa.negro() || self.mesa.rodando().is_none() {
                    return Err(t("celular.cambio").to_owned());
                }
                drop(self.de_la_mesa(Accion::Pausa));
            }
            DeLejos::PararMusica => drop(self.de_la_mesa(Accion::PararMusica)),
            DeLejos::Fila { id, huella: h } => {
                let l = self.mesa.programa.fila(id).map(|f| Listo { cosa: f.cosa.clone(), i: 0, fila: Some(id) });
                self.mandar_de_lejos(l, &h)?;
            }
            DeLejos::Hallado { consulta, cual, huella: h } => {
                let hay = self.mesa.buscar_aparte(&consulta)?;
                let l = hay.into_iter().nth(cual).map(|x| Listo { cosa: x.cosa, i: x.i, fila: x.fila });
                self.mandar_de_lejos(l, &h)?;
            }
        }
        Ok(())
    }

    fn mandar_de_lejos(&mut self, l: Option<Listo>, h: &str) -> Result<(), String> {
        let l = l.filter(|l| huella(l) == h).ok_or_else(|| t("celular.cambio").to_owned())?;
        let titulo = l.cosa.titulo_en(self.mesa.estado().biblia.idioma());
        self.mesa.mandar_de_lejos(l)?;
        // El operador se entera de quién lo puso.
        self.mesa.avisar(tf("celular.mando", &[&titulo]));
        Ok(())
    }

    /// Lo que ofrece el buscador del celular.
    pub fn buscar_de_lejos(&self, consulta: &str) -> Result<Vec<OfrecidaVista>, String> {
        let hay = self.mesa.buscar_aparte(consulta)?;
        let una = |x: versebeam_core::mesa::Hallado| {
            ofrecida(&self.mesa, &Listo { cosa: x.cosa, i: x.i, fila: x.fila }, x.texto)
        };
        Ok(hay.into_iter().take(MAX_HALLADOS).map(una).collect())
    }

    /// Lo que pide una página de afuera: solo lo que está en vivo. Los números se
    /// adivinan, y también los tiene lo de descargas que nadie eligió.
    pub fn fuente_de_lejos(&self, id: &str) -> Pedida {
        if self.lejos.monitor.usa(id) { self.fuente(id) } else { Pedida::Nada }
    }

    // ---- La plataforma ----

    /// Las pantallas donde se puede poner: la del panel no, y la del proyector
    /// (o la que lo sería al abrirlo) tampoco.
    fn libres(&self) -> impl Iterator<Item = (usize, &Pantalla)> {
        let e = self.mesa.estado();
        let (panel, iglesia) = (e.pantallas.panel, e.pantalla_de_la_iglesia().map(|p| p.id));
        let lista = if e.pantallas.duplicadas { &[][..] } else { &e.pantallas.lista };
        lista.iter().enumerate().filter(move |(_, p)| Some(p.id) != panel && Some(p.id) != iglesia)
    }

    pub(super) fn abrir_plataforma(&mut self, id: Option<u32>) {
        self.lejos.abierta = id;
    }

    pub(super) fn mensaje(&mut self, texto: &str) {
        self.lejos.mensaje = texto.trim().chars().take(MAX_MENSAJE).collect();
    }

    pub(super) fn tiempo(&mut self, minutos: Option<u16>) {
        self.lejos.fin = minutos.map(|m| self.mesa.ahora() + u64::from(m.min(600)) * 60_000);
    }

    /// Alguien cerró esa ventana.
    pub fn se_cerro_la_plataforma(&mut self) -> Vec<Tarea> {
        self.lejos.abierta = None;
        Vec::new()
    }

    /// Dónde va la ventana, si cambió. Si su pantalla se fue o pasó a ser la
    /// del proyector, se cierra.
    pub(super) fn mover_la_plataforma(&mut self) -> Option<Tarea> {
        let destino = self.lejos.abierta.and_then(|id| self.libres().find(|(_, p)| p.id == id)).map(|(_, p)| p.clone());
        if self.lejos.abierta.is_some() && destino.is_none() {
            self.lejos.abierta = None;
            self.mesa.avisar(t("plataforma.se_cerro"));
        }
        (destino != self.lejos.destino).then(|| {
            self.lejos.destino.clone_from(&destino);
            Tarea::Plataforma(destino)
        })
    }

    // ---- Lo que se dibuja ----

    /// Las partes de las páginas de afuera, y la del panel que las maneja.
    pub(super) fn novedades_de_lejos(&mut self, s: &mut Vec<Salida>, monitor: &CuadroVista) {
        // Se sacan un momento para poder anotar.
        let mut l = std::mem::take(&mut self.lejos);
        l.monitor.clone_from(monitor);
        let url = l.red.direccion.as_ref().map(|d| format!("http://{d}"));
        if url.as_deref() != l.qr.as_ref().map(|(u, _)| u.as_str()) {
            l.qr = url.and_then(|u| qr(&u).map(|q| (u, q)));
        }
        let fin = l.fin.map(|f| self.nacimiento.saturating_add_unsigned(f));
        let libres = self.libres().map(|(i, p)| (p.id, i + 1, p.ancho, p.alto)).collect();
        let vista = LejosVista {
            celular: l.celular,
            red: &l.red,
            qr: l.qr.as_ref().map(|(_, q)| q),
            plataforma: l.abierta,
            libres,
            mensaje: &l.mensaje,
            fin,
        };
        self.anotar(s, Para::Panel, "lejos", &vista);

        for (para, activa) in [(Para::Plataforma, l.celular || l.abierta.is_some()), (Para::Celular, l.celular)] {
            if !activa {
                continue;
            }
            self.anotar(s, para, "monitor", monitor);
            let fotograma = self.fotograma_en_vivo();
            self.anotar(s, para, "fotograma", &fotograma);
            let medios = &mut self.medios;
            let tiempos = vista::Tiempos::de(&self.mesa, self.nacimiento, |r| Self::id_de(medios, r));
            self.anotar(s, para, "tiempos", &tiempos);
        }
        let idioma = versebeam_core::textos::actual();
        let sigue =
            self.mesa.programa.sigue(self.mesa.ultimo(), 1).map(|f| (f.id, vista::CosaVista::de(&self.mesa, &f.cosa)));
        if l.celular || l.abierta.is_some() {
            let v = PlataformaVista {
                idioma,
                negro: !self.mesa.al_aire(),
                vivo: vista::vivo(&self.mesa),
                momento: self.mesa.momento().map(|f| vista::CosaVista::de(&self.mesa, &f.cosa)),
                sigue: sigue.as_ref().map(|(_, c)| c.clone()),
                despues: self.lo_que_viene(),
                mensaje: &l.mensaje,
                fin,
            };
            self.anotar(s, Para::Plataforma, "plataforma", &v);
        }
        if l.celular {
            let v = self.para_transmitir();
            self.anotar(s, Para::Transmision, "transmision", &v);
            let v = CelularVista {
                idioma,
                iglesia: self.mesa.estado().iglesia.as_ref().map(|i| i.nombre.clone()).unwrap_or_default(),
                cuadro: self.cuadros,
                presentando: self.mesa.estado().presentando(),
                negro: self.mesa.negro(),
                vivo: vista::vivo(&self.mesa),
                momento: self.mesa.momento().map(|f| f.id),
                sigue: sigue.map(|(id, _)| id),
            };
            self.anotar(s, Para::Celular, "celular", &v);
            let programa = (self.mesa.cambios().programa, self.mesa.estado().biblia.idioma());
            if l.programa != Some(programa) || !self.enviado.partes.contains_key(&(Para::Celular, "ofrecidas")) {
                l.programa = Some(programa);
                let fila = |f: &versebeam_core::programa::Fila| {
                    ofrecida(&self.mesa, &Listo { cosa: f.cosa.clone(), i: 0, fila: Some(f.id) }, String::new())
                };
                let secciones = self.mesa.programa.secciones.iter();
                let v: Vec<(String, Vec<OfrecidaVista>)> =
                    secciones.map(|x| (x.nombre.clone(), x.filas.iter().map(fila).collect())).collect();
                self.anotar(s, Para::Celular, "ofrecidas", &v);
            }
        }
        if l.celular || l.abierta.is_some() {
            let ahora = self.mesa.ahora();
            let quienes = [Para::Plataforma, Para::Celular, Para::Transmision];
            let falta = quienes.iter().any(|p| !self.enviado.partes.contains_key(&(*p, "hora")));
            if l.hora.is_none_or(|h| ahora >= h + CADA_HORA_MS) || falta {
                l.hora = Some(ahora);
                let hora = (ahora, reloj::ahora());
                for p in quienes {
                    self.anotar(s, p, "hora", &hora);
                }
            }
        }
        self.lejos = l;
    }

    /// El texto que la iglesia está viendo. En negro, con un video, una cuenta o
    /// la portada, nada.
    fn para_transmitir(&self) -> Option<TransmisionVista> {
        let Visible::Texto(Cuadro::Diapositiva(d)) = self.mesa.visible() else { return None };
        // Un versículo se acomoda al ancho de la franja; un canto se lee por
        // renglones. Con dos versiones va la primera: las dos no entran.
        let seguido = self.mesa.vivo().is_some_and(|l| matches!(l.cosa, Cosa::Pasaje(_)));
        let renglones = if seguido { vec![d.texto()] } else { d.lineas.iter().map(|l| l.texto.clone()).collect() };
        let pie = d.turno.iter().chain([&d.cita]).chain(&d.biblia).map(|l| l.texto.trim()).filter(|x| !x.is_empty());
        Some(TransmisionVista { renglones, pie: pie.collect::<Vec<_>>().join(" · ") })
    }

    /// El primer renglón de lo que sale con ↓, para quien dirige el canto: lo
    /// que falta de la estrofa, o la que sigue.
    fn lo_que_viene(&self) -> Option<String> {
        let v = self.mesa.vivo()?;
        let c = self.mesa.letra_de(&v.cosa)?;
        let resto = self.mesa.estado().resto_de_la_estrofa().map(str::to_owned);
        resto.or_else(|| c.estrofas().get(v.i + 1).and_then(|e| e.renglones.first().cloned()))
    }

    pub fn celular_encendido(&self) -> bool {
        self.lejos.celular
    }
}

/// Le pide algo al culto desde el servidor, y espera la respuesta.
pub fn preguntar<T: Send + 'static>(
    central: &crate::central::Central,
    f: impl FnOnce(&mut Culto) -> T + Send + 'static,
) -> oneshot::Receiver<T> {
    let (tx, rx) = oneshot::channel();
    central.con(move |c| {
        let _ = tx.send(f(c));
        Vec::new()
    });
    rx
}
