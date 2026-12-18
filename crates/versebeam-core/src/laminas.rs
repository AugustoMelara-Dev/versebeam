//! Las láminas detrás del versículo: grabados en dominio público, ya tratados
//! por `cargo xtask laminas`. Cada libro tiene la suya o la de su sección, y
//! algunos capítulos tienen una propia (Mateo 14: Jesús sobre el mar).

use crate::libros::LIBROS;

/// Un grabado con su procedencia.
#[derive(Debug, PartialEq)]
pub struct Lamina {
    pub id: &'static str,
    pub titulo: &'static str,
    pub autor: &'static str,
    pub publicado: u16,
    /// Página del archivo original (Wikimedia Commons).
    pub fuente: &'static str,
    pub licencia: &'static str,
    /// Fracción del ancho desde la que puede haber caras: el texto no llega ahí.
    pub caras_desde: f32,
    /// El grabado trae aureola.
    pub aureola: bool,
    /// «Libro», «Libro 3», «Libro 1-2» o «portada».
    pub usos: &'static [&'static str],
    /// La imagen, ya tratada (JPEG, 1080 de alto).
    pub jpg: &'static [u8],
}

include!(concat!(env!("OUT_DIR"), "/laminas.rs"));

/// Un uso leído: índice del libro y capítulos (`None` = todo el libro).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Uso {
    pub libro: usize,
    pub capitulos: Option<(u16, u16)>,
}

/// Lee un uso. `None` si el libro no existe o el rango no se entiende.
pub fn leer_uso(uso: &str) -> Option<Uso> {
    let (nombre, caps) = match uso.rsplit_once(' ') {
        Some((n, c)) if c.chars().next().is_some_and(|c| c.is_ascii_digit()) && !n.is_empty() => (n, Some(c)),
        _ => (uso, None),
    };
    let libro = LIBROS.iter().position(|l| l.nombre == nombre)?;
    let capitulos = match caps {
        None => None,
        Some(c) => {
            let (a, b) = c.split_once('-').unwrap_or((c, c));
            let (a, b) = (a.parse().ok()?, b.parse().ok()?);
            if a == 0 || b < a {
                return None;
            }
            Some((a, b))
        }
    };
    Some(Uso { libro, capitulos })
}

/// La lámina de un capítulo: la de ese capítulo si hay, si no la del libro.
pub fn de(libro: usize, capitulo: u16) -> Option<&'static Lamina> {
    let mut del_libro = None;
    for l in LAMINAS {
        for u in l.usos.iter().filter_map(|u| leer_uso(u)) {
            if u.libro != libro {
                continue;
            }
            match u.capitulos {
                Some((a, b)) if (a..=b).contains(&capitulo) => return Some(l),
                Some(_) => {}
                None => del_libro = del_libro.or(Some(l)),
            }
        }
    }
    del_libro
}

/// La lámina de la portada.
pub fn portada() -> Option<&'static Lamina> {
    LAMINAS.iter().find(|l| l.usos.contains(&"portada"))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lee_libro_capitulo_y_rango() {
        assert_eq!(leer_uso("Mateo"), Some(Uso { libro: 39, capitulos: None }));
        assert_eq!(leer_uso("Mateo 14"), Some(Uso { libro: 39, capitulos: Some((14, 14)) }));
        assert_eq!(leer_uso("1 Samuel 9-10"), Some(Uso { libro: 8, capitulos: Some((9, 10)) }));
        assert_eq!(leer_uso("1 Samuel"), Some(Uso { libro: 8, capitulos: None }));
        assert_eq!(leer_uso("Mateo 3-2"), None);
        assert_eq!(leer_uso("Matías"), None);
        assert_eq!(leer_uso("portada"), None);
    }

    #[test]
    fn mateo_14_es_jesus_sobre_el_mar() {
        assert_eq!(de(39, 14).map(|l| l.id), Some("sobre-el-mar"));
        assert_ne!(de(39, 13).map(|l| l.id), Some("sobre-el-mar"));
    }
}
