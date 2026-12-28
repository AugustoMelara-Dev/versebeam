//! La hora de esta computadora.

use chrono::{Datelike as _, Local, NaiveDate, Timelike as _};

/// Milisegundos desde 1970.
pub fn ahora() -> i64 {
    Local::now().timestamp_millis()
}

/// Cuántos milisegundos pasaron desde la medianoche de acá.
pub fn desde_medianoche() -> i64 {
    let h = Local::now();
    i64::from(h.num_seconds_from_midnight()) * 1000 + i64::from(h.nanosecond() / 1_000_000) % 1000
}

/// La fecha de hoy, «2027-01-02».
pub fn hoy() -> String {
    Local::now().format("%F").to_string()
}

/// La del próximo sábado, o la de hoy si es sábado.
pub fn sabado() -> String {
    sabado_desde(Local::now().date_naive()).to_string()
}

fn sabado_desde(d: NaiveDate) -> NaiveDate {
    let falta = (5 + 7 - d.weekday().num_days_from_monday()) % 7;
    d + chrono::Days::new(falta.into())
}

/// La fecha en que cambió un archivo.
pub fn fecha_de(ruta: &std::path::Path) -> Option<String> {
    let m = std::fs::metadata(ruta).and_then(|m| m.modified()).ok()?;
    Some(chrono::DateTime::<Local>::from(m).format("%F").to_string())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_sabado_que_viene() {
        for (dia, sabado) in [("2027-01-01", "2027-01-02"), ("2027-01-02", "2027-01-02"), ("2027-01-03", "2027-01-09")]
        {
            assert_eq!(sabado_desde(dia.parse().unwrap()).to_string(), sabado, "{dia}");
        }
    }
}
