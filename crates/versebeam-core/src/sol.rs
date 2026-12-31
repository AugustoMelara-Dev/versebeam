//! La puesta de sol, que abre y cierra el sábado. Se calcula acá, sin internet,
//! con las fórmulas de la NOAA: acierta al minuto en las latitudes habitadas.

use crate::libros::normalizar;
use crate::semana::dia;

/// Un lugar de la Tierra, en grados: norte y este son positivos.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lugar {
    pub latitud: f64,
    pub longitud: f64,
}

/// A cuántos minutos de la medianoche se pone el sol ese día. `corrimiento` es
/// la hora local menos la universal, en minutos. `None`: ese día no se pone.
pub fn puesta(l: Lugar, (a, m, d): (i64, u32, u32), corrimiento: i32) -> Option<u32> {
    // Días julianos desde el año 2000, al final de la tarde de ese lugar.
    let base = dia(a, m, d) as f64 - 10957.5;
    let mut hora = 18.0 * 60.0 - f64::from(corrimiento);
    // La posición del sol cambia durante el día: con la hora hallada, otra vez.
    for _ in 0..3 {
        let siglo = (base + hora / 1440.0) / 36525.0;
        let (ecuacion, declinacion) = sol(siglo);
        let lat = l.latitud.to_radians();
        // El borde de arriba del sol toca el horizonte, con la refracción del aire.
        let cos = 90.833_f64.to_radians().cos() / (lat.cos() * declinacion.cos()) - lat.tan() * declinacion.tan();
        if !(-1.0..=1.0).contains(&cos) {
            return None;
        }
        hora = 720.0 - 4.0 * l.longitud - ecuacion + 4.0 * cos.acos().to_degrees();
    }
    Some((hora + f64::from(corrimiento)).round().rem_euclid(1440.0) as u32)
}

/// La ecuación del tiempo, en minutos, y la declinación, en radianes.
fn sol(t: f64) -> (f64, f64) {
    let l0 = (280.46646 + t * (36000.76983 + t * 0.0003032)).rem_euclid(360.0).to_radians();
    let m = (357.52911 + t * (35999.05029 - 0.0001537 * t)).to_radians();
    let e = 0.016708634 - t * (0.000042037 + 0.0000001267 * t);
    let centro = m.sin() * (1.914602 - t * (0.004817 + 0.000014 * t))
        + (2.0 * m).sin() * (0.019993 - 0.000101 * t)
        + (3.0 * m).sin() * 0.000289;
    let omega = (125.04 - 1934.136 * t).to_radians();
    let aparente = (l0.to_degrees() + centro - 0.00569 - 0.00478 * omega.sin()).to_radians();
    let oblicua = (23.439291 - t * 0.0130042 + 0.00256 * omega.cos()).to_radians();
    let y = (oblicua / 2.0).tan().powi(2);
    let ecuacion = y * (2.0 * l0).sin() - 2.0 * e * m.sin() + 4.0 * e * y * m.sin() * (2.0 * l0).cos()
        - 0.5 * y * y * (4.0 * l0).sin()
        - 1.25 * e * e * (2.0 * m).sin();
    (4.0 * ecuacion.to_degrees(), (oblicua.sin() * aparente.sin()).asin())
}

/// El lugar escrito: una ciudad de la lista, o dos números como los copia un
/// mapa («14.07, -87.19»). Con su nombre, si lo tiene.
pub fn lugar(texto: &str) -> Option<(Lugar, Option<&'static str>)> {
    if let Some((a, b)) = texto.split_once(',')
        && let (Ok(latitud), Ok(longitud)) = (a.trim().parse::<f64>(), b.trim().parse::<f64>())
    {
        let sirve = (-90.0..=90.0).contains(&latitud) && (-180.0..=180.0).contains(&longitud);
        return sirve.then_some((Lugar { latitud, longitud }, None));
    }
    let busca = normalizar(texto);
    // Sin el país alcanza, si hay una sola con ese nombre.
    let mut hay = CIUDADES.iter().filter(|c| {
        let n = normalizar(c.0);
        n == busca || n == busca.replace(',', "") || normalizar(c.0.split(',').next().unwrap_or("")) == busca
    });
    let c = hay.next()?;
    hay.next().is_none().then_some((Lugar { latitud: c.1, longitud: c.2 }, Some(c.0)))
}

/// Ciudades para elegir. Una de al lado sirve: 25 km son cerca de un minuto.
pub const CIUDADES: &[(&str, f64, f64)] = &[
    ("Tegucigalpa, Honduras", 14.07, -87.19),
    ("San Pedro Sula, Honduras", 15.50, -88.03),
    ("La Ceiba, Honduras", 15.76, -86.79),
    ("Choluteca, Honduras", 13.30, -87.19),
    ("Comayagua, Honduras", 14.45, -87.64),
    ("Danlí, Honduras", 14.03, -86.58),
    ("Juticalpa, Honduras", 14.67, -86.22),
    ("Santa Rosa de Copán, Honduras", 14.77, -88.78),
    ("Puerto Cortés, Honduras", 15.83, -87.93),
    ("Roatán, Honduras", 16.32, -86.54),
    ("Ciudad de Guatemala, Guatemala", 14.63, -90.51),
    ("Quetzaltenango, Guatemala", 14.84, -91.52),
    ("Cobán, Guatemala", 15.47, -90.37),
    ("San Salvador, El Salvador", 13.69, -89.22),
    ("Santa Ana, El Salvador", 13.99, -89.56),
    ("San Miguel, El Salvador", 13.48, -88.18),
    ("Managua, Nicaragua", 12.11, -86.24),
    ("León, Nicaragua", 12.44, -86.88),
    ("San José, Costa Rica", 9.93, -84.08),
    ("Limón, Costa Rica", 9.99, -83.04),
    ("Ciudad de Panamá, Panamá", 8.98, -79.52),
    ("David, Panamá", 8.43, -82.43),
    ("Belmopán, Belice", 17.25, -88.77),
    ("Ciudad de México, México", 19.43, -99.13),
    ("Guadalajara, México", 20.67, -103.35),
    ("Monterrey, México", 25.67, -100.31),
    ("Puebla, México", 19.04, -98.21),
    ("Tuxtla Gutiérrez, México", 16.75, -93.12),
    ("Tapachula, México", 14.90, -92.26),
    ("Mérida, México", 20.97, -89.62),
    ("Cancún, México", 21.16, -86.85),
    ("Oaxaca, México", 17.07, -96.72),
    ("Veracruz, México", 19.17, -96.13),
    ("Villahermosa, México", 17.99, -92.95),
    ("Hermosillo, México", 29.07, -110.96),
    ("Tijuana, México", 32.51, -117.04),
    ("Santo Domingo, República Dominicana", 18.49, -69.93),
    ("Santiago, República Dominicana", 19.45, -70.70),
    ("San Juan, Puerto Rico", 18.47, -66.11),
    ("Mayagüez, Puerto Rico", 18.20, -67.14),
    ("La Habana, Cuba", 23.11, -82.37),
    ("Santiago, Cuba", 20.02, -75.82),
    ("Bogotá, Colombia", 4.71, -74.07),
    ("Medellín, Colombia", 6.25, -75.56),
    ("Cali, Colombia", 3.45, -76.53),
    ("Barranquilla, Colombia", 10.97, -74.80),
    ("Bucaramanga, Colombia", 7.12, -73.12),
    ("Cartagena, Colombia", 10.39, -75.51),
    ("Caracas, Venezuela", 10.49, -66.88),
    ("Maracaibo, Venezuela", 10.65, -71.64),
    ("Barquisimeto, Venezuela", 10.07, -69.35),
    ("Valencia, Venezuela", 10.16, -68.00),
    ("Quito, Ecuador", -0.18, -78.47),
    ("Guayaquil, Ecuador", -2.19, -79.89),
    ("Lima, Perú", -12.05, -77.04),
    ("Arequipa, Perú", -16.41, -71.54),
    ("Juliaca, Perú", -15.49, -70.13),
    ("Trujillo, Perú", -8.11, -79.03),
    ("Cusco, Perú", -13.53, -71.97),
    ("Tarapoto, Perú", -6.49, -76.37),
    ("La Paz, Bolivia", -16.50, -68.15),
    ("Santa Cruz, Bolivia", -17.78, -63.18),
    ("Cochabamba, Bolivia", -17.39, -66.16),
    ("Santiago, Chile", -33.45, -70.67),
    ("Concepción, Chile", -36.83, -73.05),
    ("Temuco, Chile", -38.74, -72.59),
    ("Antofagasta, Chile", -23.65, -70.40),
    ("Asunción, Paraguay", -25.26, -57.58),
    ("Montevideo, Uruguay", -34.90, -56.16),
    ("Buenos Aires, Argentina", -34.60, -58.38),
    ("Córdoba, Argentina", -31.42, -64.18),
    ("Rosario, Argentina", -32.95, -60.64),
    ("Mendoza, Argentina", -32.89, -68.84),
    ("Libertador San Martín, Argentina", -32.07, -60.46),
    ("Salta, Argentina", -24.79, -65.41),
    ("São Paulo, Brasil", -23.55, -46.63),
    ("Río de Janeiro, Brasil", -22.91, -43.17),
    ("Brasilia, Brasil", -15.79, -47.88),
    ("Manaos, Brasil", -3.12, -60.02),
    ("Salvador, Brasil", -12.97, -38.50),
    ("Madrid, España", 40.42, -3.70),
    ("Barcelona, España", 41.39, 2.17),
    ("Valencia, España", 39.47, -0.38),
    ("Sevilla, España", 37.39, -5.98),
    ("Málaga, España", 36.72, -4.42),
    ("Zaragoza, España", 41.65, -0.89),
    ("Las Palmas, España", 28.12, -15.43),
    ("Miami, Estados Unidos", 25.76, -80.19),
    ("Orlando, Estados Unidos", 28.54, -81.38),
    ("Houston, Estados Unidos", 29.76, -95.37),
    ("Dallas, Estados Unidos", 32.78, -96.80),
    ("Los Ángeles, Estados Unidos", 34.05, -118.24),
    ("Nueva York, Estados Unidos", 40.71, -74.01),
    ("Washington, Estados Unidos", 38.91, -77.04),
    ("Chicago, Estados Unidos", 41.88, -87.63),
    ("Atlanta, Estados Unidos", 33.75, -84.39),
    ("Phoenix, Estados Unidos", 33.45, -112.07),
    ("Denver, Estados Unidos", 39.74, -104.99),
    ("Charlotte, Estados Unidos", 35.23, -80.84),
    ("Berrien Springs, Estados Unidos", 41.95, -86.34),
    ("Toronto, Canadá", 43.65, -79.38),
];

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_lugar_por_su_nombre_o_por_sus_numeros() {
        assert_eq!(lugar("tegucigalpa").unwrap().1, Some("Tegucigalpa, Honduras"));
        assert_eq!(lugar("Danli, honduras").unwrap().1, Some("Danlí, Honduras"));
        assert_eq!(lugar(" 14.07, -87.19 ").unwrap(), (Lugar { latitud: 14.07, longitud: -87.19 }, None));
        // Hay una Valencia de cada lado del mar: con el país.
        assert!(lugar("Valencia").is_none() && lugar("Valencia, España").is_some());
        for malo in ["", "Macondo", "95, 0", "1, 2, 3", ","] {
            assert!(lugar(malo).is_none(), "{malo}");
        }
        // Todas se encuentran como están escritas.
        for c in CIUDADES {
            assert_eq!(lugar(c.0).unwrap().1, Some(c.0));
        }
    }

    /// Comparada con la biblioteca `astral`, que hace otra cuenta.
    #[test]
    fn la_hora_es_la_de_las_tablas() {
        for (ciudad, dia, corrimiento, tabla) in [
            ("Tegucigalpa", (2027, 1, 1), -360, 17 * 60 + 31),
            ("Tegucigalpa", (2027, 6, 26), -360, 18 * 60 + 20),
            ("Buenos Aires", (2027, 1, 2), -180, 20 * 60 + 9),
            ("Santiago, Chile", (2027, 7, 3), -240, 17 * 60 + 46),
            ("Madrid", (2027, 7, 3), 120, 21 * 60 + 48),
            ("Los Ángeles", (2027, 3, 20), -420, 19 * 60 + 4),
            ("Quito", (2028, 2, 29), -300, 18 * 60 + 29),
            ("Toronto", (2027, 12, 18), -300, 16 * 60 + 41),
        ] {
            let m = puesta(lugar(ciudad).unwrap().0, dia, corrimiento).unwrap();
            assert!(m.abs_diff(tabla) <= 1, "{ciudad} {dia:?}: {}:{:02}", m / 60, m % 60);
        }
    }

    #[test]
    fn donde_el_sol_no_se_pone() {
        let polo = Lugar { latitud: 78.0, longitud: 15.0 };
        assert_eq!((puesta(polo, (2027, 6, 21), 120), puesta(polo, (2027, 12, 21), 60)), (None, None));
    }
}
