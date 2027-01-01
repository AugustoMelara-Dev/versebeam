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

/// El lugar de una ventana: x, y, ancho y alto, en las medidas de [`Pantalla`].
pub type Marco = (i32, i32, u32, u32);

fn marco_de(p: &Pantalla) -> Marco {
    (p.x, p.y, p.ancho, p.alto)
}

/// Pone la ventana encima de todo, cubriendo esa pantalla entera.
pub fn poner_encima(raw: u64, p: &Pantalla) -> bool {
    insistir(p, || win::poner(raw, p), || marco(raw))
}

/// La pone, mira cómo quedó y la pone otra vez si no cubre. Al pasar a una
/// pantalla con otra escala, Windows y Tauri le cambian el tamaño después de
/// ponerla; la segunda vez ya está ahí y queda.
fn insistir(p: &Pantalla, poner: impl Fn() -> bool, ver: impl Fn() -> Option<Marco>) -> bool {
    for _ in 0..3 {
        if !poner() {
            return false;
        }
        if ver().is_none_or(|m| m == marco_de(p)) {
            break;
        }
    }
    true
}

/// Si no queda en su lugar, moverla sin parar se vería como un parpadeo.
const MAX_INTENTOS: u8 = 5;

/// Mira que una ventana siga cubriendo su pantalla.
#[derive(Default)]
pub struct Cuidado {
    /// A dónde se la movió, y cuántas veces seguidas sin que quedara.
    intentos: (Marco, u8),
}

impl Cuidado {
    /// `va`: la pantalla que tiene que cubrir; `esta`: dónde está, si se sabe.
    pub fn hay_que_mover(&mut self, va: &Pantalla, esta: Option<Marco>, ahora: &Pantallas) -> bool {
        let (va_a, Some(esta)) = (marco_de(va), esta) else { return false };
        if esta == va_a || self.intentos.0 != va_a {
            self.intentos = (va_a, 0);
        }
        // Si esa pantalla ya no es la misma, a dónde va lo decide el culto: en
        // ese lugar puede estar ahora el panel.
        if esta == va_a || ahora.duplicadas || !ahora.lista.contains(va) || self.intentos.1 == MAX_INTENTOS {
            return false;
        }
        self.intentos.1 += 1;
        true
    }
}

/// ¿Es la única copia abierta con esta carpeta de configuración? Si ya hay
/// otra, la trae al frente: dos se pisarían la lista y la portada.
pub fn unica() -> bool {
    // Medir abre la app aunque la del usuario esté abierta.
    midiendo() || primera_copia(&carpeta_config().unwrap_or_default(), if reabierta().is_some() { 100 } else { 0 })
}

/// Por qué se abrió sola esta copia, en lugar de otra.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reabierta {
    SeCayo,
    /// La otra no llegó a mostrar nada.
    NoAbrio,
}

const REABIERTA: &str = "VERSEBEAM_REABIERTA";

pub fn reabierta() -> Option<Reabierta> {
    static COMO: std::sync::OnceLock<Option<Reabierta>> = std::sync::OnceLock::new();
    *COMO.get_or_init(|| de_la_marca(std::env::var(REABIERTA).ok().as_deref()))
}

fn de_la_marca(marca: Option<&str>) -> Option<Reabierta> {
    marca.map(|m| if m == "no_abrio" { Reabierta::NoAbrio } else { Reabierta::SeCayo })
}

/// Lee la marca y la saca: si no, la heredaría la versión nueva que abre el
/// instalador, y diría que Versebeam falló.
///
/// # Safety
/// Se llama al principio de `main`, antes de crear otros hilos.
pub unsafe fn quitar_marca() {
    reabierta();
    // SAFETY: lo promete quien llama.
    unsafe { std::env::remove_var(REABIERTA) };
}

/// Abre otra copia, que espera a que esta termine de cerrarse.
pub fn reabrir(por: Reabierta) -> std::io::Result<()> {
    let marca = if por == Reabierta::NoAbrio { "no_abrio" } else { "se_cayo" };
    std::process::Command::new(std::env::current_exe()?).env(REABIERTA, marca).spawn().map(|_| ())
}

/// Esta copia la abrió quien mide, que la espera y la corta él.
pub fn midiendo() -> bool {
    std::env::var_os("VERSEBEAM_ARRANQUE").is_some() || std::env::var_os(crate::medicion::DONDE).is_some()
}

/// Termina este proceso aunque algo haya quedado trabado. Todo lo que había que
/// guardar ya tiene que estar en el disco.
pub fn terminar() -> ! {
    // En Windows `exit` espera a las bibliotecas de cada hilo, y una trabada lo
    // deja esperando para siempre.
    #[cfg(windows)]
    win::cortar();
    std::process::exit(0)
}

/// Las pantallas conectadas, en píxeles físicos (en una Mac, en puntos); `None` si no se pudo leer.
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
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use webview2_com::ProcessFailedEventHandler;
    use windows::Win32::Devices::Display::*;
    use windows::Win32::Foundation::{
        CloseHandle, ERROR_ALREADY_EXISTS, ERROR_SUCCESS, GetLastError, HANDLE, HWND, RECT, WAIT_OBJECT_0,
    };
    use windows::Win32::Graphics::Gdi::{HMONITOR, MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
    use windows::Win32::System::Power::{
        ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState,
    };
    use windows::Win32::System::Threading::{
        CreateEventW, GetCurrentProcess, INFINITE, SetEvent, TerminateProcess, WaitForSingleObject,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        ASFW_ANY, AllowSetForegroundWindow, GetWindowRect, HWND_TOPMOST, IsIconic, SW_SHOWNOACTIVATE, SWP_NOACTIVATE,
        SWP_SHOWWINDOW, SetWindowPos, ShowWindow,
    };

    /// El aviso con que otra copia llama a esta. Windows lo cierra al salir.
    static LLAMADO: std::sync::OnceLock<isize> = std::sync::OnceLock::new();

    /// `esperar`: cuántas décimas de segundo se le da a la otra para irse.
    pub fn primera_copia(carpeta: &std::path::Path, esperar: u8) -> bool {
        let mut h = std::hash::DefaultHasher::new();
        carpeta.hash(&mut h);
        let nombre = windows::core::HSTRING::from(format!("Local\\Versebeam-{:016x}", h.finish()));
        // SAFETY: el nombre vive hasta el final; el evento queda abierto
        // mientras dure el proceso, o se avisa a su dueño y este proceso sale.
        unsafe {
            // Si no se puede saber, se abre: peor es no abrir.
            let Ok(aviso) = CreateEventW(None, false, false, &nombre) else { return true };
            if GetLastError() == ERROR_ALREADY_EXISTS {
                if esperar > 0 {
                    let _ = CloseHandle(aviso);
                    std::thread::sleep(std::time::Duration::from_millis(100));
                    return primera_copia(carpeta, esperar - 1);
                }
                // Esta la abrió el operador, así que puede ceder el frente.
                let _ = AllowSetForegroundWindow(ASFW_ANY);
                let _ = SetEvent(aviso);
                return false;
            }
            LLAMADO.get_or_init(|| aviso.0 as isize);
            true
        }
    }

    pub fn cortar() {
        // SAFETY: es la manija de este mismo proceso, que siempre vale.
        let _ = unsafe { TerminateProcess(GetCurrentProcess(), 0) };
    }

    /// Mientras se proyecta, ni la pantalla ni la computadora se duermen.
    /// Windows lo recuerda por hilo: se llama siempre desde el mismo.
    pub fn despierta(si: bool) {
        let que = if si { ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED } else { ES_CONTINUOUS };
        // SAFETY: no recibe memoria; solo cambia cómo se duerme la computadora.
        unsafe { SetThreadExecutionState(que) };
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

    /// En píxeles físicos.
    pub fn poner(raw: u64, p: &Pantalla) -> bool {
        let (v, w, h) = (HWND(raw as *mut _), p.ancho as i32, p.alto as i32);
        // SAFETY: `raw` es el HWND de una ventana de la app.
        unsafe {
            // Minimizada no se puede mover.
            if IsIconic(v).as_bool() {
                let _ = ShowWindow(v, SW_SHOWNOACTIVATE);
            }
            SetWindowPos(v, Some(HWND_TOPMOST), p.x, p.y, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW).is_ok()
        }
    }

    /// Dónde está de verdad.
    pub fn marco(raw: u64) -> Option<Marco> {
        let mut r = RECT::default();
        // SAFETY: `r` vive durante la llamada; una ventana que ya no está da error.
        unsafe { GetWindowRect(HWND(raw as *mut _), &raw mut r) }.ok()?;
        Some((r.left, r.top, (r.right - r.left).cast_unsigned(), (r.bottom - r.top).cast_unsigned()))
    }

    /// Lo que se cayó de WebView2.
    #[derive(Clone, Copy, Debug)]
    pub enum Caida {
        /// El proceso que dibuja esa página: se recarga y vuelve.
        Pagina,
        /// El navegador entero: las ventanas ya no sirven.
        Todo,
    }

    /// Avisa si se cae lo que dibuja esa página. De lo demás (la placa de
    /// video, el sonido) se recupera WebView2 solo.
    pub fn si_se_cae(vista: &ICoreWebView2Controller, avisar: impl Fn(Caida) + 'static) -> bool {
        let atender = ProcessFailedEventHandler::create(Box::new(move |_, que| {
            let mut cual = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
            if let Some(que) = que {
                // SAFETY: `cual` vive durante la llamada.
                unsafe { que.ProcessFailedKind(&raw mut cual)? };
                match cual {
                    COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED => avisar(Caida::Pagina),
                    COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED => avisar(Caida::Todo),
                    _ => {}
                }
            }
            Ok(())
        }));
        let mut turno = 0;
        // SAFETY: se llama desde el hilo de la ventana, con su propia vista viva.
        let r = unsafe {
            vista.CoreWebView2().and_then(|v| {
                // Que la iglesia no vea la página de error del navegador.
                v.Settings()?.SetIsBuiltInErrorPageEnabled(false)?;
                v.add_ProcessFailed(&atender, &raw mut turno)
            })
        };
        r.is_ok()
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

/// En una Mac las pantallas se miden en puntos, y el origen es la esquina de
/// arriba a la izquierda de la principal.
#[cfg(target_os = "macos")]
mod win {
    use super::*;
    use objc2_app_kit::{NSWindow, NSWindowCollectionBehavior};
    use objc2_core_foundation::{CFString, CGPoint, CGRect, CGSize};
    use objc2_core_graphics::*;
    use std::sync::Mutex;

    /// El lugar de una pantalla en un solo número: 0 es la principal.
    fn empacar(x: i32, y: i32) -> u64 {
        (u64::from(x.cast_unsigned()) << 32) | u64::from(y.cast_unsigned())
    }

    /// Dónde empieza la pantalla que tiene el panel.
    pub fn recordar_lugar_del_panel(x: i32, y: i32) {
        recordar_panel(empacar(x, y));
    }

    pub fn manija(d: &display_info::DisplayInfo) -> isize {
        empacar(d.x, d.y).cast_signed() as isize
    }

    pub fn monitor_del_panel() -> Option<isize> {
        Some(PANEL.load(Ordering::Relaxed).cast_signed() as isize)
    }

    /// El sistema ya trae al frente la que estaba abierta.
    pub fn primera_copia(_: &std::path::Path, _: u8) -> bool {
        true
    }
    pub fn otra_copia() -> bool {
        false
    }

    fn conectadas() -> Vec<CGDirectDisplayID> {
        let (mut ids, mut n) = ([0; 32], 0);
        // SAFETY: caben 32 y se dice; `n` recibe cuántas hay.
        let r = unsafe { CGGetOnlineDisplayList(32, ids.as_mut_ptr(), &raw mut n) };
        if r == CGError::Success { ids[..(n as usize).min(32)].to_vec() } else { Vec::new() }
    }

    pub fn duplicadas() -> bool {
        conectadas().into_iter().any(|d| CGDisplayIsInMirrorSet(d))
    }

    pub fn extender() {
        let copias: Vec<_> = conectadas().into_iter().filter(|d| CGDisplayMirrorsDisplay(*d) != 0).collect();
        let mut config: CGDisplayConfigRef = std::ptr::null_mut();
        // SAFETY: `config` la da el sistema, y se termina o se cancela una vez.
        unsafe {
            if copias.is_empty() || CGBeginDisplayConfiguration(&raw mut config) != CGError::Success {
                return;
            }
            // Que copie a la 0 es que no copie a ninguna.
            if copias.iter().all(|d| CGConfigureDisplayMirrorOfDisplay(config, *d, 0) == CGError::Success) {
                CGCompleteDisplayConfiguration(config, CGConfigureOption::Permanently);
            } else {
                CGCancelDisplayConfiguration(config);
            }
        }
    }

    /// La ventana cubre esa pantalla, con el menú y el Dock abajo, en todos los
    /// escritorios. La pantalla completa común abriría un escritorio nuevo, y
    /// las otras pantallas quedarían en negro. Se llama desde el hilo principal.
    pub fn poner(raw: u64, p: &Pantalla) -> bool {
        // SAFETY: quien llama da su propia NSWindow, viva, en el hilo principal.
        let Some(w) = (unsafe { (raw as *const NSWindow).as_ref() }) else { return false };
        // Cocoa cuenta desde abajo de la pantalla principal.
        let alto = CGDisplayBounds(CGMainDisplayID()).size.height;
        let marco = CGRect {
            origin: CGPoint { x: p.x.into(), y: alto - f64::from(p.y) - f64::from(p.alto) },
            size: CGSize { width: p.ancho.into(), height: p.alto.into() },
        };
        /// El nivel de los protectores de pantalla: arriba del menú y del Dock.
        const ARRIBA: isize = 1000;
        w.setLevel(ARRIBA);
        w.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::IgnoresCycle,
        );
        // «Ocultar Versebeam» no puede dejar a la iglesia mirando el escritorio.
        w.setCanHide(false);
        w.setFrame_display(marco, true);
        w.orderFrontRegardless();
        true
    }

    /// Dónde está de verdad. Se llama desde el hilo principal.
    pub fn marco(raw: u64) -> Option<Marco> {
        // SAFETY: quien llama da su propia NSWindow, viva, en el hilo principal.
        let m = unsafe { (raw as *const NSWindow).as_ref() }?.frame();
        let alto = CGDisplayBounds(CGMainDisplayID()).size.height;
        let y = alto - m.origin.y - m.size.height;
        let [x, y, w, h] = [m.origin.x, y, m.size.width, m.size.height].map(|n| n.round() as i32);
        Some((x, y, w.cast_unsigned(), h.cast_unsigned()))
    }

    #[link(name = "IOKit", kind = "framework")]
    unsafe extern "C" {
        fn IOPMAssertionCreateWithName(tipo: &CFString, nivel: u32, nombre: &CFString, id: *mut u32) -> i32;
        fn IOPMAssertionRelease(id: u32) -> i32;
    }

    pub fn despierta(si: bool) {
        static PEDIDO: Mutex<Option<u32>> = Mutex::new(None);
        let mut pedido = PEDIDO.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        match *pedido {
            None if si => {
                let mut id = 0;
                let (tipo, nombre) = ("PreventUserIdleDisplaySleep", "Versebeam");
                // SAFETY: los textos viven hasta el final de la llamada; 255 es
                // el nivel que enciende el pedido.
                let r = unsafe {
                    IOPMAssertionCreateWithName(
                        &CFString::from_str(tipo),
                        255,
                        &CFString::from_str(nombre),
                        &raw mut id,
                    )
                };
                *pedido = (r == 0).then_some(id);
            }
            Some(id) if !si => {
                // SAFETY: es el pedido de arriba, y se suelta una vez.
                unsafe { IOPMAssertionRelease(id) };
                *pedido = None;
            }
            _ => {}
        }
    }

    pub fn pagina_de_codigos() -> u32 {
        65001
    }
    pub fn consola() {}
}

#[cfg(target_os = "macos")]
pub use win::recordar_lugar_del_panel;

#[cfg(not(any(windows, target_os = "macos")))]
mod win {
    use super::*;

    pub fn manija(d: &display_info::DisplayInfo) -> isize {
        d.id as isize
    }
    pub fn primera_copia(_: &std::path::Path, _: u8) -> bool {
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
    pub fn poner(_: u64, _: &Pantalla) -> bool {
        false
    }
    pub fn marco(_: u64) -> Option<Marco> {
        None
    }
    pub fn extender() {}
    pub fn despierta(_: bool) {}
    pub fn pagina_de_codigos() -> u32 {
        65001
    }
    pub fn consola() {}
}

#[cfg(windows)]
pub use win::{Caida, si_se_cae};
pub use win::{consola, despierta, extender, marco, otra_copia, pagina_de_codigos};
use win::{duplicadas, manija, monitor_del_panel, primera_copia};

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::cell::Cell;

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

    /// La laptop a 125 % y el proyector a 100 %: al cruzar, Windows achica la
    /// ventana después de ponerla. Así quedaba, con el escritorio a la vista.
    #[test]
    fn cubre_el_proyector_aunque_tenga_otra_escala() {
        let p = Pantalla { id: 2, x: 1920, y: 0, ancho: 1920, alto: 1080, escala: 1.0 };
        let (esta, escala, veces) = (Cell::new((0, 0, 800, 600)), Cell::new(1.25), Cell::new(0));
        let poner = || {
            veces.set(veces.get() + 1);
            let k = 1.0 / escala.replace(1.0);
            esta.set((p.x, p.y, (1920.0 * k) as u32, (1080.0 * k) as u32));
            true
        };
        assert!(insistir(&p, poner, || Some(esta.get())));
        assert_eq!((esta.get(), veces.get()), (marco_de(&p), 2));
        // Ya está en su pantalla: una sola vez, sin parpadeo.
        assert!(insistir(&p, poner, || Some(esta.get())));
        assert_eq!(veces.get(), 3);
        // Si no hay caso, no se queda ahí para siempre.
        let veces = Cell::new(0);
        let poner = || {
            veces.set(veces.get() + 1);
            true
        };
        insistir(&p, poner, || Some((0, 0, 1, 1)));
        assert_eq!(veces.get(), 3);
        assert!(!insistir(&p, || false, || None), "no se pudo poner");
    }

    /// Abrirse de nuevo porque no aparecía no es haber fallado en el culto.
    #[test]
    fn se_sabe_por_que_se_abrio_sola() {
        assert_eq!(de_la_marca(None), None);
        assert_eq!(de_la_marca(Some("no_abrio")), Some(Reabierta::NoAbrio));
        // «1» la dejaba la 1.0.
        assert_eq!(de_la_marca(Some("1")), Some(Reabierta::SeCayo));
    }

    #[test]
    fn la_ventana_que_se_corre_vuelve_a_su_lugar() {
        let dos = con(&[1, 2], false).unwrap();
        let va = dos.lista[1].clone();
        let (bien, mal) = (Some(marco_de(&va)), Some((0, 0, 1536, 864)));
        let mut c = Cuidado::default();
        assert!(!c.hay_que_mover(&va, bien, &dos), "ya está: no se toca");
        assert!(!c.hay_que_mover(&va, None, &dos), "no se sabe dónde está");
        assert!(c.hay_que_mover(&va, mal, &dos));
        assert!(!c.hay_que_mover(&va, bien, &dos));
        // Esa pantalla ya no está, cambió de medida o muestra el panel: a dónde
        // va lo decide el culto, y mientras tanto no tapa otra cosa.
        assert!(!c.hay_que_mover(&va, mal, &con(&[1], false).unwrap()));
        assert!(!c.hay_que_mover(&va, mal, &con(&[1, 2], true).unwrap()));
        let otra = Pantalla { ancho: 1280, alto: 720, ..va.clone() };
        assert!(!c.hay_que_mover(&otra, mal, &dos));
        // Sin caso, se deja de probar: si no, parpadea todo el culto.
        let movidas = (0..50).filter(|_| c.hay_que_mover(&va, mal, &dos)).count();
        assert_eq!(movidas, 5);
        // Si cambió la pantalla, o volvió a estar bien, se empieza de nuevo.
        let cambiada = Pantallas { lista: vec![otra.clone()], ..dos.clone() };
        assert!(c.hay_que_mover(&otra, mal, &cambiada));
        assert!(!c.hay_que_mover(&va, bien, &dos));
        assert!(c.hay_que_mover(&va, mal, &dos));
    }
}
