//! Todo lo que depende del sistema operativo: pantallas, ventanas, archivos.

pub mod oido;

use crate::app::Msj;
use crate::canciones::Traidas;
use crate::imagen::{Foto, Logo};
use iced::futures::{SinkExt, Stream, channel::mpsc};
use iced::{Point, Task, window};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use versebeam_core::cancion::{self, Cancion, Item};
use versebeam_core::cita::citas_en;
use versebeam_core::estado::{MAX_LISTA, revisar_iglesia};
use versebeam_core::textos::{t, tf};
use versebeam_core::{
    Biblia,
    estado::{Estado, Iglesia, Mensaje, Pantalla, Pantallas, Propio},
    iglesia::Paquete,
    preferencias::Preferencias,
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

/// Mira las pantallas cada medio segundo y avisa cuando cambian.
pub fn vigilar_pantallas() -> impl Stream<Item = Msj> {
    iced::stream::channel(4, async |mut tx: mpsc::Sender<Msj>| {
        let (enviar, mut recibir) = mpsc::unbounded();
        std::thread::spawn(move || {
            let mut vigia = Vigia::default();
            loop {
                if let Some(p) = vigia.mirar(pantallas())
                    && enviar.unbounded_send(p).is_err()
                {
                    return;
                }
                // Con una duda se vuelve a mirar enseguida.
                std::thread::sleep(Duration::from_millis(if vigia.duda { 150 } else { 500 }));
            }
        });
        while let Some(p) = iced::futures::StreamExt::next(&mut recibir).await {
            if tx.send(Msj::Estado(Mensaje::Pantallas(p))).await.is_err() {
                return;
            }
        }
    })
}

/// Decide qué cambio de pantallas es cierto. Windows a veces no puede leer un
/// monitor por un instante (el driver se reinicia, la laptop despierta): eso no
/// es un cable desenchufado, y cerrar la proyección la devolvería en negro.
#[derive(Default)]
struct Vigia {
    antes: Option<Pantallas>,
    duda: bool,
}

impl Vigia {
    /// Lo que se leyó (`None` si falló) → lo que hay que avisar, si cambió.
    fn mirar(&mut self, ahora: Option<Pantallas>) -> Option<Pantallas> {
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
    // Medir el arranque abre la app con la del usuario abierta.
    std::env::var_os("VERSEBEAM_ARRANQUE").is_some() || primera_copia(&carpeta_config().unwrap_or_default())
}

/// Espera a que se abra otra copia: es el operador buscando esta ventana.
pub fn esperar_otra_copia() -> impl Stream<Item = Msj> {
    iced::stream::channel(1, async |mut tx: mpsc::Sender<Msj>| {
        let (enviar, mut recibir) = mpsc::unbounded();
        std::thread::spawn(move || {
            while otra_copia() {
                if enviar.unbounded_send(()).is_err() {
                    return;
                }
            }
        });
        while iced::futures::StreamExt::next(&mut recibir).await.is_some() {
            if tx.send(Msj::AlFrente).await.is_err() {
                return;
            }
        }
    })
}

/// Las pantallas conectadas, en píxeles físicos; `None` si no se pudo leer.
fn pantallas() -> Option<Pantallas> {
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

/// Lee una Biblia y deja lista la búsqueda por palabras. Tarda: va en otro hilo.
fn leer_biblia(datos: &[u8]) -> Result<Arc<Biblia>, String> {
    let b = Biblia::leer(datos)?;
    b.indice();
    Ok(Arc::new(b))
}

/// La segunda versión que se usó la última vez.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SegundaGuardada {
    pub ruta: PathBuf,
    /// Se estaba usando como primera (Ctrl B).
    pub primera: bool,
    /// Salían las dos a la vez.
    pub doble: bool,
}

/// La segunda versión de la última vez: la copia que guarda la app o, si no
/// está, el archivo que se eligió. `Err` lleva el nombre del que no se pudo leer.
pub fn segunda_guardada() -> Option<Result<(SegundaGuardada, Arc<Biblia>), String>> {
    let dir = carpeta_config()?;
    let texto = std::fs::read_to_string(dir.join("segunda.txt")).ok()?;
    let mut renglones = texto.lines();
    let ruta = PathBuf::from(renglones.next()?);
    let como = renglones.next().unwrap_or_default();
    let g = SegundaGuardada { ruta, primera: como.contains("primera"), doble: como.contains("doble") };
    let leer = |r: &std::path::Path| {
        let datos = std::fs::read(r).ok()?;
        leer_biblia(&datos).ok().map(|b| (b, datos))
    };
    let b = leer(&dir.join(COPIA_SEGUNDA)).map(|(b, _)| b).or_else(|| {
        // Guardada por una versión que no copiaba, o se perdió la copia.
        let (b, datos) = leer(&g.ruta)?;
        copiar_segunda(&datos);
        Some(b)
    });
    let nombre = g.ruta.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    Some(b.map(|b| (g, b)).ok_or(nombre))
}

/// La copia de la segunda versión: el archivo elegido puede estar en una
/// memoria USB que mañana no está.
const COPIA_SEGUNDA: &str = "segunda-biblia.txt";

/// Si no se puede copiar no queda la de antes: sería otra Biblia.
pub fn copiar_segunda(datos: &[u8]) {
    let Ok(dir) = carpeta_lista() else { return };
    let copia = dir.join(COPIA_SEGUNDA);
    if escribir(&[(copia.clone(), datos.to_vec())]).is_err() {
        let _ = std::fs::remove_file(copia);
    }
}

pub fn leer_segunda() -> Task<Msj> {
    Task::perform(en_otro_hilo(segunda_guardada), |r| match r.flatten() {
        Some(Ok((g, b))) => Msj::SegundaGuardada(g, b),
        Some(Err(nombre)) => Msj::SegundaPerdida(nombre),
        None => Msj::Nada,
    })
}

pub fn guardar_segunda(g: Option<&SegundaGuardada>) -> Result<(), String> {
    let dir = carpeta_lista()?;
    let ruta = dir.join("segunda.txt");
    match g {
        Some(g) => {
            let como =
                [(g.primera, "primera"), (g.doble, "doble")].iter().filter(|x| x.0).map(|x| x.1).collect::<Vec<_>>();
            escribir(&[(ruta, format!("{}\n{}\n", g.ruta.display(), como.join(" ")).into_bytes())])
        }
        None => match std::fs::remove_file(ruta) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => {
                let _ = std::fs::remove_file(dir.join(COPIA_SEGUNDA));
                Ok(())
            }
        },
    }
}

/// Donde quedan las canciones de la iglesia.
const CANCIONES: &str = "canciones.txt";

/// Las canciones guardadas, y qué avisar si alguna no se entendió. Que no haya
/// ninguna no es un error; que haya y no se puedan leer, sí: no hay que pisarlas.
pub fn leer_canciones() -> Result<(Vec<Arc<Cancion>>, Option<String>), String> {
    let Some(dir) = carpeta_config() else { return Ok(Default::default()) };
    let ruta = dir.join(CANCIONES);
    let datos = match std::fs::read(&ruta) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Default::default()),
        r => r.map_err(|e| e.to_string())?,
    };
    let texto = std::str::from_utf8(&datos).map_err(|_| t("error.no_canciones"))?;
    let (canciones, malas) = cancion::de_texto(texto).ok_or(t("error.no_canciones"))?;
    if malas == 0 {
        return Ok((canciones, None));
    }
    // Al guardar se perderían las que no se entendieron: antes, una copia.
    let copia = (1..100)
        .map(|n| dir.join(format!("canciones-sin-leer-{n}.txt")))
        .find(|c| !c.exists() || std::fs::read(c).is_ok_and(|d| d == datos))
        .ok_or(t("error.no_canciones"))?;
    if !copia.exists() {
        escribir(&[(copia.clone(), datos)])?;
    }
    Ok((canciones, Some(tf("canciones.rotas", &[&malas, &copia.display()]))))
}

fn de_canciones(dir: &std::path::Path, c: &[Arc<Cancion>]) -> (PathBuf, Vec<u8>) {
    (dir.join(CANCIONES), cancion::a_texto(c).into_bytes())
}

pub fn guardar_canciones(c: &[Arc<Cancion>]) -> Result<(), String> {
    escribir(&[de_canciones(&carpeta_lista()?, c)])
}

/// Lee letras de archivos de texto, una canción en cada uno. También sirve el
/// archivo de canciones de otra computadora.
pub fn traer_canciones(rutas: &[PathBuf]) -> Traidas {
    let mut x = Traidas::default();
    for r in rutas {
        let nombre = |n: Option<&std::ffi::OsStr>| n.unwrap_or_default().to_string_lossy().into_owned();
        // Una letra pesa unos pocos KB; 32 MB alcanzan para miles juntas.
        let leida = std::fs::metadata(r)
            .and_then(
                |m| if m.len() > 32 << 20 { Err(std::io::ErrorKind::FileTooLarge.into()) } else { std::fs::read(r) },
            )
            .map_err(|_| t("error.leer").to_owned())
            .and_then(|datos| {
                let texto = cancion::texto_de_archivo(&datos);
                match cancion::de_texto(&texto) {
                    Some((_, malas)) if malas > 0 => Err(t("error.canciones_rotas").to_owned()),
                    Some((c, _)) => Ok(c),
                    None => Cancion::de_archivo(&nombre(r.file_stem()), &texto).map(|c| vec![Arc::new(c)]),
                }
            });
        match leida {
            Ok(c) => x.canciones.extend(c),
            Err(e) => x.fallidas.push((nombre(r.file_name()), e)),
        }
    }
    x
}

pub fn elegir_canciones() -> Task<Msj> {
    Task::future(async {
        let archivos = rfd::AsyncFileDialog::new()
            .set_title(t("dialogo.canciones"))
            .add_filter(t("dialogo.texto_filtro"), &["txt"])
            .pick_files()
            .await;
        let Some(archivos) = archivos else { return Msj::Nada };
        let rutas: Vec<PathBuf> = archivos.iter().map(|a| a.path().to_path_buf()).collect();
        en_otro_hilo(move || Msj::CancionesTraidas(traer_canciones(&rutas))).await.unwrap_or(Msj::Nada)
    })
}

/// La lista del culto, una cita o canción por renglón. Que no haya ninguna no es un
/// error; que haya una y no se pueda leer, sí: no hay que pisarla.
pub fn leer_lista(biblia: &Biblia) -> Result<Vec<Item>, String> {
    let Some(dir) = carpeta_config() else { return Ok(Vec::new()) };
    let texto = match std::fs::read_to_string(dir.join("lista.txt")) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        r => r.map_err(|e| e.to_string())?,
    };
    // Sin los números es de una versión anterior, o escrita a mano.
    let citas = |r: &str| match Item::de_renglon(r) {
        Some(i) => vec![i],
        None => citas_en(r, biblia).into_iter().map(Item::Pasaje).collect(),
    };
    Ok(texto.lines().flat_map(citas).take(MAX_LISTA).collect())
}

pub fn guardar_lista(lista: &[Item]) -> Result<(), String> {
    let texto: String = lista.iter().map(|p| p.renglon() + "\n").collect();
    escribir(&[(carpeta_lista()?.join("lista.txt"), texto.into_bytes())])
}

/// Abre el diálogo para elegir la segunda versión y la lee.
pub fn elegir_segunda() -> Task<Msj> {
    elegir_archivo_de_biblia(|ruta, datos| {
        let b = leer_biblia(datos);
        if b.is_ok() {
            copiar_segunda(datos);
        }
        Msj::SegundaElegida(ruta, b)
    })
}

/// Abre el diálogo para elegir una Biblia y la lee.
pub fn elegir_biblia() -> Task<Msj> {
    elegir_archivo_de_biblia(|_, datos| Msj::Estado(Mensaje::BibliaLeida(leer_biblia(datos))))
}

fn elegir_archivo_de_biblia(listo: fn(PathBuf, &[u8]) -> Msj) -> Task<Msj> {
    Task::future(async move {
        let archivo = rfd::AsyncFileDialog::new()
            .set_title(t("dialogo.biblia"))
            .add_filter(t("dialogo.biblia_filtro"), &["xml", "usfx", "txt"])
            .pick_file()
            .await;
        match archivo {
            None => Msj::Nada,
            Some(a) => {
                let (ruta, datos) = (a.path().to_owned(), a.read().await);
                en_otro_hilo(move || listo(ruta, &datos)).await.unwrap_or(Msj::Nada)
            }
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

pub use win::{consola, extender, pagina_de_codigos};
use win::{duplicadas, manija, monitor_del_panel, otra_copia, poner_encima, primera_copia};

/// Carpeta donde esta computadora guarda la portada (`%APPDATA%\Versebeam`).
fn carpeta_config() -> Option<PathBuf> {
    let base = std::env::var_os("VERSEBEAM_CONFIG")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("Versebeam")))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".versebeam")))?;
    Some(base)
}

/// Preferencias guardadas; si no hay o no se entienden, las de siempre.
pub fn leer_preferencias() -> Preferencias {
    carpeta_config()
        .and_then(|d| std::fs::read_to_string(d.join("preferencias.txt")).ok())
        .map_or_else(Preferencias::default, |t| Preferencias::de_texto(&t))
}

/// Escribe varios archivos sin pisar ninguno hasta que todos estén enteros en
/// el disco: si falta lugar o se corta la luz, queda lo de antes.
fn escribir(archivos: &[(PathBuf, Vec<u8>)]) -> Result<(), String> {
    use std::io::Write as _;
    let nuevo = |r: &PathBuf| r.with_added_extension("nuevo");
    let r = (|| {
        for (ruta, datos) in archivos {
            let mut f = std::fs::File::create(nuevo(ruta))?;
            f.write_all(datos)?;
            f.sync_all()?;
        }
        archivos.iter().try_for_each(|(ruta, _)| std::fs::rename(nuevo(ruta), ruta))
    })();
    r.map_err(|e: std::io::Error| {
        for (ruta, _) in archivos {
            let _ = std::fs::remove_file(nuevo(ruta));
        }
        e.to_string()
    })
}

fn carpeta_lista() -> Result<PathBuf, String> {
    let dir = carpeta_config().ok_or(t("error.sin_carpeta"))?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

fn de_preferencias(dir: &std::path::Path, p: &Preferencias) -> (PathBuf, Vec<u8>) {
    (dir.join("preferencias.txt"), p.a_texto().into_bytes())
}

pub fn guardar_preferencias(p: &Preferencias) -> Result<(), String> {
    escribir(&[de_preferencias(&carpeta_lista()?, p)])
}

/// Lee la portada guardada: nombre, ciudad y, si hay, la ruta del logo.
pub fn leer_iglesia() -> Option<(Iglesia, Option<PathBuf>)> {
    let dir = carpeta_config()?;
    let texto = std::fs::read_to_string(dir.join("portada.txt")).ok()?;
    let iglesia = iglesia_de_texto(&texto)?;
    let logo = logos(&dir).into_iter().find(|r| r.exists());
    Some((iglesia, logo))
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
    // Escrita a mano, también pasa por las reglas del formulario.
    (!i.nombre.is_empty()).then_some(i).and_then(|i| revisar_iglesia(&i).ok()).map(|(i, _)| i)
}

/// Guarda la portada y copia el logo elegido. Devuelve dónde quedó el logo.
pub fn guardar_iglesia(i: &Iglesia, logo: Option<&std::path::Path>) -> Result<Option<PathBuf>, String> {
    let dir = carpeta_lista()?;
    let (archivos, queda) = de_iglesia(&dir, i, logo.map(|r| (r, None)))?;
    escribir(&archivos)?;
    quitar_otros_logos(&dir, queda.as_ref());
    Ok(queda)
}

type Archivos = Vec<(PathBuf, Vec<u8>)>;

/// Lo que hay que escribir para guardar la portada, y dónde queda el logo.
/// `datos`: el logo que ya se leyó (si no, se lee de su ruta).
fn de_iglesia(
    dir: &std::path::Path,
    i: &Iglesia,
    logo: Option<(&std::path::Path, Option<&[u8]>)>,
) -> Result<(Archivos, Option<PathBuf>), String> {
    let mut archivos = Archivos::new();
    let queda = match logo {
        Some((r, None)) if logos(dir).iter().any(|v| v == r) => Some(r.to_path_buf()),
        Some((r, datos)) => {
            let datos = datos.map_or_else(|| std::fs::read(r).map_err(|_| t("error.leer")), |d| Ok(d.to_vec()))?;
            let (datos, ext) = crate::imagen::para_guardar(datos)?;
            let destino = dir.join(format!("logo.{ext}"));
            archivos.push((destino.clone(), datos));
            Some(destino)
        }
        None => None,
    };
    let limpio = |t: &str| t.replace(['\t', '\n', '\r'], " ");
    let texto = format!("nombre\t{}\nciudad\t{}\n", limpio(&i.nombre), limpio(&i.ciudad));
    archivos.push((dir.join("portada.txt"), texto.into_bytes()));
    Ok((archivos, queda))
}

fn logos(dir: &std::path::Path) -> [PathBuf; 2] {
    ["logo.png", "logo.svg"].map(|n| dir.join(n))
}

fn quitar_otros_logos(dir: &std::path::Path, queda: Option<&PathBuf>) {
    for v in logos(dir).iter().filter(|v| Some(*v) != queda) {
        let _ = std::fs::remove_file(v);
    }
}

// ─────────────────────────── Versiones nuevas ───────────────────────────
//
// La única conexión a internet de la app: al abrir, si el operador no la
// apagó y no se está presentando, pregunta a las Releases de GitHub si hay
// una versión nueva. No manda nada sobre quién la usa.

/// Dónde están las versiones publicadas.
pub const REPOSITORIO: &str = "https://github.com/AugustoMelara-Dev/versebeam";

/// Con `VERSEBEAM_ACTUALIZAR_DE=carpeta` se usa una carpeta local (para probar
/// el ciclo sin internet).
fn administrador() -> Option<velopack::UpdateManager> {
    let r = match std::env::var_os("VERSEBEAM_ACTUALIZAR_DE") {
        Some(dir) => velopack::UpdateManager::new(velopack::sources::FileSource::new(dir), None, None),
        None => {
            velopack::UpdateManager::new(velopack::sources::GithubSource::new(REPOSITORIO, None, false), None, None)
        }
    };
    // Falla si la app no está instalada (portable o compilada a mano): nada.
    r.ok()
}

/// Busca en segundo plano. Sin internet, sin instalación o al día: `None`.
pub fn buscar_novedades() -> Task<Msj> {
    Task::perform(
        async {
            let (tx, rx) = iced::futures::channel::oneshot::channel();
            std::thread::spawn(move || {
                let v = administrador().and_then(|m| match m.check_for_updates() {
                    Ok(velopack::UpdateCheck::UpdateAvailable(u)) => Some(u.TargetFullRelease.Version.clone()),
                    _ => None,
                });
                let _ = tx.send(v);
            });
            rx.await.ok().flatten()
        },
        |v| Msj::Estado(Mensaje::Novedad(v)),
    )
}

/// Una versión nueva en el disco, lista para instalar.
#[derive(Clone)]
pub struct Bajada(velopack::VelopackAsset);

impl std::fmt::Debug for Bajada {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Bajada({})", self.0.Version)
    }
}

/// Cierra la app, instala lo bajado y la vuelve a abrir. Solo vuelve si falla.
pub fn instalar(b: &Bajada) -> Result<(), String> {
    administrador().ok_or(t("error.no_instalada"))?.apply_updates_and_restart(&b.0).map_err(|e| e.to_string())
}

/// Baja la versión nueva, sin instalarla. Si algo falla, avisa y sigue todo
/// como estaba.
pub fn bajar_version() -> Task<Msj> {
    Task::perform(
        async {
            let (tx, rx) = iced::futures::channel::oneshot::channel();
            std::thread::spawn(move || {
                let r = (|| {
                    let m = administrador().ok_or(t("error.no_instalada"))?;
                    let velopack::UpdateCheck::UpdateAvailable(u) = m.check_for_updates().map_err(|e| e.to_string())?
                    else {
                        return Err(t("error.sin_version").to_owned());
                    };
                    m.download_updates(&u, None).map_err(|e| e.to_string())?;
                    Ok(Bajada(u.TargetFullRelease))
                })();
                let _ = tx.send(r);
            });
            rx.await.unwrap_or_else(|_| Err(t("error.descarga").to_owned()))
        },
        Msj::Bajada,
    )
}

/// `versebeam --actualizar`: busca, baja e instala la versión nueva sin abrir
/// el panel ni reiniciar. La instalación termina cuando este proceso sale.
pub fn actualizar_sin_abrir() -> Result<Option<String>, String> {
    let m = administrador().ok_or(t("error.no_instalada"))?;
    match m.check_for_updates().map_err(|e| e.to_string())? {
        velopack::UpdateCheck::UpdateAvailable(u) => {
            m.download_updates(&u, None).map_err(|e| e.to_string())?;
            m.wait_exit_then_apply_updates(&u.TargetFullRelease, true, false, Vec::<String>::new())
                .map_err(|e| e.to_string())?;
            Ok(Some(u.TargetFullRelease.Version.clone()))
        }
        _ => Ok(None),
    }
}

/// La versión que se usó la última vez (y se anota la de ahora). La primera
/// vez, o con una versión vieja que no la anotaba, `None`.
pub fn version_anterior() -> Option<String> {
    let dir = carpeta_config()?;
    let archivo = dir.join("version.txt");
    let antes = std::fs::read_to_string(&archivo).ok().map(|t| t.trim().to_owned());
    let ahora = env!("CARGO_PKG_VERSION");
    if antes.as_deref() != Some(ahora) && std::fs::create_dir_all(&dir).is_ok() {
        let _ = std::fs::write(&archivo, ahora);
    }
    antes
}

/// El idioma de la interfaz: `VERSEBEAM_IDIOMA` o el de Windows. El español
/// y sus variantes, en español; cualquier otro, en inglés.
pub fn elegir_idioma() {
    let codigo = std::env::var("VERSEBEAM_IDIOMA").ok().or_else(sys_locale::get_locale).unwrap_or_default();
    versebeam_core::textos::elegir(&codigo);
}

/// Nunca se usó la app en esta computadora: no hay portada ni preferencias.
pub fn primera_vez() -> bool {
    carpeta_config().is_some_and(|d| !d.join("portada.txt").exists() && !d.join("preferencias.txt").exists())
}

/// Guarda en un solo archivo la portada, el logo y las preferencias.
pub fn exportar(ruta: &std::path::Path, e: &Estado, logo: Option<&Logo>, foto: Option<&Foto>) -> Result<(), String> {
    let logo = match logo {
        Some(l) => {
            let ext = if l.ruta.extension().is_some_and(|x| x.eq_ignore_ascii_case("svg")) { "svg" } else { "png" };
            Some((std::fs::read(&l.ruta).map_err(|e| e.to_string())?, ext.to_owned()))
        }
        None => None,
    };
    let paquete = Paquete {
        iglesia: e.iglesia.clone(),
        preferencias: e.preferencias(),
        logo,
        foto: foto.map(|f| f.datos.to_vec()),
        canciones: e.canciones.clone(),
    };
    foto_completa(&paquete)?;
    escribir(&[(ruta.to_path_buf(), paquete.a_texto().into_bytes())])
}

/// La foto que nombran las preferencias tiene que venir, y ser esa.
fn foto_completa(p: &Paquete) -> Result<Option<Foto>, String> {
    let foto = p.foto.clone().map(Foto::de).transpose()?;
    match p.preferencias.propio {
        Some(Propio::Foto(h)) if foto.as_ref().is_none_or(|f| f.huella != h) => Err(t("error.foto_falta").to_owned()),
        _ => Ok(foto),
    }
}

/// Lo que trajo un archivo exportado, ya guardado en esta computadora.
pub struct Importado {
    pub paquete: Paquete,
    pub logo: Option<PathBuf>,
    pub foto: Option<Foto>,
    /// Cuántas canciones de acá cambiaron por las del archivo, y dónde quedó
    /// la copia de las de antes.
    pub reemplazadas: Option<(usize, PathBuf)>,
}

/// Lee un archivo exportado y lo deja guardado en esta computadora: o entra
/// todo, o no cambia nada.
pub fn importar(ruta: &std::path::Path) -> Result<Importado, String> {
    let texto = std::fs::read_to_string(ruta).map_err(|_| t("error.leer").to_owned())?;
    // El Bloc de notas puede guardar con BOM.
    let paquete = Paquete::de_texto(texto.trim_start_matches('\u{feff}'))?;
    let foto = foto_completa(&paquete)?;
    // La portada pasa por las mismas reglas que el formulario: lo que no se
    // puede dibujar no se importa, y lo largo se guarda acortado.
    let iglesia = paquete.iglesia.as_ref().map(revisar_iglesia).transpose()?.map(|(i, _)| i);
    let dir = carpeta_lista()?;
    let mut archivos = Archivos::new();
    let mut logo = None;
    let mut reemplazadas = None;
    if let Some(i) = &iglesia {
        let elegido = paquete.logo.as_ref().map(|(bytes, _)| (ruta, Some(bytes.as_slice())));
        (archivos, logo) = de_iglesia(&dir, i, elegido)?;
    }
    if let Some(f) = &foto {
        archivos.push((ruta_foto(&dir, f.huella), f.datos.to_vec()));
    }
    if !paquete.canciones.is_empty() {
        // Se suman a las de esta computadora; con el mismo título, queda la
        // del archivo.
        let (mut canciones, _) = leer_canciones()?;
        let otra = |c: &&Arc<Cancion>| {
            let nueva = paquete.canciones.binary_search_by(|n| n.clave().cmp(c.clave()));
            nueva.is_ok_and(|i| paquete.canciones[i] != **c)
        };
        let cambian = canciones.iter().filter(otra).count();
        if cambian > 0 {
            // Acá podían estar corregidas: quedan en una copia.
            let copia = (1..1000).map(|n| dir.join(format!("canciones-de-antes-{n}.txt"))).find(|c| !c.exists());
            let copia = copia.ok_or(t("error.leer"))?;
            archivos.push((copia.clone(), cancion::a_texto(&canciones).into_bytes()));
            reemplazadas = Some((cambian, copia));
        }
        cancion::sumar(&mut canciones, paquete.canciones.clone());
        archivos.push(de_canciones(&dir, &canciones));
    }
    archivos.push(de_preferencias(&dir, &paquete.preferencias));
    escribir(&archivos)?;
    if iglesia.is_some() {
        quitar_otros_logos(&dir, logo.as_ref());
    }
    Ok(Importado { paquete, logo, foto, reemplazadas })
}

pub fn elegir_donde_exportar() -> Task<Msj> {
    Task::future(async {
        let archivo = rfd::AsyncFileDialog::new()
            .set_title(t("dialogo.exportar"))
            .set_file_name("versebeam.config")
            .add_filter(t("dialogo.config_filtro"), &["config"])
            .save_file()
            .await;
        Msj::Exportado(archivo.map(|a| a.path().to_path_buf()))
    })
}

pub fn elegir_que_importar() -> Task<Msj> {
    Task::future(async {
        let archivo = rfd::AsyncFileDialog::new()
            .set_title(t("dialogo.importar"))
            .add_filter(t("dialogo.config_filtro"), &["config"])
            .pick_file()
            .await;
        Msj::Importado(archivo.map(|a| a.path().to_path_buf()))
    })
}

/// Diálogo para elegir el logo de la iglesia.
pub fn elegir_logo() -> Task<Msj> {
    Task::future(async {
        let archivo = rfd::AsyncFileDialog::new()
            .set_title(t("dialogo.logo"))
            .add_filter(t("dialogo.imagen_filtro"), &crate::imagen::EXTENSIONES)
            .pick_file()
            .await;
        let Some(a) = archivo else { return Msj::Nada };
        let ruta = a.path().to_path_buf();
        en_otro_hilo(move || Msj::logo_elegido(ruta)).await.unwrap_or(Msj::Nada)
    })
}

/// Cada foto de fondo se guarda con su huella en el nombre: la de antes sigue
/// ahí hasta que las preferencias nombran a la nueva.
fn ruta_foto(dir: &std::path::Path, huella: u64) -> PathBuf {
    dir.join(format!("fondo-{huella:016x}.jpg"))
}

pub fn guardar_foto(f: &Foto) -> Result<(), String> {
    escribir(&[(ruta_foto(&carpeta_lista()?, f.huella), f.datos.to_vec())])
}

/// Borra las fotos que las preferencias guardadas ya no nombran.
pub fn quitar_otras_fotos(propio: Option<Propio>) {
    let Some(dir) = carpeta_config() else { return };
    let queda = if let Some(Propio::Foto(h)) = propio { Some(ruta_foto(&dir, h)) } else { None };
    for f in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
        let nombre = f.file_name();
        let nombre = nombre.to_string_lossy();
        let huella = nombre.strip_prefix("fondo-").and_then(|n| n.strip_suffix(".jpg"));
        if huella.is_some_and(|h| h.len() == 16) && Some(f.path()) != queda {
            let _ = std::fs::remove_file(f.path());
        }
    }
}

/// La foto que nombran las preferencias, si está y es esa.
pub fn foto_guardada() -> Option<Foto> {
    let Some(Propio::Foto(h)) = leer_preferencias().propio else { return None };
    let datos = std::fs::read(ruta_foto(&carpeta_config()?, h)).ok()?;
    Foto::de(datos).ok().filter(|f| f.huella == h)
}

/// Corre algo lento en otro hilo.
async fn en_otro_hilo<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (tx, rx) = iced::futures::channel::oneshot::channel();
    std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx.await.ok()
}

/// Al abrir: la foto se lee aparte, el panel no la espera.
pub fn leer_foto() -> Task<Msj> {
    Task::perform(en_otro_hilo(foto_guardada), |f| Msj::FotoLeida(f.flatten()))
}

pub fn elegir_foto() -> Task<Msj> {
    Task::future(async {
        let archivo = rfd::AsyncFileDialog::new()
            .set_title(t("dialogo.foto"))
            .add_filter(t("dialogo.imagen_filtro"), &crate::imagen::EXTENSIONES)
            .pick_file()
            .await;
        let Some(a) = archivo else { return Msj::FotoElegida(None) };
        let ruta = a.path().to_path_buf();
        Msj::FotoElegida(en_otro_hilo(move || Foto::leer(&ruta).map_err(str::to_owned)).await)
    })
}

/// `libvosk.dll`, con solo las funciones que se usan (`vosk_api.h`, 0.3.45).
mod vosk {
    use std::ffi::{CStr, CString, c_char, c_float, c_int, c_void};
    use std::path::Path;
    use std::sync::{Arc, Mutex, Weak};
    use versebeam_core::textos::t;

    type Puntero = *mut c_void;
    type Texto = unsafe extern "C" fn(Puntero) -> *const c_char;
    type Soltar = unsafe extern "C" fn(Puntero);

    /// La biblioteca y el modelo, que ocupan unos 150 MB: uno solo para todos.
    pub struct Modelo {
        modelo: Puntero,
        nuevo: unsafe extern "C" fn(Puntero, c_float) -> Puntero,
        aceptar: unsafe extern "C" fn(Puntero, *const c_char, c_int) -> c_int,
        resultado: Texto,
        a_medias: Texto,
        ultimo: Texto,
        soltar: Soltar,
        soltar_modelo: Soltar,
        // Se cierra después de soltar lo demás.
        _dll: libloading::Library,
    }

    // SAFETY: Vosk cuenta los usos del modelo con un contador atómico y solo lo
    // lee después de abrirlo; las funciones son direcciones fijas de la DLL.
    unsafe impl Send for Modelo {}
    // SAFETY: lo mismo; cada reconocedor tiene su propia memoria.
    unsafe impl Sync for Modelo {}

    /// El modelo de la carpeta que armó `oido`. Apagar y encender enseguida usa
    /// el mismo, en vez de cargar otro mientras el primero se cierra.
    pub fn modelo(dir: &Path) -> Result<Arc<Modelo>, String> {
        static ABIERTO: Mutex<Weak<Modelo>> = Mutex::new(Weak::new());
        let mut abierto = ABIERTO.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(m) = abierto.upgrade() {
            return Ok(m);
        }
        let m = Arc::new(Modelo::abrir(dir)?);
        *abierto = Arc::downgrade(&m);
        Ok(m)
    }

    impl Modelo {
        fn abrir(dir: &Path) -> Result<Self, String> {
            let ruta = CString::new(dir.join("modelo").to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
            // SAFETY: la biblioteca salió del paquete con la huella esperada, y
            // las firmas son las de su `vosk_api.h`.
            unsafe {
                let dll = abrir(&dir.join("libvosk.dll")).map_err(|e| e.to_string())?;
                let falta = |e: libloading::Error| e.to_string();
                let nivel: unsafe extern "C" fn(c_int) = *dll.get(b"vosk_set_log_level").map_err(falta)?;
                let modelo_nuevo: unsafe extern "C" fn(*const c_char) -> Puntero =
                    *dll.get(b"vosk_model_new").map_err(falta)?;
                let mut m = Self {
                    modelo: std::ptr::null_mut(),
                    nuevo: *dll.get(b"vosk_recognizer_new").map_err(falta)?,
                    aceptar: *dll.get(b"vosk_recognizer_accept_waveform").map_err(falta)?,
                    resultado: *dll.get(b"vosk_recognizer_result").map_err(falta)?,
                    a_medias: *dll.get(b"vosk_recognizer_partial_result").map_err(falta)?,
                    ultimo: *dll.get(b"vosk_recognizer_final_result").map_err(falta)?,
                    soltar: *dll.get(b"vosk_recognizer_free").map_err(falta)?,
                    soltar_modelo: *dll.get(b"vosk_model_free").map_err(falta)?,
                    _dll: dll,
                };
                nivel(-1);
                m.modelo = modelo_nuevo(ruta.as_ptr());
                if m.modelo.is_null() { Err(t("voz.archivo_cambiado").to_owned()) } else { Ok(m) }
            }
        }
    }

    impl Drop for Modelo {
        fn drop(&mut self) {
            if !self.modelo.is_null() {
                // SAFETY: se abrió en `abrir` y se suelta una sola vez, cuando
                // ya no queda ningún reconocedor.
                unsafe { (self.soltar_modelo)(self.modelo) }
            }
        }
    }

    pub struct Vosk {
        reconocedor: Puntero,
        modelo: Arc<Modelo>,
    }

    impl Vosk {
        pub fn nuevo(modelo: Arc<Modelo>, frecuencia: u32) -> Result<Self, String> {
            // SAFETY: el modelo está abierto mientras viva `modelo`.
            let reconocedor = unsafe { (modelo.nuevo)(modelo.modelo, frecuencia as c_float) };
            if reconocedor.is_null() {
                return Err(t("voz.archivo_cambiado").to_owned());
            }
            Ok(Self { reconocedor, modelo })
        }

        /// Un trozo de sonido: si terminó una frase, y lo oído (JSON).
        pub fn oir(&mut self, sonido: &[i16]) -> (bool, String) {
            let bytes = c_int::try_from(size_of_val(sonido)).unwrap_or(0);
            // SAFETY: el reconocedor vive lo que vive `self`, y `bytes` es el
            // tamaño de `sonido`, que Vosk copia antes de volver.
            let termino = unsafe { (self.modelo.aceptar)(self.reconocedor, sonido.as_ptr().cast(), bytes) } == 1;
            (termino, self.leer(if termino { self.modelo.resultado } else { self.modelo.a_medias }))
        }

        pub fn terminar(&mut self) -> String {
            self.leer(self.modelo.ultimo)
        }

        fn leer(&mut self, f: Texto) -> String {
            // SAFETY: Vosk devuelve un texto suyo que vale hasta la próxima
            // llamada: se copia acá mismo.
            unsafe { CStr::from_ptr(f(self.reconocedor)) }.to_string_lossy().into_owned()
        }
    }

    impl Drop for Vosk {
        fn drop(&mut self) {
            // SAFETY: se creó en `nuevo` y se suelta una sola vez.
            unsafe { (self.modelo.soltar)(self.reconocedor) }
        }
    }

    #[cfg(windows)]
    unsafe fn abrir(ruta: &Path) -> Result<libloading::Library, libloading::Error> {
        use libloading::os::windows::{LOAD_WITH_ALTERED_SEARCH_PATH, Library};
        // SAFETY: lo asegura quien llama. Con la ruta entera, las otras DLL se
        // buscan en esa misma carpeta.
        unsafe { Library::load_with_flags(ruta, LOAD_WITH_ALTERED_SEARCH_PATH).map(Into::into) }
    }

    #[cfg(not(windows))]
    unsafe fn abrir(ruta: &Path) -> Result<libloading::Library, libloading::Error> {
        // SAFETY: lo asegura quien llama.
        unsafe { libloading::Library::new(ruta) }
    }
}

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

    /// Vosk abre sus archivos con la página de códigos del proceso: sin UTF-8,
    /// en la carpeta de un usuario «José» no encontraba el modelo.
    #[test]
    fn las_rutas_con_tilde_van_en_utf8() {
        assert_eq!(pagina_de_codigos(), 65001);
    }
}
