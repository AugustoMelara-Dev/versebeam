//! La hora de esta computadora.

use jiff::civil::{Date, Weekday};
use jiff::{Timestamp, ToSpan as _, ZonedDateTime};

/// Milisegundos desde 1970.
pub fn ahora() -> i64 {
    Timestamp::now().as_millisecond()
}

/// Cuántos milisegundos pasaron desde la medianoche de acá.
pub fn desde_medianoche() -> i64 {
    let h = ZonedDateTime::now().time();
    let segundos = (i64::from(h.hour()) * 60 + i64::from(h.minute())) * 60 + i64::from(h.second());
    segundos * 1000 + i64::from(h.subsec_nanosecond()) / 1_000_000
}

/// La fecha de hoy, «2027-01-02».
pub fn hoy() -> String {
    ZonedDateTime::now().date().to_string()
}

/// La del próximo sábado, o la de hoy si es sábado.
pub fn sabado() -> String {
    sabado_desde(ZonedDateTime::now().date()).to_string()
}

fn sabado_desde(d: Date) -> Date {
    let falta = d.weekday().until(Weekday::Saturday);
    d.checked_add(i64::from(falta).days()).unwrap_or(d)
}

/// La fecha en que cambió un archivo.
pub fn fecha_de(ruta: &std::path::Path) -> Option<String> {
    let m = std::fs::metadata(ruta).and_then(|m| m.modified()).ok()?;
    Some(ZonedDateTime::try_from(m).ok()?.date().to_string())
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
