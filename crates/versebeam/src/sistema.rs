//! Todo lo que depende del sistema operativo: pantallas, ventanas, archivos.

use crate::app::Msj;
use iced::futures::{SinkExt, Stream, channel::mpsc};
use iced::{Point, Task, window};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use versebeam_core::{
    Biblia,
    estado::{Iglesia, Mensaje, Pantalla, Pantallas},
};

/// Identificador nativo de la ventana del panel (0 si todavía no se sabe).
static PANEL: AtomicU64 = AtomicU64::new(0);

static INICIO: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

/// Marca el inicio del proceso.
pub fn empezar_reloj() {
    INICIO.get_or_init(std::time::Instant::now);
}

/// Milisegundos desde `empezar_reloj`.
/// Marcas de tiempo del arranque (para ver dónde se va el tiempo).
pub static MARCAS: std::sync::Mutex<Vec<(&'static str, u128)>> = std::sync::Mutex::new(Vec::new());

pub fn marcar(que: &'static str) {
    if let Ok(mut m) = MARCAS.lock() {
        m.push((que, desde_el_inicio()));
    }
}

pub fn desde_el_inicio() -> u128 {
    INICIO.get().map_or(0, |t| t.elapsed().as_millis())
}

/// Dibuja con tiny-skia salvo que se pida otra cosa con ICED_BACKEND: abre en
/// medio segundo y no depende del driver de video (decisión D24).
pub fn elegir_dibujante() {
    if std::env::var_os("ICED_BACKEND").is_none() {
        // SAFETY: se llama al principio de main, antes de crear otros hilos.
        unsafe { std::env::set_var("ICED_BACKEND", "tiny-skia") };
    }
}

pub fn recordar_panel(raw: u64) {
    PANEL.store(raw, Ordering::Relaxed);
}

/// Mira las pantallas cada medio segundo y avisa cuando cambian.
pub fn vigilar_pantallas() -> impl Stream<Item = Msj> {
    iced::stream::channel(4, async |mut tx: mpsc::Sender<Msj>| {
        let (enviar, mut recibir) = mpsc::unbounded();
        std::thread::spawn(move || {
            let mut antes = None;
            loop {
                let ahora = pantallas();
                if antes.as_ref() != Some(&ahora) {
                    if enviar.unbounded_send(ahora.clone()).is_err() {
                        return;
                    }
                    antes = Some(ahora);
                }
                std::thread::sleep(Duration::from_millis(500));
            }
        });
        while let Some(p) = iced::futures::StreamExt::next(&mut recibir).await {
            if tx.send(Msj::Estado(Mensaje::Pantallas(p))).await.is_err() {
                return;
            }
        }
    })
}

/// Las pantallas conectadas, en píxeles físicos.
pub fn pantallas() -> Pantallas {
    let lista: Vec<_> = display_info::DisplayInfo::all().unwrap_or_default();
    let panel = monitor_del_panel();
    Pantallas {
        panel: lista.iter().find(|d| Some(manija(d)) == panel).or(lista.iter().find(|d| d.is_primary)).map(|d| d.id),
        lista: lista
            .iter()
            .map(|d| Pantalla { id: d.id, x: d.x, y: d.y, ancho: d.width, alto: d.height, escala: d.scale_factor })
            .collect(),
        duplicadas: duplicadas(),
    }
}

/// Abre el diálogo para elegir una Biblia y la lee.
pub fn elegir_biblia() -> Task<Msj> {
    Task::future(async {
        let archivo = rfd::AsyncFileDialog::new()
            .set_title("Elegí una Biblia")
            .add_filter("Biblia (USFX o texto)", &["xml", "usfx", "txt"])
            .pick_file()
            .await;
        match archivo {
            None => Msj::Nada,
            Some(a) => Msj::Estado(Mensaje::BibliaLeida(Biblia::leer(&a.read().await).map(Arc::new))),
        }
    })
}

/// Coloca la ventana de proyección sobre la pantalla, sin bordes y arriba de todo.
pub fn colocar(id: window::Id, p: &Pantalla) -> Task<Msj> {
    let p = p.clone();
    window::raw_id::<Msj>(id).then(move |raw| {
        if !poner_encima(raw, &p) {
            let e = f64::from(p.escala.max(0.5));
            let punto = Point::new((f64::from(p.x) / e) as f32, (f64::from(p.y) / e) as f32);
            return window::move_to(id, punto).chain(window::set_mode(id, window::Mode::Fullscreen));
        }
        window::set_mode(id, window::Mode::Windowed)
    })
}

#[cfg(windows)]
mod win {
    use super::*;
    use windows::Win32::Devices::Display::*;
    use windows::Win32::Foundation::{ERROR_SUCCESS, HWND};
    use windows::Win32::Graphics::Gdi::{HMONITOR, MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
    use windows::Win32::UI::WindowsAndMessaging::{HWND_TOPMOST, SWP_NOACTIVATE, SWP_SHOWWINDOW, SetWindowPos};

    pub fn manija(d: &display_info::DisplayInfo) -> isize {
        d.raw_handle.0 as isize
    }

    pub fn monitor_del_panel() -> Option<isize> {
        let raw = PANEL.load(Ordering::Relaxed);
        if raw == 0 {
            return None;
        }
        // SAFETY: MonitorFromWindow acepta cualquier valor; con una ventana inválida
        // devuelve el monitor más cercano.
        let m: HMONITOR = unsafe { MonitorFromWindow(HWND(raw as *mut _), MONITOR_DEFAULTTONEAREST) };
        Some(m.0 as isize)
    }

    /// Windows muestra lo mismo en dos salidas: dos caminos activos con el mismo origen.
    pub fn duplicadas() -> bool {
        let (mut n, mut m) = (0u32, 0u32);
        // SAFETY: los punteros apuntan a variables y vectores del tamaño que se informa.
        unsafe {
            if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut n, &mut m) != ERROR_SUCCESS {
                return false;
            }
            let mut caminos = vec![DISPLAYCONFIG_PATH_INFO::default(); n as usize];
            let mut modos = vec![DISPLAYCONFIG_MODE_INFO::default(); m as usize];
            let r = QueryDisplayConfig(
                QDC_ONLY_ACTIVE_PATHS,
                &mut n,
                caminos.as_mut_ptr(),
                &mut m,
                modos.as_mut_ptr(),
                None,
            );
            if r != ERROR_SUCCESS {
                return false;
            }
            caminos.truncate(n as usize);
            let mut origenes: Vec<_> = caminos
                .iter()
                .map(|c| (c.sourceInfo.adapterId.LowPart, c.sourceInfo.adapterId.HighPart, c.sourceInfo.id))
                .collect();
            origenes.sort_unstable();
            origenes.dedup();
            origenes.len() < caminos.len()
        }
    }

    /// Pone la ventana encima de todo, cubriendo la pantalla entera (en píxeles físicos).
    pub fn poner_encima(raw: u64, p: &Pantalla) -> bool {
        let (w, h) = (p.ancho as i32, p.alto as i32);
        // SAFETY: `raw` es el HWND que winit le dio a la ventana de proyección.
        unsafe {
            SetWindowPos(HWND(raw as *mut _), Some(HWND_TOPMOST), p.x, p.y, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW)
                .is_ok()
        }
    }

    /// En los modos de línea de comandos, escribe en la consola que lo llamó.
    pub fn consola() {
        use windows::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
        // SAFETY: sin punteros; si no hay consola, no pasa nada.
        let _ = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    }

    /// Pide a Windows que extienda el escritorio en vez de duplicarlo.
    pub fn extender() {
        let _ = std::process::Command::new("DisplaySwitch.exe").arg("/extend").spawn();
    }
}

#[cfg(not(windows))]
mod win {
    use super::*;

    pub fn manija(d: &display_info::DisplayInfo) -> isize {
        d.id as isize
    }
    pub fn monitor_del_panel() -> Option<isize> {
        None
    }
    pub fn duplicadas() -> bool {
        false
    }
    pub fn poner_encima(_: u64, _: &Pantalla) -> bool {
        false
    }
    pub fn extender() {}
    pub fn consola() {}
}

pub use win::{consola, extender};
use win::{duplicadas, manija, monitor_del_panel, poner_encima};

/// Carpeta donde esta computadora guarda la portada (`%APPDATA%\Versebeam`).
fn carpeta_config() -> Option<PathBuf> {
    let base = std::env::var_os("VERSEBEAM_CONFIG")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("Versebeam")))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".versebeam")))?;
    Some(base)
}

/// Lee la portada guardada: nombre, ciudad y, si hay, la ruta del logo.
pub fn leer_iglesia() -> Option<(Iglesia, Option<PathBuf>)> {
    let dir = carpeta_config()?;
    let texto = std::fs::read_to_string(dir.join("portada.txt")).ok()?;
    let iglesia = iglesia_de_texto(&texto)?;
    let logo = dir.join("logo.png");
    Some((iglesia, logo.exists().then_some(logo)))
}

pub fn iglesia_de_texto(texto: &str) -> Option<Iglesia> {
    let mut i = Iglesia::default();
    for linea in texto.lines() {
        match linea.split_once('\t') {
            Some(("nombre", v)) => i.nombre = v.trim().to_owned(),
            Some(("ciudad", v)) => i.ciudad = v.trim().to_owned(),
            _ => {}
        }
    }
    (!i.nombre.is_empty()).then_some(i)
}

/// Guarda la portada y copia el logo elegido. Devuelve dónde quedó el logo.
pub fn guardar_iglesia(i: &Iglesia, logo: Option<&std::path::Path>) -> Result<Option<PathBuf>, String> {
    let dir = carpeta_config().ok_or("no hay carpeta de configuración")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let limpio = |t: &str| t.replace(['\t', '\n', '\r'], " ");
    let texto = format!("nombre\t{}\nciudad\t{}\n", limpio(&i.nombre), limpio(&i.ciudad));
    std::fs::write(dir.join("portada.txt"), texto).map_err(|e| e.to_string())?;
    let destino = dir.join("logo.png");
    match logo {
        None => {
            let _ = std::fs::remove_file(&destino);
            Ok(None)
        }
        Some(r) if r == destino => Ok(Some(destino)),
        Some(r) => {
            crate::captura::leer_png(r).ok_or("el logo tiene que ser un PNG de hasta 4096 px")?;
            std::fs::copy(r, &destino).map_err(|e| e.to_string())?;
            Ok(Some(destino))
        }
    }
}

/// Diálogo para elegir el logo de la iglesia (PNG).
pub fn elegir_logo() -> Task<Msj> {
    Task::future(async {
        let archivo = rfd::AsyncFileDialog::new()
            .set_title("Elegí el logo de la iglesia")
            .add_filter("PNG", &["png"])
            .pick_file()
            .await;
        Msj::LogoElegido(archivo.map(|a| a.path().to_path_buf()))
    })
}
