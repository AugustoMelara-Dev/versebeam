//! Las pantallas, las ventanas y las otras copias abiertas.

use crate::archivos::carpeta_config;
use std::sync::atomic::{AtomicU64, Ordering};
use versebeam_core::estado::{Pantalla, Pantallas};

/// Identificador nativo de la ventana del panel (0 si todavía no se sabe).
static PANEL: AtomicU64 = AtomicU64::new(0);

/// Dibuja con tiny-skia salvo que se pida otra cosa con ICED_BACKEND: abre en
/// medio segundo y no depende del driver de video (`docs/adr/0001-dos-crates-y-dibujo-sin-ventana.md`).
pub fn elegir_dibujante() {
    if std::env::var_os("ICED_BACKEND").is_none() {
        // SAFETY: se llama al principio de main, antes de crear otros hilos.
        unsafe { std::env::set_var("ICED_BACKEND", "tiny-skia") };
    }
}

pub fn recordar_panel(raw: u64) {
    PANEL.store(raw, Ordering::Relaxed);
}

/// Decide qué cambio de pantallas es cierto. Windows a veces no puede leer un
/// monitor por un instante (el driver se reinicia, la laptop despierta): eso no
/// es un cable desenchufado, y cerrar la proyección la devolvería en negro.
#[derive(Default)]
pub struct Vigia {
    antes: Option<Pantallas>,
    /// Con una duda se vuelve a mirar enseguida.
    pub duda: bool,
}

impl Vigia {
    /// Lo que se leyó (`None` si falló) → lo que hay que avisar, si cambió.
    pub fn mirar(&mut self, ahora: Option<Pantallas>) -> Option<Pantallas> {
        let ahora = ahora?;
        // Que falte un monitor tiene que verse dos veces seguidas. Lo que
        // aparece vale enseguida, y también que Windows duplique: ahí la
        // iglesia estaría viendo el panel.
        let falta = self.antes.as_ref().is_some_and(|a| {
            !(ahora.duplicadas && !a.duplicadas) && a.lista.iter().any(|s| ahora.lista.iter().all(|x| x.id != s.id))
        });
        self.duda = falta && !self.duda;
        if self.duda || self.antes.as_ref() == Some(&ahora) {
            return None;
        }
        self.antes = Some(ahora.clone());
        Some(ahora)
    }
}

/// ¿Es la única copia abierta con esta carpeta de configuración? Si ya hay
/// otra, la trae al frente: dos se pisarían la lista y la portada.
pub fn unica() -> bool {
    // Medir abre la app aunque la del usuario esté abierta.
    std::env::var_os("VERSEBEAM_ARRANQUE").is_some()
        || std::env::var_os(crate::medicion::DONDE).is_some()
        || primera_copia(&carpeta_config().unwrap_or_default())
}

/// Las pantallas conectadas, en píxeles físicos; `None` si no se pudo leer.
pub fn pantallas() -> Option<Pantallas> {
    let lista = display_info::DisplayInfo::all().ok().filter(|l| !l.is_empty())?;
    let panel = monitor_del_panel();
    Some(Pantallas {
        panel: lista.iter().find(|d| Some(manija(d)) == panel).or(lista.iter().find(|d| d.is_primary)).map(|d| d.id),
        lista: lista
            .iter()
            .map(|d| Pantalla { id: d.id, x: d.x, y: d.y, ancho: d.width, alto: d.height, escala: d.scale_factor })
            .collect(),
        duplicadas: duplicadas(),
    })
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::hash::{Hash as _, Hasher as _};
    use windows::Win32::Devices::Display::*;
    use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, ERROR_SUCCESS, GetLastError, HANDLE, HWND, WAIT_OBJECT_0};
    use windows::Win32::Graphics::Gdi::{HMONITOR, MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
    use windows::Win32::System::Threading::{CreateEventW, INFINITE, SetEvent, WaitForSingleObject};
    use windows::Win32::UI::WindowsAndMessaging::{
        ASFW_ANY, AllowSetForegroundWindow, HWND_TOPMOST, SWP_NOACTIVATE, SWP_SHOWWINDOW, SetWindowPos,
    };

    /// El aviso con que otra copia llama a esta. Windows lo cierra al salir.
    static LLAMADO: std::sync::OnceLock<isize> = std::sync::OnceLock::new();

    pub fn primera_copia(carpeta: &std::path::Path) -> bool {
        let mut h = std::hash::DefaultHasher::new();
        carpeta.hash(&mut h);
        let nombre = windows::core::HSTRING::from(format!("Local\\Versebeam-{:016x}", h.finish()));
        // SAFETY: el nombre vive hasta el final; el evento queda abierto
        // mientras dure el proceso, o se avisa a su dueño y este proceso sale.
        unsafe {
            // Si no se puede saber, se abre: peor es no abrir.
            let Ok(aviso) = CreateEventW(None, false, false, &nombre) else { return true };
            if GetLastError() == ERROR_ALREADY_EXISTS {
                // Esta la abrió el operador, así que puede ceder el frente.
                let _ = AllowSetForegroundWindow(ASFW_ANY);
                let _ = SetEvent(aviso);
                return false;
            }
            LLAMADO.get_or_init(|| aviso.0 as isize);
            true
        }
    }

    /// Duerme hasta que otra copia avisa. `false` si no hay a quién esperar.
    pub fn otra_copia() -> bool {
        let Some(aviso) = LLAMADO.get() else { return false };
        // SAFETY: el evento sigue abierto mientras dure el proceso.
        unsafe { WaitForSingleObject(HANDLE(*aviso as *mut _), INFINITE) == WAIT_OBJECT_0 }
    }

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

    /// La página de códigos del proceso: 65001 es UTF-8.
    pub fn pagina_de_codigos() -> u32 {
        // SAFETY: sin punteros.
        unsafe { windows::Win32::Globalization::GetACP() }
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
    pub fn primera_copia(_: &std::path::Path) -> bool {
        true
    }
    pub fn otra_copia() -> bool {
        false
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
    pub fn pagina_de_codigos() -> u32 {
        65001
    }
    pub fn consola() {}
}

pub use win::{consola, extender, otra_copia, pagina_de_codigos, poner_encima};
use win::{duplicadas, manija, monitor_del_panel, primera_copia};

#[cfg(test)]
mod pruebas {
    use super::*;

    fn con(ids: &[u32], duplicadas: bool) -> Option<Pantallas> {
        let una = |id: &u32| Pantalla { id: *id, x: 0, y: 0, ancho: 1920, alto: 1080, escala: 1.0 };
        Some(Pantallas { lista: ids.iter().map(una).collect(), duplicadas, panel: Some(1) })
    }

    /// Un fallo de un instante al leer los monitores cerraba la proyección.
    #[test]
    fn un_monitor_se_da_por_perdido_a_la_segunda() {
        let mut v = Vigia::default();
        assert_eq!(v.mirar(con(&[1, 2], false)), con(&[1, 2], false));
        // Falta una vez, o no se pudo leer: nada.
        assert_eq!(v.mirar(con(&[1], false)), None);
        assert_eq!(v.mirar(con(&[1, 2], false)), None);
        assert_eq!(v.mirar(None), None);
        assert_eq!(v.mirar(con(&[1], false)), None);
        // Falta otra vez seguida: es el cable.
        assert_eq!(v.mirar(con(&[1], false)), con(&[1], false));
        assert_eq!(v.mirar(con(&[1], false)), None);
        // Lo que aparece, y Windows duplicando, valen enseguida.
        assert_eq!(v.mirar(con(&[1, 2], false)), con(&[1, 2], false));
        assert_eq!(v.mirar(con(&[1], true)), con(&[1], true));
        assert_eq!(v.mirar(con(&[1, 2], false)), con(&[1, 2], false));
    }
}
