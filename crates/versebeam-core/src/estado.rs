//! El estado de Versebeam y los mensajes que lo cambian.
//!
//! La promesa: al proyector solo llega lo que el operador mandó. Lo que se
//! proyecta sale de `vivo`, y `vivo` solo cambia con Enter, avanzar y
//! retroceder. Negro, letra, tema y F5 cambian cómo se ve. Nada más lo toca.

use crate::{
    Biblia,
    cita::{self, Lectura, Pasaje},
    libros::LIBROS,
    maqueta::{Diapositiva, Medidor, TAMANOS},
};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Tema {
    #[default]
    Oscuro,
    Claro,
}

/// Una pantalla conectada, en unidades lógicas.
#[derive(Clone, Debug, PartialEq)]
pub struct Pantalla {
    pub id: u32,
    pub x: i32,
    pub y: i32,
    pub ancho: u32,
    pub alto: u32,
    pub escala: f32,
}

/// Cómo están conectadas las pantallas.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Pantallas {
    pub lista: Vec<Pantalla>,
    /// Windows muestra lo mismo en todas: la gente vería el panel.
    pub duplicadas: bool,
    /// Pantalla donde está el panel.
    pub panel: Option<u32>,
}

/// Lo que muestra la portada: lo escribe cada iglesia y se guarda en su computadora.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Iglesia {
    pub nombre: String,
    pub ciudad: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Mensaje {
    /// Nuevo texto del buscador.
    Escribir(String),
    Enter,
    Siguiente,
    Anterior,
    Escape,
    Negro,
    /// Letra más grande (+1) o más chica (-1).
    Letra(i8),
    Tema,
    /// F5 o el botón Presentar.
    Presentar,
    /// F6 o el botón Portada: el nombre de la iglesia en el proyector.
    Portada,
    /// Clic derecho en «Portada»: cambiar nombre, ciudad o logo.
    EditarIglesia,
    /// El operador guardó los datos de la portada.
    GuardarIglesia(Iglesia),
    /// Clic en un versículo del capítulo; con Shift extiende el pasaje.
    Clic {
        versiculo: u16,
        extender: bool,
    },
    ElegirOpcion(usize),
    /// Botón «Cambiar Biblia».
    CambiarBiblia,
    /// Resultado de leer el archivo elegido.
    BibliaLeida(Result<Arc<Biblia>, String>),
    Pantallas(Pantallas),
    ElegirPantalla(u32),
    /// Botón «Extender pantallas».
    Extender,
    Confirmar,
    Cancelar,
    /// El operador quiere cerrar el panel.
    Cerrar,
    /// El reloj llegó a este milisegundo.
    Tic(u64),
}

/// Lo que la app tiene que hacer afuera del estado.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Efecto {
    ElegirArchivo,
    /// Guardar los datos de la portada en esta computadora.
    GuardarIglesia(Iglesia),
    ExtenderPantallas,
    Salir,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confirmacion {
    Terminar,
    Cerrar,
    Duplicadas,
}

/// Lo que muestra el proyector en un instante.
#[derive(Clone, Debug, PartialEq)]
pub enum Cuadro {
    Negro,
    Diapositiva(Diapositiva),
    /// La portada, con los datos que había cuando se apretó F6.
    Portada(Iglesia),
}

impl Cuadro {
    /// Texto y cita visibles (para comparar contenidos).
    pub fn contenido(&self) -> Option<(String, String)> {
        match self {
            Cuadro::Negro => None,
            Cuadro::Diapositiva(d) => Some((d.texto(), d.cita.texto.clone())),
            Cuadro::Portada(i) => Some((i.nombre.clone(), i.ciudad.clone())),
        }
    }
}

/// El versículo que está en vivo.
#[derive(Clone, Debug, PartialEq)]
pub struct Vivo {
    pub pasaje: Pasaje,
    pub versiculo: u16,
    pub parte: usize,
    texto: String,
    /// Nombre de la Biblia de la que salió el texto: no cambia si después se
    /// carga otra.
    biblia: String,
    /// Primera palabra de la parte que se ve. Al cambiar la letra o la pantalla
    /// se busca la parte que la contiene, así la iglesia no salta de lugar.
    palabra: Option<usize>,
}

/// La transición del texto dura 250 ms en total (la columna no se mueve).
pub const DURACION_MS: u64 = 250;

/// Qué está en vivo, si hay negro, la resolución y el tamaño de letra.
/// Lo que define el cuadro: el texto entra también, porque el mismo pasaje en
/// otra Biblia es otro cuadro.
type ClaveCuadro = (Option<(Pasaje, u16, usize, String)>, Option<Iglesia>, bool, (u32, u32), i8);
const MAX_CONSULTA: usize = 120;
/// Letras como máximo del nombre y de la ciudad de la portada: con más, tapaban la séptima columna.
pub const MAX_IGLESIA: usize = 80;

pub struct Estado {
    pub biblia: Arc<Biblia>,
    pub consulta: String,
    pub lectura: Lectura,
    /// Lo que saldría con Enter.
    pub listo: Option<Pasaje>,
    ancla: Option<u16>,
    /// Capítulo que se ve a la izquierda.
    pub capitulo: Option<(usize, u16)>,
    pub vivo: Option<Vivo>,
    pub negro: bool,
    pub presentando: bool,
    /// Una sola pantalla: la proyección tapa el panel.
    pub superpuesta: bool,
    pub superpuesta_visible: bool,
    pub pantallas: Pantallas,
    pub elegida: Option<u32>,
    pub tema: Tema,
    pub tamano: i8,
    pub ahora: u64,
    pub duracion: u64,
    pub aviso: Option<String>,
    pub confirmar: Option<Confirmacion>,
    /// Datos guardados de la portada.
    pub iglesia: Option<Iglesia>,
    /// La portada que está en el proyector (se copió al apretar F6).
    pub portada: Option<Iglesia>,
    /// El panel muestra el formulario de la portada.
    pub editar_iglesia: bool,
    cuadro: Cuadro,
    anterior: Option<(Cuadro, u64)>,
    /// Lo que determinó el cuadro actual; si no cambia, no se recalcula.
    clave_cuadro: Option<ClaveCuadro>,
    medidor: Medidor,
}

impl Estado {
    pub fn new(biblia: Arc<Biblia>) -> Self {
        Self::con_medidor(biblia, Medidor::default())
    }

    pub fn con_medidor(biblia: Arc<Biblia>, medidor: Medidor) -> Self {
        Self {
            biblia,
            consulta: String::new(),
            lectura: Lectura::Vacia,
            listo: None,
            ancla: None,
            capitulo: None,
            vivo: None,
            negro: false,
            presentando: false,
            superpuesta: false,
            superpuesta_visible: false,
            pantallas: Pantallas::default(),
            elegida: None,
            tema: Tema::Oscuro,
            tamano: 0,
            ahora: 0,
            duracion: DURACION_MS,
            aviso: None,
            confirmar: None,
            iglesia: None,
            portada: None,
            editar_iglesia: false,
            cuadro: Cuadro::Negro,
            anterior: None,
            clave_cuadro: None,
            medidor,
        }
    }

    /// Devuelve el medidor (para reusar sus mediciones en otro estado).
    pub fn soltar_medidor(self) -> Medidor {
        self.medidor
    }

    pub fn medidor(&mut self) -> &mut Medidor {
        &mut self.medidor
    }

    /// Pantalla donde tiene que estar la ventana de proyección, si tiene que estar.
    pub fn destino(&self) -> Option<&Pantalla> {
        if !self.presentando {
            return None;
        }
        let p = &self.pantallas;
        if self.superpuesta {
            return self.superpuesta_visible.then(|| self.pantalla_panel()).flatten();
        }
        if p.duplicadas {
            return None;
        }
        let otras = || p.lista.iter().filter(|s| Some(s.id) != p.panel);
        otras().find(|s| Some(s.id) == self.elegida).or_else(|| otras().next())
    }

    fn pantalla_panel(&self) -> Option<&Pantalla> {
        let p = &self.pantallas;
        p.lista.iter().find(|s| Some(s.id) == p.panel).or(p.lista.first())
    }

    /// Se está presentando, pero el proyector se fue (cable, apagado): la iglesia
    /// no ve nada y el panel tiene que decirlo.
    pub fn proyector_desconectado(&self) -> bool {
        self.presentando && !self.superpuesta && !self.hay_proyector()
    }

    /// Hay otra pantalla además de la del panel.
    pub fn hay_proyector(&self) -> bool {
        !self.pantallas.duplicadas && self.pantallas.lista.iter().any(|s| Some(s.id) != self.pantallas.panel)
    }

    /// Tamaño de la proyección: la pantalla de destino o, si no hay, 1920×1080.
    pub fn resolucion(&self) -> (u32, u32) {
        let p = self.destino().or_else(|| {
            let p = &self.pantallas;
            p.lista.iter().find(|s| Some(s.id) != p.panel && !p.duplicadas)
        });
        p.map_or((1920, 1080), |s| (s.ancho.max(1), s.alto.max(1)))
    }

    /// Lo que se ve en el proyector ahora: el cuadro actual y, durante la
    /// transición, el anterior con su opacidad (1 → 0).
    pub fn proyeccion(&self) -> (&Cuadro, Option<(&Cuadro, f32)>) {
        let anterior = self.anterior.as_ref().and_then(|(c, inicio)| {
            let t = self.ahora.saturating_sub(*inicio) as f32 / self.duracion.max(1) as f32;
            (t < 1.0).then(|| (c, 1.0 - suave(t)))
        });
        (&self.cuadro, anterior)
    }

    /// Lo que efectivamente se proyecta (None: la ventana no está).
    pub fn visible(&self) -> Option<&Cuadro> {
        self.destino().map(|_| &self.cuadro)
    }

    /// Cómo se vería «Listo» en el proyector.
    pub fn vista_listo(&mut self) -> Option<Diapositiva> {
        let p = self.listo?;
        let texto = self.biblia.versiculo(p.libro, p.capitulo, p.desde)?.to_owned();
        let (w, h) = self.resolucion();
        self.medidor.maquetar(&texto, &p.cita(p.desde), &self.biblia.nombre, w, h, self.tamano).into_iter().next()
    }

    pub fn actualizar(&mut self, m: Mensaje) -> Vec<Efecto> {
        let mut efectos = Vec::new();
        // Se compara el monitor entero, no su número: si otro monitor ocupa el
        // lugar del proyector, también es otra pantalla.
        let destino_antes = self.destino().cloned();
        let por_pantallas = matches!(m, Mensaje::Pantallas(_) | Mensaje::ElegirPantalla(_));
        match m {
            Mensaje::Escribir(s) => {
                if self.consulta.is_empty() && matches!(s.as_str(), "." | "b" | "B") {
                    // Clicker: con el buscador vacío, «.» y «b» ponen negro.
                    self.alternar_negro();
                } else {
                    self.consulta = s.chars().take(MAX_CONSULTA).collect();
                    self.releer();
                }
            }
            // Enter nunca confirma un aviso: quien escribe la próxima cita y da
            // Enter no puede terminar la presentación por accidente.
            // Con el formulario de la portada abierto, Enter es de ese formulario.
            Mensaje::Enter if self.editar_iglesia => {}
            Mensaje::Enter => self.mandar(),
            // Con la portada en el proyector, las flechas no la tapan: hace falta Enter.
            Mensaje::Siguiente | Mensaje::Anterior if self.portada.is_some() && !self.negro => {}
            Mensaje::Siguiente => self.mover(true),
            Mensaje::Anterior => self.mover(false),
            Mensaje::Escape if self.editar_iglesia => self.editar_iglesia = false,
            Mensaje::Escape => {
                if !self.consulta.is_empty() {
                    self.consulta.clear();
                    self.releer();
                } else if self.confirmar.take().is_some() {
                } else if self.superpuesta && self.superpuesta_visible {
                    self.superpuesta_visible = false;
                } else if self.presentando {
                    self.alternar_negro();
                }
            }
            Mensaje::Negro => self.alternar_negro(),
            Mensaje::Letra(d) => self.tamano = (self.tamano + d.signum()).clamp(*TAMANOS.start(), *TAMANOS.end()),
            Mensaje::Tema => {
                self.tema = match self.tema {
                    Tema::Oscuro => Tema::Claro,
                    Tema::Claro => Tema::Oscuro,
                }
            }
            Mensaje::Presentar => self.presentar(),
            Mensaje::Portada => self.mostrar_portada(),
            Mensaje::EditarIglesia => self.editar_iglesia = true,
            Mensaje::GuardarIglesia(i) => {
                let corto = |t: &str| {
                    let t: String = t.chars().filter(|&c| crate::biblia::se_puede_dibujar(c)).collect();
                    t.trim().chars().take(MAX_IGLESIA).collect::<String>().trim_end().to_owned()
                };
                let i = Iglesia { nombre: corto(&i.nombre), ciudad: corto(&i.ciudad) };
                if i.nombre.is_empty() {
                    self.aviso = Some("Falta el nombre de la iglesia.".into());
                } else {
                    self.aviso = Some("Listo. F6 muestra la portada.".into());
                    self.iglesia = Some(i.clone());
                    self.editar_iglesia = false;
                    efectos.push(Efecto::GuardarIglesia(i));
                }
            }
            Mensaje::Clic { versiculo, extender } => self.clic(versiculo, extender),
            Mensaje::ElegirOpcion(i) => {
                if let Lectura::Opciones(o) = &self.lectura
                    && let Some(p) = o.get(i)
                {
                    self.consulta = p.titulo();
                    self.releer();
                }
            }
            Mensaje::CambiarBiblia => efectos.push(Efecto::ElegirArchivo),
            Mensaje::BibliaLeida(Ok(b)) => {
                self.aviso = Some(format!("Ahora se usa {} ({} versículos).", b.nombre, b.total_versiculos()));
                self.biblia = b;
                self.releer_sin_aviso();
                if let Some((l, c)) = self.capitulo
                    && self.biblia.capitulo(l, c).is_none()
                {
                    self.capitulo = None;
                }
            }
            Mensaje::BibliaLeida(Err(e)) => {
                self.aviso = Some(format!("No se pudo usar ese archivo. {e} Se sigue usando {}.", self.biblia.nombre));
            }
            Mensaje::Pantallas(p) => {
                self.pantallas = p;
                // Apareció un proyector: la proyección deja de tapar el panel.
                if self.presentando && self.superpuesta && self.hay_proyector() {
                    self.superpuesta = false;
                    self.superpuesta_visible = false;
                }
            }
            Mensaje::ElegirPantalla(id) => self.elegida = Some(id),
            Mensaje::Extender => {
                self.confirmar = None;
                efectos.push(Efecto::ExtenderPantallas);
            }
            Mensaje::Confirmar => match self.confirmar.take() {
                Some(Confirmacion::Terminar) => self.terminar(),
                Some(Confirmacion::Cerrar) => efectos.push(Efecto::Salir),
                Some(Confirmacion::Duplicadas) => {
                    self.empezar();
                    self.superpuesta = true;
                    self.superpuesta_visible = true;
                }
                None => {}
            },
            Mensaje::Cancelar => {
                self.confirmar = None;
                self.editar_iglesia = false;
            }
            Mensaje::Cerrar => {
                if self.en_vivo_visible() {
                    self.confirmar = Some(Confirmacion::Cerrar);
                } else {
                    efectos.push(Efecto::Salir);
                }
            }
            Mensaje::Tic(t) => {
                self.ahora = self.ahora.max(t);
                if let Some((_, inicio)) = self.anterior
                    && self.ahora >= inicio + self.duracion
                {
                    self.anterior = None;
                }
            }
        }
        // Si conectar, desconectar o elegir pantalla mueve, muestra o esconde la
        // proyección, vuelve en negro: nunca reaparece contenido sin que el
        // operador lo pida.
        let otra_pantalla = self.presentando && por_pantallas && self.destino() != destino_antes.as_ref();
        if otra_pantalla {
            self.negro = true;
        }
        self.refrescar();
        if otra_pantalla {
            // La pantalla nueva arranca en negro desde el primer cuadro: el
            // fundido de lo que se veía antes no viaja a otro monitor.
            self.anterior = None;
        }
        efectos
    }

    fn en_vivo_visible(&self) -> bool {
        self.presentando && self.vivo.is_some() && !self.negro
    }

    fn alternar_negro(&mut self) {
        if self.presentando {
            self.negro = !self.negro;
        }
    }

    fn releer(&mut self) {
        self.aviso = None;
        self.releer_sin_aviso();
    }

    fn releer_sin_aviso(&mut self) {
        self.lectura = cita::leer(&self.consulta, &self.biblia);
        self.listo = match &self.lectura {
            Lectura::Pasaje(p) => Some(*p),
            _ => None,
        };
        // Con varias lecturas la lista no se mueve: ninguna está elegida todavía.
        let primero = match &self.lectura {
            Lectura::Pasaje(p) => Some(*p),
            _ => None,
        };
        if let Some(p) = primero {
            self.capitulo = Some((p.libro, p.capitulo));
            self.ancla = Some(p.desde);
        }
    }

    fn mandar(&mut self) {
        let Some(p) = self.listo else {
            self.aviso = match &self.lectura {
                Lectura::Opciones(_) => Some("Hay más de una lectura. Elegí una de la lista.".into()),
                Lectura::Problema(m) => Some(m.clone()),
                Lectura::Vacia | Lectura::Pasaje(_) => None,
            };
            return;
        };
        if !self.presentando {
            self.aviso = Some("Presioná F5 para empezar.".into());
            return;
        }
        let Some(texto) = self.biblia.versiculo(p.libro, p.capitulo, p.desde) else { return };
        let (texto, biblia) = (texto.to_owned(), self.biblia.nombre.clone());
        self.vivo = Some(Vivo { pasaje: p, versiculo: p.desde, parte: 0, texto, biblia, palabra: None });
        self.negro = false;
        self.portada = None;
        if self.superpuesta {
            self.superpuesta_visible = true;
        }
        self.capitulo = Some((p.libro, p.capitulo));
        self.consulta.clear();
        self.lectura = Lectura::Vacia;
        self.listo = None;
        self.aviso = None;
    }

    fn partes(&mut self, v: &Vivo) -> usize {
        let (w, h) = self.resolucion();
        self.medidor.maquetar(&v.texto, &v.pasaje.cita(v.versiculo), &v.biblia, w, h, self.tamano).len()
    }

    fn mover(&mut self, adelante: bool) {
        if !self.presentando {
            return;
        }
        let Some(mut v) = self.vivo.clone() else { return };
        if self.negro {
            // Como en una presentación: la primera tecla solo vuelve del negro.
            self.negro = false;
            return;
        }
        let partes = self.partes(&v);
        if adelante && v.parte + 1 < partes {
            v.parte += 1;
        } else if !adelante && v.parte > 0 {
            v.parte -= 1;
        } else {
            let b = &self.biblia;
            let (l, c) = (v.pasaje.libro, v.pasaje.capitulo);
            let destino = if adelante {
                b.versiculo(l, c, v.versiculo + 1)
                    .map(|_| (c, v.versiculo + 1))
                    .or_else(|| b.versiculo(l, c + 1, 1).map(|_| (c + 1, 1)))
            } else if v.versiculo > 1 && b.versiculo(l, c, v.versiculo - 1).is_some() {
                Some((c, v.versiculo - 1))
            } else {
                c.checked_sub(1).and_then(|pc| b.capitulo(l, pc).map(|vs| (pc, vs.len() as u16)))
            };
            let Some((nc, nv)) = destino else { return };
            let Some(texto) = b.versiculo(l, nc, nv) else { return };
            v.pasaje = if nc == c { v.pasaje } else { Pasaje::versiculo(l, nc, nv) };
            v.versiculo = nv;
            v.texto = texto.to_owned();
            v.biblia = self.biblia.nombre.clone();
            v.parte = 0;
            if !adelante {
                v.parte = self.partes(&v).saturating_sub(1);
            }
            self.capitulo = Some((l, nc));
        }
        // La parte la eligió el operador: manda sobre la palabra guardada.
        v.palabra = None;
        self.vivo = Some(v);
    }

    /// F6: la portada sale solo presentando y solo con datos guardados.
    fn mostrar_portada(&mut self) {
        if !self.presentando {
            self.aviso = Some("La portada sale en el proyector: primero presioná F5.".into());
            return;
        }
        let Some(i) = self.iglesia.clone() else {
            self.editar_iglesia = true;
            self.aviso = Some("Escribí el nombre de la iglesia y la ciudad. Después, F6 la muestra.".into());
            return;
        };
        self.portada = Some(i);
        self.negro = false;
        if self.superpuesta {
            self.superpuesta_visible = true;
        }
        self.aviso = None;
    }

    fn empezar(&mut self) {
        self.presentando = true;
        // Una presentación nueva no arrastra el fundido de la anterior.
        self.anterior = None;
        self.portada = None;
        self.vivo = None;
        self.negro = false;
        self.confirmar = None;
        self.superpuesta = !self.hay_proyector();
        self.superpuesta_visible = self.superpuesta;
        self.aviso = None;
    }

    fn presentar(&mut self) {
        if self.presentando {
            if self.en_vivo_visible() {
                self.confirmar = Some(Confirmacion::Terminar);
            } else {
                self.terminar();
            }
        } else if self.pantallas.duplicadas {
            self.confirmar = Some(Confirmacion::Duplicadas);
        } else {
            self.empezar();
        }
    }

    fn terminar(&mut self) {
        self.presentando = false;
        self.portada = None;
        self.vivo = None;
        self.negro = false;
        self.superpuesta = false;
        self.superpuesta_visible = false;
        self.confirmar = None;
    }

    fn clic(&mut self, versiculo: u16, extender: bool) {
        let Some((l, c)) = self.capitulo else { return };
        if self.biblia.versiculo(l, c, versiculo).is_none() {
            return;
        }
        let mut p = Pasaje::versiculo(l, c, versiculo);
        match self.ancla {
            Some(a) if extender && self.biblia.versiculo(l, c, a).is_some() => {
                p.desde = a.min(versiculo);
                p.hasta = a.max(versiculo);
            }
            _ => self.ancla = Some(versiculo),
        }
        self.listo = Some(p);
        self.aviso = None;
    }

    /// Recalcula el cuadro del proyector; si cambió, arranca la transición.
    fn refrescar(&mut self) {
        let clave = (
            self.vivo.as_ref().map(|v| (v.pasaje, v.versiculo, v.parte, v.texto.clone() + &v.biblia)),
            self.portada.clone(),
            self.negro,
            self.resolucion(),
            self.tamano,
        );
        if self.clave_cuadro.as_ref() == Some(&clave) {
            return;
        }
        self.clave_cuadro = Some(clave);
        let nuevo = match (&self.vivo, self.negro) {
            (_, false) if self.portada.is_some() => {
                let mut i = self.portada.clone().unwrap_or_default();
                // Como en `vista`: la ciudad va en una línea de Inter al 4 % del alto,
                // hasta 5,2/7 del ancho. Si no entra, se acorta con «…».
                let (w, h) = self.resolucion();
                let (tam, ancho) = ((h as f32 * 0.04).round(), w as f32 * 5.2 / 7.0);
                i.ciudad = self.medidor.acortar(&i.ciudad, tam, crate::maqueta::fuentes::PANEL, 400, ancho);
                Cuadro::Portada(i)
            }
            (Some(v), false) => {
                let v = v.clone();
                let (w, h) = self.resolucion();
                let mut d = self.medidor.maquetar(&v.texto, &v.pasaje.cita(v.versiculo), &v.biblia, w, h, self.tamano);
                // Dónde empieza cada parte, contando palabras.
                let mut inicios = Vec::with_capacity(d.len());
                let mut n = 0;
                for x in &d {
                    inicios.push(n);
                    n += x.texto().split_whitespace().count();
                }
                let parte = match v.palabra {
                    Some(p) => inicios.iter().rposition(|&i| i <= p).unwrap_or(0),
                    None => v.parte.min(d.len().saturating_sub(1)),
                };
                if let Some(vivo) = self.vivo.as_mut() {
                    vivo.parte = parte;
                    vivo.palabra = inicios.get(parte).copied();
                }
                if d.is_empty() { Cuadro::Negro } else { Cuadro::Diapositiva(d.swap_remove(parte)) }
            }
            _ => Cuadro::Negro,
        };
        if nuevo != self.cuadro {
            let antes = std::mem::replace(&mut self.cuadro, nuevo);
            let cambia_contenido = antes.contenido() != self.cuadro.contenido();
            // Cambiar letra o tema no se anima; cambiar de texto, sí.
            self.anterior = cambia_contenido.then_some((antes, self.ahora));
        }
    }

    /// Nombre del capítulo visible y sus versículos.
    pub fn capitulo_visible(&self) -> Option<(String, &[Box<str>])> {
        let (l, c) = self.capitulo?;
        let vs = self.biblia.capitulo(l, c)?;
        let titulo = if crate::libros::un_capitulo(l) {
            LIBROS[l].nombre.to_owned()
        } else {
            format!("{} {c}", LIBROS[l].nombre)
        };
        Some((titulo, vs))
    }
}

/// Curva suave de la transición (ease-in-out).
fn suave(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::sync::LazyLock;

    static B: LazyLock<Arc<Biblia>> = LazyLock::new(|| Arc::new(Biblia::rv1909()));

    fn dos_pantallas() -> Pantallas {
        Pantallas {
            lista: vec![
                Pantalla { id: 1, x: 0, y: 0, ancho: 1366, alto: 768, escala: 1.0 },
                Pantalla { id: 2, x: 1366, y: 0, ancho: 1024, alto: 768, escala: 1.0 },
            ],
            duplicadas: false,
            panel: Some(1),
        }
    }

    fn texto(e: &Estado) -> Option<String> {
        e.visible().and_then(|c| c.contenido()).map(|(t, _)| t)
    }

    fn nuevo() -> Estado {
        let mut e = Estado::new(B.clone());
        e.actualizar(Mensaje::Pantallas(dos_pantallas()));
        e
    }

    #[test]
    fn estado_seis_teclas_juan_3_16() {
        let mut e = nuevo();
        assert_eq!(e.destino(), None, "al abrir no se proyecta nada");
        e.actualizar(Mensaje::Presentar);
        assert_eq!(e.destino().map(|p| p.id), Some(2));
        assert_eq!(e.visible(), Some(&Cuadro::Negro));
        e.actualizar(Mensaje::Escribir("jn316".into()));
        assert_eq!(e.visible(), Some(&Cuadro::Negro), "escribir no cambia el proyector");
        assert!(e.vista_listo().is_some());
        e.actualizar(Mensaje::Enter);
        assert!(texto(&e).unwrap().starts_with("Porque de tal manera amó Dios"));
        assert_eq!(e.consulta, "");
    }

    #[test]
    fn estado_enter_sin_presentar_avisa() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        assert_eq!(e.aviso.as_deref(), Some("Presioná F5 para empezar."));
        assert_eq!(e.consulta, "jn316", "la cita queda escrita");
        assert_eq!(e.visible(), None);
    }

    #[test]
    fn estado_cita_mala_no_manda_y_dice_por_que() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        let antes = texto(&e);
        for q in ["juan 22", "sal23", "xyz"] {
            e.actualizar(Mensaje::Escribir(q.into()));
            e.actualizar(Mensaje::Enter);
            assert!(e.aviso.is_some(), "{q}");
            assert_eq!(texto(&e), antes, "{q}");
        }
    }

    #[test]
    fn estado_avanzar_sigue_despues_del_pasaje_y_negro_vuelve() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn 3:16-17".into()));
        e.actualizar(Mensaje::Enter);
        e.actualizar(Mensaje::Siguiente);
        assert!(texto(&e).unwrap().starts_with("Porque no envió Dios"));
        e.actualizar(Mensaje::Siguiente);
        assert!(texto(&e).unwrap().starts_with("El que en él cree"), "sigue con 3:18");
        e.actualizar(Mensaje::Negro);
        assert_eq!(texto(&e), None);
        e.actualizar(Mensaje::Escape);
        assert!(texto(&e).unwrap().starts_with("El que en él cree"), "vuelve al mismo");
        e.actualizar(Mensaje::Anterior);
        assert!(texto(&e).unwrap().starts_with("Porque no envió Dios"));
    }

    #[test]
    fn estado_clicker_punto_y_b_con_buscador_vacio() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        e.actualizar(Mensaje::Escribir("b".into()));
        assert_eq!(texto(&e), None);
        assert_eq!(e.consulta, "");
        e.actualizar(Mensaje::Escribir(".".into()));
        assert!(texto(&e).is_some());
    }

    #[test]
    fn estado_desconectar_esconde_y_reconectar_vuelve_en_negro() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        let mut una = dos_pantallas();
        una.lista.pop();
        e.actualizar(Mensaje::Pantallas(una));
        assert_eq!(e.destino(), None, "no tapa el panel");
        e.actualizar(Mensaje::Pantallas(dos_pantallas()));
        assert_eq!(e.visible(), Some(&Cuadro::Negro));
        e.actualizar(Mensaje::Escape);
        assert!(texto(&e).is_some(), "Esc reanuda");
    }

    #[test]
    fn estado_enter_no_confirma_avisos() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn317".into()));
        e.actualizar(Mensaje::Enter);
        assert!(e.presentando, "Enter no terminó la presentación");
        assert!(texto(&e).unwrap().starts_with("Porque no envió Dios"));
        assert_eq!(e.confirmar, Some(Confirmacion::Terminar), "el aviso sigue esperando su botón");
    }

    #[test]
    fn estado_terminar_con_algo_en_vivo_pide_confirmacion() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        e.actualizar(Mensaje::Presentar);
        assert_eq!(e.confirmar, Some(Confirmacion::Terminar));
        assert!(texto(&e).is_some());
        e.actualizar(Mensaje::Escape);
        assert!(e.presentando);
        assert_eq!(e.actualizar(Mensaje::Cerrar), vec![]);
        assert_eq!(e.actualizar(Mensaje::Confirmar), vec![Efecto::Salir]);
    }

    #[test]
    fn estado_conectar_proyector_con_la_proyeccion_escondida_vuelve_en_negro() {
        let mut e = Estado::new(B.clone());
        let mut una = dos_pantallas();
        una.lista.pop();
        e.actualizar(Mensaje::Pantallas(una));
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        e.actualizar(Mensaje::Escape);
        assert_eq!(e.visible(), None);
        e.actualizar(Mensaje::Pantallas(dos_pantallas()));
        assert_eq!(e.destino().map(|p| p.id), Some(2), "pasa al proyector");
        assert_eq!(e.visible(), Some(&Cuadro::Negro));
    }

    #[test]
    fn estado_una_sola_pantalla_y_duplicadas() {
        let mut e = Estado::new(B.clone());
        let mut una = dos_pantallas();
        una.lista.pop();
        e.actualizar(Mensaje::Pantallas(una.clone()));
        e.actualizar(Mensaje::Presentar);
        assert_eq!(e.destino().map(|p| p.id), Some(1), "encima del panel");
        e.actualizar(Mensaje::Escape);
        assert_eq!(e.destino(), None, "Esc vuelve al panel");
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        assert!(texto(&e).is_some());

        let mut d = Estado::new(B.clone());
        d.actualizar(Mensaje::Pantallas(Pantallas { duplicadas: true, ..una }));
        d.actualizar(Mensaje::Presentar);
        assert!(!d.presentando);
        assert_eq!(d.confirmar, Some(Confirmacion::Duplicadas));
        assert_eq!(d.actualizar(Mensaje::Extender), vec![Efecto::ExtenderPantallas]);
    }

    #[test]
    fn estado_transicion_con_reloj_manual() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        let (_, anterior) = e.proyeccion();
        assert_eq!(anterior.map(|(c, a)| (c.clone(), a)), Some((Cuadro::Negro, 1.0)));
        e.actualizar(Mensaje::Tic(DURACION_MS / 2));
        let a = e.proyeccion().1.unwrap().1;
        assert!(a > 0.3 && a < 0.7, "{a}");
        e.actualizar(Mensaje::Tic(DURACION_MS));
        assert!(e.proyeccion().1.is_none());
    }

    #[test]
    fn estado_cambiar_biblia_no_toca_el_proyector() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        let antes = texto(&e);
        let otra = Arc::new(Biblia::leer_texto("#nombre: Otra\nJuan 3:16\tOtro texto.").unwrap());
        e.actualizar(Mensaje::BibliaLeida(Ok(otra)));
        assert_eq!(texto(&e), antes);
        e.actualizar(Mensaje::BibliaLeida(Err("Línea 3: roto.".into())));
        assert_eq!(texto(&e), antes);
        assert!(e.aviso.as_deref().unwrap().contains("Se sigue usando Otra"));
    }

    #[test]
    fn estado_clic_y_shift_clic() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Escribir("sal 23".into()));
        e.actualizar(Mensaje::Clic { versiculo: 2, extender: false });
        e.actualizar(Mensaje::Clic { versiculo: 4, extender: true });
        assert_eq!(e.listo.map(|p| p.titulo()), Some("Salmos 23:2-4".into()));
        assert_eq!(e.visible(), None, "un clic no proyecta");
    }

    fn con_iglesia() -> Estado {
        let mut e = Estado::new(B.clone());
        e.actualizar(Mensaje::Pantallas(Pantallas {
            lista: vec![
                Pantalla { id: 1, x: 0, y: 0, ancho: 1366, alto: 768, escala: 1.0 },
                Pantalla { id: 2, x: 1366, y: 0, ancho: 1920, alto: 1080, escala: 1.0 },
            ],
            duplicadas: false,
            panel: Some(1),
        }));
        e
    }

    fn guardar(e: &mut Estado) -> Vec<Efecto> {
        e.actualizar(Mensaje::GuardarIglesia(Iglesia {
            nombre: " Iglesia Central ".into(),
            ciudad: "Tegucigalpa".into(),
        }))
    }

    #[test]
    fn portada_sin_presentar_no_proyecta_y_avisa() {
        let mut e = con_iglesia();
        guardar(&mut e);
        e.actualizar(Mensaje::Portada);
        assert!(e.visible().is_none());
        assert!(e.aviso.as_deref().is_some_and(|a| a.contains("F5")));
    }

    #[test]
    fn portada_la_primera_vez_pide_los_datos_y_no_proyecta() {
        let mut e = con_iglesia();
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Portada);
        assert!(e.editar_iglesia);
        assert_eq!(e.visible(), Some(&Cuadro::Negro));
        // Enter en el formulario no manda nada; sin nombre no se guarda.
        e.actualizar(Mensaje::Enter);
        assert!(e.actualizar(Mensaje::GuardarIglesia(Iglesia::default())).is_empty());
        let ef = guardar(&mut e);
        assert_eq!(
            ef,
            vec![Efecto::GuardarIglesia(Iglesia { nombre: "Iglesia Central".into(), ciudad: "Tegucigalpa".into() })]
        );
        // Guardar no proyecta: hace falta F6.
        assert_eq!(e.visible(), Some(&Cuadro::Negro));
        e.actualizar(Mensaje::Portada);
        assert!(matches!(e.visible(), Some(Cuadro::Portada(i)) if i.nombre == "Iglesia Central"));
    }

    #[test]
    fn portada_enter_manda_el_versiculo_encima_y_esc_pone_negro() {
        let mut e = con_iglesia();
        guardar(&mut e);
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Portada);
        e.actualizar(Mensaje::Siguiente);
        assert!(matches!(e.visible(), Some(Cuadro::Portada(_))), "las flechas no tapan la portada");
        e.actualizar(Mensaje::Escape);
        assert_eq!(e.visible(), Some(&Cuadro::Negro));
        e.actualizar(Mensaje::Escape);
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        assert!(matches!(e.visible(), Some(Cuadro::Diapositiva(_))));
        assert!(e.portada.is_none());
    }

    #[test]
    fn portada_editar_con_la_portada_al_aire_no_cambia_lo_proyectado() {
        let mut e = con_iglesia();
        guardar(&mut e);
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Portada);
        let antes = e.visible().cloned();
        e.actualizar(Mensaje::EditarIglesia);
        e.actualizar(Mensaje::GuardarIglesia(Iglesia { nombre: "Otra".into(), ciudad: String::new() }));
        assert_eq!(e.visible().cloned(), antes);
    }

    #[test]
    fn opciones_no_mueven_la_lista_a_una_lectura_que_no_se_eligio() {
        let mut e = con_iglesia();
        e.actualizar(Mensaje::Escribir("jn316".into()));
        let antes = e.capitulo;
        e.actualizar(Mensaje::Escribir("sal23".into()));
        assert!(matches!(e.lectura, Lectura::Opciones(_)));
        assert_eq!(e.capitulo, antes, "la lista sigue en lo anterior hasta que se elija");
        // La segunda opción es Salmos 2:3: el capítulo completo va primero (D50).
        e.actualizar(Mensaje::ElegirOpcion(1));
        assert_eq!(e.capitulo.map(|c| c.1), Some(2));
    }

    /// Hallazgo de la ola 5: una portada de miles de letras tapaba la séptima columna.
    #[test]
    fn portada_textos_largos_se_acortan_al_guardar() {
        let mut e = nuevo();
        let largo = "Iglesia ".repeat(400);
        e.actualizar(Mensaje::GuardarIglesia(Iglesia { nombre: largo.clone(), ciudad: largo }));
        let i = e.iglesia.expect("guardada");
        assert!(i.nombre.chars().count() <= MAX_IGLESIA && i.ciudad.chars().count() <= MAX_IGLESIA);
        assert!(!i.nombre.ends_with(' '));
    }

    fn diapositiva(e: &Estado) -> crate::maqueta::Diapositiva {
        match e.visible() {
            Some(Cuadro::Diapositiva(d)) => d.clone(),
            otro => panic!("se esperaba un versículo: {otro:?}"),
        }
    }

    /// Ronda 3 de la ola 5: lo que está en vivo conserva el nombre de la Biblia
    /// de la que salió, aunque después se cambie de Biblia y se toque la letra.
    #[test]
    fn cambiar_biblia_no_cambia_el_nombre_de_lo_que_esta_en_vivo() {
        let otra = Arc::new(Biblia::leer_texto("#nombre: Otra\nJuan 3:16\tOtro texto.").expect("otra"));
        for teclas in [[Mensaje::Letra(1), Mensaje::Letra(-1)], [Mensaje::Escape, Mensaje::Escape]] {
            let mut e = nuevo();
            e.actualizar(Mensaje::Presentar);
            e.actualizar(Mensaje::Escribir("jn316".into()));
            e.actualizar(Mensaje::Enter);
            e.actualizar(Mensaje::Escribir(String::new()));
            e.actualizar(Mensaje::BibliaLeida(Ok(otra.clone())));
            for t in teclas {
                e.actualizar(t);
            }
            let d = diapositiva(&e);
            assert_eq!(d.biblia.texto, "Reina-Valera 1909");
            assert!(d.texto().starts_with("Porque de tal manera"));
        }
    }

    /// Ronda 3: cambiar la letra en un versículo de varias pantallas sigue en
    /// el mismo lugar del texto, no salta a otras palabras.
    #[test]
    fn letra_en_un_versiculo_partido_sigue_en_el_mismo_lugar() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Pantallas(Pantallas {
            lista: vec![
                Pantalla { id: 1, x: 0, y: 0, ancho: 1366, alto: 768, escala: 1.0 },
                Pantalla { id: 2, x: 1366, y: 0, ancho: 1024, alto: 768, escala: 1.0 },
            ],
            duplicadas: false,
            panel: Some(1),
        }));
        e.actualizar(Mensaje::Presentar);
        for _ in 0..8 {
            e.actualizar(Mensaje::Letra(1));
        }
        e.actualizar(Mensaje::Escribir("est 8 9".into()));
        e.actualizar(Mensaje::Enter);
        e.actualizar(Mensaje::Siguiente);
        e.actualizar(Mensaje::Siguiente);
        let antes = diapositiva(&e).texto();
        let comienzo: Vec<&str> = antes.split_whitespace().take(3).collect();
        e.actualizar(Mensaje::Letra(-1));
        let despues = diapositiva(&e).texto();
        assert!(despues.contains(&comienzo.join(" ")), "antes: «{antes}»\ndespués: «{despues}»");
    }

    /// Ronda 3: la ciudad de la portada se acorta para que entre en una línea
    /// sin llegar a la séptima columna, y solo con letras que la fuente tiene.
    #[test]
    fn portada_ciudad_larga_entra_en_la_pantalla() {
        let mut e = con_iglesia();
        e.actualizar(Mensaje::Pantallas(Pantallas {
            lista: vec![
                Pantalla { id: 1, x: 0, y: 0, ancho: 1366, alto: 768, escala: 1.0 },
                Pantalla { id: 2, x: 1366, y: 0, ancho: 800, alto: 600, escala: 1.0 },
            ],
            duplicadas: false,
            panel: Some(1),
        }));
        e.actualizar(Mensaje::GuardarIglesia(Iglesia {
            nombre: "Iglesia Central 聖經".into(),
            ciudad: "Ciudad Autónoma de Buenos Aires, República Argentina, Sudamérica 😀".into(),
        }));
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Portada);
        let Some(Cuadro::Portada(i)) = e.visible() else { panic!("sin portada") };
        let i = i.clone();
        assert!(!i.nombre.contains('聖') && !i.ciudad.contains('😀'), "{i:?}");
        let ancho =
            crate::maqueta::Medidor::default().ancho(&i.ciudad, 600.0 * 0.04, crate::maqueta::fuentes::PANEL, 400);
        assert!(ancho <= 800.0 * 5.2 / 7.0, "la ciudad mide {ancho} px: «{}»", i.ciudad);
        assert!(i.ciudad.ends_with('…'));
    }
}
