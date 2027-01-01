//! Una Biblia en memoria y sus dos formatos de archivo: USFX y texto plano.
//!
//! Texto plano: una línea por versículo, `Juan 3:16<TAB>texto`. Las líneas
//! vacías y las que empiezan con `#` se ignoran; `#nombre: ...` le da nombre.

use crate::libros::{self, Idioma, LIBROS};

/// Lo que Source Serif 4 y Source Sans 3 dibujan: latín, griego, cirílico y su puntuación.
/// Otra letra se dibujaría con una fuente del sistema, más ancha que la medida,
/// y saldría de la pantalla.
/// Sin los caracteres invisibles que cambian la dirección del texto.
pub(crate) fn se_puede_dibujar(c: char) -> bool {
    static TIENEN: std::sync::OnceLock<Vec<bool>> = std::sync::OnceLock::new();
    let tienen = TIENEN.get_or_init(|| {
        use cosmic_text::skrifa::{FontRef, MetadataProvider as _};
        let fuentes: Vec<FontRef<'_>> = [
            crate::maqueta::fuentes::SERIF_REGULAR,
            crate::maqueta::fuentes::SERIF_SEMIBOLD,
            crate::maqueta::fuentes::SANS_REGULAR,
            crate::maqueta::fuentes::SANS_SEMIBOLD,
        ]
        .iter()
        .filter_map(|d| FontRef::new(d).ok())
        .collect();
        (0..=FIN_DIBUJABLE).map(|n| fuentes.iter().any(|f| f.charmap().map(n).is_some())).collect()
    });
    let n = u32::from(c);
    // Un carácter de control o un lugar sin letra asignada no está en ninguna
    // de las cuatro fuentes: se dibujaba como un hueco o con otro alfabeto.
    // (La serif no trae el griego con acentos; esas letras salen de la sans,
    // que se mide igual.)
    matches!(n, 0x20..=0x52F | 0x1E00..=0x1FFF | 0x2010..=0x2027 | 0x2030..=0x205E | 0x20A0..=0x20CF | 0x2100..=0x214F)
        && tienen.get(n as usize).copied().unwrap_or(false)
}

/// El último lugar que puede pasar `se_puede_dibujar`.
const FIN_DIBUJABLE: u32 = 0x214F;

/// Marcas (tildes, diéresis) seguidas sobre una misma letra: más de tres se
/// apilan hasta salir de la pantalla.
pub(crate) fn marcas_apiladas(texto: &str) -> bool {
    let mut seguidas = 0;
    texto.chars().any(|c| {
        seguidas = if es_marca(c) { seguidas + 1 } else { 0 };
        seguidas > 3
    })
}

/// Una marca que va sobre la letra de antes (tilde o diéresis sueltas, como
/// en un texto descompuesto): no es una letra más.
pub(crate) fn es_marca(c: char) -> bool {
    matches!(u32::from(c), 0x300..=0x36F | 0x483..=0x489)
}

/// Letras de un texto, sin contar las marcas sueltas: «José» son 4 letras
/// escrito con «é» o con «e» y una tilde aparte.
pub(crate) fn letras(texto: &str) -> usize {
    texto.chars().filter(|&c| !es_marca(c)).count()
}

/// Letras como máximo del nombre de una versión.
pub const MAX_NOMBRE: usize = 60;

/// Letras como máximo de un versículo importado. El más largo de la RV1909
/// (Ester 8:9) tiene unas 530; uno de decenas de miles congelaba la app.
pub const MAX_LETRAS: usize = 2000;

/// Hasta dónde llegan los capítulos y los versículos: el Salmo 119 tiene 176, y
/// alguna Biblia trae el Salmo 151. Se reserva lugar para todos los de antes.
const MAX_NUMERO: u16 = 200;

/// Una versión completa, cargada en memoria.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Biblia {
    pub nombre: String,
    /// `libros[l][c - 1][v - 1]`. Un libro sin capítulos no está en esta
    /// versión; un versículo vacío no existe en ella.
    pub libros: Vec<Vec<Vec<Box<str>>>>,
    /// Los que la iglesia pegó de otra versión, y cómo se nombra cada uno.
    prestados: std::collections::BTreeMap<(usize, u16, u16), Box<str>>,
    indice: crate::buscar::Perezoso,
    /// El de su texto: en ese se nombran los libros.
    idioma: Idioma,
}

/// Una versión completa que viene en el programa, comprimida.
pub struct Incluida {
    /// Con esto se la nombra en los archivos guardados: no se cambia.
    pub id: &'static str,
    pub nombre: &'static str,
    /// El botón que la elige.
    pub corto: &'static str,
    /// Una línea que ayuda a elegir.
    pub detalle: &'static str,
    datos: &'static [u8],
}

macro_rules! texto {
    ($id:literal) => {
        include_bytes!(concat!(env!("OUT_DIR"), "/", $id, ".z"))
    };
}

/// La de siempre: la primera de la lista.
pub const BASE: &str = "Reina-Valera 1909";
pub const NOMBRE_SENCILLA: &str = "Biblia en Español Sencillo";

/// De dónde salen y con qué permiso: `LICENCIAS-DE-TERCEROS.md`.
pub static INCLUIDAS: &[Incluida] = &[
    Incluida {
        id: "rv1909",
        nombre: BASE,
        corto: "RV 1909",
        detalle: "biblia.detalle_rv1909",
        datos: texto!("rv1909"),
    },
    Incluida {
        id: "gomez",
        nombre: "Reina Valera Gómez",
        corto: "RV Gómez",
        detalle: "biblia.detalle_gomez",
        datos: texto!("gomez"),
    },
    Incluida {
        id: "sencilla",
        nombre: NOMBRE_SENCILLA,
        corto: "Sencilla",
        detalle: "biblia.detalle_sencilla",
        datos: texto!("sencilla"),
    },
    Incluida {
        id: "libre",
        nombre: "Versión Biblia Libre",
        corto: "Libre",
        detalle: "biblia.detalle_libre",
        datos: texto!("libre"),
    },
    Incluida {
        id: "kjv",
        nombre: "King James Version",
        corto: "KJV",
        detalle: "biblia.detalle_kjv",
        datos: texto!("kjv"),
    },
];

impl Biblia {
    pub fn vacia(nombre: &str) -> Self {
        Self {
            nombre: nombre.to_owned(),
            libros: vec![Vec::new(); LIBROS.len()],
            prestados: Default::default(),
            indice: Default::default(),
            idioma: Idioma::default(),
        }
    }

    pub fn idioma(&self) -> Idioma {
        self.idioma
    }

    /// La de siempre. La prueba `biblias_incluidas` comprueba que se lee
    /// entera; si algún día no se pudiera, la app abre sin versículos en vez
    /// de caerse.
    pub fn rv1909() -> Self {
        Self::incluida("rv1909").unwrap_or_else(|_| Self::vacia(BASE))
    }

    /// Una de las que vienen en el programa.
    pub fn incluida(id: &str) -> Result<Self, String> {
        let i = INCLUIDAS.iter().find(|i| i.id == id).ok_or_else(|| id.to_owned())?;
        let texto = miniz_oxide::inflate::decompress_to_vec(i.datos).map_err(|e| e.to_string())?;
        let mut b = Self::leer_texto(&String::from_utf8(texto).map_err(|e| e.to_string())?)?;
        // Su fuente trae un solo versículo sin texto (1 Samuel 13:1, «***»):
        // ese se muestra de la 1909, y lo dice.
        if let Some(l) = libros::por_codigo("1SA").filter(|_| id == "sencilla") {
            let de_la_1909 = "Había ya Saúl reinado un año; y reinado que hubo dos años sobre Israel,";
            b.prestar((l, 13, 1), de_la_1909, BASE);
        }
        // No trae los versículos que faltan en los manuscritos más antiguos
        // (Juan 5:4, Hechos 8:37…). Quien los pida los ve de la 1909.
        if id == "libre" {
            b.completar_con(&Self::rv1909());
        }
        Ok(b)
    }

    fn completar_con(&mut self, otra: &Self) {
        for (l, caps) in otra.libros.iter().enumerate() {
            for (c, vs) in (1..).zip(caps) {
                for (v, texto) in (1..).zip(vs) {
                    if self.versiculo(l, c, v).is_some() {
                        continue;
                    }
                    let lugar = self.libros.get_mut(l).and_then(|x| x.get_mut(usize::from(c) - 1));
                    let Some(capitulo) = lugar else { continue };
                    if capitulo.len() < usize::from(v) {
                        capitulo.resize(usize::from(v), "".into());
                    }
                    capitulo[usize::from(v) - 1] = texto.clone();
                    self.prestados.insert((l, c, v), otra.nombre.clone().into());
                }
            }
        }
    }

    /// Para buscar por palabras. La primera vez tarda: la app lo arma en el
    /// hilo que lee la Biblia.
    pub fn indice(&self) -> &crate::buscar::Indice {
        self.indice.de(self)
    }

    /// Texto del versículo, si existe en esta versión.
    pub fn versiculo(&self, libro: usize, cap: u16, vers: u16) -> Option<&str> {
        let t = self.capitulo(libro, cap)?.get(usize::from(vers).checked_sub(1)?)?;
        (!t.is_empty()).then_some(&**t)
    }

    /// Versículos de un capítulo (índice 0 = versículo 1).
    pub fn capitulo(&self, libro: usize, cap: u16) -> Option<&[Box<str>]> {
        let c = self.libros.get(libro)?.get(usize::from(cap).checked_sub(1)?)?;
        (!c.is_empty()).then_some(c)
    }

    pub fn capitulos(&self, libro: usize) -> u16 {
        self.libros.get(libro).map_or(0, |l| l.len() as u16)
    }

    /// Todavía no se leyó ningún libro.
    pub fn esta_vacia(&self) -> bool {
        self.libros.iter().all(Vec::is_empty)
    }

    pub fn total_versiculos(&self) -> usize {
        self.libros.iter().flatten().flatten().filter(|t| !t.is_empty()).count()
    }

    /// La versión de ese versículo: la de la Biblia o, si la iglesia lo pegó de
    /// otra, su sigla.
    pub fn nombre_en(&self, libro: usize, cap: u16, vers: u16) -> &str {
        self.prestados.get(&(libro, cap, vers)).map_or(&self.nombre, |n| n)
    }

    /// Pone el texto de otra versión en un versículo que esta tiene.
    pub(crate) fn prestar(&mut self, (l, c, v): (usize, u16, u16), texto: &str, nombre: &str) {
        let (c0, v0) = (usize::from(c).wrapping_sub(1), usize::from(v).wrapping_sub(1));
        let caps = self.libros.get_mut(l).and_then(|l| l.get_mut(c0));
        if let Some(x) = caps.and_then(|c| c.get_mut(v0)).filter(|x| !x.is_empty()) {
            *x = texto.into();
            self.prestados.insert((l, c, v), nombre.into());
            self.indice = Default::default();
        }
    }

    pub(crate) fn poner(&mut self, libro: usize, cap: u16, vers: u16, texto: String) -> Result<(), String> {
        if cap == 0 || vers == 0 {
            return Err("capítulo y versículo empiezan en 1.".into());
        }
        if cap.max(vers) > MAX_NUMERO {
            return Err(format!(
                "{} {cap}:{vers} no existe: ningún capítulo ni versículo pasa de {MAX_NUMERO}.",
                LIBROS[libro].nombre
            ));
        }
        let caps = &mut self.libros[libro];
        if caps.len() < usize::from(cap) {
            caps.resize(usize::from(cap), Vec::new());
        }
        let vs = &mut caps[usize::from(cap) - 1];
        if vs.len() < usize::from(vers) {
            vs.resize(usize::from(vers), Box::from(""));
        }
        if texto.chars().count() > MAX_LETRAS {
            return Err(format!(
                "{} {cap}:{vers} tiene más de {MAX_LETRAS} letras: ningún versículo es tan largo.",
                LIBROS[libro].nombre
            ));
        }
        if marcas_apiladas(&texto) {
            return Err(format!(
                "{} {cap}:{vers} tiene más de tres marcas seguidas sobre una letra.",
                LIBROS[libro].nombre
            ));
        }
        if let Some(c) = texto.chars().find(|&c| !se_puede_dibujar(c)) {
            return Err(format!(
                "{} {cap}:{vers} tiene «{}», una letra que las fuentes de Versebeam no tienen (solo latinas, griegas y cirílicas).",
                LIBROS[libro].nombre,
                crate::textos::visible(&c.to_string())
            ));
        }
        let lugar = &mut vs[usize::from(vers) - 1];
        if !lugar.is_empty() {
            return Err(format!("{} {cap}:{vers} aparece dos veces.", LIBROS[libro].nombre));
        }
        *lugar = texto.into_boxed_str();
        Ok(())
    }

    pub(crate) fn terminar(mut self) -> Result<Self, String> {
        // Sin ninguna letra que se vea (una tilde suelta, un guion
        // invisible), es como vacío.
        if !self.nombre.chars().any(char::is_alphanumeric) {
            return Err("Falta el nombre de la versión: la línea «#nombre:» está vacía.".into());
        }
        if letras(&self.nombre) > MAX_NOMBRE {
            return Err(format!("El nombre de la versión tiene más de {MAX_NOMBRE} letras."));
        }
        if let Some(c) = self.nombre.chars().find(|&c| !se_puede_dibujar(c)) {
            return Err(format!(
                "El nombre de la versión tiene «{}», una letra que las fuentes de Versebeam no tienen.",
                crate::textos::visible(&c.to_string())
            ));
        }
        if marcas_apiladas(&self.nombre) {
            return Err("El nombre de la versión tiene más de tres tildes o marcas sobre una misma letra.".into());
        }
        // Con unos cuantos versículos alcanza.
        let textos = self.libros.iter().flatten().flatten().map(|t| &**t).filter(|t| !t.is_empty());
        self.idioma = Idioma::de_textos(textos.take(300));
        match self.total_versiculos() {
            0 => Err("El archivo no tiene versículos.".into()),
            _ => Ok(self),
        }
    }

    /// Lee el formato de texto plano.
    pub fn leer_texto(texto: &str) -> Result<Self, String> {
        let mut b = Self::vacia("Biblia");
        let mut ultimo: Option<(&str, usize)> = None;
        for (n, linea) in texto.trim_start_matches('\u{feff}').lines().enumerate() {
            let error = |m: &str| format!("Línea {}: {m}", n + 1);
            let linea = linea.trim_end_matches('\r');
            if let Some(nombre) = linea.strip_prefix("#nombre:") {
                b.nombre = nombre.trim().to_owned();
            }
            if linea.trim().is_empty() || linea.starts_with('#') {
                continue;
            }
            let (cita, cuerpo) =
                linea.split_once('\t').ok_or_else(|| error("falta el tabulador entre la cita y el texto."))?;
            let (nombre, numeros) = cita
                .trim()
                .rsplit_once(' ')
                .ok_or_else(|| error("la cita tiene que ser «Libro capítulo:versículo»."))?;
            let libro = match ultimo {
                Some((previo, l)) if previo == nombre => l,
                _ => {
                    let l = libros::exacto(&libros::clave(nombre)).ok_or_else(|| {
                        error(&format!("no reconozco el libro «{}».", crate::textos::visible(nombre)))
                    })?;
                    ultimo = Some((nombre, l));
                    l
                }
            };
            let (c, v) = numeros.split_once(':').ok_or_else(|| error("falta «:» entre capítulo y versículo."))?;
            let num = |s: &str| {
                s.trim().parse::<u16>().map_err(|_| error(&format!("«{}» no es un número.", crate::textos::visible(s))))
            };
            let cuerpo = limpiar(cuerpo);
            if cuerpo.is_empty() {
                return Err(error("el versículo está vacío."));
            }
            b.poner(libro, num(c)?, num(v)?, cuerpo).map_err(|m| error(&m))?;
        }
        b.terminar()
    }

    /// Escribe el formato de texto plano.
    pub fn escribir_texto(&self) -> String {
        let mut s = format!("#nombre: {}\n", self.nombre);
        for (l, caps) in self.libros.iter().enumerate() {
            for (c, vs) in caps.iter().enumerate() {
                for (v, t) in vs.iter().enumerate() {
                    if !t.is_empty() {
                        s += &format!("{} {}:{}\t{t}\n", LIBROS[l].nombre, c + 1, v + 1);
                    }
                }
            }
        }
        s
    }

    /// Lee USFX. Junta el texto de las palabras (`<w>`, `<add>`...) y deja
    /// afuera títulos, notas y referencias cruzadas.
    pub fn leer_usfx(xml: &str) -> Result<Self, String> {
        const IGNORAR: [&str; 9] = ["h", "toc", "id", "f", "x", "fe", "rem", "languageCode", "ide"];
        let mut b = Self::vacia("Biblia");
        let (mut libro, mut cap, mut vers) = (None::<usize>, 0u16, 0u16);
        let mut texto = String::new();
        let mut ignorando = 0usize;
        let mut completo = false;
        let mut resto = xml;
        let cerrar =
            |b: &mut Self, libro: Option<usize>, cap, vers: &mut u16, texto: &mut String| -> Result<(), String> {
                if let (Some(l), 1..) = (libro, *vers) {
                    let t = limpiar(texto);
                    if !t.is_empty() {
                        b.poner(l, cap, *vers, t)?;
                    }
                }
                *vers = 0;
                texto.clear();
                Ok(())
            };
        while !resto.is_empty() {
            let Some(i) = resto.find('<') else {
                if ignorando == 0 && vers > 0 {
                    texto.push_str(&entidades(resto));
                }
                break;
            };
            if ignorando == 0 && vers > 0 {
                texto.push_str(&entidades(&resto[..i]));
            }
            let fin = resto[i..].find('>').ok_or("Etiqueta sin cerrar.")? + i;
            let etiqueta = &resto[i + 1..fin];
            resto = &resto[fin + 1..];
            if etiqueta.starts_with(['?', '!']) {
                continue;
            }
            let cierre = etiqueta.starts_with('/');
            let sola = etiqueta.ends_with('/');
            let nombre = etiqueta.trim_start_matches('/').split([' ', '/', '\t', '\n', '\r']).next().unwrap_or("");
            if IGNORAR.contains(&nombre) {
                if cierre {
                    ignorando = ignorando.saturating_sub(1);
                } else if !sola {
                    ignorando += 1;
                }
                continue;
            }
            let id = || atributo(etiqueta, "id");
            match (nombre, cierre) {
                ("book", false) => {
                    cerrar(&mut b, libro, cap, &mut vers, &mut texto)?;
                    libro = id().and_then(|c| libros::por_codigo(&c));
                    cap = 0;
                }
                ("c", false) => {
                    cerrar(&mut b, libro, cap, &mut vers, &mut texto)?;
                    cap = id().and_then(|c| numero_inicial(&c)).unwrap_or(0);
                }
                ("v", false) => {
                    cerrar(&mut b, libro, cap, &mut vers, &mut texto)?;
                    vers = id().and_then(|c| numero_inicial(&c)).unwrap_or(0);
                }
                ("ve", false) | ("book", true) => cerrar(&mut b, libro, cap, &mut vers, &mut texto)?,
                ("usfx", true) => completo = true,
                _ => {}
            }
        }
        if !completo {
            return Err("El archivo USFX está incompleto: falta «</usfx>» al final.".into());
        }
        cerrar(&mut b, libro, cap, &mut vers, &mut texto)?;
        b.terminar()
    }

    /// Lee un archivo en cualquiera de los formatos: texto, USFX o los otros XML.
    pub fn leer(bytes: &[u8]) -> Result<Self, String> {
        let texto = std::str::from_utf8(bytes).map_err(|_| "El archivo no es texto UTF-8.".to_owned())?;
        if texto.trim_start_matches('\u{feff}').trim_start().starts_with('<') {
            match crate::importar::raiz(texto) {
                Some("usfx") | None => Self::leer_usfx(texto),
                _ => crate::importar::leer_xml(texto),
            }
        } else {
            Self::leer_texto(texto)
        }
    }
}

pub(crate) fn atributo(etiqueta: &str, nombre: &str) -> Option<String> {
    let i = etiqueta.find(&format!(" {nombre}=\""))? + nombre.len() + 3;
    let fin = etiqueta[i..].find('"')? + i;
    Some(etiqueta[i..fin].to_owned())
}

pub(crate) fn numero_inicial(s: &str) -> Option<u16> {
    let fin = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    s[..fin].parse().ok()
}

pub(crate) fn entidades(s: &str) -> String {
    if !s.contains('&') {
        return s.to_owned();
    }
    let mut out = String::with_capacity(s.len());
    let mut resto = s;
    while let Some(i) = resto.find('&') {
        out.push_str(&resto[..i]);
        resto = &resto[i..];
        // Solo cerca: hasta el final por cada «&», un archivo raro no termina.
        let Some(fin) = resto.bytes().take(11).position(|b| b == b';') else {
            out.push('&');
            resto = &resto[1..];
            continue;
        };
        let nombre = &resto[1..fin];
        let c = match nombre {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => nombre
                .strip_prefix("#x")
                .map(|h| u32::from_str_radix(h, 16))
                .or_else(|| nombre.strip_prefix('#').map(str::parse))
                .and_then(Result::ok)
                .and_then(char::from_u32),
        };
        match c {
            Some(c) => {
                out.push(c);
                resto = &resto[fin + 1..];
            }
            None => {
                out.push('&');
                resto = &resto[1..];
            }
        }
    }
    out + resto
}

/// Texto corrido: un solo espacio entre palabras, sin espacios en los bordes
/// ni antes de la puntuación que cierra.
pub fn limpiar(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for palabra in s.split_whitespace() {
        let pegar = palabra.starts_with([',', '.', ';', ':', '?', '!', ')', '»']) && !out.is_empty();
        if !out.is_empty() && !pegar {
            out.push(' ');
        }
        out.push_str(palabra);
    }
    out
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn usfx_texto_corrido() {
        let xml = r#"<?xml version="1.0"?><usfx><book id="JHN"><id id="JHN">Juan</id><h>Juan</h>
<c id="3" /><p><v id="16" /><w s="G3779">Porque</w> <w>de tal manera</w> <add>amó</add> Dios &amp; el mundo
, <f>nota</f>que<ve /><v id="17" />Otro.<ve /></p></book></usfx>"#;
        let b = Biblia::leer_usfx(xml).unwrap();
        assert_eq!(b.versiculo(42, 3, 16), Some("Porque de tal manera amó Dios & el mundo, que"));
        assert_eq!(b.versiculo(42, 3, 17), Some("Otro."));
        assert_eq!(b.versiculo(42, 3, 15), None);
        assert_eq!(b.total_versiculos(), 2);
    }

    /// Cada número pide lugar para todos los de antes: 6000 renglones así
    /// cerraban la app.
    #[test]
    fn un_numero_imposible_no_pide_memoria() {
        for cita in ["Juan 1:65535", "Juan 65535:1", "Juan 3:201"] {
            let e = Biblia::leer_texto(&format!("#nombre: X\n{cita}\tUno.\n")).unwrap_err();
            assert!(e.contains(cita), "{e}");
        }
        let b = Biblia::leer_texto("#nombre: X\nSalmos 119:176\tUno.\nSalmos 151:1\tDos.\n").unwrap();
        assert_eq!(b.total_versiculos(), 2);
    }

    #[test]
    fn muchos_signos_sueltos_terminan_enseguida() {
        assert_eq!(entidades("a &amp; b & c &#233; &ñandúes; &lt"), "a & b & c é &ñandúes; &lt");
        let desde = std::time::Instant::now();
        assert_eq!(entidades(&"&".repeat(2_000_000)).len(), 2_000_000);
        assert!(desde.elapsed().as_secs_f32() < 3.0, "{:?}", desde.elapsed());
    }

    #[test]
    fn texto_ida_y_vuelta() {
        let t = "#nombre: Prueba\nJuan 3:16\tPorque de tal manera.\n1 Corintios 13:4\tLa caridad.\n";
        let b = Biblia::leer_texto(t).unwrap();
        assert_eq!(b.nombre, "Prueba");
        assert_eq!(b.versiculo(45, 13, 4), Some("La caridad."));
        assert_eq!(Biblia::leer_texto(&b.escribir_texto()).unwrap(), b);
    }

    #[test]
    fn errores_claros() {
        assert!(Biblia::leer_texto("Jaun 3:16\tx").unwrap_err().contains("Línea 1"));
        assert!(Biblia::leer_texto("Juan 3:16 x").unwrap_err().contains("tabulador"));
        assert!(Biblia::leer_texto("Juan 3:16\tx\nJuan 3:16\ty").unwrap_err().contains("dos veces"));
        assert!(Biblia::leer_texto("").is_err());
        assert!(Biblia::leer(&[0xff, 0xfe, 0x00]).is_err());
        assert!(Biblia::leer_usfx("<usfx><book id=\"GEN\"><c id=\"1\"/><v id=\"1\"").is_err());
    }

    /// Un USFX cortado a la mitad no es una Biblia: la app tiene que decir qué
    /// está mal y seguir con la que tenía.
    #[test]
    fn usfx_incompleto_es_un_error() {
        let e = Biblia::leer_usfx("<usfx><book id=\"JHN\"><c id=\"3\"/><v id=\"16\"/>Sin cerrar").unwrap_err();
        assert!(e.contains("incompleto"), "{e}");
        let e = Biblia::leer_usfx("<usfx><book id=\"JHN\"><c id=\"3\"/><v id=\"16\"/>Uno.<ve/></book>").unwrap_err();
        assert!(e.contains("incompleto"), "{e}");
    }

    /// Marcas apiladas en el nombre de la versión se rechazan como en el
    /// texto: se apilan sobre la cita en el proyector.
    #[test]
    fn nombre_con_marcas_apiladas_es_un_error() {
        let nombre = format!("B{}iblia", "\u{302}\u{308}".repeat(20));
        let e = Biblia::leer_texto(&format!("#nombre: {nombre}\nJuan 3:16\tTexto.\n")).unwrap_err();
        assert!(e.contains("marcas"), "{e}");
        // Con una tilde suelta por letra (NFD), el nombre se cuenta por letras.
        let sesenta = "e\u{301}".repeat(60);
        assert!(Biblia::leer_texto(&format!("#nombre: {sesenta}\nJuan 3:16\tTexto.\n")).is_ok());
    }

    /// Ronda 14: un nombre sin ninguna letra que se vea (una tilde suelta, un
    /// guion invisible) es como un nombre vacío.
    #[test]
    fn nombre_sin_letras_visibles_es_un_error() {
        for nombre in ["\u{301}", "\u{ad}\u{ad}", "\u{34f}"] {
            assert!(Biblia::leer_texto(&format!("#nombre: {nombre}\nJuan 3:16\tUno.\n")).is_err(), "{nombre:?}");
        }
    }

    /// Ronda 13: el error que nombra un carácter invisible lo muestra por su
    /// código; metido tal cual, U+202E daba vuelta el aviso.
    #[test]
    fn el_error_nombra_los_invisibles_por_su_codigo() {
        for (archivo, codigo) in [
            ("#nombre: Prueba\nJuan 3:16\tUno \u{202e}dos.\n", "U+202E"),
            ("#nombre: Pru\u{202e}eba\nJuan 3:16\tUno.\n", "U+202E"),
            ("#nombre: Prueba\nJuan 3:16\tUno \u{93}dos\u{94}.\n", "U+0093"),
            ("#nombre: Prueba\nXy\u{202e}z 3:16\tUno.\n", "U+202E"),
        ] {
            let e = Biblia::leer_texto(archivo).unwrap_err();
            assert!(!e.chars().any(|c| c.is_control() || c == '\u{202e}'), "{e:?}");
            assert!(e.contains(codigo), "{e}");
        }
    }

    /// Caracteres de control (C1, como las comillas de cp1252 leídas mal) y
    /// lugares sin letra asignada no son letras: se dibujaban como huecos o
    /// como otro alfabeto. Son un error que nombra el carácter.
    #[test]
    fn caracteres_de_control_o_sin_asignar_son_un_error() {
        for malo in ['\u{93}', '\u{96}', '\u{90}', '\u{7f}', '\u{378}', '\u{3a2}', '\u{1f16}', '\u{20cf}'] {
            let e = Biblia::leer_texto(&format!("#nombre: Prueba\nJuan 3:16\tUno {malo}dos.\n")).unwrap_err();
            assert!(e.contains("Juan 3:16"), "U+{:04X}: {e}", u32::from(malo));
            assert!(Biblia::leer_texto(&format!("#nombre: Biblia{malo}Rara\nJuan 3:16\tUno.\n")).is_err());
        }
        // Griego, cirílico, comillas y rayas de verdad, sí.
        assert!(Biblia::leer_texto("#nombre: Ἀγάπη Любовь\nJuan 3:16\t«Uno» — “dos” – ‘tres’ €.\n").is_ok());
    }

    /// Sin nombre la versión no se ve en el proyector ni en el botón que abre
    /// otra Biblia.
    #[test]
    fn nombre_vacio_es_un_error() {
        let e = Biblia::leer_texto("#nombre:   \nJuan 3:16\tTexto.\n").unwrap_err();
        assert!(e.contains("nombre"), "{e}");
    }
}
