//! Utilidades compartidas por las pruebas grandes.
#![allow(dead_code, reason = "cada prueba usa una parte distinta de estas utilidades")]

use versebeam_core::estado::{Pantalla, Pantallas};

/// Generador pseudoaleatorio determinista (xorshift64*).
pub struct Azar(pub u64);

impl Azar {
    pub fn n(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn hasta(&mut self, n: usize) -> usize {
        (self.n() % n.max(1) as u64) as usize
    }
    pub fn de<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[self.hasta(xs.len())]
    }
}

fn p(id: u32, x: i32, ancho: u32, alto: u32) -> Pantalla {
    Pantalla { id, x, y: 0, ancho, alto, escala: 1.0 }
}

/// Configuraciones de pantallas posibles en una iglesia.
pub fn pantallas(r: &mut Azar) -> Pantallas {
    let laptop = p(1, 0, 1366, 768);
    match r.hasta(7) {
        0 => Pantallas { lista: vec![laptop], duplicadas: false, panel: Some(1) },
        1 => Pantallas { lista: vec![laptop, p(2, 1366, 1024, 768)], duplicadas: false, panel: Some(1) },
        2 => Pantallas { lista: vec![laptop, p(3, 1366, 1920, 1080)], duplicadas: false, panel: Some(1) },
        3 => Pantallas {
            lista: vec![laptop, p(2, 1366, 1024, 768), p(3, 2390, 1920, 1080)],
            duplicadas: false,
            panel: Some(1),
        },
        4 => Pantallas { lista: vec![laptop], duplicadas: true, panel: Some(1) },
        5 => Pantallas { lista: vec![p(1, 0, 1366, 768), p(2, -1024, 1024, 768)], duplicadas: false, panel: Some(2) },
        _ => Pantallas { lista: vec![], duplicadas: false, panel: None },
    }
}
