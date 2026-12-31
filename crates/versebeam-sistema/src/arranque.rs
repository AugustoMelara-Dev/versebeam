//! Cuánto tarda en abrir.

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
