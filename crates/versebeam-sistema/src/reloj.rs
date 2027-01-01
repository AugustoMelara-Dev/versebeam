//! La hora de esta computadora.

use jiff::civil::{Date, Weekday};
use jiff::{Timestamp, ToSpan as _, ZonedDateTime};
use versebeam_core::textos::{t, tf};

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

/// «2027-01-02» es «sábado 2 de enero», y «2027-01-02 (2)», «sábado 2 de enero
/// (2)». Lo que no es una fecha queda igual.
pub fn en_palabras(fecha: &str) -> String {
    let (fecha, numero) = con_numero(fecha);
    en_palabras_desde(fecha, ZonedDateTime::now().date().year()) + numero
}

/// El nombre, y el « (2)» del final si lo tiene.
pub(crate) fn con_numero(nombre: &str) -> (&str, &str) {
    let numero = |n: &str| n.strip_suffix(')').is_some_and(|n| n.parse::<u16>().is_ok());
    let corte = nombre.rfind(" (").filter(|i| numero(&nombre[i + 2..]));
    nombre.split_at(corte.unwrap_or(nombre.len()))
}

fn en_palabras_desde(fecha: &str, este: i16) -> String {
    let Some(d) = fecha.parse::<Date>().ok().filter(|d| d.to_string() == fecha) else { return fecha.to_owned() };
    let uno = |clave, i: i8| t(clave).split(' ').nth(usize::try_from(i).unwrap_or_default()).unwrap_or_default();
    let dia = uno("fecha.dias", d.weekday().to_monday_zero_offset());
    let dicho = tf("fecha.dia", &[&dia, &d.day(), &uno("fecha.meses", d.month() - 1)]);
    if d.year() == este { dicho } else { tf("fecha.con_anio", &[&dicho, &d.year()]) }
}

/// La del próximo sábado, o la de hoy si es sábado.
pub fn sabado() -> String {
    sabado_desde(ZonedDateTime::now().date()).to_string()
}

fn sabado_desde(d: Date) -> Date {
    let falta = d.weekday().until(Weekday::Saturday);
    d.checked_add(i64::from(falta).days()).unwrap_or(d)
}

/// Hoy y el próximo sábado, en días desde 1970, y qué sábado del trimestre es.
pub fn semana() -> (i64, i64, u32) {
    let hoy = ZonedDateTime::now().date();
    let s = sabado_desde(hoy);
    let ymd = |d: Date| (i64::from(d.year()), d.month() as u32, d.day() as u32);
    let dia = |(a, m, d)| versebeam_core::semana::dia(a, m, d);
    let (a, m, d) = ymd(s);
    (dia(ymd(hoy)), dia((a, m, d)), versebeam_core::semana::semana_del_trimestre(a, m, d))
}

/// El día en que cambió un archivo, desde 1970 y con la hora de acá.
pub fn dia_de(m: std::time::SystemTime) -> Option<i64> {
    let d = ZonedDateTime::try_from(m).ok()?.date();
    Some(versebeam_core::semana::dia(d.year().into(), d.month() as u32, d.day() as u32))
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
    fn la_fecha_en_palabras() {
        for (f, dicho) in [
            ("2027-01-02", "sábado 2 de enero"),
            ("2026-12-28", "lunes 28 de diciembre de 2026"),
            ("Semana santa", "Semana santa"),
            ("2027-1-2", "2027-1-2"),
        ] {
            assert_eq!(en_palabras_desde(f, 2027), dicho);
        }
        assert!(en_palabras("2026-12-28 (2)").starts_with("lunes 28 de diciembre"));
        assert!(en_palabras("2026-12-28 (2)").ends_with(" (2)"));
        assert_eq!(en_palabras("Coro (2)"), "Coro (2)");
    }

    #[test]
    fn el_sabado_que_viene() {
        for (dia, sabado) in [("2027-01-01", "2027-01-02"), ("2027-01-02", "2027-01-02"), ("2027-01-03", "2027-01-09")]
        {
            assert_eq!(sabado_desde(dia.parse().unwrap()).to_string(), sabado, "{dia}");
        }
    }
}
