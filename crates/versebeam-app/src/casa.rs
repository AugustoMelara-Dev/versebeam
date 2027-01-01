//! Las ventanas de Tauri: lo que `central` manda llega a las páginas, y lo que
//! pide el culto se hace en Windows, Mac o Linux.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tauri::utils::config::BackgroundThrottlingPolicy;
use tauri::window::Color;
use tauri::{AppHandle, Emitter, EventTarget, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use versebeam_app::central::{Casa, Central};
use versebeam_app::culto::{Para, Que, Salida, Tarea};
use versebeam_app::navegador;
use versebeam_app::red::Servidor;
use versebeam_core::estado::Pantalla;
use versebeam_core::programa::Clase;
use versebeam_core::textos::{t, tf};
use versebeam_sistema::imagen::EXTENSIONES as IMAGENES;
use versebeam_sistema::ventanas::Reabierta;
use versebeam_sistema::{arranque, medicion, oido, ventanas, versiones};

pub const PANEL: &str = "panel";
pub const PROYECCION: &str = "proyeccion";
pub const PLATAFORMA: &str = "plataforma";

/// Lo que WebView2 recibe al abrir. Reemplaza a lo de fábrica de wry, así que
/// lo repite. Lo demás: el video suena sin que nadie haga clic en esa ventana,
/// y Windows no la da por tapada ni le frena los relojes (el operador trabaja
/// en otra).
const NAVEGADOR: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,CalculateNativeWinOcclusion \
     --autoplay-policy=no-user-gesture-required --disable-backgrounding-occluded-windows \
     --disable-background-timer-throttling --disable-renderer-backgrounding";

/// La pantalla que tiene que cubrir una ventana, si tiene que verse.
pub type Lugar = Arc<Mutex<Option<Pantalla>>>;

pub struct Ventanas {
    app: AppHandle,
    /// Hay un diálogo abierto: otro clic no abre un segundo.
    eligiendo: Arc<AtomicBool>,
    /// Dónde va cada ventana.
    proyeccion: Lugar,
    plataforma: Lugar,
    red: Arc<Servidor>,
}

impl Ventanas {
    pub fn new(app: AppHandle) -> Self {
        // Las mismas páginas que van adentro del programa.
        let archivos = app.clone();
        let paginas = move |r: &str| archivos.asset_resolver().get(r.to_owned()).map(|a| (a.bytes, a.mime_type));
        let red = Servidor::new(Box::new(paginas), None);
        Self { app, eligiendo: Arc::default(), proyeccion: Arc::default(), plataforma: Arc::default(), red }
    }

    /// Para que [`vigilar`] mire que sigan ahí.
    pub fn lugares(&self) -> [(&'static str, Lugar); 2] {
        [(PROYECCION, self.proyeccion.clone()), (PLATAFORMA, self.plataforma.clone())]
    }

    fn elegir(&self, que: Que, central: &Arc<Central>) {
        if self.eligiendo.swap(true, Ordering::Relaxed) {
            return;
        }
        let (eligiendo, central) = (self.eligiendo.clone(), central.clone());
        // El diálogo no se cuelga del panel: con él abierto, el operador
        // todavía puede apagar el proyector.
        let abrir = move || {
            tauri::async_runtime::spawn(async move {
                let rutas = dialogo(que).await;
                eligiendo.store(false, Ordering::Relaxed);
                central.con(move |c| c.elegido(que, rutas));
            });
        };
        if self.app.run_on_main_thread(abrir).is_err() {
            self.eligiendo.store(false, Ordering::Relaxed);
        }
    }

    fn proyectar(&self, donde: Option<Pantalla>) {
        *self.proyeccion.lock().unwrap_or_else(PoisonError::into_inner) = donde;
        ubicar(&self.app, PROYECCION, self.proyeccion.clone());
    }
}

/// Lleva una ventana a donde va ahora, si ya está: pudo cambiar mientras se creaba.
fn ubicar(app: &AppHandle, cual: &'static str, lugar: Lugar) {
    let a = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(w) = a.get_webview_window(cual) else { return };
        let r = match &*lugar.lock().unwrap_or_else(PoisonError::into_inner) {
            None => w.hide(),
            Some(p) => colocar(&w, p),
        };
        if let Err(e) = r {
            eprintln!("la ventana «{cual}» no se pudo mover: {e}");
        }
        // Las teclas siguen yendo al panel.
        if let Some(p) = a.get_webview_window(PANEL) {
            let _ = p.set_focus();
        }
    });
}

/// La ventana de la plataforma se crea la primera vez que se pide.
impl Ventanas {
    fn mostrar_plataforma(&self, donde: Option<Pantalla>) {
        self.plataforma.lock().unwrap_or_else(PoisonError::into_inner).clone_from(&donde);
        if donde.is_none() && self.app.get_webview_window(PLATAFORMA).is_none() {
            return;
        }
        let (app, donde) = (self.app.clone(), self.plataforma.clone());
        // Crear una ventana desde el hilo principal traba a WebView2.
        std::thread::spawn(move || {
            if app.get_webview_window(PLATAFORMA).is_none()
                && let Err(e) = ventana(&app, PLATAFORMA, "plataforma.html", "ventana.plataforma").build()
            {
                eprintln!("la ventana de la plataforma no se pudo abrir: {e}");
                return;
            }
            if let Some(w) = app.get_webview_window(PLATAFORMA) {
                si_se_cae(&w);
            }
            ubicar(&app, PLATAFORMA, donde);
        });
    }
}

impl Casa for Ventanas {
    fn mandar(&self, s: Salida) {
        self.red.mandar(&s);
        if s.para == Para::Celular {
            return;
        }
        let a = EventTarget::webview_window(s.para.nombre());
        if let Err(e) = self.app.emit_str_to(a, s.parte, s.json) {
            eprintln!("no se pudo avisar «{}»: {e}", s.parte);
        }
    }

    fn hacer(&self, t: Tarea, central: &Arc<Central>) {
        match t {
            Tarea::Elegir(que) => self.elegir(que, central),
            Tarea::Proyeccion(p) => self.proyectar(p),
            Tarea::Plataforma(p) => self.mostrar_plataforma(p),
            Tarea::Red(p) => self.red.hacer(p, central),
            Tarea::Extender => ventanas::extender(),
            Tarea::BajarVoz(turno) => {
                let central = central.clone();
                oido::bajar(move |a| {
                    let (sigue, turno) = (turno.sigue(), turno.clone());
                    central.con(move |c| c.oir(a, &turno));
                    sigue
                });
            }
            Tarea::Escuchar(turno) => {
                let central = central.clone();
                oido::escuchar(move |a| {
                    let sigue = turno.sigue();
                    // «Sigue» solo pregunta si hay que cortar: llega muchas
                    // veces por segundo.
                    if sigue && !matches!(a, oido::Aviso::Sigue) {
                        let turno = turno.clone();
                        central.con(move |c| c.oir(a, &turno));
                    }
                    sigue
                });
            }
            Tarea::Instalar(b) => match versiones::instalar(&b) {
                Ok(()) => salir(&self.app),
                Err(e) => central.con(move |c| {
                    c.mesa.avisar_problema(tf("error.actualizar", &[&e]));
                    Vec::new()
                }),
            },
            Tarea::Recargar(para, espera) => {
                let app = self.app.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(espera);
                    if let Some(Err(e)) = app.get_webview_window(para.nombre()).map(|w| w.reload()) {
                        eprintln!("no se pudo recargar «{}»: {e}", para.nombre());
                    }
                });
            }
            Tarea::Reabrir => match ventanas::reabrir(Reabierta::SeCayo) {
                Ok(()) => salir(&self.app),
                Err(e) => eprintln!("no se pudo abrir de nuevo: {e}"),
            },
            Tarea::Salir => salir(&self.app),
            // De los hilos se ocupa `central`.
            Tarea::EnHilo(_) => {}
        }
    }
}

/// La proyección cubre su pantalla entera, encima de todo y sin quitarle el
/// teclado al panel. En píxeles de verdad: cada pantalla puede tener otra escala.
fn colocar(w: &WebviewWindow, p: &Pantalla) -> tauri::Result<()> {
    if id_de(w).is_some_and(|v| ventanas::poner_encima(v, p)) {
        // Ya está en su lugar: no se ve pasar por la del operador. Tauri tiene
        // que enterarse de que se ve, y al mostrarla la puede mover.
        #[cfg(windows)]
        {
            w.show()?;
            ventanas::poner_encima(w.hwnd()?.0 as u64, p);
        }
        return Ok(());
    }
    w.set_position(tauri::PhysicalPosition::new(p.x, p.y))?;
    w.set_size(tauri::PhysicalSize::new(p.ancho, p.alto))?;
    w.show()?;
    w.set_always_on_top(true)?;
    Ok(())
}

/// La ventana, como la conoce el sistema.
fn id_de(w: &WebviewWindow) -> Option<u64> {
    #[cfg(windows)]
    return w.hwnd().ok().map(|v| v.0 as u64);
    #[cfg(target_os = "macos")]
    return w.ns_window().ok().map(|v| v as u64);
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = w;
        None
    }
}

/// Se cayó el proceso que dibuja esa página.
#[cfg(any(windows, target_os = "macos"))]
pub fn se_cayo(app: &AppHandle, etiqueta: &str) {
    if let (Some(c), Some(para)) = (app.try_state::<Arc<Central>>(), Para::de(etiqueta)) {
        c.con(move |c| c.se_cayo(para));
    }
}

/// WebView2 no recarga solo una página que se cayó: avisa y espera. En una Mac
/// avisa Tauri (`main.rs`).
fn si_se_cae(w: &WebviewWindow) {
    #[cfg(windows)]
    {
        let (app, etiqueta) = (w.app_handle().clone(), w.label().to_owned());
        let avisar = move |que| match que {
            ventanas::Caida::Pagina => se_cayo(&app, &etiqueta),
            ventanas::Caida::Todo => se_cayo_todo(&app),
        };
        let r = w.with_webview(move |v| {
            if !ventanas::si_se_cae(&v.controller(), avisar) {
                eprintln!("no se va a saber si se cae una página");
            }
        });
        if let Err(e) = r {
            eprintln!("no se va a saber si se cae «{}»: {e}", w.label());
        }
    }
    let _ = w;
}

/// Avisa una vez por ventana, y se abre otra copia una sola vez. Si se cayó
/// apenas abrió, abrir otra no arregla nada.
#[cfg(windows)]
fn se_cayo_todo(app: &AppHandle) {
    static YA: AtomicBool = AtomicBool::new(false);
    if arranque::desde_el_inicio() > 60_000
        && !YA.swap(true, Ordering::Relaxed)
        && let Some(c) = app.try_state::<Arc<Central>>()
    {
        c.con(|c| c.reabrir());
    }
}

async fn dialogo(que: Que) -> Vec<PathBuf> {
    let d = rfd::AsyncFileDialog::new();
    let medios = Clase::todas_las_extensiones();
    let canciones = [&versebeam_core::traer::EXTENSIONES[..], &["pptx"]].concat();
    let (titulo, filtro, tipos): (_, _, &[&str]) = match que {
        Que::Logo => ("dialogo.logo", "dialogo.imagen_filtro", &IMAGENES),
        Que::Foto => ("dialogo.foto", "dialogo.imagen_filtro", &IMAGENES),
        Que::Canciones => ("dialogo.canciones", "dialogo.texto_filtro", &canciones),
        Que::Biblia { .. } => ("dialogo.biblia", "dialogo.biblia_filtro", &["xml", "usfx", "osis", "txt"]),
        Que::Exportar => ("dialogo.exportar", "dialogo.config_filtro", &["config"]),
        Que::Importar => ("dialogo.importar", "dialogo.config_filtro", &["config"]),
        Que::Archivos(_) => ("dialogo.medios", "dialogo.medios_filtro", &medios),
        Que::Himnario => ("dialogo.himnario", "", &[]),
        Que::Semana => ("dialogo.semana", "", &[]),
    };
    let d = d.set_title(t(titulo));
    // Las canciones de OpenSong no llevan extensión, y en una Mac un filtro no
    // las deja elegir.
    let sueltas = que == Que::Canciones;
    let d = if tipos.is_empty() || sueltas && cfg!(target_os = "macos") { d } else { d.add_filter(t(filtro), tipos) };
    let d = if sueltas && !cfg!(target_os = "macos") { d.add_filter(t("dialogo.todos_filtro"), &["*"]) } else { d };
    let uno = match que {
        Que::Canciones | Que::Archivos(_) => {
            let varios = d.pick_files().await.unwrap_or_default();
            return varios.iter().map(|a| a.path().to_path_buf()).collect();
        }
        Que::Exportar => d.set_file_name("versebeam.config").save_file().await,
        Que::Himnario | Que::Semana => d.pick_folder().await,
        _ => d.pick_file().await,
    };
    uno.iter().map(|a| a.path().to_path_buf()).collect()
}

/// Con `--medir`, las páginas se usan solas y se toman el tiempo; antes, se mira
/// cuánto tarda en abrir.
fn al_empezar() -> &'static str {
    let hay = |v| std::env::var_os(v).is_some();
    if hay(medicion::DONDE) {
        "window.MIDIENDO = true"
    } else if hay(arranque::DONDE) {
        "window.ABRIENDO = true"
    } else {
        ""
    }
}

/// Una ventana para otra pantalla: sin bordes, escondida, y sin quitarle el
/// teclado al panel.
fn ventana<'a, M: Manager<tauri::Wry>>(
    app: &'a M,
    etiqueta: &str,
    pagina: &str,
    titulo: &str,
) -> WebviewWindowBuilder<'a, tauri::Wry, M> {
    WebviewWindowBuilder::new(app, etiqueta, WebviewUrl::App(pagina.into()))
        .title(t(titulo))
        .background_color(Color(0, 0, 0, 255))
        .decorations(false)
        .resizable(false)
        .shadow(false)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .background_throttling(BackgroundThrottlingPolicy::Disabled)
        .additional_browser_args(NAVEGADOR)
        .initialization_script(al_empezar())
}

/// El panel va primero: es lo que se está esperando para escribir. La
/// proyección se crea apenas se ve ([`abrir_proyeccion`]) y espera en negro: mandar
/// no abre nada. Sin proyector queda escondida.
pub fn abrir(app: &tauri::App) -> tauri::Result<()> {
    si_no_abre();
    let panel = WebviewWindowBuilder::new(app, PANEL, WebviewUrl::App("index.html".into()))
        .title("Versebeam")
        .background_color(Color(11, 11, 13, 255))
        // La barra del título, oscura como el panel: en una Mac salía blanca.
        .theme(Some(tauri::Theme::Dark))
        .inner_size(1366.0, 768.0)
        .min_inner_size(960.0, 600.0)
        .maximized(true)
        .background_throttling(BackgroundThrottlingPolicy::Disabled)
        .additional_browser_args(NAVEGADOR)
        .initialization_script(al_empezar())
        .on_page_load(|_, p| {
            arranque::marcar(match p.event() {
                tauri::webview::PageLoadEvent::Started => "la página empieza",
                tauri::webview::PageLoadEvent::Finished => "la página cargada",
            });
        })
        .build()?;
    arranque::marcar("la ventana del panel");
    #[cfg(windows)]
    ventanas::recordar_panel(panel.hwnd()?.0 as u64);
    si_se_cae(&panel);
    Ok(())
}

/// El panel ya se dibujó.
static A_LA_VISTA: AtomicBool = AtomicBool::new(false);

pub fn a_la_vista() {
    A_LA_VISTA.store(true, Ordering::Relaxed);
}

/// La proyección, cuando el panel ya se ve: las dos a la vez se estorbaban, y
/// lo que se espera al abrir es poder escribir. Una sola vez.
pub fn abrir_proyeccion(app: &AppHandle, lugar: Lugar) {
    static YA: AtomicBool = AtomicBool::new(false);
    if YA.swap(true, Ordering::Relaxed) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        // Un panel tapado o minimizado no avisa que se dibujó.
        for _ in 0..100 {
            if A_LA_VISTA.load(Ordering::Relaxed) {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        match ventana(&app, PROYECCION, "proyeccion.html", "ventana.proyeccion").build() {
            Ok(w) => si_se_cae(&w),
            Err(e) => {
                // En una Mac un cuadro solo sale del hilo principal.
                if app.run_on_main_thread(move || no_se_abrio(&e.to_string())).is_err() {
                    ventanas::terminar();
                }
                return;
            }
        }
        anda();
        // Lo que se pidió mientras no estaba.
        ubicar(&app, PROYECCION, lugar);
    });
}

/// La página del panel habló y está la ventana de la proyección.
static ANDA: AtomicBool = AtomicBool::new(false);

fn anda() {
    ANDA.store(true, Ordering::Relaxed);
}

/// WebView2 puede no dar las ventanas que se le piden, por ejemplo con el
/// navegador de la vez anterior todavía cerrándose. Un programa sin nada a la
/// vista no deja abrir otro. Si el panel no aparece se abre de nuevo,
/// una sola vez; si tampoco, se cierra, para que el próximo intento empiece de
/// cero. La segunda espera es más larga: puede ser una computadora muy lenta.
fn si_no_abre() {
    if ventanas::midiendo() {
        return;
    }
    std::thread::spawn(|| {
        // De a poco: con la computadora dormida no corre el tiempo.
        for _ in 0..if ventanas::reabierta().is_some() { 1200 } else { 300 } {
            std::thread::sleep(Duration::from_millis(100));
            if ANDA.load(Ordering::Relaxed) {
                return;
            }
        }
        if ventanas::reabierta().is_some() {
            // En una Mac un cuadro solo sale del hilo principal, y está ocupado.
            #[cfg(not(target_os = "macos"))]
            no_abre(t("error.no_abre_ventanas"));
        } else if let Err(e) = ventanas::reabrir(Reabierta::NoAbrio) {
            eprintln!("no se pudo abrir de nuevo: {e}");
        }
        ventanas::terminar();
    });
}

/// No se pudo crear una ventana: el navegador de la vez anterior se puede estar
/// cerrando, y en un rato sí.
pub fn no_se_abrio(por: &str) {
    if !ventanas::midiendo() {
        if ventanas::reabierta().is_none() {
            std::thread::sleep(Duration::from_secs(3));
            if let Err(e) = ventanas::reabrir(Reabierta::NoAbrio) {
                eprintln!("no se pudo abrir de nuevo: {e}");
            }
        } else {
            no_abre(por);
        }
    }
    ventanas::terminar();
}

fn no_abre(por: &str) {
    decirlo(&tf("error.no_abre", &[&por]));
}

/// Sin ventanas donde decirlo, lo dice un cuadro del sistema.
fn decirlo(que: &str) {
    rfd::MessageDialog::new().set_level(rfd::MessageLevel::Error).set_title("Versebeam").set_description(que).show();
}

/// Las páginas las dibuja el navegador del sistema. Con uno viejo el panel sale
/// en blanco y no explica nada: mejor decir qué hay que actualizar.
pub fn ver_si_alcanza() {
    let falta = match tauri::webview_version() {
        Ok(v) => navegador::falta(&v, std::env::consts::OS),
        // En Windows no está puesto.
        Err(_) => cfg!(windows).then_some("error.navegador_viejo.windows"),
    };
    if let Some(falta) = falta {
        decirlo(t(falta));
        ventanas::terminar();
    }
}

/// Mira las pantallas cada medio segundo: Tauri no avisa cuando se enchufa o
/// se suelta un cable, ni cuando el sistema corre una ventana de su lugar.
pub fn vigilar(app: AppHandle, central: Arc<Central>, lugares: [(&'static str, Lugar); 2]) {
    std::thread::spawn(move || {
        let mut vigia = ventanas::Vigia::default();
        let lugares = lugares.map(|(v, lugar)| (v, lugar, Arc::<Mutex<ventanas::Cuidado>>::default()));
        loop {
            #[cfg(target_os = "macos")]
            if let Some(Ok(Some(m))) = app.get_webview_window(PANEL).map(|p| p.current_monitor()) {
                let p = m.position().to_logical::<i32>(m.scale_factor());
                ventanas::recordar_lugar_del_panel(p.x, p.y);
            }
            let se_ve = |v: &str| app.get_webview_window(v).is_some_and(|w| w.is_visible().unwrap_or(false));
            ventanas::despierta(se_ve(PROYECCION) || se_ve(PLATAFORMA));
            let ahora = ventanas::pantallas();
            if let Some(p) = &ahora {
                for (v, lugar, cuidado) in &lugares {
                    let (app, v, lugar, cuidado, p) = (app.clone(), *v, lugar.clone(), cuidado.clone(), p.clone());
                    // En una Mac las ventanas solo se miran desde el hilo principal.
                    let _ = app.clone().run_on_main_thread(move || {
                        let lugar = lugar.lock().unwrap_or_else(PoisonError::into_inner);
                        let (Some(va), Some(id)) = (&*lugar, app.get_webview_window(v).and_then(|w| id_de(&w))) else {
                            return;
                        };
                        let mut cuidado = cuidado.lock().unwrap_or_else(PoisonError::into_inner);
                        if cuidado.hay_que_mover(va, ventanas::marco(id), &p) {
                            ventanas::poner_encima(id, va);
                        }
                    });
                }
            }
            if let Some(p) = vigia.mirar(ahora) {
                central.con(move |c| c.pantallas(p));
            }
            // Con una duda se vuelve a mirar enseguida.
            std::thread::sleep(Duration::from_millis(if vigia.duda { 150 } else { 500 }));
        }
    });
}

/// Cierra el programa, aunque WebView2 se trabe al cerrar sus páginas: una copia
/// que quedara sin verse sería «la que ya está abierta», y no se abriría otra.
pub fn salir(app: &AppHandle) {
    app.exit(0);
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_secs(3));
        ventanas::terminar();
    });
}

/// Otra copia que se abre es el operador buscando esta ventana.
pub fn esperar_otra_copia(app: AppHandle) {
    std::thread::spawn(move || {
        while ventanas::otra_copia() {
            if let Some(p) = app.get_webview_window(PANEL) {
                let _ = p.unminimize();
                let _ = p.set_focus();
            }
        }
    });
}

/// El menú de arriba de una Mac. Sin «Ocultar» ni «Minimizar»: ⌘H y ⌘M son del
/// panel, y ⌘Q pregunta como la X si hay algo en el proyector.
#[cfg(target_os = "macos")]
pub fn menu(app: &AppHandle) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    use tauri::menu::{MenuBuilder, MenuItemBuilder, SubmenuBuilder};
    let salir = MenuItemBuilder::with_id(SALIR, t("menu.salir")).accelerator("Cmd+Q").build(app)?;
    let programa = SubmenuBuilder::new(app, "Versebeam").item(&salir).build()?;
    // Sin esto, ⌘C y ⌘V no andan en los campos.
    let editar = SubmenuBuilder::new(app, t("menu.editar"))
        .undo_with_text(t("menu.deshacer"))
        .redo_with_text(t("menu.rehacer"))
        .separator()
        .cut_with_text(t("menu.cortar"))
        .copy_with_text(t("menu.copiar"))
        .paste_with_text(t("menu.pegar"))
        .select_all_with_text(t("menu.todo"))
        .build()?;
    MenuBuilder::new(app).items(&[&programa, &editar]).build()
}

#[cfg(target_os = "macos")]
pub const SALIR: &str = "salir";
