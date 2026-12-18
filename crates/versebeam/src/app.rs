//! La app: un solo estado, la ventana del panel y la de proyección.

use crate::{laminas::Laminas, sistema, vista};
use iced::keyboard::{self, Key, Modifiers, key::Named};
use iced::widget::image;
use iced::widget::operation;
use iced::{Element, Event, Size, Subscription, Task, event, window};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use versebeam_core::estado::revisar_iglesia;
use versebeam_core::textos::{t, tf};
use versebeam_core::{
    Biblia,
    estado::{Cuadro, Efecto, Estado, Iglesia, Mensaje, Pantalla},
    icono,
    maqueta::fuentes,
    preferencias::Preferencias,
};

pub const BUSCAR: &str = "buscar";
pub const LISTA: &str = "lista";
pub const NOMBRE: &str = "nombre";
/// La parte de Ajustes que se desplaza.
pub const AJUSTES: &str = "ajustes";
pub const CIUDAD: &str = "ciudad";

/// El logo de la iglesia (opcional), ya leído.
#[derive(Debug, Clone)]
pub struct Logo {
    pub imagen: image::Handle,
    pub ancho: u32,
    pub alto: u32,
    pub ruta: PathBuf,
    /// Luminancia media de lo que se ve del logo (para decidir la placa).
    pub luminancia: f32,
    /// La placa blanca y la oscura, ya con la forma del logo más su margen.
    /// Son imágenes y no trazos: así quedan encima de la lámina.
    pub placas: [image::Handle; 2],
}

/// Margen de la placa alrededor del logo, en fracción del alto del logo.
pub const MARGEN_PLACA: f32 = 0.14;

impl Logo {
    pub fn leer(ruta: PathBuf) -> Option<Self> {
        let (rgba, ancho, alto) = crate::captura::leer_logo(&ruta)?;
        let luminancia = versebeam_core::iglesia::luminancia_media(&rgba).unwrap_or(1.0);
        let placas = [[255, 255, 255], [0x05, 0x09, 0x0d]].map(|c| placa(ancho as f32 / alto.max(1) as f32, c));
        Some(Self { imagen: image::Handle::from_rgba(ancho, alto, rgba), ancho, alto, ruta, luminancia, placas })
    }
}

/// Un rectángulo redondeado del color dado, con bordes suaves.
fn placa(aspecto: f32, color: [u8; 3]) -> image::Handle {
    let alto_logo = 200.0;
    let m = alto_logo * MARGEN_PLACA;
    let (w, h) = ((alto_logo * aspecto + 2.0 * m).round().max(1.0) as u32, (alto_logo + 2.0 * m).round() as u32);
    let radio = m * 0.6;
    let mut px = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            // Distancia al rectángulo interior: fuera de las esquinas es 0.
            let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
            let dx = (radio - cx).max(cx - (w as f32 - radio)).max(0.0);
            let dy = (radio - cy).max(cy - (h as f32 - radio)).max(0.0);
            let d = (dx * dx + dy * dy).sqrt();
            let a = (radio - d + 0.5).clamp(0.0, 1.0);
            px.extend_from_slice(&[color[0], color[1], color[2], (a * 255.0).round() as u8]);
        }
    }
    image::Handle::from_rgba(w, h, px)
}

pub fn icono_ventana() -> Option<window::Icon> {
    window::icon::from_rgba(icono::pixeles(64), 64, 64).ok()
}

#[derive(Debug, Clone)]
pub enum Msj {
    Estado(Mensaje),
    /// Clic en un versículo de la lista (Shift se mira aparte).
    Clic(u16),
    Tecla(Key, Modifiers, window::Id),
    Modificadores(Modifiers),
    CerrarVentana(window::Id),
    PanelAbierto(u64),
    /// Un cuadro más de la transición.
    Cuadro,
    /// Paso de la demostración (`VERSEBEAM_DEMO=carpeta`).
    Demo(usize),
    Foto(String, window::Screenshot),
    /// La Biblia terminó de cargarse (en paralelo con el panel).
    BibliaLista(Arc<Biblia>),
    /// `VERSEBEAM_ARRANQUE`: el panel ya se dibujó; se anota el tiempo y se sale.
    ArranqueMedido,
    /// Demostración: la proyección ya dibujó el cuadro que pidió el Enter.
    EnterMedido(Instant),
    Tamano(window::Id, Size),
    BorradorNombre(String),
    BorradorCiudad(String),
    ElegirLogo,
    LogoElegido(Option<PathBuf>),
    QuitarLogo,
    BorradorEsquina(bool),
    BorradorNovedades(bool),
    /// Terminó (mal) la actualización: si sale bien, la app ya se reinició.
    Actualizado(Result<(), String>),
    Exportar,
    Exportado(Option<PathBuf>),
    Importar,
    Importado(Option<PathBuf>),
    GuardarPortada,
    Nada,
}

/// Nombre, ancho, alto, con lámina y con logo.
pub type ClavePortada = (String, u32, u32, bool, bool);

/// Lo más chico que puede ser la ventana del panel. En una pantalla más
/// chica la ventana no se achica más (y las capturas la dibujan así).
pub const MINIMO_PANEL: (u32, u32) = (960, 600);

pub struct App {
    pub estado: Estado,
    /// El formulario se abrió solo, la primera vez que se usa la app.
    pub bienvenida: bool,
    pub borrador_esquina: bool,
    pub borrador_novedades: bool,
    /// Lo último que se guardó de las preferencias; `None` si esta instancia no
    /// guarda nada (capturas, pruebas, demostración).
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
    panel: Option<window::Id>,
    proyeccion: Option<(window::Id, Pantalla)>,
    inicio: Instant,
    shift: bool,
    demo: Option<PathBuf>,
    /// El ícono, para la barra de búsqueda.
    pub icono: image::Handle,
    /// El logo guardado de la iglesia.
    pub logo: Option<Logo>,
    /// Lo que se está escribiendo en el formulario de la portada.
    pub borrador: Iglesia,
    pub logo_borrador: Option<PathBuf>,
    /// `VERSEBEAM_ARRANQUE=archivo`: anota cuánto tardó en verse el panel y sale.
    medir_arranque: Option<PathBuf>,
    /// Tamaño lógico de la ventana del panel.
    pub tam_panel: Size,
    /// Las láminas ya decodificadas.
    pub laminas: Laminas,
    /// Los nombres de iglesia medidos para la portada del proyector, con lo
    /// que se usó para medirlos (nombre, pantalla, lámina y logo): el de la
    /// portada al aire, el de la que se desvanece, el de la vista previa y el
    /// guardado. Cada portada se dibuja con el suyo.
    pub portadas: Vec<(ClavePortada, versebeam_core::maqueta::Portada)>,
    /// Demostración: milisegundos de cada Enter hasta el cuadro en la ventana.
    enter_ms: Vec<[f64; 3]>,
    /// La medición en curso: cuándo fue el Enter y cuánto tardó la foto.
    medicion: Option<Instant>,
    foto_ms: Option<f64>,
}

/// La demostración: corre la app de verdad y saca fotos de sus propias ventanas.
/// No toca el teclado del sistema ni fotografía el escritorio.
const DEMO: &[(&str, u64)] = &[
    ("", 1500),
    ("foto 1-panel", 100),
    ("f5", 900),
    ("foto 2-f5", 100),
    ("escribir jn316", 300),
    ("enter", 150),
    ("foto 3-transicion", 900),
    ("foto 4-jn316", 100),
    ("esc", 700),
    ("foto 5-esc", 100),
    ("siguiente", 700),
    ("foto 6-siguiente", 300),
    ("f6", 700),
    ("foto 7-portada", 300),
    // Veinte veces: Enter y esperar a que la ventana de proyección muestre el cuadro.
    ("escribir jn 3 1", 120),
    ("medir", 400),
    ("escribir jn 3 2", 120),
    ("medir", 400),
    ("escribir jn 3 3", 120),
    ("medir", 400),
    ("escribir jn 3 4", 120),
    ("medir", 400),
    ("escribir jn 3 5", 120),
    ("medir", 400),
    ("escribir jn 3 6", 120),
    ("medir", 400),
    ("escribir jn 3 7", 120),
    ("medir", 400),
    ("escribir jn 3 8", 120),
    ("medir", 400),
    ("escribir jn 3 9", 120),
    ("medir", 400),
    ("escribir jn 3 10", 120),
    ("medir", 400),
    ("escribir jn 3 11", 120),
    ("medir", 400),
    ("escribir jn 3 12", 120),
    ("medir", 400),
    ("escribir jn 3 13", 120),
    ("medir", 400),
    ("escribir jn 3 14", 120),
    ("medir", 400),
    ("escribir jn 3 15", 120),
    ("medir", 400),
    ("escribir jn 3 16", 120),
    ("medir", 400),
    ("escribir jn 3 17", 120),
    ("medir", 400),
    ("escribir jn 3 18", 120),
    ("medir", 400),
    ("escribir jn 3 19", 120),
    ("medir", 400),
    ("escribir jn 3 20", 120),
    ("medir", 400),
    ("salir", 0),
];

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
        let demo = std::env::var_os("VERSEBEAM_DEMO").map(Into::into);
        let icono = image::Handle::from_rgba(68, 68, icono::pixeles(68));
        let mut app = Self {
            estado,
            bienvenida: false,
            borrador_esquina: false,
            borrador_novedades: true,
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
            panel: None,
            proyeccion: None,
            inicio: Instant::now(),
            shift: false,
            demo,
            icono,
            logo: None,
            borrador: Iglesia::default(),
            logo_borrador: None,
            medir_arranque: std::env::var_os("VERSEBEAM_ARRANQUE").map(Into::into),
            tam_panel: Size::new(1366.0, 768.0),
            laminas: Laminas::default(),
            portadas: Vec::new(),
            enter_ms: Vec::new(),
            medicion: None,
            foto_ms: None,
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
                let _ = tx.send(Arc::new(Biblia::rv1909()));
            });
            rx.await.map_or(Msj::Nada, Msj::BibliaLista)
        });
        let mut app = Self::new(Estado::new(Arc::new(Biblia::vacia("Reina-Valera 1909"))));
        let mut novedades = Task::none();
        if let Some((iglesia, logo)) = sistema::leer_iglesia() {
            app.estado.iglesia = Some(iglesia);
            app.logo = logo.and_then(Logo::leer);
        }
        if app.demo.is_none() && app.medir_arranque.is_none() {
            let primera_vez = sistema::primera_vez();
            let p = sistema::leer_preferencias();
            app.estado.aplicar(&p);
            app.preferencias = Some(p);
            if primera_vez {
                // Un paso corto que se puede saltar: nombre, ciudad y logo.
                app.bienvenida = true;
                app.estado.actualizar(Mensaje::EditarIglesia);
                app.abrir_formulario();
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
        (app, Task::batch([leer, novedades, tarea.chain(operation::focus(BUSCAR))]))
    }

    /// Milisegundos desde que arrancó la app (el reloj del estado).
    pub fn ms(&self) -> u64 {
        self.inicio.elapsed().as_millis() as u64
    }

    /// Deja listo lo que la vista va a dibujar: las láminas decodificadas y
    /// el nombre de la iglesia medido para la portada.
    pub fn preparar(&mut self) {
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

    pub fn update(&mut self, m: Msj) -> Task<Msj> {
        let tarea = self.atender(m);
        self.guardar_preferencias();
        tarea
    }

    /// Guarda las preferencias cuando cambian (y la Biblia ya está leída, para
    /// no pisar el capítulo recordado con el de arranque).
    fn guardar_preferencias(&mut self) {
        let Some(antes) = &self.preferencias else { return };
        if self.estado.biblia.libros.is_empty() {
            return;
        }
        let ahora = self.estado.preferencias();
        if *antes != ahora {
            sistema::guardar_preferencias(&ahora);
            self.preferencias = Some(ahora);
        }
    }

    fn atender(&mut self, m: Msj) -> Task<Msj> {
        self.estado.actualizar(Mensaje::Tic(self.ms()));
        let mensaje = match m {
            Msj::Estado(m) => Some(m),
            Msj::Clic(n) => Some(Mensaje::Clic { versiculo: n, extender: self.shift }),
            Msj::Tecla(k, mods, id) => self.tecla(&k, mods, id),
            Msj::Modificadores(mods) => {
                self.shift = mods.shift();
                None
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
                if let Some(dir) = &self.demo {
                    if self.estado.iglesia.is_none() {
                        // Solo para la demostración: no se guarda.
                        self.estado.iglesia =
                            Some(Iglesia { nombre: "Iglesia de la Esperanza".into(), ciudad: "San Pedro Sula".into() });
                    }
                    let _ = std::fs::create_dir_all(dir);
                    let _ = std::fs::write(dir.join("arranque.txt"), format!("{}\n", sistema::desde_el_inicio()));
                    return self.demo(0);
                }
                None
            }
            Msj::Demo(paso) => return self.demo(paso),
            Msj::Foto(nombre, f) => {
                if let Some(dir) = &self.demo {
                    let ruta = dir.join(format!("{nombre}.png"));
                    let _ = crate::captura::guardar_png(&ruta, &f.rgba, f.size.width, f.size.height);
                }
                return Task::none();
            }
            Msj::Tamano(id, t) => {
                if Some(id) == self.panel {
                    self.tam_panel = t;
                }
                return Task::none();
            }
            Msj::EnterMedido(t0) => {
                self.foto_ms = Some(t0.elapsed().as_secs_f64() * 1000.0);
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
                self.estado.biblia = b;
                if let Some(p) = &self.preferencias {
                    let p = p.clone();
                    self.estado.aplicar(&p);
                }
                let consulta = self.estado.consulta.clone();
                Some(Mensaje::Escribir(consulta))
            }
            Msj::BorradorNombre(t) => {
                // Sin cortar: al guardar se acorta entre palabras, con aviso.
                // El tope solo evita pegar un libro entero.
                self.borrador.nombre = t.chars().take(1000).collect();
                return Task::none();
            }
            Msj::BorradorCiudad(t) => {
                self.borrador.ciudad = t.chars().take(1000).collect();
                return Task::none();
            }
            Msj::ElegirLogo => return sistema::elegir_logo(),
            Msj::LogoElegido(r) => {
                if r.is_some() {
                    self.logo_borrador = r;
                }
                return Task::none();
            }
            Msj::QuitarLogo => {
                self.logo_borrador = None;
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
            Msj::Actualizado(r) => {
                if let Err(e) = r {
                    self.estado.aviso = Some(tf("error.actualizar", &[&e]));
                }
                return Task::none();
            }
            Msj::Exportar => return sistema::elegir_donde_exportar(),
            Msj::Exportado(Some(ruta)) => {
                self.estado.aviso = Some(match sistema::exportar(&ruta, &self.estado, self.logo.as_ref()) {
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
                match sistema::importar(&ruta) {
                    Ok((paquete, logo)) => {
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
                        self.abrir_formulario();
                        let clave = if acortada { "config.importada_acortada" } else { "config.importada" };
                        self.estado.aviso = Some(t(clave).to_owned());
                    }
                    Err(e) => self.estado.aviso = Some(tf("error.importar", &[&e])),
                }
                return Task::none();
            }
            Msj::Exportado(None) | Msj::Importado(None) => return Task::none(),
            // La esquina y las novedades se aplican solo si se guarda.
            Msj::GuardarPortada => Some(Mensaje::GuardarIglesia(self.borrador.clone())),
            Msj::Cuadro | Msj::Nada => return Task::none(),
        };
        let Some(m) = mensaje else { return Task::none() };
        let lista_antes = (self.estado.capitulo, vista::arriba_de_la_lista(&self.estado));
        let editando = self.estado.editar_iglesia;
        let iglesia_antes = self.estado.iglesia.clone();
        let por_pantallas = matches!(m, Mensaje::Pantallas(_));
        // Esc cierra Ajustes sin guardar: lo escrito queda para la próxima vez.
        let por_esc = editando && matches!(m, Mensaje::Escape) && self.borrador_cambiado();
        let mut tareas = Vec::new();
        for efecto in self.estado.actualizar(m) {
            tareas.push(match efecto {
                Efecto::ElegirArchivo => sistema::elegir_biblia(),
                Efecto::ExtenderPantallas => {
                    sistema::extender();
                    Task::none()
                }
                Efecto::Salir => iced::exit(),
                Efecto::BuscarNovedades => sistema::buscar_novedades(),
                Efecto::Actualizar(v) => {
                    self.estado.aviso = Some(tf("version.bajando", &[&v]));
                    sistema::actualizar()
                }
                Efecto::GuardarIglesia(i) => {
                    match self.guardar_portada(&i) {
                        Ok(logo) => {
                            self.logo = logo;
                            self.estado.logo_en_esquina = self.borrador_esquina;
                            self.estado.buscar_novedades = self.borrador_novedades;
                        }
                        Err(e) => {
                            // No se guardó: lo de antes sigue siendo lo
                            // guardado, y el formulario sigue abierto con lo
                            // escrito y el aviso adentro.
                            self.estado.iglesia = iglesia_antes.clone();
                            self.estado.editar_iglesia = true;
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
        self.listo = self.estado.vista_listo().map(Cuadro::Diapositiva);
        self.preparar();
        let lista = (self.estado.capitulo, vista::arriba_de_la_lista(&self.estado));
        if lista != lista_antes
            && let Some(desde) = lista.1
        {
            tareas.push(iced::advanced::widget::operate(vista::AlVersiculo::new(desde)).discard());
        }
        tareas.push(self.sincronizar());
        if self.estado.editar_iglesia {
            if !editando && !std::mem::take(&mut self.borrador_pendiente) {
                self.abrir_formulario();
                tareas.push(operation::focus(NOMBRE));
            }
        } else {
            if self.bienvenida {
                // Guardado o saltado, la bienvenida no vuelve.
                self.bienvenida = false;
                sistema::guardar_preferencias(&self.estado.preferencias());
            }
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
                Some(r) => Logo::leer(r.clone()).map(Some).ok_or_else(|| t("error.logo").to_owned()),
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
    }

    pub fn abrir_formulario(&mut self) {
        self.borrador = self.estado.iglesia.clone().unwrap_or_default();
        self.logo_borrador = self.logo.as_ref().map(|l| l.ruta.clone());
        self.borrador_esquina = self.estado.logo_en_esquina;
        self.borrador_novedades = self.estado.buscar_novedades;
    }

    /// Cierra la medición anterior con lo que dibujó la ventana desde el Enter.
    fn cerrar_medicion(&mut self) {
        let Some(t0) = self.medicion.take() else { return };
        let dibujos = vista::DIBUJOS.lock().map(|d| d.clone()).unwrap_or_default();
        let ms = |t: Instant| t.duration_since(t0).as_secs_f64() * 1000.0;
        let despues: Vec<_> = dibujos.iter().filter(|(t, _, _)| *t > t0).collect();
        if let Some(dir) = &self.demo {
            let ult: Vec<String> = despues.iter().map(|(t, e, a)| format!("{:.0}:{e}:{a:.3}", ms(*t))).collect();
            let _ = std::fs::write(dir.join("dibujos.txt"), ult.join(" "));
        }
        let primero = despues.first().map_or(f64::NAN, |(t, _, _)| ms(*t));
        let entero = despues.iter().find(|(_, e, _)| *e).map_or(f64::NAN, |(t, _, _)| ms(*t));
        self.enter_ms.push([primero, entero, self.foto_ms.take().unwrap_or(f64::NAN)]);
    }

    fn demo(&mut self, paso: usize) -> Task<Msj> {
        if !DEMO.get(paso).is_some_and(|(a, _)| a.starts_with("escribir") || *a == "medir") {
            self.cerrar_medicion();
        }
        let Some(&(accion, espera)) = DEMO.get(paso) else { return Task::none() };
        let (orden, resto) = accion.split_once(' ').unwrap_or((accion, ""));
        let mensaje = match orden {
            "f5" => Some(Mensaje::Presentar),
            "enter" => Some(Mensaje::Enter),
            "esc" => Some(Mensaje::Escape),
            "siguiente" => Some(Mensaje::Siguiente),
            "f6" => Some(Mensaje::Portada),
            "medir" => {
                self.cerrar_medicion();
                if let Ok(mut d) = vista::DIBUJOS.lock() {
                    d.clear();
                }
                let t0 = Instant::now();
                self.medicion = Some(t0);
                let mut tareas = vec![self.update(Msj::Estado(Mensaje::Enter))];
                if let Some((id, _)) = &self.proyeccion {
                    tareas.push(window::screenshot(*id).map(move |_| Msj::EnterMedido(t0)));
                }
                tareas.push(Task::future(esperar(espera, paso + 1)));
                return Task::batch(tareas);
            }
            "escribir" => Some(Mensaje::Escribir(resto.to_owned())),
            "salir" => {
                if let Some(dir) = &self.demo {
                    let _ = std::fs::write(dir.join("enter.txt"), resumen_enter(&self.enter_ms));
                }
                return iced::exit();
            }
            _ => None,
        };
        let mut tareas = Vec::new();
        if orden == "foto" {
            let ventanas = [(self.panel, "panel"), (self.proyeccion.as_ref().map(|p| p.0), "proyeccion")];
            for (id, cual) in ventanas {
                if let Some(id) = id {
                    let nombre = format!("{resto}-{cual}");
                    tareas.push(window::screenshot(id).map(move |f| Msj::Foto(nombre.clone(), f)));
                }
            }
        }
        if let Some(m) = mensaje {
            tareas.push(self.update(Msj::Estado(m)));
        }
        tareas.push(Task::future(esperar(espera, paso + 1)));
        Task::batch(tareas)
    }

    /// Qué hace cada tecla. Las letras van al buscador; acá solo las que mandan.
    pub fn tecla(&self, k: &Key, mods: Modifiers, ventana: window::Id) -> Option<Mensaje> {
        match k.as_ref() {
            Key::Named(Named::F5) => Some(Mensaje::Presentar),
            Key::Named(Named::F6) => Some(Mensaje::Portada),
            Key::Named(Named::Enter) => Some(Mensaje::Enter),
            Key::Named(Named::ArrowDown | Named::PageDown) => Some(Mensaje::Siguiente),
            Key::Named(Named::ArrowUp | Named::PageUp) => Some(Mensaje::Anterior),
            Key::Named(Named::Escape) => Some(Mensaje::Escape),
            Key::Character(c) if mods.command() => match c {
                "+" | "=" => Some(Mensaje::Letra(1)),
                "-" => Some(Mensaje::Letra(-1)),
                "t" | "T" => Some(Mensaje::Fondo),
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
        let mut s = vec![event::listen_with(evento), Subscription::run(sistema::vigilar_pantallas)];
        if self.estado.proyeccion().1.is_some() {
            s.push(window::frames().map(|_| Msj::Cuadro));
        }
        Subscription::batch(s)
    }
}

async fn esperar(ms: u64, siguiente: usize) -> Msj {
    let (tx, rx) = iced::futures::channel::oneshot::channel();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(ms));
        let _ = tx.send(());
    });
    let _ = rx.await;
    Msj::Demo(siguiente)
}

/// «enter: N veces, p50 … p95 … máximo … ms (Enter hasta el cuadro en la ventana)».
pub fn resumen_enter(ms: &[[f64; 3]]) -> String {
    let nombres = [
        "Enter hasta el primer cuadro nuevo dibujado en la ventana de proyección",
        "Enter hasta el versículo entero dibujado (termina la transición de 250 ms)",
        "Enter hasta la foto de la ventana (cota de arriba)",
    ];
    let mut out = String::new();
    for (i, nombre) in nombres.iter().enumerate() {
        let mut v: Vec<f64> = ms.iter().map(|m| m[i]).filter(|x| x.is_finite()).collect();
        v.sort_by(f64::total_cmp);
        let p = |q: f64| v.get(((v.len() as f64 - 1.0) * q).round() as usize).copied().unwrap_or(f64::NAN);
        out += &format!(
            "{nombre}: {} veces, p50 {:.1} ms, p95 {:.1} ms, máximo {:.1} ms\n",
            v.len(),
            p(0.5),
            p(0.95),
            p(1.0)
        );
    }
    out
}

fn evento(e: Event, estado: event::Status, id: window::Id) -> Option<Msj> {
    match e {
        // Un campo de Ajustes ya usó el Enter para guardar: no es para el buscador.
        Event::Keyboard(keyboard::Event::KeyPressed { key: Key::Named(Named::Enter), .. })
            if estado == event::Status::Captured =>
        {
            None
        }
        Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => Some(Msj::Tecla(key, modifiers, id)),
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
}
