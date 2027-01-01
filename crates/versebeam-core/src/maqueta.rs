//! Reparto de un versículo en diapositivas que caben en la pantalla.
//!
//! Se mide con cosmic-text 0.15 y las mismas fuentes que dibuja iced, así
//! que lo que se mide es lo que se ve. Cada línea sale con su posición.

use crate::cita::Turno;
use cosmic_text::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping, Weight, Wrap, fontdb};
use std::collections::HashMap;

/// Fuentes incluidas (Source Serif 4 y Source Sans 3, licencia OFL).
pub mod fuentes {
    pub const SERIF_REGULAR: &[u8] = include_bytes!("../fuentes/SourceSerif4Subhead-Regular.ttf");
    pub const SERIF_SEMIBOLD: &[u8] = include_bytes!("../fuentes/SourceSerif4Subhead-Semibold.ttf");
    pub const SANS_REGULAR: &[u8] = include_bytes!("../fuentes/SourceSans3-Regular.ttf");
    pub const SANS_SEMIBOLD: &[u8] = include_bytes!("../fuentes/SourceSans3-Semibold.ttf");
    /// Familia del versículo y de la página del panel.
    pub const PROYECCION: &str = "Source Serif 4 Subhead";
    /// Familia de la cita y del resto del panel.
    pub const PANEL: &str = "Source Sans 3";
    pub const TODAS: [&[u8]; 4] = [SERIF_REGULAR, SERIF_SEMIBOLD, SANS_REGULAR, SANS_SEMIBOLD];
}

/// Cómo quiere la iglesia el texto de la proyección (se elige en Ajustes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Apariencia {
    /// Letra sin remates (Source Sans 3) en vez de la de libro.
    pub sans: bool,
    /// Los renglones al centro en vez de a la izquierda.
    pub centro: bool,
}

impl Apariencia {
    /// Familia y peso del versículo. La letra sin remates va seminegra: la
    /// normal es fina y de lejos se pierde.
    fn letra(self, peso: u16) -> (&'static str, u16) {
        if self.sans { (fuentes::PANEL, 600) } else { (fuentes::PROYECCION, peso) }
    }
}

/// Tamaños de letra que el operador puede elegir: de -3 a +3.
pub const TAMANOS: std::ops::RangeInclusive<i8> = -3..=3;

/// Proporciones de la diapositiva, relativas a la pantalla.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Estilo {
    /// Peso del versículo (400, Source Serif 4 Subhead).
    pub peso: u16,
    /// Alto de la letra en el tamaño 0, como fracción del alto de pantalla…
    pub letra: f32,
    /// …o del ancho de la pantalla, lo que dé menos.
    pub letra_ancho: f32,
    /// Cuánto crece la letra en cada paso de tamaño.
    pub paso: f32,
    /// Alto de línea, en múltiplos del tamaño de letra.
    pub interlineado: f32,
    /// Margen izquierdo, como fracción del ancho.
    pub margen_x: f32,
    /// Margen de arriba y de abajo, como fracción del alto.
    pub margen_y: f32,
    /// Ancho del texto como fracción del ancho: con lámina y sin ella.
    pub columna_lamina: f32,
    pub columna_sola: f32,
    /// Lo mismo con el texto al centro y sin lámina: más angosta, para no
    /// llegar al logo de la esquina.
    pub columna_centro: f32,
    /// Tamaño de la cita, como fracción del alto de pantalla…
    pub cita: f32,
    /// …o del ancho, lo que dé menos: en una pantalla vertical la cita no
    /// crece más que el versículo y el nombre de la Biblia entra entero.
    pub cita_ancho: f32,
    /// Espacio entre el versículo y la cita, como fracción del alto.
    pub separacion: f32,
}

impl Default for Estilo {
    fn default() -> Self {
        Self {
            peso: 400,
            letra: 0.078,
            letra_ancho: 0.0435,
            paso: 1.12,
            interlineado: 1.3,
            margen_x: 0.062,
            margen_y: 0.07,
            columna_lamina: 0.6,
            columna_sola: 0.78,
            columna_centro: 0.7,
            cita: 0.037,
            cita_ancho: 0.03,
            separacion: 0.05,
        }
    }
}

/// El nombre de la iglesia en la portada, medido: renglones dentro de la
/// columna del texto, apoyados sobre la ciudad.
#[derive(Clone, Debug, PartialEq)]
pub struct Portada {
    /// La pantalla para la que se midió.
    pub ancho: u32,
    pub alto: u32,
    pub nombre: Vec<Linea>,
    pub tam_nombre: f32,
    pub alto_nombre: f32,
    /// Dónde va el pie del logo, si hay: arriba del nombre.
    pub pie_logo: f32,
}

/// La base de la portada (el renglón de la ciudad), como fracción del alto.
pub const BASE_PORTADA: f32 = 0.9;
/// La letra de la ciudad en la portada: 3,7 % del alto, o 3 % del ancho en
/// una pantalla angosta (en 5:4 o más ancha da lo mismo).
pub fn tam_ciudad(w: f32, h: f32) -> f32 {
    (h * 0.037).min(w * 0.03)
}

/// Alto máximo del logo en la portada, como fracción del alto.
pub const LOGO_PORTADA: f32 = 0.15;

/// La lámina más ancha, en múltiplos del alto de la pantalla.
pub const LAMINA_MAX: f32 = 1.0;
/// Hasta qué fracción de su ancho una lámina no tiene caras (`laminas.toml`).
pub const SIN_CARAS: f32 = 0.5;

/// ¿Hay lugar para la lámina a la derecha? Solo en pantallas de 5:4 (1280×1024)
/// o más anchas; en una vertical o cuadrada el texto quedaría en una tira.
pub fn lamina_cabe(w: f32, h: f32) -> bool {
    w * 4.0 >= h * 5.0 - 1.0
}

impl Estilo {
    /// Caja del texto en una pantalla de `w`×`h`: izquierda, derecha, arriba, abajo.
    /// Con lámina, la derecha no pasa de la mitad sin caras de la lámina más
    /// ancha: en 4:3 ninguna letra cae sobre una cara.
    pub fn caja(&self, w: f32, h: f32, lamina: bool) -> (f32, f32, f32, f32) {
        let mx = w * self.margen_x;
        let ancho = if lamina && lamina_cabe(w, h) {
            let sin_caras = w - LAMINA_MAX * h * (1.0 - SIN_CARAS);
            (w * self.columna_lamina).min(sin_caras - mx - 0.02 * w)
        } else {
            w * self.columna_sola
        };
        (mx, mx + ancho, h * self.margen_y, h * (1.0 - self.margen_y))
    }

    /// La caja con el texto al centro. Con lámina es la misma, a su lado; sin
    /// lámina, queda en el medio de la pantalla.
    fn caja_de(&self, w: f32, h: f32, lamina: bool, centro: bool) -> (f32, f32, f32, f32) {
        let (izq, der, arriba, abajo) = self.caja(w, h, lamina);
        if centro && !(lamina && lamina_cabe(w, h)) {
            let mx = w * (1.0 - self.columna_centro) / 2.0;
            return (mx, w - mx, arriba, abajo);
        }
        (izq, der, arriba, abajo)
    }

    /// Las proporciones de media pantalla, para dos versiones lado a lado.
    fn de_mitad(self) -> Self {
        Self {
            letra: 0.062,
            letra_ancho: 0.068,
            margen_x: 0.09,
            columna_sola: 0.84,
            columna_centro: 0.84,
            cita: 0.032,
            cita_ancho: 0.05,
            ..self
        }
    }

    /// Tamaño de la letra del versículo en el tamaño 0.
    pub fn letra_normal(&self, w: f32, h: f32) -> f32 {
        (h * self.letra).min(w * self.letra_ancho)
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
    /// La letra del texto es Source Sans 3, no la de libro.
    pub sans: bool,
    pub lineas: Vec<Linea>,
    /// La cita (Source Sans 3 Semibold) y el nombre de la Biblia (Source Sans 3 Regular).
    pub cita: Linea,
    pub cita_tam: f32,
    pub cita_alto_linea: f32,
    /// El nombre de la versión (con «2 de 3» si va en varias pantallas): un
    /// renglón al lado de la cita, o uno o más debajo si ahí no entra.
    pub biblia: Vec<Linea>,
    pub biblia_tam: f32,
    /// Parte de un versículo que no entra en una sola pantalla (desde 0).
    pub parte: usize,
    pub partes: usize,
    /// Libro y capítulo: eligen la lámina. Lo pone el estado.
    pub lugar: Option<(usize, u16)>,
    /// La segunda versión, a la derecha. Entonces no hay grabado.
    pub otra: Option<Box<Diapositiva>>,
    /// Qué palabra del versículo es la primera de esta pantalla. Lo pone el estado.
    pub primera: usize,
    /// Las palabras marcadas, con su lugar. En `lineas` siguen enteras.
    pub marcas: Vec<Marca>,
    /// A quién le toca leer, arriba del texto (Source Sans 3 Semibold, del
    /// tamaño de la cita).
    pub turno: Option<Linea>,
}

/// Un pedazo de un renglón con palabras marcadas.
#[derive(Clone, Debug, PartialEq)]
pub struct Marca {
    pub renglon: usize,
    /// Lo que va antes, lo marcado y lo que sigue.
    pub antes: Linea,
    pub marcado: Linea,
    pub despues: Linea,
}

impl Diapositiva {
    /// El texto del versículo que muestra esta diapositiva.
    pub fn texto(&self) -> String {
        self.lineas.iter().map(|l| l.texto.as_str()).collect::<Vec<_>>().join(" ")
    }

    /// Lleva los renglones al medio de la caja. La cita y lo que va a su lado
    /// se mueven juntos.
    fn centrar(&mut self, izq: f32, der: f32) {
        let medio = |l: &mut Linea| l.x = (izq + (der - izq - l.ancho) / 2.0).max(izq).round();
        self.lineas.iter_mut().chain(&mut self.turno).for_each(medio);
        let al_lado = self.biblia.first().filter(|b| b.y == self.cita.y).map(|b| b.x + b.ancho);
        match al_lado {
            Some(fin) => {
                let dx = ((der - izq - (fin - self.cita.x)) / 2.0).max(0.0).round();
                self.cita.x += dx;
                self.biblia.iter_mut().for_each(|b| b.x += dx);
            }
            None => {
                medio(&mut self.cita);
                self.biblia.iter_mut().for_each(medio);
            }
        }
    }
}

const REF: f32 = 100.0;
/// La suma de palabras puede diferir unas centésimas de la línea entera;
/// se reserva este margen y la prueba `todo_cabe` lo verifica con la línea entera.
const SEGURIDAD: f32 = 0.985;

/// Texto, cita, Biblia, ancho, alto, tamaño de letra, si hay lámina, qué letra
/// y a quién le toca.
type Clave = (String, String, String, u32, u32, i8, Lugar, Apariencia, Option<&'static str>);

/// Cuánto de la pantalla usa el versículo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Lugar {
    Solo,
    ConLamina,
    /// Media pantalla: al lado va la otra versión.
    Mitad,
}

/// Mide texto con las fuentes de la proyección.
pub struct Medidor {
    fuentes: FontSystem,
    /// Ancho de cada palabra del versículo en `REF`, por letra y peso.
    palabras: HashMap<(&'static str, u16), HashMap<String, f32>>,
    /// Ancho de la cita y de los rótulos: se repiten en cada diapositiva.
    rotulos: HashMap<(u32, u16), HashMap<String, f32>>,
    cache: HashMap<Clave, Vec<Diapositiva>>,
    pub estilo: Estilo,
    /// La letra y la alineación de lo próximo que se reparta.
    pub apariencia: Apariencia,
    /// A quién le toca lo próximo que se reparta, en una lectura por turnos.
    pub turno: Option<Turno>,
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
            rotulos: HashMap::new(),
            cache: HashMap::new(),
            estilo,
            apariencia: Apariencia::default(),
            turno: None,
        }
    }

    pub fn cambiar_estilo(&mut self, estilo: Estilo) {
        if estilo != self.estilo {
            self.estilo = estilo;
            self.cache.clear();
        }
    }

    /// Ancho real de una línea entera del versículo, como la dibuja iced.
    pub fn ancho_linea(&mut self, texto: &str, tam: f32, peso: u16) -> f32 {
        self.ancho(texto, tam, fuentes::PROYECCION, peso)
    }

    /// Ancho real de una línea en cualquiera de las fuentes incluidas.
    /// El texto tal cual si entra en `ancho`; si no, cortado con «…» al final.
    pub fn acortar(&mut self, texto: &str, tam: f32, familia: &str, peso: u16, ancho: f32) -> String {
        if self.ancho(texto, tam, familia, peso) <= ancho {
            return texto.to_owned();
        }
        let letras: Vec<char> = texto.chars().collect();
        // Búsqueda binaria de cuántas letras entran con el «…».
        let (mut lo, mut hi) = (0, letras.len());
        while lo < hi {
            let medio = (lo + hi).div_ceil(2);
            let prueba: String = letras[..medio].iter().collect::<String>().trim_end().to_owned() + "…";
            if self.ancho(&prueba, tam, familia, peso) <= ancho { lo = medio } else { hi = medio - 1 }
        }
        if lo == 0 {
            return String::new();
        }
        letras[..lo].iter().collect::<String>().trim_end().to_owned() + "…"
    }

    /// Cuántas líneas ocupa `texto` partido por palabras en `ancho`, con el mismo
    /// motor de texto que la interfaz.
    pub fn lineas(&mut self, texto: &str, tam: f32, familia: &str, peso: u16, ancho: f32) -> usize {
        let mut b = Buffer::new(&mut self.fuentes, Metrics::new(tam, tam * 1.45));
        b.set_wrap(&mut self.fuentes, Wrap::WordOrGlyph);
        b.set_size(&mut self.fuentes, Some(ancho), None);
        let attrs = Attrs::new().family(Family::Name(familia)).weight(Weight(peso));
        b.set_text(&mut self.fuentes, texto, &attrs, Shaping::Advanced, None);
        b.shape_until_scroll(&mut self.fuentes, false);
        b.layout_runs().count()
    }

    pub fn ancho(&mut self, texto: &str, tam: f32, familia: &str, peso: u16) -> f32 {
        let mut b = Buffer::new(&mut self.fuentes, Metrics::new(tam, tam * 1.3));
        b.set_wrap(&mut self.fuentes, Wrap::None);
        b.set_size(&mut self.fuentes, None, None);
        let attrs = Attrs::new().family(Family::Name(familia)).weight(Weight(peso));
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

    /// Ancho de un pedazo del texto de esta diapositiva.
    pub fn ancho_en(&mut self, d: &Diapositiva, texto: &str) -> f32 {
        let familia = if d.sans { fuentes::PANEL } else { fuentes::PROYECCION };
        self.ancho(texto, d.tam, familia, d.peso)
    }

    /// Familia y peso de lo que se reparte. Por turnos, quien dirige va fino y
    /// todos en seminegra, con cualquiera de las dos letras.
    fn letra(&self, peso: u16) -> (&'static str, u16) {
        let (familia, peso) = self.apariencia.letra(peso);
        match self.turno {
            None => (familia, peso),
            Some(Turno::Lector) => (familia, 400),
            Some(Turno::Todos) => (familia, 600),
        }
    }

    fn palabra(&mut self, p: &str, peso: u16) -> f32 {
        let (familia, peso) = self.letra(peso);
        if let Some(&w) = self.palabras.get(&(familia, peso)).and_then(|m| m.get(p)) {
            return w;
        }
        let w = self.ancho(p, REF, familia, peso);
        self.palabras.entry((familia, peso)).or_default().insert(p.to_owned(), w);
        w
    }

    /// Como `ancho` con la fuente del panel, pero recuerda lo ya medido.
    fn ancho_rotulo(&mut self, texto: &str, tam: f32, peso: u16) -> f32 {
        let clave = (tam.to_bits(), peso);
        if let Some(&w) = self.rotulos.get(&clave).and_then(|m| m.get(texto)) {
            return w;
        }
        let w = self.ancho(texto, tam, fuentes::PANEL, peso);
        let medidos = self.rotulos.entry(clave).or_default();
        if medidos.len() > 1024 {
            medidos.clear();
        }
        medidos.insert(texto.to_owned(), w);
        w
    }

    /// Diapositivas de un versículo en una pantalla de `ancho`×`alto`.
    #[expect(
        clippy::too_many_arguments,
        reason = "son los datos de la clave del caché, uno por uno; agruparlos solo movería la lista"
    )]
    pub fn maquetar(
        &mut self,
        texto: &str,
        cita: &str,
        biblia: &str,
        ancho: u32,
        alto: u32,
        tamano: i8,
        lamina: bool,
    ) -> Vec<Diapositiva> {
        let lugar = if lamina { Lugar::ConLamina } else { Lugar::Solo };
        self.con_cache(texto, cita, biblia, ancho, alto, tamano, lugar)
    }

    /// El mismo versículo en dos versiones, lado a lado. Si una ocupa más
    /// pantallas, la otra se queda en la última suya hasta que termina.
    pub fn maquetar_doble(
        &mut self,
        versiones: [(&str, &str); 2],
        cita: &str,
        ancho: u32,
        alto: u32,
        tamano: i8,
    ) -> Vec<Diapositiva> {
        let mitad = ancho / 2;
        let [a, b] =
            versiones.map(|(texto, biblia)| self.con_cache(texto, cita, biblia, mitad, alto, tamano, Lugar::Mitad));
        let (Some(ua), Some(ub)) = (a.last(), b.last()) else { return a };
        (0..a.len().max(b.len()))
            .map(|k| {
                let mut d = a.get(k).unwrap_or(ua).clone();
                let mut o = b.get(k).unwrap_or(ub).clone();
                // Los dos textos empiezan a la misma altura.
                let arriba = |d: &Diapositiva| d.lineas.first().map_or(0.0, |l| l.y);
                let y = arriba(&d).min(arriba(&o));
                let correr = |d: &mut Diapositiva, dx: f32| {
                    let dy = y - arriba(d);
                    for l in d.lineas.iter_mut().chain([&mut d.cita]).chain(&mut d.biblia).chain(&mut d.turno) {
                        l.x += dx;
                        l.y += dy;
                    }
                    d.ancho = ancho;
                };
                correr(&mut d, 0.0);
                correr(&mut o, mitad as f32);
                d.otra = Some(Box::new(o));
                d
            })
            .collect()
    }

    /// Marca las palabras `desde..=hasta` del versículo en esta diapositiva.
    pub fn resaltar(&mut self, d: &mut Diapositiva, desde: usize, hasta: usize) {
        let mut n = d.primera;
        for (renglon, l) in d.lineas.iter().enumerate() {
            let ps: Vec<&str> = l.texto.split(' ').collect();
            let (a, b) = (desde.max(n), (hasta + 1).min(n + ps.len()));
            if a < b {
                let (a, b) = (a - n, b - n);
                // Se mide desde el comienzo del renglón: así cada pedazo cae
                // donde estaba en el renglón entero.
                let mut hasta_aca = |k: usize, espacio: &str| {
                    if k == 0 {
                        return 0.0;
                    }
                    self.ancho_en(d, &format!("{}{espacio}a", ps[..k].join(" "))) - self.ancho_en(d, "a")
                };
                let (x0, x1, x2) = (hasta_aca(a, " "), hasta_aca(b, ""), hasta_aca(b, " "));
                let pedazo = |ps: &[&str], x: f32, ancho: f32| Linea { texto: ps.join(" "), x: l.x + x, y: l.y, ancho };
                d.marcas.push(Marca {
                    renglon,
                    antes: pedazo(&ps[..a], 0.0, x0),
                    marcado: pedazo(&ps[a..b], x0, x1 - x0),
                    despues: pedazo(&ps[b..], x2, (l.ancho - x2).max(0.0)),
                });
            }
            n += ps.len();
        }
    }

    /// Qué palabra de la diapositiva está en ese punto (en píxeles del
    /// proyector). Entre dos palabras, la más cercana.
    pub fn palabra_en(&mut self, d: &Diapositiva, x: f32, y: f32) -> Option<usize> {
        let mut n = d.primera;
        for l in &d.lineas {
            let ps: Vec<&str> = l.texto.split(' ').collect();
            if (l.y..l.y + d.alto_linea).contains(&y) {
                if x < l.x - d.tam || x > l.x + l.ancho + d.tam {
                    return None;
                }
                let k = (1..ps.len()).find(|&k| l.x + self.ancho_en(d, &ps[..k].join(" ")) + d.tam * 0.12 > x);
                return Some(n + k.map_or(ps.len() - 1, |k| k - 1));
            }
            n += ps.len();
        }
        None
    }

    #[expect(clippy::too_many_arguments, reason = "los mismos datos que `maquetar`")]
    fn con_cache(
        &mut self,
        texto: &str,
        cita: &str,
        biblia: &str,
        ancho: u32,
        alto: u32,
        tamano: i8,
        lugar: Lugar,
    ) -> Vec<Diapositiva> {
        let turno = self.turno.map(Turno::nombre);
        let clave =
            (texto.to_owned(), cita.to_owned(), biblia.to_owned(), ancho, alto, tamano, lugar, self.apariencia, turno);
        if let Some(d) = self.cache.get(&clave) {
            return d.clone();
        }
        let d = self.calcular(texto, cita, biblia, ancho, alto, tamano, lugar);
        if self.cache.len() > 4096 {
            self.cache.clear();
        }
        self.cache.insert(clave, d.clone());
        d
    }

    #[expect(clippy::too_many_arguments, reason = "los mismos datos que `maquetar`")]
    fn calcular(
        &mut self,
        texto: &str,
        cita: &str,
        biblia: &str,
        ancho: u32,
        alto: u32,
        tamano: i8,
        lugar: Lugar,
    ) -> Vec<Diapositiva> {
        let e = if lugar == Lugar::Mitad { self.estilo.de_mitad() } else { self.estilo };
        let (w, h) = (ancho.max(64) as f32, alto.max(48) as f32);
        let (izq, der, arriba_caja, abajo_caja) = e.caja_de(w, h, lugar == Lugar::ConLamina, self.apariencia.centro);
        let util_x = der - izq;
        let paso = e.paso.powi(i32::from(tamano.clamp(*TAMANOS.start(), *TAMANOS.end())));
        let tam_normal = (e.letra_normal(w, h) * paso).round();
        // La letra se achica por una palabra larga, pero no a menos del 60 %:
        // una palabra que ni así entra (un texto sin espacios) se corta en pedazos.
        let tam_minimo = (tam_normal * 0.6).round().max(8.0);
        let entra = util_x * SEGURIDAD * REF / tam_minimo * 0.95;
        let palabras = self.cortar_largas(pegar_cortas(texto), entra, e.peso);
        let palabras: Vec<&str> = palabras.iter().map(String::as_str).collect();
        let base: Vec<f32> = palabras.iter().map(|p| self.palabra(p, e.peso)).collect();
        let espacio_ref = self.palabra("a a", e.peso) - 2.0 * self.palabra("a", e.peso);
        let cita_tam = (h * e.cita).min(w * e.cita_ancho).round();
        let cita_alto = (cita_tam * 1.25).round();
        let biblia_tam = cita_tam;
        let mut tam = tam_normal;
        // Una palabra más ancha que la línea achica la letra de este versículo.
        let mas_ancha = base.iter().copied().fold(0.0, f32::max);
        while tam > tam_minimo && mas_ancha * tam / REF > util_x * SEGURIDAD {
            tam -= 1.0;
        }
        let alto_linea = (tam * e.interlineado).round();
        let separacion = (h * e.separacion).round();
        let anchos: Vec<f32> = base.iter().map(|b| b * tam / REF).collect();
        let espacio = espacio_ref * tam / REF;
        let limite = util_x * SEGURIDAD;
        // A quién le toca va arriba, en un renglón como el de la cita.
        let turno = self.turno.map(|t| (t.nombre(), self.ancho_rotulo(t.nombre(), cita_tam, 600)));
        let cabeza = if turno.is_some() { cita_alto + (h * 0.012).round() } else { 0.0 };
        // Reparte el versículo dejando lugar abajo para `pie` (la cita, en uno
        // o dos renglones).
        let reparte = |pie: f32| {
            let util_y = abajo_caja - arriba_caja - cabeza - separacion - pie;
            let max_lineas = ((util_y / alto_linea).floor() as usize).max(1);
            repartir(&palabras, &anchos, &|i: usize, j: usize| {
                lineas(&anchos[i..j], espacio, limite).len() <= max_lineas
            })
        };
        let mut cortes = reparte(cita_alto);
        let mut partes = cortes.len() - 1;
        let cita_ancho = self.ancho_rotulo(cita, cita_tam, 600);
        // El nombre de la versión va después de la cita. Si el versículo va en
        // varias pantallas, antes dice cuál es («2 de 3»). Si eso no entra al
        // lado de la cita, baja a uno o más renglones propios (por palabras, y
        // una palabra que sola no entra, por letras), y el versículo se reparte
        // de nuevo con esos renglones reservados. Nunca se acorta con «…».
        let rotulo = |k: usize, partes: usize| {
            if partes > 1 { format!("{} de {partes} · {biblia}", k + 1) } else { biblia.to_owned() }
        };
        let al_lado = der - (izq + cita_ancho + cita_tam * 0.6);
        let debajo = der - izq;
        // Renglones del rótulo debajo de la cita: 0 si va al lado.
        let mut renglones = 0;
        loop {
            let rotulos: Vec<String> = (0..partes).map(|k| rotulo(k, partes)).collect();
            let hace_falta = if rotulos.iter().all(|r| self.ancho_rotulo(r, biblia_tam, 400) <= al_lado) {
                0
            } else {
                rotulos.iter().map(|r| self.partir(r, biblia_tam, fuentes::PANEL, 400, debajo).len()).max().unwrap_or(1)
            };
            if hace_falta <= renglones {
                break;
            }
            renglones = hace_falta;
            cortes = reparte((1 + renglones) as f32 * cita_alto);
            partes = cortes.len() - 1;
        }
        let pie = (1 + renglones) as f32 * cita_alto;
        let biblias: Vec<Vec<Linea>> = (0..partes)
            .map(|k| {
                let r = rotulo(k, partes);
                if renglones == 0 {
                    let ancho = self.ancho_rotulo(&r, biblia_tam, 400);
                    vec![Linea { texto: r, x: (izq + cita_ancho + cita_tam * 0.6).round(), y: 0.0, ancho }]
                } else {
                    self.partir(&r, biblia_tam, fuentes::PANEL, 400, debajo)
                        .into_iter()
                        .enumerate()
                        .map(|(n, texto)| {
                            let ancho = self.ancho(&texto, biblia_tam, fuentes::PANEL, 400);
                            Linea { texto, x: izq.round(), y: (n + 1) as f32 * cita_alto, ancho }
                        })
                        .collect()
                }
            })
            .collect();
        let Apariencia { sans, centro } = self.apariencia;
        let (_, peso) = self.letra(e.peso);
        (0..partes)
            .map(|k| {
                let (i, j) = (cortes[k], cortes[k + 1]);
                let filas = equilibrar(&anchos[i..j], espacio, limite);
                let bloque = cabeza + filas.len() as f32 * alto_linea + separacion + pie;
                let arriba = (arriba_caja + (abajo_caja - arriba_caja - bloque) / 2.0).max(arriba_caja).round();
                let turno = turno.map(|(n, ancho)| Linea { texto: n.to_owned(), x: izq.round(), y: arriba, ancho });
                let arriba = arriba + cabeza;
                let lineas = filas
                    .iter()
                    .enumerate()
                    .map(|(n, &(a, b, ancho_fila))| Linea {
                        texto: palabras[i + a..i + b].join(" "),
                        x: izq.round(),
                        y: arriba + n as f32 * alto_linea,
                        ancho: ancho_fila,
                    })
                    .collect();
                let cita_y = arriba + filas.len() as f32 * alto_linea + separacion;
                let cita = Linea { texto: cita.to_owned(), x: izq.round(), y: cita_y, ancho: cita_ancho };
                // Los renglones del rótulo, relativos a la cita.
                let biblia = biblias[k].iter().map(|l| Linea { y: cita_y + l.y, ..l.clone() }).collect();
                let mut d = Diapositiva {
                    ancho,
                    alto,
                    tam,
                    alto_linea,
                    peso,
                    sans,
                    lineas,
                    cita,
                    cita_tam,
                    cita_alto_linea: cita_alto,
                    biblia,
                    biblia_tam,
                    parte: k,
                    partes,
                    lugar: None,
                    otra: None,
                    primera: 0,
                    marcas: Vec::new(),
                    turno,
                };
                if centro {
                    d.centrar(izq, der);
                }
                d
            })
            .collect()
    }
}

impl Medidor {
    /// Mide el nombre de la iglesia para la portada de una pantalla de
    /// `ancho`×`alto`, con lugar arriba para el logo si `logo`.
    pub fn portada(&mut self, nombre: &str, ancho: u32, alto: u32, lamina: bool, logo: bool) -> Portada {
        let (w, h) = (ancho.max(64) as f32, alto.max(48) as f32);
        let (izq, der, arriba, _) = self.estilo.caja(w, h, lamina);
        // El nombre se apoya sobre la ciudad (un renglón de Source Sans de
        // `tam_ciudad`, sobre la base) y no sube más que el margen de
        // arriba, más el logo y su aire si hay logo.
        let pie = h * BASE_PORTADA - tam_ciudad(w, h) * 1.25 - h * 0.022;
        let tope = arriba + if logo { h * (LOGO_PORTADA + 0.04) } else { 0.0 };
        // 8,8 % del alto, o 7,05 % del ancho en una pantalla angosta (en 5:4 o
        // más ancha da lo mismo).
        let mut tam = (h * 0.088).min(w * 0.0705);
        let renglones = loop {
            let r = self.partir(nombre, tam, fuentes::PROYECCION, 600, der - izq);
            if pie - r.len() as f32 * tam * 1.1 >= tope || tam <= 8.0 {
                break r;
            }
            tam = (tam - 1.0).max(8.0);
        };
        let alto_nombre = tam * 1.1;
        let n = renglones.len() as f32;
        let nombre = renglones
            .into_iter()
            .enumerate()
            .map(|(k, texto)| {
                let ancho = self.ancho(&texto, tam, fuentes::PROYECCION, 600);
                Linea { texto, x: izq, y: pie - (n - k as f32) * alto_nombre, ancho }
            })
            .collect();
        Portada { ancho, alto, nombre, tam_nombre: tam, alto_nombre, pie_logo: pie - n * alto_nombre - h * 0.04 }
    }

    /// Parte `texto` en renglones de `ancho` como máximo: por palabras, y una
    /// palabra que sola no entra, por letras.
    fn partir(&mut self, texto: &str, tam: f32, familia: &str, peso: u16, ancho: f32) -> Vec<String> {
        let mut renglones = Vec::new();
        let mut actual = String::new();
        for palabra in texto.split(' ') {
            let prueba = if actual.is_empty() { palabra.to_owned() } else { format!("{actual} {palabra}") };
            if self.ancho(&prueba, tam, familia, peso) <= ancho {
                actual = prueba;
                continue;
            }
            if !actual.is_empty() {
                renglones.push(std::mem::take(&mut actual));
            }
            for c in palabra.chars() {
                let mut con = actual.clone();
                con.push(c);
                if !actual.is_empty() && self.ancho(&con, tam, familia, peso) > ancho {
                    renglones.push(std::mem::replace(&mut actual, c.to_string()));
                } else {
                    actual = con;
                }
            }
        }
        if !actual.is_empty() {
            renglones.push(actual);
        }
        renglones
    }

    /// Parte en pedazos las palabras más anchas que `entra` (en la medida de referencia).
    fn cortar_largas(&mut self, palabras: Vec<String>, entra: f32, peso: u16) -> Vec<String> {
        let mut out = Vec::with_capacity(palabras.len());
        for p in palabras {
            if self.palabra(&p, peso) <= entra {
                out.push(p);
                continue;
            }
            let (mut pedazo, mut ancho) = (String::new(), 0.0);
            for c in p.chars() {
                let a = self.palabra(c.encode_utf8(&mut [0; 4]), peso);
                if !pedazo.is_empty() && ancho + a > entra {
                    out.push(std::mem::take(&mut pedazo));
                    ancho = 0.0;
                }
                pedazo.push(c);
                ancho += a;
            }
            out.push(pedazo);
        }
        out
    }
}

mod canto;

/// Las palabras de una letra («á», «y», «o») van pegadas a la siguiente: así
/// ninguna línea termina en una de ellas. Al unir con espacios sale el texto.
fn pegar_cortas(texto: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut pendiente: Option<String> = None;
    for p in texto.split_whitespace() {
        let (p, unida) = match pendiente.take() {
            Some(previa) => (format!("{previa} {p}"), previa.contains(' ')),
            None => (p.to_owned(), false),
        };
        let ultima = p.rsplit(' ').next().unwrap_or("");
        let mut letras = ultima.chars();
        // Se pega a lo sumo dos veces («y á su»): una fila de letras sueltas no
        // se vuelve un bloque que no entra en la línea.
        if !unida && letras.next().is_some_and(char::is_alphabetic) && letras.next().is_none() {
            pendiente = Some(p);
        } else {
            out.push(p);
        }
    }
    out.extend(pendiente);
    out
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
    // alcance[i]: hasta dónde llega una diapositiva que empieza en i. Crece con i
    // (menos palabras nunca ocupan más), así que se calcula con dos punteros.
    let mut alcance = vec![0usize; n];
    let mut j = 1;
    for (i, a) in alcance.iter_mut().enumerate() {
        j = j.max(i + 1);
        while j < n && caben(i, j + 1) {
            j += 1;
        }
        *a = j;
    }
    // La menor cantidad de diapositivas: el corte voraz.
    let (mut k, mut i) = (0, 0);
    while i < n {
        i = alcance[i];
        k += 1;
    }
    let mut suma = vec![0.0f32; n + 1];
    for (x, a) in anchos.iter().enumerate() {
        suma[x + 1] = suma[x] + a;
    }
    let ideal = total / k as f32;
    // costo[p][j]: mejor costo para cubrir palabras[..j] con p partes parejas.
    let mut costo = vec![vec![f32::INFINITY; n + 1]; k + 1];
    let mut previo = vec![vec![0usize; n + 1]; k + 1];
    costo[0][0] = 0.0;
    for p in 1..=k {
        for i in (p - 1)..n {
            if costo[p - 1][i].is_infinite() {
                continue;
            }
            for j in (i + 1)..=alcance[i] {
                let desvio = (suma[j] - suma[i] - ideal) / ideal;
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
    (0..=n).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn juan_3_16_en_una_pantalla_a_la_izquierda() {
        let mut m = Medidor::default();
        let t = "Porque de tal manera amó Dios al mundo, que ha dado á su Hijo unigénito, para que todo aquel que en él cree, no se pierda, mas tenga vida eterna.";
        let d = m.maquetar(t, "Juan 3:16", "RV", 1920, 1080, 0, true);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].texto(), t);
        let l = &d[0].lineas;
        assert!(l.len() >= 3 && l.len() <= 6, "{} líneas", l.len());
        // Equilibrado: ninguna línea queda muy corta.
        let max = l.iter().map(|x| x.ancho).fold(0.0, f32::max);
        assert!(l.iter().all(|x| x.ancho > max * 0.55), "{l:#?}");
        // Alineado a la izquierda de la caja y antes de la lámina.
        let (izq, der, _, _) = m.estilo.caja(1920.0, 1080.0, true);
        for x in l {
            assert!((x.x - izq.round()).abs() <= 0.5, "{x:?}");
            assert!(x.x + x.ancho <= der && der <= 1920.0 * 0.67);
        }
    }

    #[test]
    fn versiculo_largo_se_reparte_con_cortes_en_puntuacion() {
        let mut m = Medidor::default();
        let t = "Entonces fueron llamados los escribanos del rey en el mes tercero, que es Siván, á veintitrés del mismo; y escribióse conforme á todo lo que mandó Mardochêo, á los Judíos, y á los sátrapas, y á los capitanes, y á los príncipes de las provincias que había desde la India hasta la Etiopía, ciento veintisiete provincias; á cada provincia según su escribir, y á cada pueblo conforme á su lengua, á los Judíos también conforme á su escritura y lengua.";
        let d = m.maquetar(t, "Ester 8:9", "RV", 1024, 768, 3, true);
        assert!(d.len() >= 2);
        assert_eq!(d.iter().map(Diapositiva::texto).collect::<Vec<_>>().join(" "), t);
        assert!(d.iter().all(|x| x.partes == d.len()));
        // La iglesia ve que es una continuación.
        for (k, x) in d.iter().enumerate() {
            assert_eq!(x.cita.texto, "Ester 8:9");
            assert_eq!(x.biblia.len(), 1);
            assert_eq!(x.biblia[0].texto, format!("{} de {} · RV", k + 1, d.len()));
            assert!(x.biblia[0].x >= x.cita.x + x.cita.ancho);
        }
        let corto = m.maquetar("Jesús lloró.", "Juan 11:35", "RV", 1024, 768, 0, true);
        assert_eq!((corto[0].cita.texto.as_str(), corto[0].biblia[0].texto.as_str()), ("Juan 11:35", "RV"));
    }

    #[test]
    fn la_suma_de_palabras_coincide_con_la_linea_entera() {
        let mut m = Medidor::default();
        let t = "Porque de tal manera amó Dios al mundo, que ha dado á su Hijo";
        let suma: f32 = t.split(' ').map(|p| m.palabra(p, 400)).sum::<f32>()
            + 12.0 * (m.palabra("a a", 400) - 2.0 * m.palabra("a", 400));
        let real = m.ancho_linea(t, REF, 400);
        assert!((suma - real).abs() / real < 0.01, "suma {suma} real {real}");
    }

    /// La lámina va a la derecha: en una pantalla más angosta que 5:4 (un
    /// televisor girado, un monitor cuadrado) no hay lugar para ella y el
    /// versículo se arma como sin lámina.
    #[test]
    fn en_pantalla_vertical_o_cuadrada_no_hay_lamina() {
        let mut m = Medidor::default();
        let t =
            "Entonces fueron llamados los escribanos del rey en el mes tercero, que es Siván, á veintitrés del mismo.";
        for (w, h) in [(768, 1366), (1080, 1920), (1200, 1200), (1024, 1366)] {
            assert_eq!(
                m.maquetar(t, "Ester 8:9", "Reina-Valera 1909", w, h, 0, true),
                m.maquetar(t, "Ester 8:9", "Reina-Valera 1909", w, h, 0, false),
                "{w}x{h}"
            );
            assert_eq!(m.estilo.caja(w as f32, h as f32, true), m.estilo.caja(w as f32, h as f32, false), "{w}x{h}");
        }
        // En 5:4 y más ancho, la lámina sigue.
        assert!(lamina_cabe(1280.0, 1024.0) && lamina_cabe(1024.0, 768.0) && lamina_cabe(1920.0, 1080.0));
        assert!(!lamina_cabe(1200.0, 1200.0) && !lamina_cabe(768.0, 1366.0));
    }

    /// Un nombre de Biblia del largo máximo que se acepta (60 letras), con
    /// espacios o sin ellos, se lee entero: nunca con «…».
    #[test]
    fn nombre_de_biblia_de_60_letras_se_lee_entero() {
        let mut m = Medidor::default();
        let nombres = [
            "Nueva Versión Internacional de Estudio con Notas, del año 26",
            "Versionmuylargasinespaciosparaverquepasaconlaspalabrasentera",
        ];
        assert!(nombres.iter().all(|n| n.chars().count() == 60));
        let ester = "Entonces fueron llamados los escribanos del rey en el mes tercero, que es Siván, á veintitrés del mismo; y escribióse conforme á todo lo que mandó Mardochêo, á los Judíos, y á los sátrapas, y á los capitanes, y á los príncipes de las provincias que había desde la India hasta la Etiopía, ciento veintisiete provincias; á cada provincia según su escribir, y á cada pueblo conforme á su lengua, á los Judíos también conforme á su escritura y lengua.";
        for nombre in nombres {
            for (texto, cita) in [("Jesús lloró.", "Juan 11:35"), (ester, "Ester 8:9")] {
                for (w, h) in [(1920, 1080), (1366, 768), (1024, 768), (1280, 1024), (1080, 1920), (1200, 1200)] {
                    for t in TAMANOS {
                        for lamina in [true, false] {
                            let (izq, der, _, inf) = m.estilo.caja(w as f32, h as f32, lamina);
                            for d in m.maquetar(texto, cita, nombre, w, h, t, lamina) {
                                let junto: String = d.biblia.iter().map(|b| b.texto.replace(' ', "")).collect();
                                let rotulo = if d.partes > 1 {
                                    format!("{} de {} · {nombre}", d.parte + 1, d.partes)
                                } else {
                                    nombre.to_owned()
                                };
                                assert_eq!(junto, rotulo.replace(' ', ""), "{w}x{h} t{t} {lamina}");
                                for b in &d.biblia {
                                    let real = m.ancho(&b.texto, d.biblia_tam, fuentes::PANEL, 400);
                                    assert!(
                                        b.x >= izq - 0.5 && b.x + real <= der + 0.5,
                                        "{w}x{h} t{t} {lamina}: {b:?}"
                                    );
                                    assert!(
                                        b.y + d.cita_alto_linea <= inf + 0.5,
                                        "{w}x{h} t{t} {lamina}: {b:?} bajo {inf}"
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// El nombre de la iglesia (hasta 80 letras, con o sin espacios) entra
    /// entero en la portada de cualquier pantalla, con logo o sin él: dentro
    /// de la columna, debajo del margen de arriba y del lugar del logo.
    #[test]
    fn portada_el_nombre_entra_entero_en_cualquier_pantalla() {
        let mut m = Medidor::default();
        let nombres = [
            "Iglesia Central",
            "Iglesia de Dios en Cristo Jesús, Roca de la Eternidad y el Monte de Sion, Gloria",
            "Iglesiaevangelicadelossantosdeloultimosdiasenlaciudaddelvallealtodelsurdelpaisxy",
        ];
        for n in &nombres[1..] {
            assert_eq!(n.chars().count(), 80, "{n}");
        }
        for nombre in nombres {
            for (w, h) in [(1920, 1080), (1366, 768), (1024, 768), (1280, 1024), (1080, 1920), (1200, 1200), (800, 600)]
            {
                for lamina in [true, false] {
                    for logo in [true, false] {
                        let p = m.portada(nombre, w, h, lamina, logo);
                        let (wf, hf) = (w as f32, h as f32);
                        let (izq, der, arriba, _) = m.estilo.caja(wf, hf, lamina);
                        let junto: String = p.nombre.iter().map(|l| l.texto.replace(' ', "")).collect();
                        assert_eq!(junto, nombre.replace(' ', ""), "{w}x{h} {lamina} {logo}");
                        for l in &p.nombre {
                            let real = m.ancho(&l.texto, p.tam_nombre, fuentes::PROYECCION, 600);
                            assert!(l.x >= izq - 0.5 && l.x + real <= der + 0.5, "{w}x{h} {lamina} {logo}: {l:?}");
                        }
                        let tope = if logo { arriba + hf * LOGO_PORTADA } else { arriba };
                        assert!(p.nombre[0].y >= tope - 0.5, "{w}x{h} {lamina} {logo}: arriba en {}", p.nombre[0].y);
                        assert!(p.pie_logo >= arriba + hf * LOGO_PORTADA - 0.5 || !logo, "{w}x{h}: logo afuera");
                    }
                }
            }
        }
    }

    #[test]
    fn ninguna_linea_termina_en_una_palabra_de_una_letra() {
        let mut m = Medidor::default();
        let t = "Porque de tal manera amó Dios al mundo, que ha dado á su Hijo unigénito, para que todo aquel que en él cree, no se pierda, mas tenga vida eterna.";
        let t2 = "Diciendo en alta voz: Temed á Dios, y dadle honra; porque la hora de su juicio es venida; y adorad á aquel que ha hecho el cielo y la tierra y el mar y las fuentes de las aguas.";
        for texto in [t, t2] {
            for (w, h) in [(1920, 1080), (1366, 768), (1024, 768)] {
                for d in m.maquetar(texto, "Cita", "RV", w, h, 0, true) {
                    assert_eq!(d.texto().split(' ').count(), d.texto().split_whitespace().count());
                    for l in &d.lineas[..d.lineas.len() - 1] {
                        let ultima = l.texto.rsplit(' ').next().unwrap_or("");
                        assert!(ultima.chars().count() > 1, "{w}x{h}: línea termina en «{ultima}»: {}", l.texto);
                    }
                }
            }
        }
    }

    /// Un versículo enorme de una Biblia importada no congela la app.
    #[test]
    fn versiculo_enorme_se_reparte_rapido() {
        let mut m = Medidor::default();
        let t = vec!["palabra"; 5000].join(" ");
        let reloj = std::time::Instant::now();
        let d = m.maquetar(&t, "Juan 3:16", "RV", 1920, 1080, 5, true);
        let ms = reloj.elapsed().as_millis();
        assert_eq!(d.iter().map(Diapositiva::texto).collect::<Vec<_>>().join(" "), t);
        assert!(ms < 3000, "tardó {ms} ms en repartir 5000 palabras");
    }

    /// Muchas palabras de una letra seguidas no forman un bloque gigante que achique la letra.
    #[test]
    fn letras_sueltas_seguidas_no_achican_la_letra() {
        let mut m = Medidor::default();
        let normal = m.maquetar("Porque de tal manera amó Dios al mundo.", "C", "RV", 1920, 1080, 0, true)[0].tam;
        let letras = "a b c d e f g h i j k l m n o p q r s t u v w x y z ".repeat(3);
        let d = m.maquetar(letras.trim(), "C", "RV", 1920, 1080, 0, true);
        assert_eq!(d[0].tam, normal);
    }

    /// Un texto sin espacios (chino, japonés, o una
    /// palabra larguísima) se corta en líneas y no sale de la pantalla.
    #[test]
    fn texto_sin_espacios_se_corta_y_cabe() {
        let mut m = Medidor::default();
        let normal = m.maquetar("Porque de tal manera amó Dios al mundo.", "C", "RV", 1920, 1080, 0, true)[0].tam;
        for t in ["y".repeat(1500), "abcdefghij".repeat(30)] {
            let d = m.maquetar(&t, "Juan 3:16", "RV", 1920, 1080, 0, true);
            let (izq, der, _, _) = Estilo::default().caja(1920.0, 1080.0, true);
            for x in &d {
                assert!(x.tam >= normal * 0.6, "letra {} de {normal}", x.tam);
                for l in &x.lineas {
                    assert!(l.x + l.ancho <= der + 0.5 && l.x >= izq - 0.5, "línea de {} px", l.ancho);
                }
            }
            assert_eq!(d.iter().map(Diapositiva::texto).collect::<String>().replace(' ', ""), t);
        }
    }

    /// Ronda 3: un nombre de versión largo se acorta con «…» y no llega a la
    /// séptima columna, en ninguna pantalla ni tamaño de letra.
    #[test]
    fn nombre_de_biblia_largo_no_toca_la_columna() {
        let mut m = Medidor::default();
        let nombre = "Reina-Valera Antigua 1909 (edición revisada con notas al pie)";
        for (w, h) in [(1920, 1080), (1024, 768), (800, 600)] {
            for t in [-3, 0, 8] {
                let d = &m.maquetar("Y lloró Jesús.", "2 Tesalonicenses 3:18", nombre, w, h, t, true)[0];
                let (_, der, _, _) = Estilo::default().caja(w as f32, h as f32, true);
                for b in &d.biblia {
                    assert!(b.x + b.ancho <= der + 0.5, "{w}x{h} {t}: {b:?}");
                }
            }
        }
    }
}
