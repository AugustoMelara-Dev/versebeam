//! La app: un solo estado, la ventana del panel y la de proyección.

use crate::canciones::{Borrador, Escrito, Traidas};
use crate::guia::{Guia, Paso, Toque};
use crate::imagen::Foto;
pub use crate::imagen::Logo;
use crate::sistema::oido::{self, Voz};
use crate::{laminas::Laminas, sistema, vista};
use iced::keyboard::{self, Key, Modifiers, key::Named};
use iced::widget::{Id, image, operation};
use iced::{Element, Event, Size, Subscription, Task, event, window};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use versebeam_core::estado::revisar_iglesia;
use versebeam_core::textos::{t, tf};
use versebeam_core::{
    Biblia, color,
    estado::{Confirmacion, Cuadro, Efecto, Estado, Fondo, Iglesia, Mensaje, Pantalla, Propio},
    icono,
    maqueta::{Apariencia, fuentes},
    preferencias::Preferencias,
};

pub const BUSCAR: &str = "buscar";
pub const LISTA: &str = "lista";
pub const NOMBRE: &str = "nombre";
/// La parte de Ajustes que se desplaza.
pub const AJUSTES: &str = "ajustes";
pub const CIUDAD: &str = "ciudad";
/// Los campos de una canción.
pub const TITULO: &str = "titulo";
pub const LETRA: &str = "letra";
/// El buscador de la práctica.
pub const PRACTICA: &str = "practica";

/// Como `t`, pero con dueño.
fn t_(clave: &str) -> String {
    t(clave).to_owned()
}

pub fn icono_ventana() -> Option<window::Icon> {
    window::icon::from_rgba(icono::pixeles(64), 64, 64).ok()
}

/// El fondo propio que se está eligiendo.
#[derive(Debug, Clone)]
pub enum BorradorFondo {
    Color(color::Rgb),
    Foto(Foto),
}

impl BorradorFondo {
    pub fn propio(&self) -> Propio {
        match self {
            BorradorFondo::Color(c) => Propio::Color(*c),
            BorradorFondo::Foto(f) => Propio::Foto(f.huella),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Msj {
    Estado(Mensaje),
    /// Clic en un versículo de la página: de qué libro y capítulo, y cuál
    /// (Shift se mira aparte).
    Clic((usize, u16), u16),
    /// El botón «Fondo»: abre o cierra los nombres.
    MenuFondo,
    /// Abre o cierra la hoja de las teclas.
    Teclas,
    Tecla(Key, Modifiers, window::Id),
    Modificadores(Modifiers),
    /// Se soltó el botón del mouse, en un botón o en un lugar vacío.
    Soltado(window::Id),
    /// El campo que quedó con el foco.
    EnCampo(Id),
    CerrarVentana(window::Id),
    PanelAbierto(u64),
    /// Un cuadro más de la transición.
    Cuadro,
    /// La Biblia terminó de cargarse (en paralelo con el panel).
    BibliaLista(Arc<Biblia>),
    /// `VERSEBEAM_ARRANQUE`: el panel ya se dibujó; se anota el tiempo y se sale.
    ArranqueMedido,
    Tamano(window::Id, Size),
    BorradorNombre(String),
    BorradorCiudad(String),
    ElegirLogo,
    /// El logo elegido, ya leído (o por qué no sirve).
    LogoElegido(PathBuf, Result<Box<Logo>, &'static str>),
    QuitarLogo,
    BorradorEsquina(bool),
    BorradorNovedades(bool),
    BorradorApariencia(Apariencia),
    /// Abre el formulario de una canción: la que se llama así, o una nueva.
    EditarCancion(Option<String>),
    EscribirCancion(Escrito),
    GuardarCancion,
    /// Cierra el formulario y tira lo escrito.
    SoltarCancion,
    /// «Borrar» pregunta en su lugar; `true` es el segundo botón.
    BorrarCancion(bool),
    ImportarCanciones,
    CancionesTraidas(Traidas),
    /// Terminó de bajarse la versión nueva (o no se pudo).
    Bajada(Result<sistema::Bajada, String>),
    Exportar,
    Exportado(Option<PathBuf>),
    Importar,
    Importado(Option<PathBuf>),
    GuardarPortada,
    ElegirFoto,
    /// La foto elegida, ya leída; `None` si se canceló.
    FotoElegida(Option<Result<Foto, String>>),
    /// Un color de los que se ofrecen.
    ElegirColor(color::Rgb),
    /// Lo escrito en el campo del color.
    EscribirColor(String),
    QuitarFondo,
    /// Al abrir: la foto guardada, si todavía está.
    FotoLeida(Option<Foto>),
    Guia(Toque),
    /// Pegar las citas del sermón que estén copiadas.
    Pegar,
    Pegado(Option<String>),
    /// Clic sobre el versículo al aire, en el monitor: dónde (de 0 a 1), y si
    /// es al apretar o al soltar. Marca de una palabra a la otra.
    Tocar(f32, f32, bool),
    SegundaElegida(PathBuf, Result<Arc<Biblia>, String>),
    /// La segunda versión de la última vez, ya leída.
    SegundaGuardada(sistema::SegundaGuardada, Arc<Biblia>),
    /// La segunda versión de la última vez no se pudo leer: el archivo.
    SegundaPerdida(String),
    /// Se abrió otra copia de la app: el operador busca esta ventana.
    AlFrente,
    /// El botón del micrófono: pregunta, enciende o apaga.
    Microfono,
    /// Bajar el reconocedor, o no (también a mitad de la bajada).
    BajarVoz(bool),
    Voz(oido::Aviso),
    Nada,
}

impl Msj {
    /// El operador hizo algo, además de tocar la X (o Alt F4, o Cmd Q).
    fn es_del_operador(&self) -> bool {
        match self {
            Msj::Estado(m) => !m.llega_solo(),
            Msj::Tecla(k, mods, _) => {
                let sola =
                    matches!(k, Key::Named(Named::Alt | Named::Control | Named::Shift | Named::Super | Named::Meta));
                !sola && !mods.alt() && !mods.logo()
            }
            Msj::CerrarVentana(_)
            | Msj::Modificadores(_)
            | Msj::Soltado(_)
            | Msj::EnCampo(_)
            | Msj::Tamano(..)
            | Msj::Cuadro
            | Msj::Voz(_)
            | Msj::Bajada(_)
            | Msj::FotoLeida(_)
            | Msj::SegundaGuardada(..)
            | Msj::SegundaPerdida(_)
            | Msj::PanelAbierto(_)
            | Msj::BibliaLista(_)
            | Msj::Nada => false,
            _ => true,
        }
    }

    /// Lee el logo elegido. Puede tardar: la app lo hace en otro hilo.
    pub fn logo_elegido(ruta: PathBuf) -> Self {
        let logo = std::fs::read(&ruta).map_err(|_| t("error.leer")).and_then(|datos| Logo::de(&datos, ruta.clone()));
        Self::LogoElegido(ruta, logo.map(Box::new))
    }
}

/// Nombre, ancho, alto, con lámina y con logo.
pub type ClavePortada = (String, u32, u32, bool, bool);

/// Lo más chico que puede ser la ventana del panel. En una pantalla más
/// chica la ventana no se achica más (y las capturas la dibujan así).
pub const MINIMO_PANEL: (u32, u32) = (960, 600);

pub struct App {
    pub estado: Estado,
    /// La guía de la primera vez, mientras está abierta.
    pub guia: Option<Guia>,
    /// La portada de la guía, ya medida.
    pub portada_guia: Option<(Cuadro, (ClavePortada, versebeam_core::maqueta::Portada))>,
    /// Las fotos de fondo leídas: la guardada y, si es otra, la que se ve.
    pub fotos: Vec<Foto>,
    pub borrador_fondo: Option<BorradorFondo>,
    pub borrador_color: String,
    /// Juan 3:16 como se vería con el fondo que se está eligiendo.
    pub muestra: Option<Cuadro>,
    /// El logo elegido en el formulario, ya leído (para mostrarlo).
    pub logo_previo: Option<Logo>,
    /// Lo último que se mandó a guardar quedó guardado.
    guardado: bool,
    pub borrador_esquina: bool,
    pub borrador_novedades: bool,
    pub borrador_apariencia: Apariencia,
    /// Las canciones a medio escribir. La última es la del formulario.
    pub canciones_a_medias: Vec<Borrador>,
    /// Ya se dijo que cerrar pierde una canción sin guardar.
    pub(crate) aviso_cerrar: bool,
    /// Se está preguntando si borrar la canción abierta.
    pub borrar_cancion: bool,
    /// Las canciones como están guardadas; `None` hasta leerlas.
    pub(crate) canciones_guardadas: Option<Vec<Arc<versebeam_core::cancion::Cancion>>>,
    /// Lo último que se guardó de las preferencias; `None` si esta instancia no
    /// guarda nada (capturas y pruebas).
    pub preferencias: Option<Preferencias>,
    /// Cómo se vería «Listo» en el proyector.
    pub listo: Option<Cuadro>,
    /// Lo último que vio la iglesia (para mostrarlo tenue en negro).
    pub ultimo: Option<Cuadro>,
    /// El logo y el logo en la esquina de lo que está al aire: los nuevos
    /// salen con lo próximo que mande el operador, no al guardar Ajustes.
    pub logo_vivo: Option<Logo>,
    pub esquina_vivo: bool,
    /// Los de lo que estaba antes: el fundido se lo lleva como era.
    pub logo_antes: Option<Logo>,
    pub esquina_antes: bool,
    /// Cuántas veces se había mandado algo (Enter, ↓ ↑, F6) y lo que se ve.
    vivo_clave: Option<u64>,
    visible_clave: Option<Cuadro>,
    /// Lo escrito en el formulario cuando se cerró solo (las pantallas se
    /// duplicaron): al abrirlo otra vez sigue ahí.
    borrador_pendiente: bool,
    /// El campo del formulario donde se está escribiendo.
    en_campo: Option<Id>,
    pub panel: Option<window::Id>,
    pub proyeccion: Option<(window::Id, Pantalla)>,
    inicio: Instant,
    shift: bool,
    /// El ícono, para la barra de búsqueda.
    pub icono: image::Handle,
    /// El logo guardado de la iglesia.
    pub logo: Option<Logo>,
    /// Lo que se está escribiendo en el formulario de la portada.
    pub borrador: Iglesia,
    pub logo_borrador: Option<PathBuf>,
    /// `VERSEBEAM_ARRANQUE=archivo`: anota cuánto tardó en verse el panel y sale.
    medir_arranque: Option<PathBuf>,
    pub voz: Voz,
    /// Para cortar la bajada del reconocedor.
    bajando: Option<iced::task::Handle>,
    /// La hoja con todas las teclas está abierta (F1).
    pub teclas: bool,
    /// Los nombres de los fondos están abiertos: cuál está marcado.
    pub menu_fondo: Option<usize>,
    /// La versión nueva, ya bajada.
    bajada: Option<sistema::Bajada>,
    /// Ya se dijo que no se puede guardar.
    aviso_guardar: bool,
    /// La palabra del monitor donde se apretó el botón.
    tocada: Option<usize>,
    /// La lista del sermón como está guardada; `None` hasta leerla.
    lista_guardada: Option<Vec<versebeam_core::cancion::Item>>,
    /// De qué archivo salió la segunda versión (nombre y lugar), y lo guardado.
    archivo_segunda: Option<(String, PathBuf)>,
    segunda_guardada: Option<sistema::SegundaGuardada>,
    /// Tamaño lógico de la ventana del panel.
    pub tam_panel: Size,
    /// Las láminas ya decodificadas.
    pub laminas: Laminas,
    /// Los nombres de iglesia medidos para la portada del proyector, con lo
    /// que se usó para medirlos (nombre, pantalla, lámina y logo): el de la
    /// portada al aire, el de la que se desvanece, el de la vista previa y el
    /// guardado. Cada portada se dibuja con el suyo.
    pub portadas: Vec<(ClavePortada, versebeam_core::maqueta::Portada)>,
}

pub fn correr() -> iced::Result {
    sistema::marcar("correr");
    let mut d = iced::daemon(App::boot, App::update, App::view)
        .title(|_: &App, _| "Versebeam".to_owned())
        .theme(|_: &App, _| vista::tema_iced())
        .subscription(App::subscription)
        .default_font(vista::SANS)
        .antialiasing(true);
    for f in fuentes::TODAS {
        d = d.font(f);
    }
    d.run()
}

impl App {
    pub fn new(estado: Estado) -> Self {
        let icono = image::Handle::from_rgba(96, 96, icono::pixeles(96));
        let mut app = Self {
            estado,
            guia: None,
            portada_guia: None,
            fotos: Vec::new(),
            borrador_fondo: None,
            borrador_color: String::new(),
            muestra: None,
            logo_previo: None,
            guardado: false,
            borrador_esquina: false,
            borrador_novedades: true,
            borrador_apariencia: Apariencia::default(),
            canciones_a_medias: Vec::new(),
            aviso_cerrar: false,
            borrar_cancion: false,
            canciones_guardadas: None,
            preferencias: None,
            listo: None,
            ultimo: None,
            logo_vivo: None,
            esquina_vivo: false,
            logo_antes: None,
            esquina_antes: false,
            vivo_clave: None,
            visible_clave: None,
            borrador_pendiente: false,
            en_campo: None,
            panel: None,
            proyeccion: None,
            inicio: Instant::now(),
            shift: false,
            icono,
            logo: None,
            borrador: Iglesia::default(),
            logo_borrador: None,
            medir_arranque: std::env::var_os("VERSEBEAM_ARRANQUE").map(Into::into),
            voz: Voz::Apagada,
            bajando: None,
            teclas: false,
            menu_fondo: None,
            bajada: None,
            aviso_guardar: false,
            tocada: None,
            lista_guardada: None,
            archivo_segunda: None,
            segunda_guardada: None,
            tam_panel: Size::new(1366.0, 768.0),
            laminas: Laminas::default(),
            portadas: Vec::new(),
        };
        app.listo = app.estado.vista_listo().map(Cuadro::Diapositiva);
        app.preparar();
        app
    }

    fn boot() -> (Self, Task<Msj>) {
        sistema::marcar("boot");
        // La Biblia se lee en otro hilo: el panel aparece antes de que termine.
        let leer = Task::future(async {
            let (tx, rx) = iced::futures::channel::oneshot::channel();
            std::thread::spawn(move || {
                let b = Biblia::rv1909();
                // Lista la búsqueda por palabras antes de la primera letra.
                b.indice();
                let _ = tx.send(Arc::new(b));
            });
            rx.await.map_or(Msj::Nada, Msj::BibliaLista)
        });
        let mut app = Self::new(Estado::new(Arc::new(Biblia::vacia("Reina-Valera 1909"))));
        let mut novedades = Task::none();
        let mut foto = Task::none();
        if let Some((iglesia, logo)) = sistema::leer_iglesia() {
            app.estado.iglesia = Some(iglesia);
            app.logo = logo.and_then(Logo::leer);
        }
        let primera_vez = app.medir_arranque.is_none() && sistema::primera_vez();
        if app.medir_arranque.is_none() {
            let p = sistema::leer_preferencias();
            app.estado.aplicar(&p);
            if let Some(Propio::Foto(_)) = p.propio {
                foto = sistema::leer_foto();
            }
            app.preferencias = Some(p);
            if primera_vez {
                app.abrir_guia();
            }
            // Recién actualizada: qué cambió, una sola vez.
            let ahora = env!("CARGO_PKG_VERSION");
            if sistema::version_anterior().is_some_and(|v| v != ahora)
                && let Some(n) = versebeam_core::cambios::notas(include_str!("../../../CHANGELOG.md"), ahora)
            {
                app.estado.aviso = Some(format!("Versebeam {ahora}: {n}"));
            }
            if app.estado.actualizar(Mensaje::BuscarNovedades).contains(&Efecto::BuscarNovedades) {
                novedades = sistema::buscar_novedades();
            }
        }
        let (id, abrir) = window::open(window::Settings {
            size: Size::new(1366.0, 768.0),
            min_size: Some(Size::new(MINIMO_PANEL.0 as f32, MINIMO_PANEL.1 as f32)),
            maximized: true,
            exit_on_close_request: false,
            icon: icono_ventana(),
            ..Default::default()
        });
        app.panel = Some(id);
        let tarea = abrir.then(|id| window::raw_id::<Msj>(id).map(Msj::PanelAbierto));
        (
            app,
            Task::batch([
                leer,
                novedades,
                foto,
                tarea.chain(operation::focus(if primera_vez { NOMBRE } else { BUSCAR })),
            ]),
        )
    }

    /// Milisegundos desde que arrancó la app (el reloj del estado).
    pub fn ms(&self) -> u64 {
        self.inicio.elapsed().as_millis() as u64
    }

    /// Deja listo lo que la vista va a dibujar: las láminas decodificadas y
    /// el nombre de la iglesia medido para la portada.
    pub fn preparar(&mut self) {
        self.preparar_fondos();
        self.preparar_guia();
        self.laminas.preparar(&self.estado, self.listo.as_ref());
        if !self.estado.presentando() {
            self.ultimo = None;
        } else if self.estado.negro() {
            // Lo que «Mostrar» proyectaría, armado para el proyector de ahora.
            self.ultimo = self.estado.debajo().cloned();
        } else if let Some(c @ (Cuadro::Diapositiva(_) | Cuadro::Portada(_))) = self.estado.visible() {
            self.ultimo = Some(c.clone());
        }
        // El logo de lo que está al aire cambia solo con lo que el operador
        // manda: el negro, «Mostrar» y Esc devuelven lo mismo, con su logo.
        let visible = self.estado.visible().cloned();
        if visible != self.visible_clave {
            // Lo que se va en el fundido se lleva el logo que tenía.
            self.logo_antes = self.logo_vivo.clone();
            self.esquina_antes = self.esquina_vivo;
            self.visible_clave = visible;
        }
        let mandado = self.estado.presentando().then(|| self.estado.mandados());
        if mandado.is_none() || mandado != self.vivo_clave {
            self.logo_vivo = self.logo.clone();
            self.esquina_vivo = self.estado.logo_en_esquina;
            self.vivo_clave = mandado;
        }
        let (w, h) = self.estado.resolucion();
        let lamina = self.estado.fondo.lamina();
        let (cuadro, anterior) = self.estado.proyeccion();
        let mut nombres: Vec<String> = [Some(cuadro), anterior.map(|(c, _)| c), self.ultimo.as_ref()]
            .into_iter()
            .flatten()
            .filter_map(|c| if let Cuadro::Portada(i) = c { Some(i.nombre.clone()) } else { None })
            .chain(self.estado.iglesia.as_ref().map(|i| i.nombre.clone()))
            .collect();
        nombres.dedup();
        let mut antes = std::mem::take(&mut self.portadas);
        for n in nombres {
            if self.portadas.iter().any(|(c, _)| c.0 == n) {
                continue;
            }
            // Se mide de nuevo solo si cambió algo de lo que depende.
            let clave = (n, w, h, lamina, self.logo_vivo.is_some());
            let medida = match antes.iter().position(|(c, _)| *c == clave) {
                Some(k) => antes.swap_remove(k),
                None => {
                    let p = self.estado.medidor().portada(&clave.0, w, h, lamina, clave.4);
                    (clave, p)
                }
            };
            self.portadas.push(medida);
        }
    }

    /// Corta las fotos a la forma de la pantalla y suelta las que no se usan.
    fn preparar_fondos(&mut self) {
        let (propio, fondo) = (self.estado.propio, self.estado.fondo);
        let guia = self.guia.as_ref().map(|g| g.fondo);
        self.fotos.retain(|f| {
            let p = Propio::Foto(f.huella);
            propio == Some(p) || fondo == Fondo::Propio(p) || guia == Some(Fondo::Propio(p))
        });
        let pantalla = self.estado.resolucion();
        let borrador = self.borrador_fondo.as_ref().map(|b| Fondo::Propio(b.propio()));
        let practica = self.guia.as_ref().map(|g| g.practica.estado.fondo);
        let muestra = self.estado.editar_iglesia.then(|| self.fondo_de_muestra());
        let lisos = [Some(fondo), guia, practica, borrador, muestra];
        self.laminas.preparar_lisos(lisos.into_iter().flatten(), pantalla);
        for f in &mut self.fotos {
            f.preparar(pantalla);
        }
        if let Some(BorradorFondo::Foto(f)) = &mut self.borrador_fondo {
            f.preparar(pantalla);
        }
    }

    /// Con qué fondo va la muestra de Ajustes: el propio que se está
    /// eligiendo o uno liso como el de ahora.
    pub fn fondo_de_muestra(&self) -> Fondo {
        match (&self.borrador_fondo, self.estado.fondo) {
            (Some(b), _) => Fondo::Propio(b.propio()),
            (None, Fondo::Claro) => Fondo::Claro,
            _ => Fondo::Oscuro,
        }
    }

    /// Lo que dibujan la guía y la muestra de Ajustes.
    fn preparar_guia(&mut self) {
        if self.guia.is_none() && !self.estado.editar_iglesia {
            (self.muestra, self.portada_guia) = (None, None);
            return;
        }
        let (w, h) = self.estado.resolucion();
        let fondo = self.guia.as_ref().map_or(Fondo::Oscuro, |g| g.fondo);
        let juan = versebeam_core::estado::JUAN;
        if let Some(texto) = self.estado.biblia.versiculo(juan, 3, 16).map(str::to_owned) {
            let nombre = self.estado.biblia.nombre.clone();
            // La letra que se está eligiendo, todavía sin guardar.
            self.estado.medidor().apariencia = self.borrador_apariencia;
            let d = self.estado.medidor().maquetar(&texto, "Juan 3:16", &nombre, w, h, 0, fondo.lamina());
            self.muestra = d.into_iter().next().map(|mut d| {
                d.lugar = Some((juan, 3));
                Cuadro::Diapositiva(d)
            });
        }
        let Some(g) = &mut self.guia else { return };
        self.laminas.preparar(&g.practica.estado, self.muestra.as_ref());
        // Mientras no hay nombre, el ejemplo: se ve dónde va a ir.
        let o = |t: &str, ejemplo: &str| if t.trim().is_empty() { t_(ejemplo) } else { t.to_owned() };
        let i = Iglesia {
            nombre: o(&self.borrador.nombre, "ajustes.nombre_ejemplo"),
            ciudad: o(&self.borrador.ciudad, "ajustes.ciudad_ejemplo"),
        };
        let i = revisar_iglesia(&i).map_or(i, |(i, _)| i);
        let clave = (i.nombre.clone(), w, h, fondo.lamina(), self.logo_previo.is_some());
        if self.portada_guia.as_ref().is_none_or(|(c, (k, _))| *k != clave || *c != Cuadro::Portada(i.clone())) {
            let p = self.estado.medidor().portada(&clave.0, w, h, clave.3, clave.4);
            self.portada_guia = Some((Cuadro::Portada(i), (clave, p)));
        }
    }

    /// El formulario abierto, aunque la pregunta de cerrar lo tape: su primer
    /// campo y qué canción es.
    fn formulario(&self) -> Option<(&'static str, Option<String>)> {
        match (self.guia.as_ref().map(|g| g.paso), self.borrador_cancion()) {
            (Some(Paso::Iglesia), _) => Some((NOMBRE, None)),
            (Some(Paso::Practica), _) => Some((PRACTICA, None)),
            (Some(_), _) => None,
            (None, Some(b)) => Some((if b.antes.is_some() { LETRA } else { TITULO }, b.antes.clone())),
            (None, None) => self.estado.editar_iglesia.then_some((NOMBRE, None)),
        }
    }

    /// Dónde entra lo que se escribe después de un clic afuera: en el campo donde
    /// se estaba, en el primero del formulario o, sin formulario, en el buscador.
    fn campo_que_toca(&self) -> Option<Id> {
        let sin_campos = self.guia.is_some() && self.formulario().is_none();
        if self.estado.confirmar.is_some() || sin_campos {
            return None;
        }
        let primero = Id::new(self.formulario().map_or(BUSCAR, |(campo, _)| campo));
        Some(self.en_campo.clone().unwrap_or(primero))
    }

    /// Anota en qué campo quedó el foco, para volver ahí.
    fn anotar_campo(&self, despues_de: Task<Msj>) -> Task<Msj> {
        use iced::advanced::widget::{operate, operation::focusable::find_focused};
        despues_de.chain(operate(find_focused()).map(Msj::EnCampo))
    }

    pub fn update(&mut self, m: Msj) -> Task<Msj> {
        // Lo que no se pudo guardar se vuelve a intentar con cada cosa que
        // haga el operador, no con cada cuadro ni con cada palabra oída.
        let guardar =
            !matches!(m, Msj::Cuadro | Msj::Voz(_) | Msj::Tamano(..) | Msj::Soltado(_) | Msj::EnCampo(_) | Msj::Nada);
        let canciones = matches!(
            m,
            Msj::GuardarCancion | Msj::BorrarCancion(true) | Msj::CancionesTraidas(_) | Msj::Importado(Some(_))
        )
        .then(|| self.estado.canciones.clone());
        let (abierto, tapado) = (self.formulario(), self.estado.confirmar.is_some());
        let mut tarea = self.atender(m);
        // Un formulario que aparece, lo haya abierto quien lo haya abierto,
        // recibe lo que se escribe: el buscador de atrás no.
        let ahora = self.formulario();
        let otro = ahora != abierto;
        if otro {
            self.en_campo = None;
        }
        // Al cancelar la pregunta de cerrar, también.
        if ahora.is_some()
            && (otro || tapado)
            && let Some(campo) = self.campo_que_toca()
        {
            tarea = tarea.chain(operation::focus(campo));
        }
        if guardar {
            let de_canciones = self.guardar_canciones();
            // «Está guardada» sería mentira, aunque ya se haya avisado antes.
            let cambio = canciones.is_some_and(|c| !crate::canciones::iguales(&c, &self.estado.canciones));
            if cambio {
                self.aviso_guardar &= de_canciones.is_ok();
                match self.canciones_sin_leer() {
                    Ok(None) => {}
                    Ok(Some(x)) => {
                        let aviso = self.estado.aviso.take();
                        self.estado.aviso = Some(aviso.map_or(x.clone(), |a| format!("{a} {x}")));
                    }
                    Err(e) => self.estado.aviso = Some(e),
                }
            }
            let bien = [self.guardar_preferencias(), de_canciones, self.guardar_lista(), self.guardar_segunda()];
            match bien.into_iter().find_map(Result::err) {
                None => self.aviso_guardar = false,
                Some(e) if !std::mem::replace(&mut self.aviso_guardar, true) => {
                    self.estado.aviso = Some(tf("error.guardar", &[&e]));
                }
                Some(_) => {}
            }
        }
        tarea
    }

    /// Guarda las preferencias cuando cambian (y la Biblia ya está leída, para
    /// no pisar el capítulo recordado con el de arranque).
    pub(crate) fn guardar_preferencias(&mut self) -> Result<(), String> {
        let Some(antes) = &self.preferencias else { return Ok(()) };
        if self.estado.biblia.libros.is_empty() {
            return Ok(());
        }
        let ahora = self.estado.preferencias();
        if *antes != ahora {
            sistema::guardar_preferencias(&ahora)?;
            if antes.propio != ahora.propio {
                sistema::quitar_otras_fotos(ahora.propio);
            }
            self.preferencias = Some(ahora);
        }
        Ok(())
    }

    /// La lista y la segunda versión se guardan solas: el operador las prepara
    /// el viernes y las encuentra el sábado.
    fn guardar_lista(&mut self) -> Result<(), String> {
        if self.preferencias.is_some() && self.lista_guardada.as_ref().is_some_and(|l| *l != self.estado.lista) {
            sistema::guardar_lista(&self.estado.lista)?;
            self.lista_guardada = Some(self.estado.lista.clone());
        }
        Ok(())
    }

    pub(crate) fn guardar_segunda(&mut self) -> Result<(), String> {
        let Some((nombre, ruta)) = self.archivo_segunda.as_ref().filter(|_| self.preferencias.is_some()) else {
            return Ok(());
        };
        let primera = self.estado.biblia.nombre == *nombre;
        let ahora = self
            .estado
            .segunda
            .as_ref()
            .filter(|b| primera || b.nombre == *nombre)
            .map(|_| sistema::SegundaGuardada { ruta: ruta.clone(), primera, doble: self.estado.doble });
        if ahora != self.segunda_guardada {
            sistema::guardar_segunda(ahora.as_ref())?;
            self.segunda_guardada = ahora;
        }
        Ok(())
    }

    /// Qué hace una tecla con lo que hay abierto. Con Ajustes o una pregunta
    /// encima, el teclado del panel no toca lo que ve la iglesia: solo Esc, y
    /// F8 para apagar. El control remoto (la ventana de proyección) sigue.
    fn tecla_en_el_panel(&mut self, k: &Key, mods: Modifiers, id: window::Id) -> Option<Mensaje> {
        let m = self.tecla(k, mods, id)?;
        if self.es_la_proyeccion(id) {
            return Some(m);
        }
        self.teclas = false;
        let e = &mut self.estado;
        // La pregunta se acepta con la tecla que dice su botón.
        if m == Mensaje::Enter && mods.command() {
            match e.confirmar {
                Some(Confirmacion::Duplicadas) => return Some(Mensaje::Extender),
                Some(_) => return Some(Mensaje::Confirmar),
                None => {}
            }
        }
        if e.editar_iglesia || e.editar_cancion || e.confirmar.is_some() {
            return match m {
                Mensaje::Escape => Some(m),
                Mensaje::Negro if !e.negro() => Some(m),
                // Escribiendo una canción, casi todas las teclas son del texto.
                _ if e.editar_cancion => {
                    if matches!(m, Mensaje::Presentar | Mensaje::Portada | Mensaje::VerCanciones) {
                        e.aviso = Some(t("cancion.cerrar_antes").into());
                    }
                    None
                }
                _ => {
                    // Con la pregunta a la vista no hace falta: la pregunta lo dice.
                    if e.confirmar.is_none() && !matches!(m, Mensaje::Enter | Mensaje::Marcar(_)) {
                        e.aviso = Some(t("aviso.cerrar_ajustes").into());
                    }
                    None
                }
            };
        }
        // Los fondos: Ctrl T, Tab o las flechas recorren; Enter elige; Esc cierra.
        let fondos = self.fondos();
        let mover = |i: usize, d: i8| Some((i + fondos.len()).saturating_add_signed(d.into()) % fondos.len());
        match (self.menu_fondo, m) {
            (None, Mensaje::Fondo) => self.abrir_fondos(),
            (Some(i), Mensaje::Fondo | Mensaje::Siguiente) => self.menu_fondo = mover(i, 1),
            (Some(i), Mensaje::Anterior) => self.menu_fondo = mover(i, -1),
            (Some(i), Mensaje::Marcar(d)) => self.menu_fondo = mover(i, d),
            (Some(i), Mensaje::Enter) => return fondos.get(i).copied().map(Mensaje::ElegirFondo),
            (Some(_), Mensaje::Escape) => self.menu_fondo = None,
            (_, m) => return Some(m),
        }
        None
    }

    fn es_la_proyeccion(&self, id: window::Id) -> bool {
        self.proyeccion.as_ref().is_some_and(|(p, _)| *p == id)
    }

    /// Los fondos que se pueden elegir; el propio, si hay.
    pub fn fondos(&self) -> Vec<Fondo> {
        Fondo::TODOS.into_iter().chain(self.estado.propio.map(Fondo::Propio)).collect()
    }

    fn abrir_fondos(&mut self) {
        self.menu_fondo = Some(self.fondos().iter().position(|f| *f == self.estado.fondo).unwrap_or(0));
    }

    fn atender(&mut self, m: Msj) -> Task<Msj> {
        let ms = self.ms();
        self.estado.actualizar(Mensaje::Tic(ms));
        if let Some(g) = &mut self.guia {
            g.practica.actualizar(Mensaje::Tic(ms));
        }
        // Solo una segunda X seguida cierra igual: si se siguió trabajando,
        // la próxima vuelve a avisar.
        self.aviso_cerrar &= !m.es_del_operador();
        // Esc y Enter contestan la pregunta de borrar: no siguen hasta el
        // proyector.
        if let Msj::Tecla(Key::Named(Named::Escape | Named::Enter), _, id) = &m
            && !self.es_la_proyeccion(*id)
            && std::mem::take(&mut self.borrar_cancion)
        {
            return operation::focus(BUSCAR);
        }
        let soltada = matches!(m, Msj::SoltarCancion);
        // La pregunta de borrar dura hasta que el operador hace otra cosa.
        if matches!(m, Msj::Estado(_) | Msj::Clic(..) | Msj::Tecla(..) | Msj::EditarCancion(_)) {
            self.borrar_cancion = false;
        }
        let mensaje = match m {
            // Con un formulario abierto, el buscador de atrás no escribe.
            Msj::Estado(Mensaje::Escribir(_)) if self.estado.editar_iglesia || self.estado.editar_cancion => None,
            Msj::Estado(m) => Some(m),
            // La página cambió entre que se dibujó y el clic.
            Msj::Clic(donde, _) if self.estado.capitulo != Some(donde) => None,
            Msj::Clic(_, n) => Some(Mensaje::Clic { versiculo: n, extender: self.shift }),
            // Tab pasa de campo en Ajustes y en la guía (la práctica lo usa).
            Msj::Tecla(Key::Named(Named::Tab), mods, _)
                if self.estado.confirmar.is_none()
                    && (self.estado.editar_iglesia
                        || self.estado.editar_cancion
                        || self.guia.as_ref().is_some_and(|g| g.paso != Paso::Practica)) =>
            {
                let pasar = iced::advanced::widget::operate(vista::PasarCampo::new(!mods.shift())).discard();
                return self.anotar_campo(pasar);
            }
            // F1, o cualquier tecla con la hoja abierta: Esc solo la cierra.
            // Con algo abierto encima no se vería.
            Msj::Tecla(Key::Named(Named::F1), _, id)
                if self.guia.is_none()
                    && !self.es_la_proyeccion(id)
                    && !self.estado.editar_cancion
                    && !self.estado.editar_iglesia
                    && self.estado.confirmar.is_none() =>
            {
                self.teclas = !self.teclas;
                return operation::focus(BUSCAR);
            }
            Msj::Tecla(Key::Named(Named::Escape), _, id) if self.teclas && !self.es_la_proyeccion(id) => {
                self.teclas = false;
                // Esc también le saca el foco al buscador.
                return operation::focus(BUSCAR);
            }
            Msj::Teclas => {
                self.teclas = !self.teclas;
                return operation::focus(BUSCAR);
            }
            // Con la guía abierta, las teclas son de la guía.
            Msj::Tecla(k, mods, id) if self.guia.is_some() => {
                return match self.tecla(&k, mods, id) {
                    Some(m) => self.tecla_en_la_guia(m),
                    None => Task::none(),
                };
            }
            Msj::Tecla(k, mods, id) => {
                let fondos = self.menu_fondo;
                let m = self.tecla_en_el_panel(&k, mods, id);
                if m.is_none() && self.menu_fondo != fondos {
                    return operation::focus(BUSCAR);
                }
                m
            }
            Msj::MenuFondo => {
                if self.menu_fondo.take().is_none() {
                    self.abrir_fondos();
                }
                return operation::focus(BUSCAR);
            }
            Msj::Guia(t) => return self.tocar_guia(t),
            Msj::Modificadores(mods) => {
                self.shift = mods.shift();
                None
            }
            Msj::CerrarVentana(id) if Some(id) == self.panel && self.frenar_el_cierre(false) => {
                // La ventana de la proyección taparía el aviso.
                self.preparar();
                return self.sincronizar();
            }
            Msj::CerrarVentana(id) => (Some(id) == self.panel).then_some(Mensaje::Cerrar),
            Msj::PanelAbierto(raw) => {
                sistema::recordar_panel(raw);
                sistema::marcar("panel abierto");
                if self.medir_arranque.is_some() {
                    // Se mide hasta que el panel ya se dibujó: después de su primera foto.
                    let Some(id) = self.panel else { return Task::none() };
                    return window::screenshot(id).map(|_| Msj::ArranqueMedido);
                }
                None
            }
            Msj::Tamano(id, t) => {
                if Some(id) == self.panel {
                    self.tam_panel = t;
                }
                return Task::none();
            }
            Msj::ArranqueMedido => {
                if let Some(r) = &self.medir_arranque {
                    sistema::marcar("panel dibujado");
                    let marcas = sistema::MARCAS.lock().map(|m| m.clone()).unwrap_or_default();
                    let detalle: Vec<String> = marcas.iter().map(|(q, t)| format!("{q} {t}")).collect();
                    let _ = std::fs::write(r, format!("{}\n{}\n", sistema::desde_el_inicio(), detalle.join("; ")));
                }
                return iced::exit();
            }
            Msj::BibliaLista(b) => {
                sistema::marcar("biblia lista");
                if let Some(g) = &mut self.guia {
                    g.practicar(b.clone());
                }
                self.estado.biblia = b;
                if let Some(p) = &self.preferencias {
                    let p = p.clone();
                    self.estado.aplicar(&p);
                }
                // Lo que ya se avisó (falta la foto) se tiene que poder leer.
                let aviso = self.estado.aviso.take();
                self.estado.actualizar(Mensaje::Escribir(self.estado.consulta.clone()));
                if self.preferencias.is_some() && self.lista_guardada.is_none() {
                    let de_canciones = self.leer_canciones();
                    self.estado.aviso = de_canciones.or(aviso);
                    match sistema::leer_lista(&self.estado.biblia) {
                        Ok(l) => {
                            self.estado.lista = l;
                            self.lista_guardada = Some(self.estado.lista.clone());
                        }
                        // Hay una lista y no se pudo leer: `lista_guardada`
                        // queda en `None` y nada la pisa.
                        Err(e) => self.estado.aviso = Some(tf("error.leer_lista", &[&e])),
                    }
                    self.listo = self.estado.vista_listo().map(Cuadro::Diapositiva);
                    self.preparar();
                    return sistema::leer_segunda();
                }
                self.estado.aviso = aviso.or(self.estado.aviso.take());
                Some(Mensaje::Tic(ms))
            }
            Msj::Microfono => {
                self.voz = match &self.voz {
                    Voz::Apagada if oido::instalada() => Voz::Escuchando(String::new()),
                    Voz::Apagada => Voz::Pregunta,
                    Voz::Bajando(p) => Voz::Bajando(*p),
                    Voz::Pregunta | Voz::Escuchando(_) => Voz::Apagada,
                };
                return Task::none();
            }
            Msj::BajarVoz(si) if self.voz == Voz::Pregunta => {
                self.voz = if si { Voz::Bajando(0) } else { Voz::Apagada };
                if !si {
                    return Task::none();
                }
                let (tarea, cortar) = oido::bajar().abortable();
                self.bajando = Some(cortar);
                return tarea;
            }
            Msj::BajarVoz(false) if matches!(self.voz, Voz::Bajando(_)) => {
                if let Some(cortar) = self.bajando.take() {
                    cortar.abort();
                }
                self.voz = Voz::Apagada;
                return Task::none();
            }
            Msj::BajarVoz(_) => return Task::none(),
            Msj::Voz(a) => match (a, &self.voz) {
                (oido::Aviso::Bajado(p), Voz::Bajando(_)) => {
                    self.voz = Voz::Bajando(p);
                    return Task::none();
                }
                // Recién bajado, el micrófono espera otro clic: se enciende
                // solo cuando el operador lo pide.
                (oido::Aviso::Listo, _) => {
                    self.voz = Voz::Apagada;
                    self.estado.aviso = Some(t("voz.lista").into());
                    return Task::none();
                }
                (oido::Aviso::Oido(texto, firme), Voz::Escuchando(_)) => {
                    self.voz = Voz::Escuchando(texto);
                    firme.map(Mensaje::Oido)
                }
                (oido::Aviso::SinSonido, Voz::Escuchando(_)) => {
                    self.estado.aviso = Some(t("voz.sin_sonido").into());
                    return Task::none();
                }
                // No abre aunque esté entero: se ofrece bajarlo otra vez.
                (oido::Aviso::Roto(e), Voz::Escuchando(_)) => {
                    self.voz = Voz::Pregunta;
                    self.estado.aviso = Some(e);
                    return Task::none();
                }
                (oido::Aviso::Fallo(e), Voz::Bajando(_) | Voz::Escuchando(_)) => {
                    self.voz = Voz::Apagada;
                    self.estado.aviso = Some(e);
                    return Task::none();
                }
                // Llegó tarde: ya se apagó.
                _ => return Task::none(),
            },
            Msj::Pegar => return iced::clipboard::read().map(Msj::Pegado),
            Msj::Pegado(t) => Some(Mensaje::PegarLista(t.unwrap_or_default().chars().take(100_000).collect())),
            Msj::Tocar(x, y, true) => {
                self.tocada = self.estado.palabra_en(x, y);
                return Task::none();
            }
            Msj::Tocar(x, y, false) => {
                let hasta = self.estado.palabra_en(x, y);
                self.tocada.take().zip(hasta).map(|r| Mensaje::Resaltar(Some(r)))
            }
            Msj::SegundaElegida(ruta, b) => {
                if let Ok(b) = &b {
                    self.archivo_segunda = Some((b.nombre.clone(), ruta));
                }
                Some(Mensaje::SegundaLeida(b))
            }
            Msj::SegundaGuardada(g, b) => {
                // Mientras se leía, el operador abrió otra o ya presenta.
                if self.estado.segunda.is_some() || self.estado.presentando() {
                    return Task::none();
                }
                let aviso = self.estado.aviso.take();
                self.archivo_segunda = Some((b.nombre.clone(), g.ruta.clone()));
                self.estado.actualizar(Mensaje::SegundaLeida(Ok(b)));
                self.estado.doble = g.doble;
                if g.primera {
                    self.estado.actualizar(Mensaje::Intercambiar);
                }
                self.segunda_guardada = Some(g);
                self.estado.aviso = aviso;
                Some(Mensaje::Tic(ms))
            }
            Msj::SegundaPerdida(nombre) => {
                if self.estado.segunda.is_none() && !self.estado.presentando() {
                    self.estado.aviso.get_or_insert(tf("segunda.perdida", &[&nombre]));
                }
                return Task::none();
            }
            Msj::AlFrente => {
                let Some(id) = self.panel else { return Task::none() };
                return window::minimize(id, false).chain(window::gain_focus(id));
            }
            Msj::BorradorNombre(t) => {
                // Sin cortar: al guardar se acorta entre palabras, con aviso.
                // El tope solo evita pegar un libro entero.
                self.borrador.nombre = t.chars().take(1000).collect();
                self.preparar();
                return Task::none();
            }
            Msj::BorradorCiudad(t) => {
                self.borrador.ciudad = t.chars().take(1000).collect();
                self.preparar();
                return Task::none();
            }
            Msj::ElegirLogo => return sistema::elegir_logo(),
            Msj::LogoElegido(ruta, logo) => {
                // Si no sirve se dice ahora, no al guardar.
                self.estado.aviso = logo.as_ref().err().map(|e| tf("error.logo", &[e]));
                self.logo_previo = logo.ok().map(|l| *l);
                self.logo_borrador = Some(ruta);
                self.preparar();
                return Task::none();
            }
            Msj::QuitarLogo => {
                self.logo_borrador = None;
                self.logo_previo = None;
                self.preparar();
                return Task::none();
            }
            Msj::BorradorEsquina(v) => {
                self.borrador_esquina = v;
                return Task::none();
            }
            Msj::BorradorNovedades(v) => {
                self.borrador_novedades = v;
                return Task::none();
            }
            Msj::BorradorApariencia(a) => {
                self.borrador_apariencia = a;
                self.preparar();
                return Task::none();
            }
            Msj::EditarCancion(titulo) => return self.abrir_cancion(titulo.as_deref()),
            Msj::EscribirCancion(e) => {
                self.escribir_cancion(e);
                return Task::none();
            }
            Msj::GuardarCancion => match self.guardar_cancion() {
                Some(m) => Some(m),
                None => return Task::none(),
            },
            Msj::SoltarCancion => {
                self.soltar_cancion();
                self.estado.aviso = None;
                Some(Mensaje::EditarCancion(false))
            }
            Msj::BorrarCancion(false) => {
                self.borrar_cancion = true;
                return operation::focus(BUSCAR);
            }
            Msj::BorrarCancion(true) => {
                if !std::mem::take(&mut self.borrar_cancion) {
                    return Task::none();
                }
                self.estado.abierta().map(|c| Mensaje::BorrarCancion(c.titulo().to_owned()))
            }
            Msj::ImportarCanciones => {
                return Task::batch([operation::focus(BUSCAR), sistema::elegir_canciones()]);
            }
            Msj::CancionesTraidas(x) => {
                self.sumar_traidas(x);
                self.preparar();
                // Lo que se escribe va al buscador, salvo que haya algo abierto.
                let abierto = self.estado.editar_iglesia || self.estado.editar_cancion || self.guia.is_some();
                return if abierto { Task::none() } else { operation::focus(BUSCAR) };
            }
            Msj::ElegirFoto => return sistema::elegir_foto(),
            Msj::FotoElegida(None) => return Task::none(),
            Msj::FotoElegida(Some(Err(e))) => {
                self.estado.aviso = Some(tf("error.foto", &[&e]));
                return Task::none();
            }
            Msj::FotoElegida(Some(Ok(f))) => {
                self.elegir_fondo(Some(BorradorFondo::Foto(f)));
                return Task::none();
            }
            Msj::ElegirColor(c) => {
                self.elegir_fondo(Some(BorradorFondo::Color(c)));
                return Task::none();
            }
            Msj::EscribirColor(t) => {
                // Un color a medio escribir no cambia nada todavía. El corto
                // («#abc») se toma al guardar: podría faltarle la mitad.
                if let Some(c) = color::de_hex(&t).filter(|_| t.trim().trim_start_matches('#').len() == 6) {
                    self.elegir_fondo(Some(BorradorFondo::Color(c)));
                }
                self.borrador_color = t.chars().take(12).collect();
                return Task::none();
            }
            Msj::QuitarFondo => {
                self.elegir_fondo(None);
                return Task::none();
            }
            Msj::FotoLeida(f) => {
                match f {
                    Some(f) if self.estado.propio == Some(Propio::Foto(f.huella)) => {
                        // Ajustes se abrió antes de que se terminara de leer.
                        let abierto = self.estado.editar_iglesia || self.borrador_pendiente || self.guia.is_some();
                        if abierto && self.borrador_fondo.is_none() {
                            self.borrador_fondo = Some(BorradorFondo::Foto(f.clone()));
                        }
                        self.fotos.push(f);
                    }
                    // Mientras se leía, el operador eligió otro fondo.
                    _ if !matches!(self.estado.propio, Some(Propio::Foto(_))) || self.foto_guardada().is_some() => {}
                    // Alguien borró o cambió el archivo: se dice y se sigue.
                    _ => {
                        self.estado.actualizar(Mensaje::FondoPropio(None));
                        if let Some(p) = &mut self.preferencias {
                            p.propio = None;
                            if let Fondo::Propio(_) = p.fondo {
                                p.fondo = Fondo::Lamina;
                            }
                            // Si falla, sale el mismo aviso: elegir otro fondo.
                            let _ = sistema::guardar_preferencias(p);
                        }
                        self.estado.aviso = Some(t("aviso.foto_perdida").to_owned());
                    }
                }
                self.preparar();
                return Task::none();
            }
            Msj::Bajada(Err(e)) => {
                self.estado.aviso = Some(tf("error.actualizar", &[&e]));
                return Task::none();
            }
            Msj::Bajada(Ok(b)) => {
                self.bajada = Some(b);
                Some(Mensaje::NovedadBajada)
            }
            Msj::Exportar => return sistema::elegir_donde_exportar(),
            Msj::Exportado(Some(ruta)) => {
                self.estado.aviso =
                    Some(match sistema::exportar(&ruta, &self.estado, self.logo.as_ref(), self.foto_guardada()) {
                        Ok(()) => t("config.exportada").to_owned(),
                        Err(e) => tf("error.exportar", &[&e]),
                    });
                return Task::none();
            }
            // Importar cambia el fondo, la letra y el logo: con algo al aire
            // lo vería la iglesia.
            // Importar reemplaza lo de Ajustes: lo escrito sin guardar (con
            // el formulario abierto o cerrado con Esc) se perdería sin avisar.
            Msj::Importar | Msj::Importado(Some(_))
                if (self.estado.editar_iglesia || self.borrador_pendiente) && self.borrador_cambiado() =>
            {
                self.estado.aviso = Some(t("config.borrador").to_owned());
                return Task::none();
            }
            Msj::Importar | Msj::Importado(Some(_)) if self.estado.presentando() => {
                self.estado.aviso = Some(t("config.presentando").to_owned());
                return Task::none();
            }
            Msj::Importar => return sistema::elegir_que_importar(),
            Msj::Importado(Some(ruta)) => {
                // Lo de hoy, primero al disco: lo que el archivo cambie queda
                // en la copia.
                let de_hoy = match self.canciones_sin_leer() {
                    Ok(x) => self.guardar_canciones().map(|()| x).map_err(|e| tf("error.guardar", &[&e])),
                    Err(e) => Err(e),
                };
                let de_hoy = match de_hoy {
                    Ok(x) => x,
                    Err(e) => {
                        self.estado.aviso = Some(e);
                        return Task::none();
                    }
                };
                match sistema::importar(&ruta) {
                    Ok(sistema::Importado { paquete, logo, foto, reemplazadas }) => {
                        self.estado.aplicar(&paquete.preferencias);
                        // `importar` ya rechazó lo que no entra y guardó la
                        // portada revisada; acá se sabe si se acortó.
                        let revisada = paquete.iglesia.as_ref().and_then(|i| revisar_iglesia(i).ok());
                        let acortada = revisada.as_ref().is_some_and(|(_, a)| *a);
                        if let Some((i, _)) = revisada {
                            self.estado.iglesia = Some(i);
                        }
                        // Sin portada en el paquete, la guardada y su logo quedan como estaban.
                        if paquete.iglesia.is_some() {
                            self.logo = logo.and_then(Logo::leer);
                        }
                        self.fotos.extend(foto);
                        self.estado.actualizar(Mensaje::Canciones(paquete.canciones));
                        self.preparar();
                        self.abrir_formulario();
                        let clave = if acortada { "config.importada_acortada" } else { "config.importada" };
                        let mut aviso = t(clave).to_owned();
                        if let Some((n, copia)) = reemplazadas {
                            let r = tf("config.canciones_reemplazadas", &[&n, &copia.display()]);
                            aviso = format!("{aviso} {r}");
                        }
                        if let Some(x) = de_hoy {
                            aviso = format!("{aviso} {x}");
                        }
                        self.estado.aviso = Some(aviso);
                    }
                    Err(e) => self.estado.aviso = Some(tf("error.importar", &[&e])),
                }
                return Task::none();
            }
            Msj::Exportado(None) | Msj::Importado(None) => return Task::none(),
            // La esquina y las novedades se aplican solo si se guarda.
            // Sin nombre ni nada guardado no hay portada: se guarda lo demás.
            Msj::GuardarPortada
                if self.estado.iglesia.is_none()
                    && self.logo_borrador.is_none()
                    && format!("{}{}", self.borrador.nombre, self.borrador.ciudad).trim().is_empty() =>
            {
                match self.guardar_fondo() {
                    Ok(p) => {
                        self.guardar_resto(p);
                        Some(Mensaje::Cancelar)
                    }
                    Err(e) => {
                        self.estado.aviso = Some(tf("error.foto", &[&e]));
                        return Task::none();
                    }
                }
            }
            Msj::GuardarPortada => Some(Mensaje::GuardarIglesia(self.borrador.clone())),
            Msj::Soltado(id) => {
                return match self.campo_que_toca().filter(|_| !self.es_la_proyeccion(id)) {
                    Some(campo) => {
                        self.anotar_campo(iced::advanced::widget::operate(vista::SiNadie::new(campo)).discard())
                    }
                    None => Task::none(),
                };
            }
            Msj::EnCampo(campo) => {
                self.en_campo = Some(campo).filter(|c| self.formulario().is_some() && *c != Id::new(BUSCAR));
                return Task::none();
            }
            Msj::Cuadro | Msj::Nada => return Task::none(),
        };
        let Some(m) = mensaje else { return Task::none() };
        // Escribir, elegir o tocar otra cosa cierra los fondos: el próximo Enter
        // es para lo que sigue. Lo que llega solo no los cierra.
        if !m.llega_solo() {
            self.menu_fondo = None;
        }
        let lugar = |e: &Estado| {
            let abierta = e.abierta().map(|c| c.clave().to_owned());
            // Detrás de las canciones, el capítulo puede cambiar solo.
            (
                e.hoja(),
                abierta,
                e.capitulo.filter(|_| e.hoja() == versebeam_core::estado::Hoja::Biblia),
                vista::arriba_de_la_lista(e),
            )
        };
        let lista_antes = lugar(&self.estado);
        let editando = self.estado.editar_iglesia;
        let con_cancion = self.estado.editar_cancion;
        let guarda_cancion = matches!(m, Mensaje::GuardarCancion { .. });
        let borrada = if let Mensaje::BorrarCancion(x) = &m { Some(x.clone()) } else { None };
        let iglesia_antes = self.estado.iglesia.clone();
        let por_pantallas = matches!(m, Mensaje::Pantallas(_));
        // Esc cierra Ajustes sin guardar: lo escrito queda para la próxima vez.
        let por_esc = editando && matches!(m, Mensaje::Escape) && self.borrador_cambiado();
        let mut tareas = Vec::new();
        for efecto in self.estado.actualizar(m) {
            tareas.push(match efecto {
                Efecto::ElegirArchivo => sistema::elegir_biblia(),
                Efecto::ElegirSegunda => sistema::elegir_segunda(),
                Efecto::ExtenderPantallas => {
                    sistema::extender();
                    Task::none()
                }
                Efecto::Salir => iced::exit(),
                Efecto::BuscarNovedades => sistema::buscar_novedades(),
                Efecto::Actualizar(v) => {
                    self.estado.aviso = Some(tf("version.bajando", &[&v]));
                    sistema::bajar_version()
                }
                // Acá mismo, sin otro hilo: entre decidirlo y cerrar no puede
                // entrar un F5.
                // Reiniciar se llevaría una canción sin guardar.
                Efecto::Instalar if self.frenar_el_cierre(true) || self.guia.is_some() => Task::none(),
                Efecto::Instalar => {
                    if let Some(Err(e)) = self.bajada.as_ref().map(sistema::instalar) {
                        self.estado.aviso = Some(tf("error.actualizar", &[&e]));
                    }
                    Task::none()
                }
                Efecto::GuardarIglesia(i) => {
                    let guardar = |app: &mut Self| Ok::<_, String>((app.guardar_fondo()?, app.guardar_portada(&i)?));
                    match guardar(self) {
                        Ok((propio, logo)) => {
                            self.logo = logo;
                            self.guardar_resto(propio);
                        }
                        Err(e) => {
                            // No se guardó: lo de antes sigue siendo lo
                            // guardado, y el formulario sigue abierto con lo
                            // escrito y el aviso adentro.
                            if self.preferencias.is_some() {
                                sistema::quitar_otras_fotos(self.estado.propio);
                            }
                            self.estado.iglesia = iglesia_antes.clone();
                            self.estado.editar_iglesia = self.guia.is_none();
                            self.estado.aviso = Some(tf("error.portada", &[&e]));
                        }
                    }
                    Task::none()
                }
            });
        }
        if editando && !self.estado.editar_iglesia && por_pantallas {
            self.borrador_pendiente = true;
            self.estado.aviso = Some(t("aviso.formulario_cerrado").to_owned());
        } else if por_esc && !self.estado.editar_iglesia {
            self.borrador_pendiente = true;
            self.estado.aviso = Some(t("aviso.formulario_esc").to_owned());
        }
        if let Some(x) = borrada {
            self.canciones_a_medias.retain(|b| b.antes.as_deref() != Some(&x));
        }
        if con_cancion && !self.estado.editar_cancion {
            if guarda_cancion {
                self.soltar_cancion();
            } else if let Some(b) = self.canciones_a_medias.last().filter(|_| !soltada) {
                // Se cerró con Esc o porque las pantallas se duplicaron.
                if b.cambiado() {
                    let con = if b.antes.is_some() { "cancion.editar" } else { "canciones.nueva" };
                    self.estado.aviso = Some(tf("cancion.a_medias", &[&t(con)]));
                } else {
                    self.soltar_cancion();
                }
            }
        }
        self.listo = self.estado.vista_listo().map(Cuadro::Diapositiva);
        self.preparar();
        let lista = lugar(&self.estado);
        // Otra hoja u otro capítulo empieza desde arriba: el lugar de la anterior no es el suyo.
        let desde = lista.3.or((lista.0 != lista_antes.0 || lista.2 != lista_antes.2).then_some(1));
        if lista != lista_antes
            && let Some(desde) = desde
        {
            tareas.push(iced::advanced::widget::operate(vista::AlVersiculo::new(desde)).discard());
        }
        tareas.push(self.sincronizar());
        if self.estado.editar_iglesia {
            if !editando && !std::mem::take(&mut self.borrador_pendiente) {
                self.abrir_formulario();
            }
        } else if self.guia.is_none() && !self.estado.editar_cancion {
            tareas.push(operation::focus(BUSCAR));
        }
        Task::batch(tareas)
    }

    /// Guarda la portada y el logo elegido. Las capturas, las pruebas y los
    /// guiones (sin preferencias) no tocan la carpeta del usuario: solo
    /// revisan el logo.
    fn guardar_portada(&self, i: &Iglesia) -> Result<Option<Logo>, String> {
        if self.preferencias.is_none() {
            return match &self.logo_borrador {
                Some(r) => {
                    let datos = std::fs::read(r).map_err(|_| t("error.leer").to_owned())?;
                    Logo::de(&datos, r.clone()).map(Some).map_err(str::to_owned)
                }
                None => Ok(None),
            };
        }
        Ok(sistema::guardar_iglesia(i, self.logo_borrador.as_deref())?.and_then(Logo::leer))
    }

    /// El formulario arranca con lo guardado.
    /// Si en Ajustes hay algo escrito que no está guardado.
    fn borrador_cambiado(&self) -> bool {
        self.borrador != self.estado.iglesia.clone().unwrap_or_default()
            || self.logo_borrador != self.logo.as_ref().map(|l| l.ruta.clone())
            || self.borrador_esquina != self.estado.logo_en_esquina
            || self.borrador_novedades != self.estado.buscar_novedades
            || self.borrador_apariencia != self.estado.apariencia
            || self.borrador_fondo.as_ref().map(BorradorFondo::propio) != self.estado.propio
            // Uno corto («#abc») se toma recién al guardar.
            || !self.borrador_color.trim().is_empty()
                && color::de_hex(&self.borrador_color).map(Propio::Color) != self.estado.propio
    }

    /// Hay algo escrito en Ajustes o en la guía que se perdería al cerrar.
    pub(crate) fn ajustes_sin_guardar(&self) -> bool {
        (self.estado.editar_iglesia || self.guia.is_some() || self.borrador_pendiente) && self.borrador_cambiado()
    }

    /// Abre Ajustes con lo que quedó escrito, si no se está viendo ya. En medio
    /// de `atender`, lo escrito sigue pendiente: el final no lo tiene que pisar.
    pub(crate) fn mostrar_ajustes(&mut self, atendiendo: bool) {
        if !self.estado.editar_iglesia && self.guia.is_none() {
            self.borrador_pendiente = atendiendo;
            self.estado.actualizar(Mensaje::EditarIglesia);
        }
    }

    /// La lista del culto no se pudo escribir en el disco.
    pub(crate) fn lista_sin_guardar(&mut self) -> bool {
        let sin_leer = self.lista_guardada.is_none() && !self.estado.lista.is_empty();
        self.preferencias.is_some() && (sin_leer || self.guardar_lista().is_err())
    }

    /// Algo cierra Ajustes o la guía sin que el operador lo pida: lo escrito
    /// sigue ahí la próxima vez.
    pub(crate) fn guardar_lo_de_ajustes(&mut self) {
        if (self.estado.editar_iglesia || self.guia.is_some()) && self.borrador_cambiado() {
            self.borrador_pendiente = true;
        }
    }

    pub fn abrir_formulario(&mut self) {
        self.borrador = self.estado.iglesia.clone().unwrap_or_default();
        self.logo_borrador = self.logo.as_ref().map(|l| l.ruta.clone());
        self.borrador_esquina = self.estado.logo_en_esquina;
        self.borrador_novedades = self.estado.buscar_novedades;
        self.borrador_apariencia = self.estado.apariencia;
        self.logo_previo = self.logo.clone();
        self.borrador_color.clear();
        self.borrador_fondo = match self.estado.propio {
            Some(Propio::Color(c)) => Some(BorradorFondo::Color(c)),
            Some(Propio::Foto(_)) => self.foto_guardada().cloned().map(BorradorFondo::Foto),
            None => None,
        };
        self.preparar();
    }

    /// La foto del fondo propio, si es una foto y ya se leyó.
    fn foto_guardada(&self) -> Option<&Foto> {
        self.fotos.iter().find(|f| self.estado.propio == Some(Propio::Foto(f.huella)))
    }

    /// Lo que se eligió, todavía sin guardar. En la guía ya se ve.
    fn elegir_fondo(&mut self, f: Option<BorradorFondo>) {
        self.borrador_color.clear();
        self.estado.aviso = None;
        if let Some(g) = &mut self.guia {
            g.fondo = f.as_ref().map_or(Fondo::Lamina, |f| Fondo::Propio(f.propio()));
        }
        self.borrador_fondo = f;
        self.preparar();
    }

    /// Guarda la foto elegida (si es nueva) y dice qué fondo propio queda.
    fn guardar_fondo(&mut self) -> Result<Option<Propio>, String> {
        // En la guía, el fondo se guarda recién en su paso.
        if self.guia.as_ref().is_some_and(|g| g.paso == Paso::Iglesia) {
            return Ok(self.estado.propio);
        }
        if !self.borrador_color.trim().is_empty() {
            let c = color::de_hex(&self.borrador_color).ok_or(t("error.color"))?;
            // Lo que ya se avisó («el nombre se acortó») sigue a la vista.
            let aviso = self.estado.aviso.take();
            self.elegir_fondo(Some(BorradorFondo::Color(c)));
            self.estado.aviso = aviso;
        }
        match &self.borrador_fondo {
            Some(BorradorFondo::Foto(f)) if self.fotos.iter().any(|x| x.huella == f.huella) => {}
            Some(BorradorFondo::Foto(f)) => {
                if self.preferencias.is_some() {
                    sistema::guardar_foto(f)?;
                }
                self.fotos.push(f.clone());
            }
            // Todavía se está leyendo la guardada: nadie la quitó.
            None if matches!(self.estado.propio, Some(Propio::Foto(_))) && self.foto_guardada().is_none() => {
                return Ok(self.estado.propio);
            }
            _ => {}
        }
        Ok(self.borrador_fondo.as_ref().map(BorradorFondo::propio))
    }

    /// Lo de Ajustes que no es la portada, cuando todo lo demás se guardó.
    fn guardar_resto(&mut self, propio: Option<Propio>) {
        self.estado.logo_en_esquina = self.borrador_esquina;
        self.estado.buscar_novedades = self.borrador_novedades;
        self.estado.apariencia = self.borrador_apariencia;
        let nuevo = propio.is_some() && propio != self.estado.propio && self.estado.presentando();
        self.estado.actualizar(Mensaje::FondoPropio(propio));
        if nuevo {
            self.estado.aviso = Some(t("aviso.fondo_con_ctrl_t").to_owned());
        }
        self.guardado = true;
        // Si no queda en el disco, «Listo» sería mentira.
        self.aviso_guardar = false;
    }

    /// Abre la guía. Presentando no se puede: taparía el panel.
    pub fn abrir_guia(&mut self) {
        if self.estado.presentando() {
            self.estado.aviso = Some(t("aviso.guia_presentando").to_owned());
            return;
        }
        self.estado.editar_iglesia = false;
        self.estado.aviso = None;
        self.guia = Some(Guia::new(self.estado.biblia.clone(), self.estado.fondo));
        self.abrir_formulario();
    }

    fn tecla_en_la_guia(&mut self, m: Mensaje) -> Task<Msj> {
        let Some(g) = &self.guia else { return Task::none() };
        match (g.paso, m) {
            (Paso::Practica, Mensaje::Enter) if g.practica.termino() && g.practica.estado.consulta.is_empty() => {
                self.tocar_guia(Toque::Siguiente)
            }
            (Paso::Practica, m) => self.tocar_guia(Toque::Practica(m)),
            (_, Mensaje::Enter) => self.tocar_guia(Toque::Siguiente),
            _ => Task::none(),
        }
    }

    fn tocar_guia(&mut self, t: Toque) -> Task<Msj> {
        if let Toque::Abrir = t {
            // La guía muestra lo guardado: lo escrito en Ajustes se perdería.
            if (self.estado.editar_iglesia || self.borrador_pendiente) && self.borrador_cambiado() {
                self.estado.aviso = Some(t_("aviso.guia_borrador"));
                return Task::none();
            }
            self.abrir_guia();
            return operation::focus(NOMBRE);
        }
        let Some(g) = &mut self.guia else { return Task::none() };
        match t {
            Toque::Abrir => {}
            Toque::Practica(m) => g.practica.actualizar(m),
            Toque::Fondo(f) => {
                g.fondo = f;
                self.borrador_color.clear();
                self.estado.aviso = None;
            }
            Toque::Atras => {
                if let Some(p) = g.paso.anterior() {
                    g.paso = p;
                    self.estado.aviso = None;
                }
            }
            Toque::Saltar => return self.cerrar_guia(),
            Toque::Siguiente => {
                // Cada paso guarda lo suyo antes de pasar: si no se puede, se
                // queda y dice por qué.
                let paso = g.paso;
                if matches!(paso, Paso::Iglesia | Paso::Fondo) {
                    self.guardado = false;
                    let _ = self.atender(Msj::GuardarPortada);
                    if !self.guardado {
                        return Task::none();
                    }
                    self.estado.aviso = None;
                    // Lo guardado puede no ser igual a lo escrito (un espacio de
                    // más, la copia del logo): ya no falta guardar nada.
                    self.borrador = self.estado.iglesia.clone().unwrap_or_default();
                    self.logo_borrador = self.logo.as_ref().map(|l| l.ruta.clone());
                    if let Some(g) = self.guia.as_ref().filter(|_| paso == Paso::Fondo) {
                        self.estado.actualizar(Mensaje::ElegirFondo(g.fondo));
                    }
                }
                let Some(p) = paso.siguiente() else { return self.cerrar_guia() };
                let biblia = self.estado.biblia.clone();
                if let Some(g) = &mut self.guia {
                    g.paso = p;
                    if p == Paso::Practica {
                        g.practicar(biblia);
                        g.practica.actualizar(Mensaje::Tic(self.inicio.elapsed().as_millis() as u64));
                    }
                }
            }
        }
        self.preparar();
        match self.guia.as_ref().map(|g| g.paso) {
            Some(Paso::Iglesia) => operation::focus(NOMBRE),
            Some(Paso::Practica) => operation::focus(PRACTICA),
            _ => Task::none(),
        }
    }

    fn cerrar_guia(&mut self) -> Task<Msj> {
        self.guia = None;
        self.estado.aviso = None;
        if self.preferencias.is_some() {
            crate::guia::cerrar(&self.estado);
        }
        self.listo = self.estado.vista_listo().map(Cuadro::Diapositiva);
        self.preparar();
        operation::focus(BUSCAR)
    }

    /// Qué hace cada tecla. Las letras van al buscador; acá solo las que mandan.
    pub fn tecla(&self, k: &Key, mods: Modifiers, ventana: window::Id) -> Option<Mensaje> {
        match k.as_ref() {
            Key::Named(Named::F5) => Some(Mensaje::Presentar),
            Key::Named(Named::F6) => Some(Mensaje::Portada),
            Key::Named(Named::F7) => Some(Mensaje::VerCanciones),
            Key::Named(Named::F8) => Some(Mensaje::Negro),
            Key::Named(Named::Enter) => Some(Mensaje::Enter),
            Key::Named(Named::ArrowDown) if mods.command() => Some(Mensaje::DeLaLista(1)),
            Key::Named(Named::ArrowUp) if mods.command() => Some(Mensaje::DeLaLista(-1)),
            Key::Named(Named::Tab) => Some(Mensaje::Marcar(if mods.shift() { -1 } else { 1 })),
            Key::Named(Named::ArrowDown | Named::PageDown) => Some(Mensaje::Siguiente),
            Key::Named(Named::ArrowUp | Named::PageUp) => Some(Mensaje::Anterior),
            Key::Named(Named::Escape) => Some(Mensaje::Escape),
            Key::Character(c) if mods.command() => match c {
                "+" | "=" => Some(Mensaje::Letra(1)),
                "-" => Some(Mensaje::Letra(-1)),
                "t" | "T" => Some(Mensaje::Fondo),
                "l" | "L" => Some(Mensaje::Anotar),
                "z" | "Z" => Some(Mensaje::Volver),
                "m" | "M" => Some(Mensaje::MarcarFrase),
                "d" | "D" => Some(Mensaje::Doble),
                "b" | "B" => Some(Mensaje::Intercambiar),
                _ => None,
            },
            // Con la proyección al frente, el buscador no recibe teclas: «b» y «.»
            // son el botón de negro del control remoto. En el panel, se escriben.
            Key::Character("." | "b" | "B") if Some(ventana) != self.panel => Some(Mensaje::Negro),
            _ => None,
        }
    }

    /// Abre, mueve o cierra la ventana de proyección según dónde tiene que estar.
    fn sincronizar(&mut self) -> Task<Msj> {
        let destino = self.estado.destino().cloned();
        match (&mut self.proyeccion, destino) {
            (None, None) => Task::none(),
            (Some((id, _)), None) => {
                let id = *id;
                self.proyeccion = None;
                window::close(id)
            }
            (Some((id, actual)), Some(d)) => {
                if *actual == d {
                    return Task::none();
                }
                *actual = d.clone();
                sistema::colocar(*id, &d)
            }
            (None, Some(d)) => {
                let (id, abrir) = window::open(window::Settings {
                    size: Size::new(640.0, 360.0),
                    decorations: false,
                    resizable: false,
                    visible: false,
                    level: window::Level::AlwaysOnTop,
                    exit_on_close_request: false,
                    icon: icono_ventana(),
                    #[cfg(windows)]
                    platform_specific: window::settings::PlatformSpecific { skip_taskbar: true, ..Default::default() },
                    ..Default::default()
                });
                self.proyeccion = Some((id, d.clone()));
                let volver = self.panel.map_or_else(Task::none, window::gain_focus);
                abrir.then(move |id| sistema::colocar(id, &d)).chain(volver)
            }
        }
    }

    pub fn view(&self, id: window::Id) -> Element<'_, Msj> {
        match &self.proyeccion {
            Some((p, _)) if *p == id => vista::proyeccion(self),
            _ => vista::panel(self),
        }
    }

    fn subscription(&self) -> Subscription<Msj> {
        let mut s = vec![
            event::listen_with(evento),
            Subscription::run(sistema::vigilar_pantallas),
            Subscription::run(sistema::esperar_otra_copia),
        ];
        let practica = self.guia.as_ref().is_some_and(|g| g.practica.estado.proyeccion().1.is_some());
        if practica || self.estado.proyeccion().1.is_some() {
            s.push(window::frames().map(|_| Msj::Cuadro));
        }
        if matches!(self.voz, Voz::Escuchando(_)) {
            s.push(Subscription::run(oido::escuchar));
        }
        Subscription::batch(s)
    }
}

pub fn evento(e: Event, estado: event::Status, id: window::Id) -> Option<Msj> {
    match e {
        // Un campo de Ajustes ya usó el Enter para guardar: no es para el buscador.
        Event::Keyboard(keyboard::Event::KeyPressed { key: Key::Named(Named::Enter), .. })
            if estado == event::Status::Captured =>
        {
            None
        }
        // Una tecla apretada vale una vez: repetida, Enter elegía y mandaba, y
        // Esc prendía y apagaba el negro. Tab solo recorre lo encontrado.
        Event::Keyboard(keyboard::Event::KeyPressed { key, repeat: true, .. }) if key != Key::Named(Named::Tab) => None,
        Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => Some(Msj::Tecla(key, modifiers, id)),
        Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left))
        | Event::Touch(iced::touch::Event::FingerLifted { .. }) => Some(Msj::Soltado(id)),
        Event::Keyboard(keyboard::Event::ModifiersChanged(m)) => Some(Msj::Modificadores(m)),
        Event::Window(window::Event::CloseRequested) => Some(Msj::CerrarVentana(id)),
        Event::Window(window::Event::Resized(t) | window::Event::Opened { size: t, .. }) => Some(Msj::Tamano(id, t)),
        _ => None,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn enter() -> Event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::Enter),
            modified_key: Key::Named(Named::Enter),
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Enter),
            location: keyboard::Location::Standard,
            modifiers: Modifiers::empty(),
            text: None,
            repeat: false,
        })
    }

    /// Ronda 19: el Enter de un campo de Ajustes ya guardó (`on_submit`); si
    /// además llegara como tecla, mandaría lo que quedó en el buscador.
    #[test]
    fn el_enter_que_tomo_un_campo_no_llega_como_tecla() {
        let id = window::Id::unique();
        assert!(evento(enter(), event::Status::Captured, id).is_none());
        assert!(matches!(evento(enter(), event::Status::Ignored, id), Some(Msj::Tecla(..))));
    }

    /// Dejar apretada una tecla elegía y mandaba, o prendía y apagaba el negro.
    #[test]
    fn una_tecla_apretada_vale_una_vez() {
        let id = window::Id::unique();
        let apretada = |k: Named| {
            let Event::Keyboard(keyboard::Event::KeyPressed { physical_key, location, modifiers, .. }) = enter() else {
                unreachable!()
            };
            let (key, modified_key) = (Key::Named(k), Key::Named(k));
            Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                modified_key,
                physical_key,
                location,
                modifiers,
                text: None,
                repeat: true,
            })
        };
        for k in [Named::Enter, Named::Escape, Named::F5, Named::F6, Named::F8, Named::ArrowDown, Named::PageUp] {
            assert!(evento(apretada(k), event::Status::Ignored, id).is_none(), "{k:?}");
        }
        // Tab solo recorre lo encontrado: apretado, sigue de largo.
        assert!(evento(apretada(Named::Tab), event::Status::Ignored, id).is_some());
    }
}
