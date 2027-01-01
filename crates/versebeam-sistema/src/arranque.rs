//! Cuánto tarda en abrir.

static INICIO: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

/// Marca el inicio del proceso.
pub fn empezar_reloj() {
    INICIO.get_or_init(std::time::Instant::now);
}

/// Marcas de tiempo del arranque (para ver dónde se va el tiempo).
pub static MARCAS: std::sync::Mutex<Vec<(std::borrow::Cow<'static, str>, u128)>> = std::sync::Mutex::new(Vec::new());

pub fn marcar(que: &'static str) {
    if let Ok(mut m) = MARCAS.lock() {
        m.push((que.into(), desde_el_inicio()));
    }
}

/// Dónde anotar cuánto tardó en abrir.
pub const DONDE: &str = "VERSEBEAM_ARRANQUE";

/// Cuándo se pidió abrir, en milisegundos de la hora del sistema: lo dice quien
/// mide. Lo que tarda Windows en cargar el programa no lo ve `empezar_reloj`.
pub const PEDIDO: &str = "VERSEBEAM_PEDIDO";

pub fn ahora_ms() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.as_millis())
}

/// Un paso que anotó otro proceso, con la hora del sistema.
pub fn marcar_a_la_hora(que: &str, hora: f64) {
    let hace = (ahora_ms() as f64 - hora).max(0.0) as u128;
    if let Ok(mut m) = MARCAS.lock() {
        m.push((que.to_owned().into(), desde_el_inicio().saturating_sub(hace)));
    }
}

/// Lo que se anota al medir: el total, y después un paso por renglón.
pub fn informe() -> String {
    let total = desde_el_inicio();
    let mut r = format!("{total}\n");
    if let Some(p) = std::env::var(PEDIDO).ok().and_then(|p| p.parse::<u128>().ok()) {
        r += &format!("desde que se pidió\t{}\n", ahora_ms().saturating_sub(p));
    }
    for (que, ms) in MARCAS.lock().map(|m| m.clone()).unwrap_or_default() {
        r += &format!("{que}\t{ms}\n");
    }
    r
}

/// Milisegundos desde `empezar_reloj`.
pub fn desde_el_inicio() -> u128 {
    INICIO.get().map_or(0, |t| t.elapsed().as_millis())
}
