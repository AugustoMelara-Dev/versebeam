//! Los himnos del Himnario Adventista que trae el programa: los que ya son de
//! dominio público, con su número, la letra y la música adentro. Los demás
//! tienen dueño y salen de la carpeta de la iglesia (`himnario`).
//!
//! La música viene en dos partes, la entrada y una estrofa. Se repite tantas
//! veces como estrofas tenga la letra, así que se sabe a qué segundo empieza
//! cada una y la letra puede seguirla.

use crate::cancion::Cancion;
use crate::himnario::Himno;
use std::sync::{Arc, OnceLock};

const LETRAS: &str = include_str!("../datos/himnos/letras.txt");

/// Delante del nombre, en lugar de la ruta de un archivo.
const INCLUIDO: &str = "incluido:";

macro_rules! uno {
    ($numero:literal) => {
        (
            $numero,
            include_bytes!(concat!("../datos/himnos/entrada_", $numero, ".mp3")),
            include_bytes!(concat!("../datos/himnos/estrofa_", $numero, ".mp3")),
        )
    };
}

/// El número, la entrada y una estrofa.
type Musica = (u16, &'static [u8], &'static [u8]);

static MUSICA: &[Musica] = &[
    uno!(1),
    uno!(8),
    uno!(16),
    uno!(20),
    uno!(61),
    uno!(81),
    uno!(87),
    uno!(96),
    uno!(114),
    uno!(119),
    uno!(139),
    uno!(198),
    uno!(204),
    uno!(215),
    uno!(246),
    uno!(249),
    uno!(290),
    uno!(300),
    uno!(302),
    uno!(304),
    uno!(307),
    uno!(378),
    uno!(394),
    uno!(400),
    uno!(415),
    uno!(421),
    uno!(444),
    uno!(446),
    uno!(448),
    uno!(449),
    uno!(492),
    uno!(507),
    uno!(516),
    uno!(532),
    uno!(601),
];

/// Todos, por número.
pub fn todos() -> &'static [Himno] {
    static TODOS: OnceLock<Vec<Himno>> = OnceLock::new();
    TODOS.get_or_init(|| LETRAS.split("\n= ").skip(1).filter_map(leer).collect())
}

fn leer(bloque: &str) -> Option<Himno> {
    let (cabeza, letra) = bloque.split_once('\n')?;
    let mut partes = cabeza.split('|').map(str::trim);
    let numero: u16 = partes.next()?.parse().ok()?;
    let (titulo, autor) = (partes.next()?, partes.next()?);
    let segundos: Vec<f64> = partes.next()?.split(' ').filter_map(|x| x.parse().ok()).collect();
    let (entrada, vuelta) = segundos.split_first()?;
    let c = Cancion::new(&format!("{numero}. {titulo}"), autor, letra, true).ok()?;
    // La estrofa y, si tiene, su coro: se turnan hasta el final.
    let mut cuando = *entrada;
    let tiempos = (0..c.estrofas().len())
        .map(|i| {
            let empieza = cuando;
            cuando += vuelta.get(i % vuelta.len().max(1)).copied().unwrap_or_default();
            empieza
        })
        .collect();
    let nombre = titulo.to_owned();
    let audio = Some(format!("{INCLUIDO}{numero}"));
    Some(Himno { numero, nombre, letra: Some(Arc::new(c)), audio, video: None, tiempos })
}

/// La música entera de una ruta `incluido:…`. `None`: es un archivo de verdad.
pub fn mp3(ruta: &str) -> Option<Vec<u8>> {
    let numero: u16 = ruta.strip_prefix(INCLUIDO)?.parse().ok()?;
    let (_, entrada, estrofa) = MUSICA.iter().find(|m| m.0 == numero)?;
    let h = todos().iter().find(|h| h.numero == numero)?;
    let letra = h.letra.as_ref()?;
    let con_coro = letra.estrofas().iter().any(|e| !e.rotulo.is_empty());
    let veces = letra.estrofas().len() / if con_coro { 2 } else { 1 };
    let mut todo = entrada.to_vec();
    (0..veces).for_each(|_| todo.extend_from_slice(estrofa));
    Some(todo)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Lo que dura un MP3 de 64 kb por segundo.
    fn dura(datos: usize) -> f64 {
        datos as f64 * 8.0 / 64_000.0
    }

    #[test]
    fn cada_himno_tiene_letra_musica_y_el_tiempo_de_cada_estrofa() {
        assert_eq!(todos().len(), MUSICA.len(), "un himno de letras.txt no se pudo leer");
        assert!(todos().windows(2).all(|h| h[0].numero < h[1].numero), "van por número, sin repetir");
        for h in todos() {
            let (letra, n) = (h.letra.as_ref().unwrap(), &h.nombre);
            assert!((1..=crate::himnario::TOTAL).contains(&h.numero));
            assert_eq!(h.tiempos.len(), letra.estrofas().len(), "{n}");
            assert!(h.tiempos.windows(2).all(|t| t[1] - t[0] > 10.0), "{n}: {:?}", h.tiempos);
            let musica = mp3(h.audio.as_deref().unwrap()).unwrap();
            // Entra otra estrofa después de la última que empieza, y no sobra más.
            let resto = dura(musica.len()) - h.tiempos.last().unwrap();
            assert!((10.0..60.0).contains(&resto), "{n}: a la última le quedan {resto} s");
            // La música dura lo que dice la cuenta: si no, la letra se corre.
            let (_, entrada, estrofa) = MUSICA.iter().find(|m| m.0 == h.numero).unwrap();
            assert!((dura(entrada.len()) - h.tiempos[0]).abs() < 0.1, "{n}: entrada");
            let veces = h.tiempos.len() as f64 / if letra.estrofas()[1].rotulo.is_empty() { 1.0 } else { 2.0 };
            let vuelta = h.tiempos.get(if veces < h.tiempos.len() as f64 { 2 } else { 1 }).unwrap() - h.tiempos[0];
            assert!((dura(estrofa.len()) - vuelta).abs() < 0.1, "{n}: {} y {vuelta}", dura(estrofa.len()));
        }
    }

    #[test]
    fn el_coro_se_repite_despues_de_cada_estrofa() {
        let h = todos().iter().find(|h| h.nombre.starts_with("Grato es")).unwrap();
        let rotulos: Vec<_> = h.letra.as_ref().unwrap().estrofas().iter().map(|e| e.rotulo.as_str()).collect();
        assert_eq!(rotulos, ["", "Coro", "", "Coro", "", "Coro", "", "Coro"]);
        assert_eq!(h.tiempos[..3], [9.9, 48.3, 68.1]);
    }
}
