//! Lo que pide el operador, y lo que contestan los diálogos y las páginas.

use super::faltan::ver_si_se_saco;
use super::*;
use serde::Deserialize;
use std::path::PathBuf;
use versebeam_core::biblia::INCLUIDAS;
use versebeam_core::mesa::{Accion, Aviso as Dicho, MS_ENTER_REPETIDO, Pedido};
use versebeam_core::pegados::Lugar;
use versebeam_core::programa::Medio;
use versebeam_core::textos::tf;
use versebeam_sistema::medios;
use versebeam_sistema::oido::{self, Aviso};
use versebeam_sistema::{archivos, diapositivas, himnario, programas};

/// Lo que puede pedir el panel, además de lo de la mesa.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "tipo", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Orden {
    Iglesia {
        nombre: String,
        ciudad: String,
    },
    ElegirLogo,
    QuitarLogo,
    Esquina {
        si: bool,
    },
    Color {
        hex: String,
    },
    ElegirFoto,
    QuitarFondo,
    Apariencia {
        moderna: bool,
        centro: bool,
    },
    Novedades {
        si: bool,
    },
    /// Ajustes está abierto: hace falta la muestra.
    VerAjustes {
        si: bool,
    },
    Exportar,
    Importar,

    ImportarCanciones,
    /// Otra Biblia, de un archivo, al lado de la que se lee.
    ElegirSegunda,
    /// Leer con una Biblia de un archivo.
    AbrirBiblia,
    /// Leer con esa: una de las que vienen adentro, o `propia`, la que abrió la
    /// iglesia. Con `segunda`, al lado de la que se está leyendo.
    UsarBiblia {
        cual: String,
        #[serde(default)]
        segunda: bool,
    },
    /// El programa a la vista, o todo el lugar para la Biblia y los himnos.
    VerPrograma {
        si: bool,
    },
    AgregarArchivos {
        seccion: Option<usize>,
    },
    ElegirHimnario,
    QuitarHimnario,
    /// Otra vez la misma carpeta: se copiaron archivos nuevos.
    LeerHimnario,

    /// Mira otra vez la carpeta de la semana.
    VerSemana,
    AgregarSemana {
        elegidas: Vec<Elegida>,
    },
    /// El aviso se va hasta que llegue otra cosa.
    NoSemana,
    ElegirCarpetaSemana,
    /// Otra vez la carpeta de descargas.
    SemanaEnDescargas,

    VerGuardados,
    GuardarPrograma {
        nombre: String,
        /// Ya se dijo que hay uno con ese nombre.
        #[serde(default)]
        reemplazar: bool,
    },
    AbrirPrograma {
        nombre: String,
    },
    BorrarPrograma {
        nombre: String,
    },

    /// Los versículos pegados de otra versión, para verlos.
    VerPegados,
    PegarVersiculos {
        version: String,
        texto: String,
    },
    QuitarPegado {
        lugar: Lugar,
    },

    AbrirGuia,
    Practicar {
        accion: Accion,
    },
    CerrarGuia,

    /// Tocar o arrastrar sobre el monitor en vivo, en partes de la pantalla.
    ResaltarEn {
        desde: (f32, f32),
        hasta: (f32, f32),
    },

    /// Se puede usar un celular, o ya no.
    Celular {
        si: bool,
    },
    EcharCelulares,
    OtraDireccion {
        ip: String,
    },
    /// La pantalla que mira quien habla; `None` la cierra.
    Plataforma {
        id: Option<u32>,
    },
    Mensaje {
        texto: String,
    },
    /// Los minutos que le quedan a quien habla; `None` quita el reloj.
    TiempoDeHablar {
        minutos: Option<u16>,
    },

    Microfono,
    BajarVoz {
        si: bool,
    },
    Actualizar,

    #[serde(untagged)]
    Mesa(Accion),
}

/// Un renglón de la tabla de `--medir`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Medicion {
    pub que: String,
    pub unidad: String,
    pub meta: Option<f64>,
    pub valores: Vec<f64>,
}

/// Lo que cuentan las páginas de lo que están reproduciendo. Nada de esto
/// puede mostrar algo: a lo sumo deja la pantalla en negro.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "tipo", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Medida {
    /// La proyección terminó de dibujar ese cuadro.
    Pintado {
        cuadro: u64,
    },
    Avance {
        envio: u64,
        segundos: f64,
        total: f64,
    },
    Termino {
        envio: u64,
    },
    Fallo {
        envio: u64,
    },
    Paginas {
        id: String,
        cuantas: usize,
    },
    Duracion {
        id: String,
        segundos: f64,
    },
    /// No se pudo abrir para ver cómo es.
    Roto {
        id: String,
    },
    /// Una foto chica del video, para el monitor del panel.
    Fotograma {
        envio: u64,
        datos: String,
    },
    /// Con `--medir`: a cuántos cuadros por segundo dibuja la proyección, y
    /// cuántos pierde el video, de cada cien (-1 sin video).
    #[serde(rename_all = "camelCase")]
    Ritmo {
        por_segundo: f64,
        perdidos: f64,
    },
    /// Midiendo la apertura: qué terminó la página, y a qué hora del sistema.
    Pasos {
        pasos: Vec<(String, f64)>,
    },
    /// Con `--medir`: lo que dio. Lo guarda quien abrió la app.
    Medicion {
        filas: Vec<Medicion>,
    },
    /// Una tecla con la proyección al frente: el control remoto, o una sola
    /// pantalla.
    Tecla {
        tecla: String,
    },
}

/// Lo más grande que se acepta como foto chica del video.
const MAX_FOTOGRAMA: usize = 200_000;
/// Dos toques seguidos del control remoto son uno solo.
const MS_DOS_TOQUES: u64 = 1500;

impl Culto {
    pub fn ordenar(&mut self, o: Orden, e: Escritura) -> Vec<Tarea> {
        self.del_operador(|c| c.cumplir(o, e))
    }

    fn cumplir(&mut self, o: Orden, Escritura(ultima, vistos): Escritura) -> Vec<Tarea> {
        self.escrito.ultima = ultima;
        self.escrito.al_dia(vistos);
        self.escrito.mirar(self.mesa.consulta());
        match o {
            // La de siempre, que es la que queda, todavía no se leyó.
            Orden::Mesa(Accion::QuitarSegunda) if self.leyendo => self.mesa.avisar_problema(t("biblia.cargando")),
            Orden::Mesa(Accion::QuitarSegunda) => {
                let turno = elegir(&self.elecciones.segunda);
                self.opciones.companera = None;
                let e = self.mesa.estado();
                let es_la_base = |b: &Arc<Biblia>| b.nombre == self.base.nombre;
                // Dos distintas de la de siempre: queda la primera.
                if !es_la_base(&e.biblia) && e.segunda.as_ref().is_some_and(|s| !es_la_base(s)) {
                    return self.traer_biblia("rv1909".into(), turno, move |c, base| {
                        // La primera de ahora: pudo cambiar mientras se leía.
                        let p = c.mesa.estado().biblia.clone();
                        if p.nombre == base.nombre {
                            c.mesa.leer_con(base, None, false);
                        } else {
                            c.mesa.leer_con(p, Some(base), false);
                        }
                        c.cambio_la_biblia();
                    });
                }
                // Se quita la agregada, aunque estuviera de primera.
                self.mesa.volver_a_la_base(&self.base.nombre);
                return self.de_la_mesa(Accion::QuitarSegunda);
            }
            Orden::Mesa(Accion::Escribir { texto }) => {
                let texto = self.escrito.leer(texto, vistos);
                let tareas = self.de_la_mesa(Accion::Escribir { texto });
                self.mesa.consulta().clone_into(&mut self.escrito.consulta);
                return tareas;
            }
            // Lo que se está leyendo quedaría mezclado con la plantilla.
            Orden::Mesa(Accion::UsarPlantilla { .. }) if self.leyendo => {
                self.mesa.avisar_problema(t("biblia.cargando"));
            }
            Orden::Mesa(a) => return self.de_la_mesa(a),
            Orden::Iglesia { nombre, ciudad } => self.poner_iglesia(nombre, ciudad),
            Orden::ElegirLogo => return vec![Tarea::Elegir(Que::Logo)],
            Orden::QuitarLogo => self.quitar_logo(),
            Orden::Esquina { si } => {
                self.mesa.logo_en_esquina(si);
                self.cambio_ajustes();
            }
            Orden::Color { hex } => match color::de_hex(&hex) {
                Some(c) => {
                    elegir(&self.elecciones.fondo);
                    self.poner_fondo(Some(Propio::Color(c)));
                }
                None => self.mesa.avisar_problema(t("error.color")),
            },
            Orden::ElegirFoto => return vec![Tarea::Elegir(Que::Foto)],
            Orden::QuitarFondo => {
                elegir(&self.elecciones.fondo);
                self.poner_fondo(None);
            }
            Orden::Apariencia { moderna, centro } => {
                self.mesa.apariencia(Apariencia { sans: moderna, centro });
                self.cambio_ajustes();
            }
            Orden::Novedades { si } => {
                self.mesa.buscar_novedades(si);
                self.cambio_ajustes();
                if si {
                    return self.buscar_novedades();
                }
            }
            Orden::VerAjustes { si } => {
                self.ajustes.abiertos = si;
                self.ajustes.cambio();
            }
            Orden::Exportar => return vec![Tarea::Elegir(Que::Exportar)],
            // Con algo en el proyector, lo importado cambiaría lo que ve la
            // iglesia.
            Orden::Importar if self.mesa.al_aire() => self.mesa.avisar_problema(t("config.presentando")),
            Orden::Importar => return vec![Tarea::Elegir(Que::Importar)],

            Orden::ImportarCanciones => return vec![Tarea::Elegir(Que::Canciones)],
            Orden::UsarBiblia { cual, segunda } => return self.usar_biblia(cual, segunda),
            Orden::VerPrograma { si } => {
                self.opciones.programa = Some(si);
                self.ajustes.cambio();
            }
            Orden::ElegirSegunda => return vec![Tarea::Elegir(Que::Biblia { segunda: true })],
            Orden::AbrirBiblia => return vec![Tarea::Elegir(Que::Biblia { segunda: false })],
            Orden::AgregarArchivos { seccion } => return vec![Tarea::Elegir(Que::Archivos(seccion))],
            Orden::ElegirHimnario => return vec![Tarea::Elegir(Que::Himnario)],
            Orden::QuitarHimnario => {
                elegir(&self.elecciones.himnario);
                self.opciones.himnario = None;
                self.poner_himnario(Default::default());
            }
            Orden::LeerHimnario => {
                if let Some(r) = self.opciones.himnario.clone() {
                    return vec![Self::leer_himnario(r, true, elegir(&self.elecciones.himnario))];
                }
            }

            Orden::VerSemana => return self.mirar_la_semana(),
            Orden::AgregarSemana { elegidas } => self.agregar_la_semana(&elegidas),
            Orden::NoSemana => self.no_por_ahora(),
            Orden::ElegirCarpetaSemana => return vec![Tarea::Elegir(Que::Semana)],
            Orden::SemanaEnDescargas => return self.carpeta_elegida_para_la_semana(None),

            Orden::VerGuardados => return vec![Self::listar_guardados()],
            Orden::GuardarPrograma { nombre, reemplazar } => return self.guardar_programa(&nombre, reemplazar),
            // El que se está leyendo se mezclaría con el que se abre.
            Orden::AbrirPrograma { .. } if self.leyendo => self.mesa.avisar_problema(t("biblia.cargando")),
            Orden::AbrirPrograma { nombre } => match programas::abrir(&nombre) {
                Ok((p, roto)) => {
                    self.mesa.listo_el_formulario();
                    self.mesa.abrir_programa(p, Some(tf("programa.abierto", &[&reloj::en_palabras(&nombre)])));
                    self.seguir_al_programa();
                    // Uno de hoy sigue en su archivo.
                    self.opciones.del_dia = Some(nombre).filter(|n| programas::es_del_dia(n, &reloj::hoy()));
                    if let Some(r) = roto {
                        self.mesa.avisar_problema(r);
                    }
                }
                Err(e) => self.mesa.avisar_problema(tf("programa.no_abre", &[&nombre, &e])),
            },
            Orden::BorrarPrograma { nombre } => {
                if let Err(e) = programas::borrar(&nombre) {
                    self.mesa.avisar_problema(e);
                }
                return vec![Self::listar_guardados()];
            }

            // La guía explica Presentar: con algo en vivo no es el momento.
            Orden::VerPegados => self.ver_pegados(),
            Orden::PegarVersiculos { version, texto } => return self.pegar_versiculos(&version, &texto),
            Orden::QuitarPegado { lugar } => return self.quitar_pegado(lugar),

            Orden::AbrirGuia if self.mesa.al_aire() => self.mesa.avisar_problema(t("aviso.guia_presentando")),
            Orden::AbrirGuia => self.abrir_guia(),
            Orden::Practicar { accion } => {
                let ahora = self.mesa.ahora();
                if let Some(g) = &mut self.guia {
                    g.practicar(accion, ahora);
                }
            }
            Orden::CerrarGuia => {
                self.guia = None;
                // Vista o salteada, no vuelve sola.
                self.guardado.ya_se_uso();
            }

            Orden::ResaltarEn { desde, hasta } => self.mesa.resaltar_en(desde, hasta),

            Orden::Celular { si } => return self.celular(si),
            Orden::EcharCelulares => return vec![Tarea::Red(PedidoRed::Echar)],
            Orden::OtraDireccion { ip } => return self.otra_direccion(ip),
            Orden::Plataforma { id } => self.abrir_plataforma(id),
            Orden::Mensaje { texto } => self.mensaje(&texto),
            Orden::TiempoDeHablar { minutos } => self.tiempo(minutos),

            Orden::Microfono => return self.microfono(),
            Orden::BajarVoz { si } => return self.bajar_voz(si),
            Orden::Actualizar => return self.actualizar(),
        }
        Vec::new()
    }

    pub fn de_la_mesa(&mut self, a: Accion) -> Vec<Tarea> {
        // Cerrar dos veces seguidas pierde lo que no se pudo guardar.
        if a != Accion::Cerrar {
            self.guardado.sigue_trabajando();
        }
        if a == Accion::Apagar {
            self.un_gesto();
        }
        let pantalla = matches!(a, Accion::ElegirPantalla { .. });
        if matches!(a, Accion::Formulario { .. }) {
            self.ya_hay = None;
        }
        let canciones = matches!(a, Accion::GuardarCancion { .. }).then(|| self.mesa.cambios().canciones);
        let pedidos = self.mesa.hacer(a);
        self.seguir_al_programa();
        // «Está guardada» no sería cierto.
        if canciones.is_some_and(|n| n != self.mesa.cambios().canciones) && self.canciones_sin_leer() {
            self.mesa.avisar_problema(t("sin_guardar.no_leido"));
        }
        if pantalla {
            self.ajustes.cambio();
        }
        let mut tareas = Vec::new();
        for p in pedidos {
            match p {
                Pedido::Salir if self.leyendo && !self.guardado.insistio => self.cerrar_al_leer(),
                Pedido::Salir if self.se_puede_cerrar() => tareas.push(Tarea::Salir),
                Pedido::Salir => {}
                Pedido::ExtenderPantallas => tareas.push(Tarea::Extender),
                Pedido::AbrirAjustes => self.ajustes.abrir_en_la_iglesia(),
            }
        }
        tareas
    }

    /// Lo que cuenta una página. `de`: cuál.
    pub fn medir(&mut self, m: Medida, de: Para) -> Vec<Tarea> {
        match m {
            Medida::Pintado { cuadro } if de == Para::Proyeccion && cuadro == self.cuadros => {
                if let Some(t) = self.mandado_en.take()
                    && self.tardanzas.len() < 10_000
                {
                    self.tardanzas.push((cuadro, t.elapsed().as_secs_f64() * 1000.0));
                }
                if let Some(m) = &mut self.midiendo {
                    m.pintado = cuadro;
                }
            }
            Medida::Pintado { .. } | Medida::Medicion { .. } | Medida::Pasos { .. } => {}
            Medida::Ritmo { por_segundo, perdidos } => {
                if let Some(m) = &mut self.midiendo {
                    (m.vuelta, m.ritmo, m.video) = (m.vuelta + 1, por_segundo, perdidos);
                }
            }
            Medida::Avance { envio, segundos, total } => self.mesa.avance(envio, segundos, total),
            Medida::Termino { envio } => self.mesa.termino(envio),
            Medida::Fallo { envio } => return self.mesa.fallo(envio).map(ver_si_se_saco).into_iter().collect(),
            Medida::Paginas { id, cuantas } => {
                if let Some(r) = self.ruta(&id) {
                    self.mesa.paginas(&r, cuantas);
                }
            }
            Medida::Duracion { id, segundos } => {
                if let Some(r) = self.ruta(&id)
                    && let Some(c) = medios::clase(r.as_ref())
                {
                    self.mesa.duracion(c, &r, segundos);
                }
            }
            Medida::Roto { id } => {
                if let Some(r) = self.ruta(&id) {
                    self.mesa.no_abre(&r);
                    let clase = medios::clase(r.as_ref());
                    let medio = clase.map(|clase| Medio { clase, titulo: String::new(), ruta: r, segundos: None });
                    return medio.map(ver_si_se_saco).into_iter().collect();
                }
            }
            Medida::Fotograma { envio, datos } => {
                let es_foto = datos.starts_with("data:image/jpeg;base64,") && datos.len() < MAX_FOTOGRAMA;
                if es_foto && de == Para::Proyeccion {
                    self.fotograma = Some((envio, datos));
                }
            }
            Medida::Tecla { tecla } if de == Para::Proyeccion => return self.del_operador(|c| c.control(&tecla)),
            Medida::Tecla { .. } => {}
        }
        Vec::new()
    }

    /// El control remoto del que predica: pasar, volver y negro. Con una sola
    /// pantalla, también lo que saca la proyección de encima del panel.
    fn control(&mut self, tecla: &str) -> Vec<Tarea> {
        let a = match tecla {
            "ArrowDown" | "ArrowRight" | "PageDown" | " " | "Enter" => Accion::Paso { paso: 1 },
            "ArrowUp" | "ArrowLeft" | "PageUp" => Accion::Paso { paso: -1 },
            // El control remoto tiene un solo botón de negro: el segundo toque
            // vuelve, pero no uno pegado al primero. F8 nunca muestra.
            "b" | "B" | "." if self.mesa.negro() => {
                if self.negro_del_control.is_some_and(|t| self.mesa.ahora() < t + MS_DOS_TOQUES) {
                    return Vec::new();
                }
                Accion::Volver
            }
            "b" | "B" | "." | "F8" => {
                self.negro_del_control = Some(self.mesa.ahora());
                Accion::Apagar
            }
            "Escape" => Accion::Escape,
            "F5" => Accion::Presentar,
            _ => return Vec::new(),
        };
        self.de_la_mesa(a)
    }

    pub(super) fn ruta(&self, id: &str) -> Option<String> {
        match self.medios.fuente(id)? {
            Fuente::Archivo(r) => Some(r.to_string_lossy().into_owned()),
            Fuente::Datos(..) => None,
        }
    }

    /// Leer con esa Biblia, o ponerla al lado de la que se está leyendo.
    fn usar_biblia(&mut self, cual: String, segunda: bool) -> Vec<Tarea> {
        let propia = self.opciones.biblia_propia.clone().filter(|_| cual == "propia");
        let de_adentro = INCLUIDAS.iter().find(|i| i.id == cual).map(|i| i.nombre.to_owned());
        let Some(nombre) = de_adentro.or(propia) else { return Vec::new() };
        let turno = self.elegir_biblia(segunda);
        let e = self.mesa.estado();
        let esta_al_lado = e.segunda.as_ref().is_some_and(|b| b.nombre == nombre);
        if e.biblia.nombre == nombre || esta_al_lado {
            // Ya leída: cambian de lugar, o se muestran las dos.
            if esta_al_lado && !segunda {
                self.mesa.hacer(Accion::Intercambiar);
            } else if esta_al_lado && !e.doble {
                self.mesa.hacer(Accion::Doble);
            }
            self.cambio_la_biblia();
            return Vec::new();
        }
        if cual == "rv1909" && self.leyendo {
            // Sin leer está vacía.
            self.mesa.avisar_problema(t("biblia.cargando"));
            return Vec::new();
        }
        self.traer_biblia(cual, turno, move |c, b| c.poner_biblia(b, segunda))
    }

    fn elegir_biblia(&self, segunda: bool) -> Turno {
        elegir(if segunda { &self.elecciones.segunda } else { &self.elecciones.biblia })
    }

    /// Lee una Biblia en otro hilo y hace algo con ella, si no se eligió otra.
    fn traer_biblia(
        &self,
        cual: String,
        turno: Turno,
        despues: impl FnOnce(&mut Self, Arc<Biblia>) + Send + 'static,
    ) -> Vec<Tarea> {
        let (base, pegados, copia) = (self.base.clone(), self.pegados.clone(), self.guardado.copia.clone());
        vec![en_hilo(move || {
            let r = match (&*cual, copia) {
                // Todavía no llegó al disco.
                ("propia", Some(d)) => archivos::leer_biblia(&d),
                ("propia", None) => archivos::leer_propia().map(|(b, _)| b),
                ("rv1909", _) => {
                    let b = pegados.sobre(&base);
                    b.indice();
                    Ok(Arc::new(b))
                }
                (id, _) => archivos::leer_incluida(id),
            };
            Box::new(move |c| {
                match r {
                    _ if !turno.sigue() => {}
                    Ok(b) => despues(c, b),
                    Err(e) => c.mesa.avisar_problema(e),
                }
                Vec::new()
            })
        })]
    }

    /// Esta pasa a ser la primera, o la que sale al lado de la primera.
    fn poner_biblia(&mut self, b: Arc<Biblia>, segunda: bool) {
        let e = self.mesa.estado();
        let (p, otra, doble) = (e.biblia.clone(), e.segunda.clone(), e.doble);
        let es_la_base = |b: &Arc<Biblia>| b.nombre == self.base.nombre;
        let (primera, al_lado, doble) = match otra {
            // Ya es una de las dos: nunca la misma de los dos lados.
            otra if b.nombre == p.nombre => (b, otra, doble),
            Some(s) if s.nombre == b.nombre && !segunda => (b, Some(p), doble),
            _ if segunda => (p, Some(b), true),
            Some(s) if doble => (b, Some(s), true),
            // Una sola: la de siempre queda a mano para volver.
            Some(s) if es_la_base(&s) => (b, Some(s), false),
            _ => (b, Some(p), false),
        };
        self.mesa.leer_con(primera, al_lado, doble);
        self.cambio_la_biblia();
    }

    fn cambio_la_biblia(&mut self) {
        self.anotar_biblias();
        self.avisar_biblia();
        self.vuelta += 1;
        self.cambio_ajustes();
    }

    /// Cuáles son las dos, para la próxima vez. Una de las dos se guarda como
    /// «la segunda»; la otra, solo si no es la de siempre.
    fn anotar_biblias(&mut self) {
        let e = self.mesa.estado();
        let Some(s) = e.segunda.as_ref() else {
            self.opciones.companera = None;
            return;
        };
        let (p, s) = (e.biblia.nombre.clone(), s.nombre.clone());
        let propia = self.opciones.biblia_propia.clone();
        let (una, otra) = if propia.as_ref() == Some(&p) || s == self.base.nombre { (p, s) } else { (s, p) };
        let id = |n: &str| INCLUIDAS.iter().find(|i| i.nombre == n).map(|i| i.id);
        self.opciones.companera = id(&otra).filter(|_| otra != self.base.nombre).map(str::to_owned);
        if self.guardado.archivo_segunda.as_ref().is_none_or(|(n, _)| *n != una) {
            let ruta = if propia.as_ref() == Some(&una) { archivos::ruta_propia() } else { None };
            let ruta = ruta.or_else(|| id(&una).map(archivos::ruta_incluida));
            self.guardado.archivo_segunda = ruta.map(|r| (una, r));
        }
    }

    fn avisar_biblia(&mut self) {
        let e = self.mesa.estado();
        let dicho = match e.segunda.as_ref().filter(|_| e.doble) {
            Some(s) => tf("biblia.las_dos", &[&e.biblia.nombre, &s.nombre]),
            None => tf("biblia.ahora", &[&e.biblia.nombre]),
        };
        self.mesa.avisar(dicho);
    }

    /// Lo elegido en un diálogo. Vacío: se canceló.
    pub fn elegido(&mut self, que: Que, rutas: Vec<PathBuf>) -> Vec<Tarea> {
        let Some(ruta) = rutas.first().cloned() else { return Vec::new() };
        match que {
            Que::Logo => vec![Self::leer_logo(ruta, elegir(&self.elecciones.logo))],
            Que::Foto => vec![Self::leer_foto(ruta, elegir(&self.elecciones.fondo))],
            Que::Canciones => vec![Self::traer_canciones(rutas, None)],
            Que::Biblia { segunda } => {
                let turno = self.elegir_biblia(segunda);
                vec![en_hilo(move || {
                    let r = std::fs::read(&ruta).map_err(|_| t("error.leer").to_owned());
                    let b = r.and_then(|d| Ok((archivos::leer_biblia(&d)?, d)));
                    Box::new(move |c| {
                        match b {
                            _ if !turno.sigue() => {}
                            Ok((b, d)) => c.abrio_biblia(b, d, ruta, segunda),
                            Err(e) => c.mesa.segunda_leida(Err(e)),
                        }
                        c.cambio_ajustes();
                        Vec::new()
                    })
                })]
            }
            Que::Archivos(seccion) => {
                // Junto con los videos pueden venir letras. Un PowerPoint acá es
                // de quien predica, no una canción: se dice cómo pasarlo.
                let es_letra = |r: &PathBuf| archivos::es_de_canciones(r) && !diapositivas::es(r);
                let (letras, rutas): (Vec<_>, Vec<_>) = rutas.into_iter().partition(es_letra);
                let mut dicho = None;
                if !rutas.is_empty() {
                    let (hay, no) = medios::separar(&rutas);
                    self.mesa.callar();
                    self.mesa.agregar_medios(hay, seccion);
                    if let Some(no) = no {
                        self.mesa.sumar_problema(&no);
                    }
                    dicho = self.mesa.aviso().cloned().map(|a| (a, self.mesa.cambios().programa));
                }
                if letras.is_empty() { Vec::new() } else { vec![Self::traer_canciones(letras, dicho)] }
            }
            Que::Himnario => vec![Self::leer_himnario(ruta, true, elegir(&self.elecciones.himnario))],
            Que::Semana => self.carpeta_elegida_para_la_semana(Some(ruta)),
            Que::Exportar => {
                self.exportar(&ruta);
                Vec::new()
            }
            Que::Importar => self.importar(&ruta),
        }
    }

    /// Una Biblia de un archivo. La copia la escribe quien guarda todo, en su
    /// orden: con dos abiertas de apuro queda la última.
    fn abrio_biblia(&mut self, b: Arc<Biblia>, datos: Vec<u8>, ruta: PathBuf, segunda: bool) {
        self.opciones.biblia_propia = Some(b.nombre.clone());
        self.guardado.copia = Some(Arc::new(datos));
        self.guardado.archivo_segunda = Some((b.nombre.clone(), ruta));
        let nombre = b.nombre.clone();
        self.poner_biblia(b, segunda);
        let e = self.mesa.estado();
        let de_archivo = |n: &str| n != nombre && n != self.base.nombre && INCLUIDAS.iter().all(|i| i.nombre != n);
        let otra = [Some(&e.biblia), e.segunda.as_ref()].into_iter().flatten().find(|b| de_archivo(&b.nombre));
        if let Some(o) = otra.map(|o| o.nombre.clone()) {
            self.mesa.avisar_problema(tf("biblia.una_de_archivo", &[&nombre, &o]));
        }
    }

    // ---- Canciones, himnario y programas ----

    /// `dicho`: lo que ya se avisó de lo que vino junto, y con qué cambio del
    /// programa. Esto no lo tapa.
    fn traer_canciones(rutas: Vec<PathBuf>, dicho: Option<(Dicho, u64)>) -> Tarea {
        en_hilo(move || {
            let x = archivos::traer_canciones(&rutas);
            Box::new(move |c| {
                c.sumar_traidas(x, dicho);
                Vec::new()
            })
        })
    }

    fn sumar_traidas(&mut self, x: archivos::Traidas, dicho: Option<(Dicho, u64)>) {
        let ya = |c: &Arc<versebeam_core::cancion::Cancion>| self.mesa.estado().cancion(c.titulo()).is_some();
        let (estaban, nuevas): (Vec<_>, Vec<_>) = x.canciones.into_iter().partition(ya);
        let mut partes = Vec::new();
        let titulos: std::collections::HashSet<String> = nuevas.iter().map(|c| c.titulo().to_owned()).collect();
        match versebeam_core::cancion::sin_repetir(nuevas) {
            n if n.is_empty() => {}
            n => {
                let antes = self.mesa.estado().canciones.len();
                let (eran, con_numero) = (n.len(), n.iter().filter(|c| !titulos.contains(c.titulo())).count());
                self.mesa.sumar_canciones(n);
                let entraron = self.mesa.estado().canciones.len() - antes;
                partes.push(match entraron {
                    1 => t("canciones.sumada").to_owned(),
                    n => tf("canciones.sumadas", &[&n]),
                });
                match con_numero {
                    0 => {}
                    1 => partes.push(t("canciones.numerada").to_owned()),
                    n => partes.push(tf("canciones.numeradas", &[&n])),
                }
                if entraron < eran {
                    partes.push(tf("cancion.llena", &[&versebeam_core::cancion::MAX_CANCIONES]));
                }
            }
        }
        match estaban.len() {
            0 => {}
            1 => partes.push(t("canciones.ya_estaba").to_owned()),
            n => partes.push(tf("canciones.ya_estaban", &[&n])),
        }
        let malas = !x.fallidas.is_empty();
        match &x.fallidas[..] {
            [] => {}
            [(archivo, por)] => partes.push(tf("canciones.no_entro", &[archivo, por])),
            v => {
                let nombres: Vec<&str> = v.iter().take(3).map(|(n, _)| n.as_str()).collect();
                let lista = nombres.join(", ") + if v.len() > 3 { "…" } else { "" };
                partes.push(tf("canciones.no_entraron", &[&v.len(), &lista]));
            }
        }
        // Si el programa cambió mientras se leía, «Deshacer» sería de otra cosa.
        let ahora = self.mesa.cambios().programa;
        let dicho = dicho.map(|(a, n)| Dicho { deshace: a.deshace && n == ahora, ..a });
        self.mesa.avisar_despues_de(dicho, &partes.join(" "), malas);
    }

    pub(super) fn leer_himnario(ruta: PathBuf, avisar: bool, turno: Turno) -> Tarea {
        en_hilo(move || {
            let r = himnario::leer(&ruta);
            Box::new(move |c| {
                match r {
                    _ if !turno.sigue() => {}
                    Ok((h, informe)) => {
                        c.opciones.himnario = Some(ruta);
                        if avisar {
                            let hay = [&informe.letras, &informe.audios, &informe.videos];
                            c.mesa.avisar(tf("himnario.listo", &hay.map(|x| x as &dyn std::fmt::Display)));
                        }
                        c.ajustes.informe = Some(informe);
                        c.poner_himnario(h);
                    }
                    // La carpeta puede estar en una memoria USB que hoy no está.
                    Err(e) => {
                        // Al abrir no es lo único que pudo salir mal.
                        if avisar {
                            c.mesa.callar();
                        }
                        c.mesa.sumar_problema(&tf("himnario.no_se_leyo", &[&e]));
                    }
                }
                Vec::new()
            })
        })
    }

    pub(super) fn poner_himnario(&mut self, h: versebeam_core::himnario::Himnario) {
        if h.himnos().is_empty() {
            self.ajustes.informe = None;
        }
        self.mesa.poner_himnario(h);
        self.himnarios += 1;
        self.vuelta += 1;
        self.ajustes.cambio();
    }

    /// Si ya hay uno, pregunta: el nombre del archivo no siempre es el que se
    /// escribió, y el panel no puede saberlo.
    fn guardar_programa(&mut self, nombre: &str, reemplazar: bool) -> Vec<Tarea> {
        let ahora = self.mesa.ahora();
        if self.ya_hay.as_ref().is_some_and(|(n, _, t)| n == nombre && ahora < t + MS_ENTER_REPETIDO) {
            return Vec::new();
        }
        let hay = programas::ya_hay(nombre);
        if let Some(n) = hay.as_ref().filter(|_| !reemplazar) {
            self.ya_hay = Some((nombre.to_owned(), n.clone(), ahora));
            return Vec::new();
        }
        self.ya_hay = None;
        match programas::guardar_como(&self.mesa.programa, hay.as_deref().unwrap_or(nombre)) {
            Ok(n) => {
                self.mesa.listo_el_formulario();
                self.mesa.avisar(tf("programa.guardado", &[&n]));
                return vec![Self::listar_guardados()];
            }
            Err(e) => self.mesa.avisar_problema(tf("programa.no_guardado", &[&e])),
        }
        Vec::new()
    }

    fn listar_guardados() -> Tarea {
        en_hilo(|| {
            let hay = programas::guardados();
            Box::new(move |c| {
                c.guardados = Some(hay);
                Vec::new()
            })
        })
    }

    // ---- La voz ----

    fn microfono(&mut self) -> Vec<Tarea> {
        match self.voz {
            Voz::Apagada if oido::instalada() => {
                self.voz = Voz::Escuchando(String::new());
                vec![Tarea::Escuchar(self.turno())]
            }
            Voz::Apagada => {
                self.voz = Voz::Pregunta;
                Vec::new()
            }
            Voz::Bajando(_) => Vec::new(),
            Voz::Pregunta | Voz::Escuchando(_) => {
                self.apagar_voz(Voz::Apagada);
                Vec::new()
            }
        }
    }

    fn apagar_voz(&mut self, v: Voz) {
        self.voz = v;
        self.turno();
    }

    fn bajar_voz(&mut self, si: bool) -> Vec<Tarea> {
        match (&self.voz, si) {
            (Voz::Pregunta, true) => {
                self.voz = Voz::Bajando(0);
                vec![Tarea::BajarVoz(self.turno())]
            }
            (Voz::Pregunta | Voz::Bajando(_), false) => {
                self.apagar_voz(Voz::Apagada);
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    /// Lo que avisa el micrófono o la bajada. De un turno viejo, nada.
    pub fn oir(&mut self, a: Aviso, turno: &Turno) -> Vec<Tarea> {
        if !turno.sigue() {
            return Vec::new();
        }
        match a {
            Aviso::Bajado(p) => self.voz = Voz::Bajando(p),
            // Recién bajado espera otro clic: el micrófono se enciende solo
            // cuando el operador lo pide.
            Aviso::Listo => {
                self.apagar_voz(Voz::Apagada);
                self.mesa.avisar(t("voz.lista"));
            }
            Aviso::Oido(texto, firme) => {
                self.voz = Voz::Escuchando(texto);
                if let Some(f) = firme {
                    self.mesa.oido(&f);
                }
            }
            Aviso::SinSonido => self.mesa.avisar_problema(t("voz.sin_sonido")),
            Aviso::Roto(e) => {
                self.apagar_voz(Voz::Pregunta);
                self.mesa.avisar_problema(e);
            }
            Aviso::Fallo(e) => {
                self.apagar_voz(Voz::Apagada);
                self.mesa.avisar_problema(e);
            }
            Aviso::Sigue => {}
        }
        Vec::new()
    }

    // ---- Versiones nuevas ----

    pub(super) fn buscar_novedades(&self) -> Vec<Tarea> {
        if !self.mesa.estado().buscar_novedades {
            return Vec::new();
        }
        vec![en_hilo(|| {
            let v = versiones::buscar();
            Box::new(move |c| {
                c.mesa.poner_novedad(v);
                Vec::new()
            })
        })]
    }

    fn actualizar(&mut self) -> Vec<Tarea> {
        let Some(v) = self.mesa.novedad().map(str::to_owned).filter(|_| !self.bajando_version) else {
            return Vec::new();
        };
        self.bajando_version = true;
        self.mesa.avisar(tf("version.bajando", &[&v]));
        vec![en_hilo(|| {
            let r = versiones::bajar();
            Box::new(move |c| {
                c.bajando_version = false;
                match r {
                    // Mientras bajaba se mandó algo: instalar cerraría la
                    // proyección. Queda ofrecida para después.
                    Ok(_) if !c.mesa.se_puede_instalar() || !c.se_puede_cerrar() => {
                        c.mesa.avisar(t("version.despues"));
                        Vec::new()
                    }
                    Ok(b) => vec![Tarea::Instalar(b)],
                    Err(e) => {
                        c.mesa.avisar_problema(tf("error.actualizar", &[&e]));
                        Vec::new()
                    }
                }
            })
        })]
    }
}

/// Un trabajo para otro hilo.
pub(super) fn en_hilo(f: impl FnOnce() -> Luego + Send + 'static) -> Tarea {
    Tarea::EnHilo(Box::new(f))
}
