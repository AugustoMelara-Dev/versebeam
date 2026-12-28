//! El panel y la proyección de Versebeam sobre Tauri.
//!
//! Todavía es un esqueleto: busca y manda versículos con el núcleo de siempre.
//! La app que se usa es `crates/versebeam` hasta que esta la iguale.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod puente;

use puente::{Accion, CuadroVista, Vista, proyectado};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder, window::Color};
use versebeam_core::Biblia;
use versebeam_core::estado::{Estado, Mensaje, Pantalla, Pantallas};

const PANEL: &str = "panel";
const PROYECCION: &str = "proyeccion";

struct Culto {
    estado: Estado,
    /// Lo último que se le mandó a la ventana de proyección.
    proyectado: CuadroVista,
}

type Compartido = Mutex<Culto>;

/// Un error a mitad de un cambio no deja al operador sin negro.
fn tomar(c: &Compartido) -> MutexGuard<'_, Culto> {
    c.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Si cambió lo que ve la iglesia, se lo manda a la proyección. Va antes de
/// contestarle al panel.
fn avisar(app: &AppHandle, c: &mut Culto) -> Result<(), String> {
    let ahora = proyectado(&c.estado);
    if ahora != c.proyectado {
        app.emit_to(PROYECCION, "cuadro", &ahora).map_err(|e| e.to_string())?;
        c.proyectado = ahora;
    }
    Ok(())
}

/// Solo el panel cambia el estado: la página de la proyección no manda nada.
#[tauri::command]
fn accion(app: AppHandle, window: WebviewWindow, culto: State<'_, Compartido>, que: Accion) -> Result<Vista, String> {
    if window.label() != PANEL {
        return Err("solo el panel manda".into());
    }
    let mut c = tomar(&culto);
    puente::hacer(&mut c.estado, que);
    avisar(&app, &mut c)?;
    Ok(Vista::de(&mut c.estado))
}

#[tauri::command]
fn vista(culto: State<'_, Compartido>) -> Vista {
    Vista::de(&mut tomar(&culto).estado)
}

#[tauri::command]
fn cuadro(culto: State<'_, Compartido>) -> CuadroVista {
    tomar(&culto).proyectado.clone()
}

/// Las pantallas conectadas, como las entiende el núcleo. La primera es la del panel.
fn pantallas(app: &AppHandle) -> tauri::Result<Pantallas> {
    let del_panel = app.primary_monitor()?.map(|m| *m.position());
    let monitores = app.available_monitors()?;
    let lista: Vec<Pantalla> = monitores
        .iter()
        .zip(0..)
        .map(|(m, id)| {
            let (p, t, escala) = (m.position(), m.size(), m.scale_factor());
            let logica = |v: f64| (v / escala).round();
            Pantalla {
                id,
                x: logica(p.x.into()) as i32,
                y: logica(p.y.into()) as i32,
                ancho: logica(t.width.into()) as u32,
                alto: logica(t.height.into()) as u32,
                escala: escala as f32,
            }
        })
        .collect();
    let panel = monitores.iter().zip(0..).find(|(m, _)| Some(*m.position()) == del_panel).map(|(_, id)| id);
    let panel = panel.or(lista.first().map(|p| p.id));
    Ok(Pantallas { lista, duplicadas: false, panel })
}

fn main() {
    let culto = Culto { estado: Estado::new(Arc::new(Biblia::rv1909())), proyectado: CuadroVista::Negro };
    let r = tauri::Builder::default()
        .manage(Mutex::new(culto))
        .invoke_handler(tauri::generate_handler![accion, vista, cuadro])
        .setup(|app| {
            let h = app.handle();
            let p = pantallas(h)?;
            let proyector = p.lista.iter().find(|x| Some(x.id) != p.panel).map(|x| x.id as usize);
            let proyector = proyector.and_then(|i| h.available_monitors().ok()?.into_iter().nth(i));
            let _ = tomar(&app.state::<Compartido>()).estado.actualizar(Mensaje::Pantallas(p));

            // La proyección se crea al abrir y espera en negro: mandar no abre
            // nada. Sin proyector queda escondida.
            let v = WebviewWindowBuilder::new(app, PROYECCION, WebviewUrl::App("proyeccion.html".into()))
                .title("Versebeam: proyección")
                .background_color(Color(0, 0, 0, 255))
                .decorations(false)
                .skip_taskbar(true)
                .focused(false)
                .visible(false)
                .build()?;
            if let Some(m) = proyector {
                // En píxeles de verdad: cada pantalla puede tener otra escala.
                v.set_position(*m.position())?;
                v.set_size(*m.size())?;
                v.show()?;
            }

            WebviewWindowBuilder::new(app, PANEL, WebviewUrl::App("index.html".into()))
                .title("Versebeam")
                .background_color(Color(11, 11, 13, 255))
                .inner_size(1366.0, 768.0)
                .min_inner_size(960.0, 600.0)
                .position(0.0, 0.0)
                .build()?;
            Ok(())
        })
        .on_window_event(|w, e| {
            // Cerrar el panel cierra todo: la proyección no queda huérfana.
            if w.label() == PANEL && matches!(e, tauri::WindowEvent::Destroyed) {
                w.app_handle().exit(0);
            }
        })
        .run(tauri::generate_context!());
    if let Err(e) = r {
        eprintln!("Versebeam no pudo abrir: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod pruebas;
