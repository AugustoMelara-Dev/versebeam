//! El culto entero: la mesa del núcleo, lo guardado en esta computadora y lo
//! que va a cada página.

use crate::vista::{self, CuadroVista, Logo};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use versebeam_core::Biblia;
use versebeam_core::color;
use versebeam_core::estado::{Cuadro, Estado, Fondo, Pantalla, Pantallas, Propio};
use versebeam_core::maqueta::{Apariencia, Portada};
use versebeam_core::mesa::{Listo, Mesa, Rodando, Visible};
use versebeam_core::pegados::Pegados;
use versebeam_core::programa::{Clase, Cosa};
use versebeam_core::textos::t;
use versebeam_sistema::imagen::LogoLeido;
use versebeam_sistema::medios::{Fuente, Respuesta, Tabla, servir};
use versebeam_sistema::oido::Voz;
use versebeam_sistema::opciones::Opciones;
use versebeam_sistema::{reloj, versiones};

mod ajustes;
mod faltan;
mod guardar;
mod guia;
mod lejos;
mod orden;
mod pegados;
mod semana;

pub use lejos::{DeLejos, OfrecidaVista, PedidoRed, Red, preguntar};
pub use orden::{Medicion, Medida, Orden};
pub use semana::Elegida;

/// Lo que hay que hacer con el culto cuando termina algo que tardaba.
pub type Luego = Box<dyn FnOnce(&mut Culto) -> Vec<Tarea> + Send>;

pub enum Tarea {
    /// Lee, escribe o calcula en otro hilo, y después sigue.
    EnHilo(Box<dyn FnOnce() -> Luego + Send>),
    /// Un diálogo de Windows. Lo elegido va a [`Culto::elegido`].
    Elegir(Que),
    /// Dónde va la ventana de proyección; `None` la esconde.
    Proyeccion(Option<Pantalla>),
    /// Dónde va la que mira la plataforma; `None` la esconde.
    Plataforma(Option<Pantalla>),
    Red(PedidoRed),
    Extender,
    BajarVoz(Turno),
    Escuchar(Turno),
    Instalar(versiones::Bajada),
    /// Carga otra vez la página que se cayó, después de esa espera.
    Recargar(Para, Duration),
    /// Cierra y se abre de nuevo.
    Reabrir,
    Salir,
}

/// Qué se está eligiendo en un diálogo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Que {
    Logo,
    Foto,
    Canciones,
    /// Una Biblia para leer con ella, o para ponerla al lado.
    Biblia {
        segunda: bool,
    },
    Exportar,
    Importar,
    /// Videos, audios, imágenes y PDF para esa sección.
    Archivos(Option<usize>),
    Himnario,
    /// La carpeta con el material de la semana.
    Semana,
}

/// Dos caídas de una página dentro de este tiempo son seguidas.
const MS_CAIDAS: u64 = 60_000;

/// Lo que se le manda a una página.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Salida {
    pub para: Para,
    pub parte: &'static str,
    /// El contenido, en JSON.
    pub json: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Para {
    Proyeccion,
    Panel,
    /// La que mira quien habla: en una ventana o en una tablet.
    Plataforma,
    Celular,
    /// El texto en vivo para OBS, en esta misma computadora.
    Transmision,
}

/// Apagar la voz corta el hilo que estaba escuchando.
#[derive(Clone)]
pub struct Turno(u64, Arc<AtomicU64>);

impl Turno {
    pub fn sigue(&self) -> bool {
        self.1.load(Ordering::Relaxed) == self.0
    }
}

/// Lo que se elige y tarda en leerse. Cada elección sube el número de lo suyo,
/// también la que no lee nada: una lectura con un número viejo no se aplica, y
/// gana lo último que se eligió, no lo que terminó más tarde.
#[derive(Default)]
struct Elecciones {
    biblia: Arc<AtomicU64>,
    /// La que va al lado: elegirla no anula la primera que se está leyendo.
    segunda: Arc<AtomicU64>,
    himnario: Arc<AtomicU64>,
    fondo: Arc<AtomicU64>,
    logo: Arc<AtomicU64>,
}

/// El operador eligió: lo que se estaba leyendo de antes ya no vale.
fn elegir(de: &Arc<AtomicU64>) -> Turno {
    Turno(de.fetch_add(1, Ordering::Relaxed) + 1, de.clone())
}

/// Lo de la última vez: vale si el operador todavía no eligió nada.
fn de_antes(de: &Arc<AtomicU64>) -> Turno {
    Turno(0, de.clone())
}

/// El nombre medido depende de la pantalla y de si hay grabado y logo.
type ClavePortada = (String, (u32, u32), bool, bool);

/// Lo que determina la vista previa; si no cambia, no se mide de nuevo.
type ClavePrevia = (Listo, Fondo, Apariencia, i8, (u32, u32), bool, u64);

/// Lo que la proyección cuenta mientras se mide.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Midiendo {
    /// El último cuadro que ya se vio.
    pintado: u64,
    /// Cuántas veces contó el ritmo: dos iguales también son dos.
    vuelta: u64,
    ritmo: f64,
    video: f64,
}

#[derive(Default)]
struct Enviado {
    partes: HashMap<(Para, &'static str), String>,
    programa: Option<(u64, versebeam_core::libros::Idioma)>,
    cantos: Option<(u64, u64)>,
}

/// El campo del buscador escribe sin esperar a la app, y la app lo borra al
/// mandar algo. Si se escribe de apuro, las letras nuevas llegan pegadas a lo
/// que la página todavía no sabe que se borró: acá se separan.
#[derive(Default)]
struct Escrito {
    /// La última escritura de la página que se atendió.
    ultima: u64,
    /// Lo que quedó escrito para la mesa.
    consulta: String,
    /// Cuántas veces la app cambió el campo por su cuenta.
    cambios: u64,
    /// Lo que se tecleó desde el último cambio.
    tecleado: String,
    /// Los cambios que la página todavía no mostró: cuál era el anterior, cómo
    /// terminó el campo si ella ya lo tenía a la vista, y lo que se tecleó si no.
    tramos: Vec<(u64, String, String)>,
}

impl Escrito {
    /// Anota si la app cambió lo escrito desde la última vez.
    fn mirar(&mut self, consulta: &str) {
        if self.consulta != consulta {
            let fin = std::mem::replace(&mut self.consulta, consulta.to_owned());
            self.tramos.push((self.cambios, fin, std::mem::take(&mut self.tecleado)));
            self.cambios += 1;
        }
    }

    /// La página ya mostró esos cambios: lo de antes no vuelve.
    fn al_dia(&mut self, vistos: u64) {
        self.tramos.retain(|t| t.0 >= vistos);
    }

    /// Lo que el campo todavía muestra y la app ya cambió. La página pudo ponerse
    /// al día en el medio: su campo empieza en el último cambio que vio, y sigue
    /// con todo lo que se tecleó después.
    fn de_antes(&self, vistos: u64) -> Option<String> {
        let ((desde, fin, _), despues) = self.tramos.split_first()?;
        (*desde == vistos).then(|| despues.iter().fold(fin.clone(), |s, t| s + &t.2))
    }

    /// Lo que de verdad se escribió. `vistos`: los cambios que la página ya puso
    /// en el campo.
    fn leer(&mut self, texto: String, vistos: u64) -> String {
        let nuevo = self.de_antes(vistos).and_then(|a| texto.strip_prefix(&a).map(str::to_owned));
        self.tecleado = nuevo.unwrap_or_else(|| {
            // Se borró hasta lo de antes: vale el campo entero, y se cuenta desde ahí.
            if vistos < self.cambios {
                self.tramos = vec![(vistos, String::new(), String::new())];
            }
            texto
        });
        self.tecleado.clone()
    }
}

/// Lo que la página cuenta con cada orden: cuántas veces se escribió, y cuántos
/// cambios de la app ya se ven en el campo.
#[derive(Clone, Copy, Debug, Default, serde::Deserialize)]
pub struct Escritura(pub u64, pub u64);

/// Menos que esto no se nota en ningún reloj de los que se muestran.
const MS_DEL_RELOJ: i64 = 250;

pub struct Culto {
    pub mesa: Mesa,
    medios: Tabla,
    /// Cuándo empezó el reloj de la mesa, en milisegundos desde 1970.
    nacimiento: i64,
    inicio: Instant,
    enviado: Enviado,
    /// Cuántos cuadros se mandaron a la proyección, y el último.
    cuadros: u64,
    cuadro: CuadroVista,
    /// Cuándo se mandó el último cuadro, hasta que la página lo dibuja.
    mandado_en: Option<Instant>,
    /// Lo que tardó cada cuadro en dibujarse, si se está midiendo.
    pub tardanzas: Vec<(u64, f64)>,
    /// Con `--medir`, lo que el panel necesita saber de la proyección.
    pub midiendo: Option<Midiendo>,
    /// Lo que hay escrito en el buscador de la página, y lo que ya se atendió.
    escrito: Escrito,

    logo: Option<(LogoLeido, Logo)>,
    /// El logo y la esquina de lo que está en vivo: los nuevos salen con lo
    /// próximo que se mande, no al cambiarlos en Ajustes.
    en_vivo: (Option<Logo>, bool),
    mandados: Option<u64>,
    portadas: Vec<(ClavePortada, Portada)>,
    previa: Option<(ClavePrevia, Option<CuadroVista>)>,
    /// Cambia con todo lo que no está en la clave de la previa.
    vuelta: u64,

    opciones: Opciones,
    ajustes: ajustes::Ajustes,
    guia: Option<guia::Guia>,
    semana: semana::Semana,
    lejos: lejos::Lejos,
    faltan: faltan::Faltan,
    /// Cuándo puso el negro el control remoto.
    negro_del_control: Option<u64>,
    guardado: guardar::Guardado,
    elecciones: Elecciones,
    /// Los programas guardados con nombre, si el panel los pidió.
    guardados: Option<Vec<(String, String)>>,
    /// Se quiso guardar con un nombre que ya está: cómo se escribió, cuál es y
    /// cuándo se dijo.
    ya_hay: Option<(String, String, u64)>,
    /// La Biblia que trae el programa, sin nada pegado encima.
    base: Arc<Biblia>,
    pegados: Pegados,
    /// Hay un archivo de pegados y no se pudo leer: no se pisa.
    pegados_sin_leer: bool,
    /// Si el panel los pidió.
    pegados_vistos: Option<Vec<pegados::PegadoVista>>,
    /// Un cambio del himnario, para mandar la lista otra vez.
    himnarios: u64,

    pub voz: Voz,
    turno: Arc<AtomicU64>,
    bajando_version: bool,
    destino: Option<Pantalla>,
    /// Qué páginas se cayeron hace poco, y cuándo.
    caidas: Vec<(Para, u64)>,
    /// Lo que se ve del video, achicado, para el monitor del panel.
    fotograma: Option<(u64, String)>,
    /// La Biblia todavía se está leyendo.
    leyendo: bool,
}

impl Culto {
    /// Un culto que no lee ni guarda nada en el disco.
    pub fn new(biblia: Arc<Biblia>) -> Self {
        Self {
            base: biblia.clone(),
            pegados: Pegados::default(),
            pegados_sin_leer: false,
            pegados_vistos: None,
            mesa: Mesa::new(Estado::new(biblia)),
            medios: Tabla::default(),
            nacimiento: reloj::ahora(),
            inicio: Instant::now(),
            enviado: Enviado::default(),
            cuadros: 0,
            cuadro: CuadroVista::default(),
            mandado_en: None,
            tardanzas: Vec::new(),
            midiendo: None,
            escrito: Escrito::default(),
            logo: None,
            en_vivo: (None, false),
            mandados: None,
            portadas: Vec::new(),
            previa: None,
            vuelta: 0,
            opciones: Opciones::default(),
            ajustes: ajustes::Ajustes::default(),
            guia: None,
            semana: semana::Semana::default(),
            lejos: lejos::Lejos::default(),
            faltan: faltan::Faltan::default(),
            negro_del_control: None,
            guardado: guardar::Guardado::default(),
            elecciones: Elecciones::default(),
            guardados: None,
            ya_hay: None,
            himnarios: 0,
            voz: Voz::Apagada,
            turno: Arc::default(),
            bajando_version: false,
            destino: None,
            caidas: Vec::new(),
            fotograma: None,
            leyendo: false,
        }
    }

    pub fn tic(&mut self) {
        self.poner_en_hora(self.inicio.elapsed().as_millis() as u64, reloj::ahora(), reloj::desde_medianoche());
    }

    /// `ms`: desde que se abrió. La hora de Windows, que es lo otro, se puede
    /// corregir a mitad del culto.
    pub fn poner_en_hora(&mut self, ms: u64, ahora: i64, desde_medianoche: i64) {
        self.mesa.tic(ms);
        // Los dos relojes se leen con un milisegundo de más o de menos: eso no
        // es un cambio, y mandaría los tiempos de nuevo a cada rato.
        let nacimiento = ahora - ms as i64;
        if (nacimiento - self.nacimiento).abs() > MS_DEL_RELOJ {
            self.nacimiento = nacimiento;
        }
        self.mesa.poner_medianoche(ms as i64 - desde_medianoche);
    }

    pub fn pantallas(&mut self, p: Pantallas) -> Vec<Tarea> {
        self.ajustes.cambio();
        self.mesa.pantallas(p);
        Vec::new()
    }

    /// Una página se abrió (o se volvió a cargar): recibe todo de nuevo.
    pub fn conectar(&mut self, para: Para) -> Vec<Tarea> {
        self.enviado.partes.retain(|(p, _), _| *p != para);
        if para == Para::Panel {
            (self.enviado.programa, self.enviado.cantos) = (None, None);
            // La página cuenta de nuevo desde cero, con el campo vacío.
            self.escrito.ultima = 0;
            self.escrito.tramos.clear();
            self.mesa.se_abrio_el_panel();
        }
        Vec::new()
    }

    /// Se cayó lo que dibuja esa página: se carga otra vez. Al volver muestra lo
    /// que el operador tiene en vivo, nunca otra cosa (docs/adr/0002).
    pub fn se_cayo(&mut self, para: Para) -> Vec<Tarea> {
        let ahora = self.mesa.ahora();
        self.caidas.retain(|(_, t)| ahora < t + MS_CAIDAS);
        let antes = self.caidas.iter().filter(|(p, _)| *p == para).count();
        self.caidas.push((para, ahora));
        match para {
            Para::Proyeccion => self.mesa.se_cayo_la_proyeccion(antes > 0),
            Para::Panel => self.mesa.avisar_problema(t("caida.panel")),
            Para::Plataforma | Para::Celular | Para::Transmision => {}
        }
        // Si se cae apenas abre, cada vez se espera más.
        vec![Tarea::Recargar(para, Duration::from_millis(500 * antes.min(20) as u64))]
    }

    /// Se cayó todo lo que dibuja: queda guardado lo último y se abre de nuevo.
    pub fn reabrir(&mut self) -> Vec<Tarea> {
        let _ = self.guardar_ya();
        vec![Tarea::Reabrir]
    }

    /// Un archivo o una imagen que pide una página, por su número. El trabajo
    /// se hace afuera: acá solo se busca de dónde sale.
    pub fn fuente(&self, id: &str) -> Pedida {
        if let Some(f) = self.medios.fuente(id) {
            return Pedida::Fuente(f);
        }
        if let Some(l) =
            id.strip_prefix("lamina-").and_then(|n| versebeam_core::laminas::LAMINAS.iter().find(|l| l.id == n))
        {
            return Pedida::Lamina(l.jpg);
        }
        let hex = |s: Option<&str>| s.and_then(color::de_hex);
        match id.strip_prefix("liso-").map(|c| (hex(c.get(..6)), hex(c.get(6..)))) {
            Some((Some(a), Some(b))) => Pedida::Liso([a, b]),
            _ => Pedida::Nada,
        }
    }

    // ---- Lo que se dibuja ----

    fn id_de(medios: &mut Tabla, ruta: &str) -> String {
        medios.de_archivo(ruta)
    }

    fn portada_medida(&mut self, nombre: &str, fondo: Fondo, logo: bool) -> Portada {
        let clave = (nombre.to_owned(), self.mesa.estado().resolucion(), fondo.lamina(), logo);
        if let Some((_, p)) = self.portadas.iter().find(|(c, _)| *c == clave) {
            return p.clone();
        }
        let p = self.mesa.portada(nombre, fondo, logo);
        if self.portadas.len() > 8 {
            self.portadas.remove(0);
        }
        self.portadas.push((clave, p.clone()));
        p
    }

    fn de_cuadro(&mut self, c: &Cuadro, fondo: Fondo, logo: Option<Logo>, esquina: bool) -> CuadroVista {
        match c {
            Cuadro::Negro => CuadroVista::default(),
            Cuadro::Diapositiva(d) => CuadroVista::de_texto(d, fondo, logo.as_ref().filter(|_| esquina)),
            Cuadro::Portada(i) => {
                let p = self.portada_medida(&i.nombre, fondo, logo.is_some());
                CuadroVista::de_portada(i, &p, fondo, logo.as_ref())
            }
        }
    }

    fn de_rodando(&mut self, r: &Rodando) -> CuadroVista {
        match &r.cosa {
            Cosa::Medio(m) if m.clase != Clase::Audio => CuadroVista::Medio(vista::MedioVista {
                envio: r.envio,
                clase: m.clase,
                id: Self::id_de(&mut self.medios, &m.ruta),
                corre: r.corre,
                saltos: r.saltos,
                desde: r.salto_a,
                volumen: self.mesa.volumen_del_video(),
                pagina: r.pagina,
            }),
            Cosa::Cuenta { titulo, .. } => {
                let fondo = self.mesa.estado().fondo;
                let titulo = if titulo.is_empty() { t("cuenta.titulo").to_owned() } else { titulo.clone() };
                CuadroVista::cuenta(titulo, vista::fin_de(r, self.nacimiento), r.falta(self.mesa.ahora()), fondo)
            }
            _ => CuadroVista::default(),
        }
    }

    /// Lo que hay que poner en el proyector y, si está en negro, lo que
    /// volvería a mostrar «Volver».
    fn proyectado(&mut self) -> (CuadroVista, Option<CuadroVista>) {
        let fondo = self.mesa.estado().fondo;
        let (logo, esquina) = self.en_vivo.clone();
        let rodando = self.mesa.rodando().cloned();
        let visible = match self.mesa.visible() {
            Visible::Nada | Visible::Negro => None,
            Visible::Texto(c) => Some(Ok(c.clone())),
            Visible::Medio(r) => Some(Err(r.clone())),
        };
        if let Some(v) = visible {
            let c = match v {
                Ok(c) => self.de_cuadro(&c, fondo, logo, esquina),
                Err(r) => self.de_rodando(&r),
            };
            return (c, None);
        }
        let debajo = match &rodando {
            Some(r) => Some(self.de_rodando(r)),
            None => self.mesa.estado().debajo().cloned().map(|c| self.de_cuadro(&c, fondo, logo, esquina)),
        };
        // El video queda cargado y en pausa detrás del negro: al volver sigue
        // en el acto. La página lo tapa con negro, no lo saca.
        let detras = match &debajo {
            Some(CuadroVista::Medio(m)) if self.mesa.negro() => Some(vista::MedioVista { corre: false, ..m.clone() }),
            _ => None,
        };
        (CuadroVista::Negro { detras }, debajo.filter(|_| self.mesa.vivo().is_some()))
    }

    /// Cómo se vería lo listo.
    fn previa(&mut self) -> Option<CuadroVista> {
        let l = self.mesa.listo()?.clone();
        let e = self.mesa.estado();
        let clave = (l.clone(), self.mesa.fondo(), e.apariencia, e.tamano, e.resolucion(), e.doble, self.vuelta);
        if let Some((_, v)) = self.previa.as_ref().filter(|(c, _)| *c == clave) {
            return v.clone();
        }
        let v = self.armar_previa(&l);
        self.previa = Some((clave, v.clone()));
        v
    }

    fn armar_previa(&mut self, l: &Listo) -> Option<CuadroVista> {
        let fondo = self.mesa.fondo();
        let logo = self.logo.as_ref().map(|(_, l)| l.clone());
        let esquina = self.mesa.estado().logo_en_esquina;
        match &l.cosa {
            Cosa::Portada => {
                let i = self.mesa.estado().iglesia.clone()?;
                Some(self.de_cuadro(&Cuadro::Portada(i), fondo, logo, esquina))
            }
            Cosa::Medio(m) if m.clase == Clase::Audio => None,
            Cosa::Medio(m) => Some(CuadroVista::Medio(vista::MedioVista {
                envio: 0,
                clase: m.clase,
                id: Self::id_de(&mut self.medios, &m.ruta),
                corre: false,
                saltos: 0,
                desde: 0.0,
                volumen: 0,
                pagina: l.i,
            })),
            Cosa::Cuenta { titulo, hasta } => {
                let titulo = if titulo.is_empty() { t("cuenta.titulo").to_owned() } else { titulo.clone() };
                let (fin, falta) = match hasta {
                    versebeam_core::programa::Hasta::Minutos(m) => (None, Some(f64::from(*m) * 60.0)),
                    versebeam_core::programa::Hasta::Hora(h) => {
                        let medianoche = reloj::ahora() - reloj::desde_medianoche();
                        (Some(medianoche + i64::from(*h) * 60_000), None)
                    }
                };
                Some(CuadroVista::cuenta(titulo, fin, falta, fondo))
            }
            _ => {
                let d = self.mesa.vista_de(l)?;
                Some(CuadroVista::de_texto(&d, fondo, logo.as_ref().filter(|_| esquina)))
            }
        }
    }

    // ---- Lo que cambió ----

    fn anotar<T: Serialize + ?Sized>(&mut self, salida: &mut Vec<Salida>, para: Para, parte: &'static str, v: &T) {
        let Ok(json) = serde_json::to_string(v) else { return };
        let antes = self.enviado.partes.entry((para, parte)).or_default();
        if *antes != json {
            antes.clone_from(&json);
            salida.push(Salida { para, parte, json });
        }
    }

    /// Lo que cada página todavía no sabe. La proyección va primero.
    pub fn novedades(&mut self) -> Vec<Salida> {
        let mut s = Vec::new();
        // El logo nuevo sale con lo próximo que se mande.
        let mandado = self.mesa.vivo().is_some().then(|| self.mesa.estado().mandados());
        if mandado.is_none() || mandado != self.mandados {
            self.en_vivo = (self.logo.as_ref().map(|(_, l)| l.clone()), self.mesa.estado().logo_en_esquina);
            self.mandados = mandado;
        }
        let (cuadro, debajo) = self.proyectado();
        if cuadro != self.cuadro || !self.enviado.partes.contains_key(&(Para::Proyeccion, "cuadro")) {
            self.cuadros += 1;
            self.mandado_en = Some(Instant::now());
            self.cuadro = cuadro.clone();
        }
        self.anotar(&mut s, Para::Proyeccion, "cuadro", &(self.cuadros, &cuadro));
        let previa = self.previa();
        // Lo próximo ya decodificado: aparece entero y de una vez.
        self.anotar(&mut s, Para::Proyeccion, "proxima", &previa.as_ref().map(CuadroVista::hace_falta));

        self.escrito.mirar(self.mesa.consulta());
        let busca = (self.escrito.ultima, vista::Busca::de(&self.mesa), self.escrito.cambios);
        self.anotar(&mut s, Para::Panel, "busca", &busca);
        let monitor = debajo.unwrap_or(cuadro);
        self.anotar(&mut s, Para::Panel, "monitor", &monitor);
        self.anotar(&mut s, Para::Panel, "previa", &previa);
        self.anotar(&mut s, Para::Panel, "estado", &vista::EstadoVista::de(&self.mesa));
        let medios = &mut self.medios;
        let pagina = vista::PaginaVista::de(&self.mesa, |r| Self::id_de(medios, r));
        self.anotar(&mut s, Para::Panel, "pagina", &pagina);
        let medios = &mut self.medios;
        let tiempos = vista::Tiempos::de(&self.mesa, self.nacimiento, |r| Self::id_de(medios, r));
        self.anotar(&mut s, Para::Panel, "tiempos", &tiempos);
        let cambios = self.mesa.cambios();
        // Con una Biblia en otro idioma cambian los nombres de los libros.
        let programa = (cambios.programa, self.mesa.estado().biblia.idioma());
        if self.enviado.programa != Some(programa) {
            self.enviado.programa = Some(programa);
            let medios = &mut self.medios;
            let programa = vista::programa(&self.mesa, |r| Self::id_de(medios, r));
            self.anotar(&mut s, Para::Panel, "programa", &programa);
        }
        if self.enviado.cantos != Some((cambios.canciones, self.himnarios)) {
            self.enviado.cantos = Some((cambios.canciones, self.himnarios));
            self.anotar(&mut s, Para::Panel, "cantos", &vista::CantosVista::de(&self.mesa));
        }
        self.anotar(&mut s, Para::Panel, "libros", &vista::libros(&self.mesa));
        self.anotar(&mut s, Para::Panel, "mostrados", &vista::mostrados(&self.mesa));
        self.anotar(&mut s, Para::Panel, "voz", &vista::VozVista::from(&self.voz));
        let guardados = self.guardados.clone();
        self.anotar(&mut s, Para::Panel, "guardados", &guardados);
        let ya_hay = self.ya_hay.as_ref().map(|(n, es, _)| (n.clone(), es.clone()));
        self.anotar(&mut s, Para::Panel, "yaHay", &ya_hay);
        let pegados = self.pegados_vistos.clone();
        self.anotar(&mut s, Para::Panel, "pegados", &pegados);
        let sin_guardar = self.sin_guardar();
        self.anotar(&mut s, Para::Panel, "sinGuardar", &sin_guardar);
        let guia = self.vista_de_la_guia();
        self.anotar(&mut s, Para::Panel, "guia", &guia);
        if let Some(a) = self.vista_de_ajustes() {
            self.anotar(&mut s, Para::Panel, "ajustes", &a);
        }
        if let Some(x) = self.vista_de_la_semana() {
            self.anotar(&mut s, Para::Panel, "semana", &x);
        }
        let fotograma = self.fotograma_en_vivo();
        self.anotar(&mut s, Para::Panel, "fotograma", &fotograma);
        self.novedades_de_lejos(&mut s, &monitor);
        if let Some(m) = self.midiendo {
            self.anotar(&mut s, Para::Panel, "medicion", &m);
        }
        s
    }

    fn fotograma_en_vivo(&self) -> Option<String> {
        let f = self.fotograma.as_ref().filter(|(e, _)| self.mesa.rodando().is_some_and(|r| r.envio == *e));
        f.map(|(_, f)| f.clone())
    }

    /// Algo falló y no se sabe qué hay que mostrar.
    pub fn ante_la_duda(&mut self) -> Salida {
        self.cuadros += 1;
        self.cuadro = CuadroVista::default();
        self.enviado.partes.clear();
        let json = serde_json::to_string(&(self.cuadros, &self.cuadro)).unwrap_or_default();
        Salida { para: Para::Proyeccion, parte: "cuadro", json }
    }

    /// Lo que hay que hacer afuera después de cada cambio: mover la ventana y
    /// guardar.
    pub fn despues(&mut self) -> Vec<Tarea> {
        // Primero se corre la de la plataforma: nunca tapa al proyector.
        let mut tareas: Vec<Tarea> = self.mover_la_plataforma().into_iter().collect();
        let destino = self.mesa.estado().destino().cloned();
        if destino != self.destino {
            self.destino.clone_from(&destino);
            tareas.push(Tarea::Proyeccion(destino));
        }
        tareas.extend(self.guardar());
        tareas.extend(self.semana_de_vez_en_cuando());
        tareas.extend(self.mirar_si_faltan());
        tareas
    }

    fn turno(&mut self) -> Turno {
        elegir(&self.turno)
    }

    /// Lo que se ve del culto, para las pruebas.
    pub fn cuadro(&self) -> &CuadroVista {
        &self.cuadro
    }

    pub fn propio(&self) -> Option<Propio> {
        self.mesa.estado().propio
    }
}

/// De dónde sale lo que pidió una página.
pub enum Pedida {
    Fuente(Fuente),
    Lamina(&'static [u8]),
    Liso([color::Rgb; 2]),
    Nada,
}

impl Pedida {
    /// Un video o un audio: no se lee entero.
    pub fn es_largo(&self) -> bool {
        match self {
            Self::Fuente(Fuente::Archivo(r)) => {
                matches!(versebeam_sistema::medios::clase(r), Some(Clase::Video | Clase::Audio))
            }
            _ => false,
        }
    }

    /// Lee o pinta lo pedido. Puede tardar: va fuera del culto.
    pub fn responder(&self, rango: Option<&str>) -> Respuesta {
        let entera = |tipo, cuerpo| Respuesta { estado: 200, tipo, rango: None, cuerpo };
        match self {
            Self::Fuente(f) => servir(f, rango),
            Self::Lamina(jpg) => entera("image/jpeg", jpg.to_vec()),
            Self::Liso(c) => entera("image/bmp", bmp(*c)),
            Self::Nada => Respuesta::no_esta(),
        }
    }
}

/// Un degradado como BMP: se arma y se abre al instante, sin comprimir.
fn bmp(c: [color::Rgb; 2]) -> Vec<u8> {
    const W: u32 = 1920;
    const H: u32 = 1080;
    let px = color::pintar_degradado(c, W, H);
    let datos = W * H * 4;
    let mut b = Vec::with_capacity(54 + datos as usize);
    b.extend(b"BM");
    for n in [54 + datos, 0, 54, 40, W, H.wrapping_neg(), 1 | 32 << 16, 0, datos, 2835, 2835, 0, 0] {
        b.extend(n.to_le_bytes());
    }
    for p in px.as_chunks::<4>().0 {
        b.extend([p[2], p[1], p[0], 255]);
    }
    b
}
