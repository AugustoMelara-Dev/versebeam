//! Cuánto tarda en abrir.

static INICIO: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

/// Marca el inicio del proceso.
pub fn empezar_reloj() {
    INICIO.get_or_init(std::time::Instant::now);
}

/// Marcas de tiempo del arranque (para ver dónde se va el tiempo).
pub static MARCAS: std::sync::Mutex<Vec<(&'static str, u128)>> = std::sync::Mutex::new(Vec::new());

pub fn marcar(que: &'static str) {
    if let Ok(mut m) = MARCAS.lock() {
        m.push((que, desde_el_inicio()));
    }
}

/// Cuándo se pidió abrir, en milisegundos de la hora del sistema: lo dice quien
/// mide. Lo que tarda Windows en cargar el programa no lo ve `empezar_reloj`.
pub const PEDIDO: &str = "VERSEBEAM_PEDIDO";

pub fn ahora_ms() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.as_millis())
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
