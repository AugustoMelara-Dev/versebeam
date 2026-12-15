//! Reparto de un versículo en diapositivas que caben en la pantalla.
//!
//! Se mide con cosmic-text 0.15 y las mismas fuentes que dibuja iced, así
//! que lo que se mide es lo que se ve. Cada línea sale con su posición.

use cosmic_text::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping, Weight, Wrap, fontdb};
use std::collections::HashMap;

/// Fuentes incluidas (Inter, licencia OFL).
pub mod fuentes {
    pub const INTER_REGULAR: &[u8] = include_bytes!("../fuentes/Inter-Regular.ttf");
    pub const INTER_MEDIUM: &[u8] = include_bytes!("../fuentes/Inter-Medium.ttf");
    pub const INTER_SEMIBOLD: &[u8] = include_bytes!("../fuentes/Inter-SemiBold.ttf");
    pub const DISPLAY_REGULAR: &[u8] = include_bytes!("../fuentes/InterDisplay-Regular.ttf");
    pub const DISPLAY_MEDIUM: &[u8] = include_bytes!("../fuentes/InterDisplay-Medium.ttf");
    pub const DISPLAY_SEMIBOLD: &[u8] = include_bytes!("../fuentes/InterDisplay-SemiBold.ttf");
    /// Familia de la proyección.
    pub const PROYECCION: &str = "Inter Display";
    /// Familia del panel.
    pub const PANEL: &str = "Inter";
    pub const TODAS: [&[u8]; 6] =
        [INTER_REGULAR, INTER_MEDIUM, INTER_SEMIBOLD, DISPLAY_REGULAR, DISPLAY_MEDIUM, DISPLAY_SEMIBOLD];
}

/// Tamaños de letra que el operador puede elegir: de -3 a +3.
pub const TAMANOS: std::ops::RangeInclusive<i8> = -3..=3;

/// Proporciones de la diapositiva, relativas a la pantalla.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Estilo {
    /// Peso del versículo (400 regular, 500 medium, 600 semibold).
    pub peso: u16,
    /// Alto de la letra en el tamaño 0, como fracción del alto de pantalla.
    pub letra: f32,
    /// Cuánto crece la letra en cada paso de tamaño.
    pub paso: f32,
    /// Alto de línea, en múltiplos del tamaño de letra.
    pub interlineado: f32,
    /// Márgenes, como fracción del ancho y del alto.
    pub margen_x: f32,
    pub margen_y: f32,
    /// Tamaño de la cita, como fracción del alto de pantalla.
    pub cita: f32,
    /// Espacio entre el versículo y la cita, en múltiplos de la letra.
    pub separacion: f32,
}

impl Default for Estilo {
    fn default() -> Self {
        Self {
            peso: 500,
            letra: 0.064,
            paso: 1.12,
            interlineado: 1.32,
            margen_x: 0.08,
            margen_y: 0.1,
            cita: 0.03,
            separacion: 0.9,
        }
    }
}

/// Una línea de texto con su caja.
#[derive(Clone, Debug, PartialEq)]
pub struct Linea {
    pub texto: String,
    pub x: f32,
    /// Borde superior de la caja de la línea.
    pub y: f32,
    pub ancho: f32,
}

/// Una pantalla completa de la proyección.
#[derive(Clone, Debug, PartialEq)]
pub struct Diapositiva {
    pub ancho: u32,
    pub alto: u32,
    pub tam: f32,
    pub alto_linea: f32,
    pub peso: u16,
    pub lineas: Vec<Linea>,
    pub cita: Linea,
    pub cita_tam: f32,
    pub cita_alto_linea: f32,
    /// Parte de un versículo que no entra en una sola pantalla (desde 0).
    pub parte: usize,
    pub partes: usize,
}

impl Diapositiva {
    /// El texto del versículo que muestra esta diapositiva.
    pub fn texto(&self) -> String {
        self.lineas.iter().map(|l| l.texto.as_str()).collect::<Vec<_>>().join(" ")
    }
}

const REF: f32 = 100.0;
/// La suma de palabras puede diferir unas centésimas de la línea entera;
/// se reserva este margen y la meta 3 lo verifica con la línea entera.
const SEGURIDAD: f32 = 0.985;

/// Mide texto con las fuentes de la proyección.
pub struct Medidor {
    fuentes: FontSystem,
    palabras: HashMap<(u16, String), f32>,
    cache: HashMap<(String, String, u32, u32, i8), Vec<Diapositiva>>,
    pub estilo: Estilo,
}

impl Default for Medidor {
    fn default() -> Self {
        Self::new(Estilo::default())
    }
}

impl Medidor {
    pub fn new(estilo: Estilo) -> Self {
        let mut db = fontdb::Database::new();
        for f in fuentes::TODAS {
            db.load_font_data(f.to_vec());
        }
        Self {
            fuentes: FontSystem::new_with_locale_and_db("es".into(), db),
            palabras: HashMap::new(),
            cache: HashMap::new(),
            estilo,
        }
    }

    pub fn cambiar_estilo(&mut self, estilo: Estilo) {
        if estilo != self.estilo {
            self.estilo = estilo;
            self.cache.clear();
        }
    }

    /// Ancho real de una línea entera, como la dibuja iced.
    pub fn ancho_linea(&mut self, texto: &str, tam: f32, peso: u16) -> f32 {
        let mut b = Buffer::new(&mut self.fuentes, Metrics::new(tam, tam * 1.3));
        b.set_wrap(&mut self.fuentes, Wrap::None);
        b.set_size(&mut self.fuentes, None, None);
        let attrs = Attrs::new().family(Family::Name(fuentes::PROYECCION)).weight(Weight(peso));
        b.set_text(&mut self.fuentes, texto, &attrs, Shaping::Advanced, None);
        b.shape_until_scroll(&mut self.fuentes, false);
        b.layout_runs().map(|r| r.line_w).fold(0.0, f32::max)
    }

    /// ¿Tiene glifo cada carácter? (sin caer en fuentes de respaldo)
    pub fn cubre(&mut self, texto: &str) -> bool {
        let id =
            self.fuentes.db().faces().find(|f| f.families.iter().any(|(n, _)| n == fuentes::PROYECCION)).map(|f| f.id);
        let Some(id) = id else { return false };
        let Some(font) = self.fuentes.get_font(id, Weight(400)) else { return false };
        let charmap = font.as_swash().charmap();
        texto.chars().all(|c| c.is_whitespace() || charmap.map(c) != 0)
    }

    fn palabra(&mut self, p: &str, peso: u16) -> f32 {
        if let Some(&w) = self.palabras.get(&(peso, p.to_owned())) {
            return w;
        }
        let w = self.ancho_linea(p, REF, peso);
        self.palabras.insert((peso, p.to_owned()), w);
        w
    }

    /// Diapositivas de un versículo en una pantalla de `ancho`×`alto`.
    pub fn maquetar(&mut self, texto: &str, cita: &str, ancho: u32, alto: u32, tamano: i8) -> Vec<Diapositiva> {
        let clave = (texto.to_owned(), cita.to_owned(), ancho, alto, tamano);
        if let Some(d) = self.cache.get(&clave) {
            return d.clone();
        }
        let d = self.calcular(texto, cita, ancho, alto, tamano);
        if self.cache.len() > 4096 {
            self.cache.clear();
        }
        self.cache.insert(clave, d.clone());
        d
    }

    fn calcular(&mut self, texto: &str, cita: &str, ancho: u32, alto: u32, tamano: i8) -> Vec<Diapositiva> {
        let e = self.estilo;
        let (w, h) = (ancho.max(64) as f32, alto.max(48) as f32);
        let palabras: Vec<&str> = texto.split_whitespace().collect();
        let base: Vec<f32> = palabras.iter().map(|p| self.palabra(p, e.peso)).collect();
        let espacio_ref = self.palabra("a a", e.peso) - 2.0 * self.palabra("a", e.peso);
        let util_x = w * (1.0 - 2.0 * e.margen_x);
        let cita_tam = (h * e.cita).round();
        let cita_alto = (cita_tam * 1.3).round();
        let mut tam = (h * e.letra * e.paso.powi(i32::from(tamano.clamp(*TAMANOS.start(), *TAMANOS.end())))).round();
        // Una palabra más ancha que la línea achica la letra de este versículo.
        let mas_ancha = base.iter().copied().fold(0.0, f32::max);
        while tam > 8.0 && mas_ancha * tam / REF > util_x * SEGURIDAD {
            tam -= 1.0;
        }
        let alto_linea = (tam * e.interlineado).round();
        let util_y = h * (1.0 - 2.0 * e.margen_y) - tam * e.separacion - cita_alto;
        let max_lineas = ((util_y / alto_linea).floor() as usize).max(1);
        let anchos: Vec<f32> = base.iter().map(|b| b * tam / REF).collect();
        let espacio = espacio_ref * tam / REF;
        let limite = util_x * SEGURIDAD;
        let caben = |i: usize, j: usize| lineas(&anchos[i..j], espacio, limite).len() <= max_lineas;

        let cortes = repartir(&palabras, &anchos, &caben);
        let partes = cortes.len() - 1;
        let cita_ancho = self.ancho_linea(cita, cita_tam, 500);
        (0..partes)
            .map(|k| {
                let (i, j) = (cortes[k], cortes[k + 1]);
                let filas = equilibrar(&anchos[i..j], espacio, limite);
                let bloque = filas.len() as f32 * alto_linea + tam * e.separacion + cita_alto;
                let arriba = ((h - bloque) / 2.0 - h * 0.015).max(h * e.margen_y).round();
                let lineas = filas
                    .iter()
                    .enumerate()
                    .map(|(n, &(a, b, ancho_fila))| Linea {
                        texto: palabras[i + a..i + b].join(" "),
                        x: ((w - ancho_fila) / 2.0).round(),
                        y: arriba + n as f32 * alto_linea,
                        ancho: ancho_fila,
                    })
                    .collect();
                let cita_y = arriba + filas.len() as f32 * alto_linea + tam * e.separacion;
                Diapositiva {
                    ancho,
                    alto,
                    tam,
                    alto_linea,
                    peso: e.peso,
                    lineas,
                    cita: Linea {
                        texto: cita.to_owned(),
                        x: ((w - cita_ancho) / 2.0).round(),
                        y: cita_y.round(),
                        ancho: cita_ancho,
                    },
                    cita_tam,
                    cita_alto_linea: cita_alto,
                    parte: k,
                    partes,
                }
            })
            .collect()
    }
}

/// Corte voraz en líneas: (desde, hasta, ancho) por línea.
fn lineas(anchos: &[f32], espacio: f32, limite: f32) -> Vec<(usize, usize, f32)> {
    let mut out = Vec::new();
    let (mut inicio, mut actual) = (0, 0.0f32);
    for (i, &a) in anchos.iter().enumerate() {
        if i > inicio && actual + espacio + a > limite {
            out.push((inicio, i, actual));
            inicio = i;
            actual = a;
        } else {
            actual += if i > inicio { espacio + a } else { a };
        }
    }
    if inicio < anchos.len() {
        out.push((inicio, anchos.len(), actual));
    }
    out
}

/// Mismo número de líneas que el corte voraz, pero con líneas parejas:
/// se busca el ancho más angosto que no agrega líneas.
fn equilibrar(anchos: &[f32], espacio: f32, limite: f32) -> Vec<(usize, usize, f32)> {
    let voraz = lineas(anchos, espacio, limite);
    if voraz.len() <= 1 {
        return voraz;
    }
    let (mut lo, mut hi) = (anchos.iter().copied().fold(0.0, f32::max), limite);
    for _ in 0..24 {
        let medio = (lo + hi) / 2.0;
        if lineas(anchos, espacio, medio).len() <= voraz.len() {
            hi = medio;
        } else {
            lo = medio;
        }
    }
    lineas(anchos, espacio, hi)
}

/// Divide las palabras en la menor cantidad de diapositivas que caben,
/// con partes parejas y cortes en la puntuación. Devuelve los bordes.
fn repartir(palabras: &[&str], anchos: &[f32], caben: &dyn Fn(usize, usize) -> bool) -> Vec<usize> {
    let n = palabras.len();
    if n == 0 || caben(0, n) {
        return vec![0, n];
    }
    let total: f32 = anchos.iter().sum();
    let castigo = |j: usize| -> f32 {
        if j == n {
            return 0.0;
        }
        match palabras[j - 1].chars().last() {
            Some('.' | '?' | '!' | ':' | ';') => 0.0,
            Some(',') => 0.25,
            _ => 1.0,
        }
    };
    for k in 2..=n {
        let ideal = total / k as f32;
        // costo[p][j]: mejor costo para cubrir palabras[..j] con p partes.
        let mut costo = vec![vec![f32::INFINITY; n + 1]; k + 1];
        let mut previo = vec![vec![0usize; n + 1]; k + 1];
        costo[0][0] = 0.0;
        for p in 1..=k {
            for j in p..=n {
                for i in (p - 1)..j {
                    if costo[p - 1][i].is_infinite() || !caben(i, j) {
                        continue;
                    }
                    let largo: f32 = anchos[i..j].iter().sum();
                    let desvio = (largo - ideal) / ideal;
                    let c = costo[p - 1][i] + desvio * desvio + castigo(j);
                    if c < costo[p][j] {
                        costo[p][j] = c;
                        previo[p][j] = i;
                    }
                }
            }
        }
        if costo[k][n].is_finite() {
            let mut bordes = vec![n];
            let mut j = n;
            for p in (1..=k).rev() {
                j = previo[p][j];
                bordes.push(j);
            }
            bordes.reverse();
            return bordes;
        }
    }
    (0..=n).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn juan_3_16_en_una_pantalla_centrada() {
        let mut m = Medidor::default();
        let t = "Porque de tal manera amó Dios al mundo, que ha dado á su Hijo unigénito, para que todo aquel que en él cree, no se pierda, mas tenga vida eterna.";
        let d = m.maquetar(t, "Juan 3:16", 1920, 1080, 0);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].texto(), t);
        let l = &d[0].lineas;
        assert!(l.len() >= 3 && l.len() <= 6, "{} líneas", l.len());
        // Equilibrado: ninguna línea queda muy corta.
        let max = l.iter().map(|x| x.ancho).fold(0.0, f32::max);
        assert!(l.iter().all(|x| x.ancho > max * 0.55), "{l:#?}");
        for x in l {
            assert!((x.x + x.ancho / 2.0 - 960.0).abs() <= 1.0);
        }
    }

    #[test]
    fn versiculo_largo_se_reparte_con_cortes_en_puntuacion() {
        let mut m = Medidor::default();
        let t = "Entonces fueron llamados los escribanos del rey en el mes tercero, que es Siván, á veintitrés del mismo; y escribióse conforme á todo lo que mandó Mardochêo, á los Judíos, y á los sátrapas, y á los capitanes, y á los príncipes de las provincias que había desde la India hasta la Etiopía, ciento veintisiete provincias; á cada provincia según su escribir, y á cada pueblo conforme á su lengua, á los Judíos también conforme á su escritura y lengua.";
        let d = m.maquetar(t, "Ester 8:9", 1024, 768, 3);
        assert!(d.len() >= 2);
        assert_eq!(d.iter().map(Diapositiva::texto).collect::<Vec<_>>().join(" "), t);
        assert!(d.iter().all(|x| x.partes == d.len()));
    }

    #[test]
    fn la_suma_de_palabras_coincide_con_la_linea_entera() {
        let mut m = Medidor::default();
        let t = "Porque de tal manera amó Dios al mundo, que ha dado á su Hijo";
        let suma: f32 = t.split(' ').map(|p| m.palabra(p, 500)).sum::<f32>()
            + 12.0 * (m.palabra("a a", 500) - 2.0 * m.palabra("a", 500));
        let real = m.ancho_linea(t, REF, 500);
        assert!((suma - real).abs() / real < 0.01, "suma {suma} real {real}");
    }
}
