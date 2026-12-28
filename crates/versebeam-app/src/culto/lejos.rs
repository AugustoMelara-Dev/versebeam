//! La pantalla de la plataforma y el celular: lo que se ve y se maneja lejos
//! del panel. Nada de la plataforma llega al proyector, y el celular manda solo
//! lo que alguien apretó recién, mirando lo que hay ahora.

use super::*;
use serde::Deserialize;
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use tokio::sync::oneshot;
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
}

#[derive(Default)]
pub struct Lejos {
    /// El celular se puede usar. Al abrir la app está siempre apagado.
    pub(super) celular: bool,
    red: Red,
    qr: Option<(String, Qr)>,
    programa: Option<u64>,
    hora: Option<u64>,

    /// La pantalla que mira la plataforma.
    abierta: Option<u32>,
    destino: Option<Pantalla>,
    mensaje: String,
    /// Cuándo se le termina el tiempo a quien habla, desde 1970.
    fin: Option<i64>,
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
    sigue: Option<vista::CosaVista>,
    /// Cómo empieza la estrofa que viene.
    despues: Option<String>,
    mensaje: &'a str,
    fin: Option<i64>,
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

fn ofrecida(l: &Listo, texto: String) -> OfrecidaVista {
    OfrecidaVista { id: l.fila, huella: huella(l), cosa: (&l.cosa).into(), texto }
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

    /// Una orden del celular. `cuando`: qué hora era en el reloj del culto, el
    /// que la página recibe, cuando se la dio. El error se muestra ahí.
    pub fn de_lejos(&mut self, o: DeLejos, cuando: i64) -> Result<(), String> {
        if !self.lejos.celular {
            return Err(t("celular.apagado").to_owned());
        }
        let ahora = i64::try_from(self.mesa.ahora()).unwrap_or(i64::MAX);
        if !(ahora - TARDE_MS..=ahora + 1_000).contains(&cuando) {
            return Err(t("celular.tarde").to_owned());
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
        let titulo = l.cosa.titulo();
        self.mesa.mandar_de_lejos(l)?;
        // El operador se entera de quién lo puso.
        self.mesa.avisar(tf("celular.mando", &[&titulo]));
        Ok(())
    }

    /// Lo que ofrece el buscador del celular.
    pub fn buscar_de_lejos(&self, consulta: &str) -> Result<Vec<OfrecidaVista>, String> {
        let hay = self.mesa.buscar_aparte(consulta)?;
        let una = |x: versebeam_core::mesa::Hallado| ofrecida(&Listo { cosa: x.cosa, i: x.i, fila: x.fila }, x.texto);
        Ok(hay.into_iter().take(MAX_HALLADOS).map(una).collect())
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
        self.lejos.fin = minutos.map(|m| reloj::ahora() + i64::from(m.min(600)) * 60_000);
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
        let url = l.red.direccion.as_ref().map(|d| format!("http://{d}"));
        if url.as_deref() != l.qr.as_ref().map(|(u, _)| u.as_str()) {
            l.qr = url.and_then(|u| qr(&u).map(|q| (u, q)));
        }
        let libres = self.libres().map(|(i, p)| (p.id, i + 1, p.ancho, p.alto)).collect();
        let vista = LejosVista {
            celular: l.celular,
            red: &l.red,
            qr: l.qr.as_ref().map(|(_, q)| q),
            plataforma: l.abierta,
            libres,
            mensaje: &l.mensaje,
            fin: l.fin,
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
        let sigue = self.mesa.programa.sigue(self.mesa.ultimo(), 1).map(|f| (f.id, vista::CosaVista::from(&f.cosa)));
        if l.celular || l.abierta.is_some() {
            let v = PlataformaVista {
                idioma,
                negro: !self.mesa.al_aire(),
                vivo: vista::vivo(&self.mesa),
                sigue: sigue.as_ref().map(|(_, c)| c.clone()),
                despues: self.lo_que_viene(),
                mensaje: &l.mensaje,
                fin: l.fin,
            };
            self.anotar(s, Para::Plataforma, "plataforma", &v);
        }
        if l.celular {
            let v = CelularVista {
                idioma,
                iglesia: self.mesa.estado().iglesia.as_ref().map(|i| i.nombre.clone()).unwrap_or_default(),
                cuadro: self.cuadros,
                presentando: self.mesa.estado().presentando(),
                negro: self.mesa.negro(),
                vivo: vista::vivo(&self.mesa),
                sigue: sigue.map(|(id, _)| id),
            };
            self.anotar(s, Para::Celular, "celular", &v);
            let programa = self.mesa.cambios().programa;
            if l.programa != Some(programa) || !self.enviado.partes.contains_key(&(Para::Celular, "ofrecidas")) {
                l.programa = Some(programa);
                let fila = |f: &versebeam_core::programa::Fila| {
                    ofrecida(&Listo { cosa: f.cosa.clone(), i: 0, fila: Some(f.id) }, String::new())
                };
                let secciones = self.mesa.programa.secciones.iter();
                let v: Vec<(String, Vec<OfrecidaVista>)> =
                    secciones.map(|x| (x.nombre.clone(), x.filas.iter().map(fila).collect())).collect();
                self.anotar(s, Para::Celular, "ofrecidas", &v);
            }
        }
        if l.celular || l.abierta.is_some() {
            let ahora = self.mesa.ahora();
            let falta = [Para::Plataforma, Para::Celular].map(|p| !self.enviado.partes.contains_key(&(p, "hora")));
            if l.hora.is_none_or(|h| ahora >= h + CADA_HORA_MS) || falta.contains(&true) {
                l.hora = Some(ahora);
                let hora = (ahora, reloj::ahora());
                self.anotar(s, Para::Plataforma, "hora", &hora);
                self.anotar(s, Para::Celular, "hora", &hora);
            }
        }
        self.lejos = l;
    }

    /// El primer renglón de la estrofa que sigue, para quien dirige el canto.
    fn lo_que_viene(&self) -> Option<String> {
        let v = self.mesa.vivo()?;
        let c = self.mesa.letra_de(&v.cosa)?;
        c.estrofas().get(v.i + 1).and_then(|e| e.renglones.first().cloned())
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
