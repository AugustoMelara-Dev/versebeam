//! El panel y la proyección de Versebeam sobre Tauri.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod casa;

use casa::{PANEL, PLATAFORMA, PROYECCION, Ventanas};
use std::io::Write as _;
use std::process::ExitCode;
use std::sync::Arc;
use tauri::http::{Request, Response, StatusCode, header};
use tauri::{Manager, State, UriSchemeResponder, WebviewWindow};
use versebeam_app::central::Central;
use versebeam_app::culto::{Culto, Escritura, Medicion, Medida, Orden, Para, Que};
use versebeam_core::mesa::Accion;
use versebeam_core::textos::t;
use versebeam_sistema::ventanas::Reabierta;
use versebeam_sistema::{archivos, arranque, medicion, ventanas, versiones};

const AYUDA: &str = "Versebeam: proyecta el culto entero.

  versebeam                abre el panel
  versebeam --version
  versebeam --help         esta ayuda (-h, /?)
  versebeam --actualizar   instala la versión nueva sin abrir el panel
  versebeam --medir [video]
                           mide la rapidez en esta computadora y escribe una
                           tabla en medicion.txt; abre y cierra ventanas solo,
                           unos dos minutos, y no toca nada de lo guardado";

/// Solo el panel manda: la página de la proyección no puede pedir nada.
#[tauri::command]
fn ordenar(window: WebviewWindow, central: State<'_, Arc<Central>>, orden: Orden, escritura: Escritura) {
    if window.label() == PANEL {
        central.con(move |c| c.ordenar(orden, escritura));
    }
}

/// Lo que cada página cuenta de lo que dibuja o reproduce.
#[tauri::command]
fn medir(window: WebviewWindow, central: State<'_, Arc<Central>>, medida: Medida) {
    let Some(de) = Para::de(window.label()) else { return };
    if de == Para::Panel && matches!(medida, Medida::Pintado { .. }) {
        casa::a_la_vista();
        anotar_arranque(&window);
    }
    if let (Medida::Pasos { pasos }, Para::Panel) = (&medida, de) {
        pasos.iter().take(20).for_each(|(que, hora)| arranque::marcar_a_la_hora(que, *hora));
    }
    if let (Medida::Medicion { filas }, Para::Panel) = (&medida, de) {
        anotar_medicion(&window, filas);
    }
    central.con(move |c| c.medir(medida, de));
}

/// Dónde va la proyección, para cuando se cree su ventana.
struct LugarDeLaProyeccion(casa::Lugar);

/// La página ya escucha: recibe todo.
#[tauri::command]
fn conectar(window: WebviewWindow, central: State<'_, Arc<Central>>) {
    if let Some(p) = Para::de(window.label()) {
        if p == Para::Panel {
            arranque::marcar("la página pide lo suyo");
            if let Some(l) = window.try_state::<LugarDeLaProyeccion>() {
                casa::abrir_proyeccion(window.app_handle(), l.0.clone());
            }
        }
        central.con(move |c| c.conectar(p));
    }
}

/// `VERSEBEAM_ARRANQUE=archivo`: anota cuánto tardó en verse el panel y sale.
fn anotar_arranque(w: &WebviewWindow) {
    if let Some(r) = std::env::var_os(arranque::DONDE) {
        let _ = std::fs::write(r, arranque::informe());
        casa::salir(w.app_handle());
    }
}

/// Con `--medir`: la página terminó de usarse sola.
fn anotar_medicion(w: &WebviewWindow, filas: &[Medicion]) {
    let Some(r) = std::env::var_os(medicion::DONDE) else { return };
    let renglon = |f: &Medicion| {
        let (que, unidad, valores) = (f.que.clone(), f.unidad.clone(), f.valores.clone());
        medicion::Medido { que, unidad, meta: f.meta, valores }.a_renglon()
    };
    let _ = std::fs::write(r, filas.iter().map(renglon).collect::<Vec<_>>().join("\n"));
    casa::salir(w.app_handle());
}

/// Mide y deja la tabla en la carpeta donde se pidió.
fn medir_y_escribir(video: Option<&str>) -> Result<String, String> {
    let t = medicion::medir(video.map(std::path::Path::new))?;
    let donde = std::env::current_dir().map_err(|e| e.to_string())?.join("medicion.txt");
    std::fs::write(&donde, &t).map_err(|e| format!("No se pudo escribir {}: {e}\n\n{t}", donde.display()))?;
    Ok(format!("{t}\nQuedó en {}", donde.display()))
}

/// `medio://localhost/<número>`: los archivos de la iglesia. Las páginas no
/// conocen las rutas, solo el número de lo que hay que mostrar.
fn medio(central: &Central, pedido: &Request<Vec<u8>>, contesta: UriSchemeResponder) {
    let id = pedido.uri().path().trim_start_matches('/').to_owned();
    let rango = pedido.headers().get(header::RANGE).and_then(|r| r.to_str().ok()).map(str::to_owned);
    central.mirar(move |c| {
        let p = c.fuente(&id);
        std::thread::spawn(move || {
            let r = p.responder(rango.as_deref());
            let mut b = Response::builder()
                .status(r.estado)
                .header(header::CONTENT_TYPE, r.tipo)
                .header(header::ACCEPT_RANGES, "bytes")
                .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*");
            if let Some(x) = r.rango {
                b = b.header(header::CONTENT_RANGE, x);
            }
            contesta.respond(b.body(r.cuerpo).unwrap_or_else(|_| {
                let mut r = Response::new(Vec::new());
                *r.status_mut() = StatusCode::INTERNAL_SERVER_ERROR;
                r
            }));
        });
    });
}

fn correr() -> tauri::Result<()> {
    let app = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    let app = app.menu(casa::menu).on_menu_event(|app, e| {
        if e.id() == casa::SALIR
            && let Some(c) = app.try_state::<Arc<Central>>()
        {
            c.con(|c| c.de_la_mesa(Accion::Cerrar));
        }
    });
    #[cfg(target_os = "macos")]
    let app = app.on_web_content_process_terminate(|w| casa::se_cayo(w.app_handle(), w.label()));
    app.invoke_handler(tauri::generate_handler![ordenar, medir, conectar])
        .register_asynchronous_uri_scheme_protocol("medio", |ctx, pedido, contesta| {
            match ctx.app_handle().try_state::<Arc<Central>>() {
                Some(c) => medio(&c, &pedido, contesta),
                None => contesta.respond(Response::new(Vec::new())),
            }
        })
        .setup(|app| {
            arranque::marcar("Tauri listo");
            casa::ver_si_alcanza();
            let (mut culto, tareas) = Culto::abrir();
            culto.midiendo = std::env::var_os(medicion::DONDE).map(|_| Default::default());
            let casa = Ventanas::new(app.handle().clone());
            let lugares = casa.lugares();
            app.manage(LugarDeLaProyeccion(lugares[0].1.clone()));
            let central = Central::new(culto, casa);
            central.con(move |c| {
                if ventanas::reabierta() == Some(Reabierta::SeCayo) {
                    c.mesa.avisar_problema(t("caida.todo"));
                }
                tareas
            });
            app.manage(central.clone());
            if let Err(e) = casa::abrir(app) {
                casa::no_se_abrio(&e.to_string());
            }
            arranque::marcar("las ventanas pedidas");
            casa::vigilar(app.handle().clone(), central.clone(), lugares);
            casa::esperar_otra_copia(app.handle().clone());
            central.latir();
            Ok(())
        })
        .on_window_event(|w, e| {
            // Archivos soltados desde una carpeta: van al programa, y las
            // letras, a las canciones.
            if let tauri::WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) = e
                && w.label() == PANEL
                && let Some(c) = w.app_handle().try_state::<Arc<Central>>()
            {
                let paths = paths.clone();
                c.con(move |c| c.elegido(Que::Archivos(None), paths));
            }
        })
        .build(tauri::generate_context!())?
        .run(al_pasar);
    Ok(())
}

/// Lo que se cierra se mira acá y no en `on_window_event`, que recién escucha a
/// una ventana cuando terminó de crearse: con la X apenas aparecía el panel, se
/// iba el panel solo y el programa quedaba abierto sin verse.
fn al_pasar(app: &tauri::AppHandle, e: tauri::RunEvent) {
    let tauri::RunEvent::WindowEvent { label, event, .. } = e else { return };
    match event {
        // La X pregunta si hay algo en el proyector. La proyección no se
        // cierra sola: se apaga desde el panel.
        tauri::WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            let Some(c) = app.try_state::<Arc<Central>>() else { return };
            match label.as_str() {
                PANEL => c.con(|c| c.de_la_mesa(Accion::Cerrar)),
                PLATAFORMA => c.con(|c| c.se_cerro_la_plataforma()),
                _ => {}
            }
        }
        // Si algo cerró una de las dos, no queda la otra huérfana.
        tauri::WindowEvent::Destroyed if [PANEL, PROYECCION].contains(&label.as_str()) => casa::salir(app),
        _ => {}
    }
}

fn main() -> ExitCode {
    // Lo primero: el instalador llama a la app al instalar, actualizar y
    // desinstalar; en esos casos hace lo suyo y sale.
    velopack::VelopackApp::build().run();
    arranque::empezar_reloj();
    ventanas::quitar_marca();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let version = env!("CARGO_PKG_VERSION");
    let resultado = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => {
            archivos::elegir_idioma();
            if !ventanas::unica() {
                return ExitCode::SUCCESS;
            }
            match correr() {
                Ok(()) => return ExitCode::SUCCESS,
                Err(e) => Err(format!("Versebeam no pudo abrir: {e}")),
            }
        }
        ["--help" | "-h" | "/?"] => Ok(AYUDA.to_owned()),
        ["--version"] => Ok(format!("Versebeam {version}")),
        ["--actualizar"] => versiones::actualizar_sin_abrir().map(|v| match v {
            Some(v) => format!("Versebeam {v} instalada: se usa la próxima vez que se abra."),
            None => format!("Versebeam {version} está al día."),
        }),
        ["--medir"] => medir_y_escribir(None),
        ["--medir", video] => medir_y_escribir(Some(video)),
        [x, ..] => Err(format!("No entiendo «{x}».\n\n{AYUDA}")),
    };
    ventanas::consola();
    // Si quien lo lanzó ya no lee la salida, no importa: el trabajo está hecho.
    match resultado {
        Ok(t) => {
            let _ = writeln!(std::io::stdout(), "{t}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            let _ = writeln!(std::io::stderr(), "{e}");
            ExitCode::FAILURE
        }
    }
}
