//! La biblioteca de Vosk, con solo las funciones que se usan (`vosk_api.h`:
//! son las mismas en la 0.3.42 de Mac y en la 0.3.45 de Windows).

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
            let dll = abrir(&dir.join(crate::oido::BIBLIOTECA)).map_err(|e| e.to_string())?;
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
