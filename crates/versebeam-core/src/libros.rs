//! Los 66 libros: código USFX, nombre para mostrar y formas de escribirlos.
//!
//! La tabla dice cómo se llama cada libro, no cuántos capítulos o
//! versículos tiene: eso se valida siempre contra la Biblia activa.

/// Un libro del canon de 66.
pub struct Libro {
    /// Código USFX/Paratext (`GEN`, `JHN`...).
    pub codigo: &'static str,
    /// Nombre tal como se muestra en la cita proyectada.
    pub nombre: &'static str,
    /// Formas cortas aceptadas, ya normalizadas (sin tildes ni espacios).
    /// La primera es la abreviatura de referencia.
    pub abreviaturas: &'static [&'static str],
}

const fn l(codigo: &'static str, nombre: &'static str, abreviaturas: &'static [&'static str]) -> Libro {
    Libro { codigo, nombre, abreviaturas }
}

/// Los 66 libros en el orden de la Biblia protestante.
pub static LIBROS: [Libro; 66] = [
    l("GEN", "Génesis", &["gn", "gen", "ge", "gns"]),
    l("EXO", "Éxodo", &["ex", "exo", "exod", "exd"]),
    l("LEV", "Levítico", &["lv", "lev", "le"]),
    l("NUM", "Números", &["nm", "num", "nu", "nmr"]),
    l("DEU", "Deuteronomio", &["dt", "deut", "deu", "dto"]),
    l("JOS", "Josué", &["jos", "josue"]),
    l("JDG", "Jueces", &["jue", "jc", "jueces", "jz"]),
    l("RUT", "Rut", &["rt", "rut", "ruth"]),
    l("1SA", "1 Samuel", &["1s", "1sa", "1sam", "1sm"]),
    l("2SA", "2 Samuel", &["2s", "2sa", "2sam", "2sm"]),
    l("1KI", "1 Reyes", &["1r", "1re", "1rey", "1ry"]),
    l("2KI", "2 Reyes", &["2r", "2re", "2rey", "2ry"]),
    l("1CH", "1 Crónicas", &["1cr", "1cro", "1cron"]),
    l("2CH", "2 Crónicas", &["2cr", "2cro", "2cron"]),
    l("EZR", "Esdras", &["esd", "esdr"]),
    l("NEH", "Nehemías", &["neh", "ne"]),
    l("EST", "Ester", &["est", "esth", "ester"]),
    l("JOB", "Job", &["job", "jb"]),
    l("PSA", "Salmos", &["sal", "sl", "salmo", "sa", "slm", "ps"]),
    l("PRO", "Proverbios", &["pr", "prov", "pro", "prv"]),
    l("ECC", "Eclesiastés", &["ec", "ecl", "ecle", "qo"]),
    l("SNG", "Cantares", &["cnt", "cant", "cantar", "cantardeloscantares", "ct"]),
    l("ISA", "Isaías", &["is", "isa", "isai"]),
    l("JER", "Jeremías", &["jer", "jr"]),
    l("LAM", "Lamentaciones", &["lm", "lam"]),
    l("EZK", "Ezequiel", &["ez", "eze", "ezeq"]),
    l("DAN", "Daniel", &["dn", "dan", "da"]),
    l("HOS", "Oseas", &["os", "ose"]),
    l("JOL", "Joel", &["jl", "joe"]),
    l("AMO", "Amós", &["am", "amo"]),
    l("OBA", "Abdías", &["abd", "ab"]),
    l("JON", "Jonás", &["jon", "jns"]),
    l("MIC", "Miqueas", &["mi", "miq"]),
    l("NAM", "Nahúm", &["nah", "na"]),
    l("HAB", "Habacuc", &["hab", "hb"]),
    l("ZEP", "Sofonías", &["sof", "so"]),
    l("HAG", "Hageo", &["hag", "hg"]),
    l("ZEC", "Zacarías", &["zac", "za"]),
    l("MAL", "Malaquías", &["mal", "ml"]),
    l("MAT", "Mateo", &["mt", "mat", "mateo"]),
    l("MRK", "Marcos", &["mr", "mc", "mar", "mrc"]),
    l("LUK", "Lucas", &["lc", "luc", "lu"]),
    l("JHN", "Juan", &["jn", "juan", "jua"]),
    l("ACT", "Hechos", &["hch", "hech", "hc", "hechosdelosapostoles"]),
    l("ROM", "Romanos", &["ro", "rom", "rm"]),
    l("1CO", "1 Corintios", &["1co", "1cor"]),
    l("2CO", "2 Corintios", &["2co", "2cor"]),
    l("GAL", "Gálatas", &["ga", "gal", "gl"]),
    l("EPH", "Efesios", &["ef", "efe", "efes"]),
    l("PHP", "Filipenses", &["fil", "flp", "filp", "filip"]),
    l("COL", "Colosenses", &["col", "cl"]),
    l("1TH", "1 Tesalonicenses", &["1ts", "1tes", "1te"]),
    l("2TH", "2 Tesalonicenses", &["2ts", "2tes", "2te"]),
    l("1TI", "1 Timoteo", &["1ti", "1tim", "1tm"]),
    l("2TI", "2 Timoteo", &["2ti", "2tim", "2tm"]),
    l("TIT", "Tito", &["tit", "tt"]),
    l("PHM", "Filemón", &["flm", "filem", "fm"]),
    l("HEB", "Hebreos", &["he", "heb", "hbr"]),
    l("JAS", "Santiago", &["stg", "sant", "st", "sg"]),
    l("1PE", "1 Pedro", &["1p", "1pe", "1ped", "1pd"]),
    l("2PE", "2 Pedro", &["2p", "2pe", "2ped", "2pd"]),
    l("1JN", "1 Juan", &["1jn", "1ju", "1jua"]),
    l("2JN", "2 Juan", &["2jn", "2ju", "2jua"]),
    l("3JN", "3 Juan", &["3jn", "3ju", "3jua"]),
    l("JUD", "Judas", &["jud", "jds"]),
    l("REV", "Apocalipsis", &["ap", "apoc", "apc", "rev"]),
];

/// Cómo se llaman en otro idioma: el nombre y las abreviaturas que se agregan
/// a las de `LIBROS`, en el mismo orden.
type Nombres = [(&'static str, &'static [&'static str]); 66];

static EN_INGLES: Nombres = [
    ("Genesis", &["gen"]),
    ("Exodus", &["exod"]),
    ("Leviticus", &["lev"]),
    ("Numbers", &["num", "numb", "nbrs"]),
    ("Deuteronomy", &["deut"]),
    ("Joshua", &["josh"]),
    ("Judges", &["judg", "jdg", "jdgs"]),
    ("Ruth", &["rth", "ru"]),
    ("1 Samuel", &["1sam"]),
    ("2 Samuel", &["2sam"]),
    ("1 Kings", &["1kgs", "1ki", "1kin"]),
    ("2 Kings", &["2kgs", "2ki", "2kin"]),
    ("1 Chronicles", &["1chr", "1ch", "1chron"]),
    ("2 Chronicles", &["2chr", "2ch", "2chron"]),
    ("Ezra", &["ezr"]),
    ("Nehemiah", &["neh"]),
    ("Esther", &["esth"]),
    ("Job", &[]),
    ("Psalms", &["psalm", "psa", "pss"]),
    ("Proverbs", &["prov", "prv"]),
    ("Ecclesiastes", &["eccl", "ecc", "eccles"]),
    ("Song of Solomon", &["song", "songofsongs", "songs", "sos", "canticles"]),
    ("Isaiah", &["isa"]),
    ("Jeremiah", &["jer"]),
    ("Lamentations", &["lam"]),
    ("Ezekiel", &["ezek", "ezk"]),
    ("Daniel", &["dan"]),
    ("Hosea", &["hos"]),
    ("Joel", &[]),
    ("Amos", &[]),
    ("Obadiah", &["obad", "oba"]),
    ("Jonah", &["jon"]),
    ("Micah", &["mic"]),
    ("Nahum", &["nah"]),
    ("Habakkuk", &["hab"]),
    ("Zephaniah", &["zeph", "zep"]),
    ("Haggai", &["hag"]),
    ("Zechariah", &["zech", "zec"]),
    ("Malachi", &["mal"]),
    ("Matthew", &["matt"]),
    ("Mark", &["mk", "mrk"]),
    ("Luke", &["lk", "luk"]),
    ("John", &["jhn", "jhon", "joh"]),
    ("Acts", &["act", "actsoftheapostles"]),
    ("Romans", &["rom"]),
    ("1 Corinthians", &["1cor"]),
    ("2 Corinthians", &["2cor"]),
    ("Galatians", &["gal"]),
    ("Ephesians", &["eph"]),
    ("Philippians", &["phil", "php"]),
    ("Colossians", &["col"]),
    ("1 Thessalonians", &["1thess", "1thes", "1th"]),
    ("2 Thessalonians", &["2thess", "2thes", "2th"]),
    ("1 Timothy", &["1tim"]),
    ("2 Timothy", &["2tim"]),
    ("Titus", &["tit"]),
    ("Philemon", &["phlm", "phm"]),
    ("Hebrews", &["heb"]),
    ("James", &["jas", "jam"]),
    ("1 Peter", &["1pet", "1pt"]),
    ("2 Peter", &["2pet", "2pt"]),
    ("1 John", &["1joh", "1jhn", "1jhon"]),
    ("2 John", &["2joh", "2jhn", "2jhon"]),
    ("3 John", &["3joh", "3jhn", "3jhon"]),
    ("Jude", &[]),
    ("Revelation", &["rev", "rv", "apocalypse"]),
];

static EN_FRANCES: Nombres = [
    ("Genèse", &["gen"]),
    ("Exode", &["exod"]),
    ("Lévitique", &["lev"]),
    ("Nombres", &["nb", "nbr", "nomb"]),
    ("Deutéronome", &["deut"]),
    ("Josué", &["jos"]),
    ("Juges", &["jg", "jug"]),
    ("Ruth", &["rt"]),
    ("1 Samuel", &["1sam"]),
    ("2 Samuel", &["2sam"]),
    ("1 Rois", &["1r"]),
    ("2 Rois", &["2r"]),
    ("1 Chroniques", &["1ch", "1chr"]),
    ("2 Chroniques", &["2ch", "2chr"]),
    ("Esdras", &["esd"]),
    ("Néhémie", &["neh"]),
    ("Esther", &["esth"]),
    ("Job", &[]),
    ("Psaumes", &["psaume", "ps"]),
    ("Proverbes", &["prov"]),
    ("Ecclésiaste", &["eccl", "qohelet"]),
    ("Cantique des Cantiques", &["cantique", "cantiques"]),
    ("Ésaïe", &["isaie", "esa"]),
    ("Jérémie", &["jer"]),
    ("Lamentations", &["lam"]),
    ("Ézéchiel", &["ezech"]),
    ("Daniel", &["dan"]),
    ("Osée", &["os"]),
    ("Joël", &[]),
    ("Amos", &[]),
    ("Abdias", &["abd"]),
    ("Jonas", &["jon"]),
    ("Michée", &["mich"]),
    ("Nahum", &["nah"]),
    ("Habacuc", &[]),
    ("Sophonie", &["soph"]),
    ("Aggée", &["ag", "agg"]),
    ("Zacharie", &["zach"]),
    ("Malachie", &["mal"]),
    ("Matthieu", &["matt"]),
    ("Marc", &[]),
    ("Luc", &[]),
    ("Jean", &[]),
    ("Actes", &["ac", "actesdesapotres"]),
    ("Romains", &["rom"]),
    ("1 Corinthiens", &["1cor"]),
    ("2 Corinthiens", &["2cor"]),
    ("Galates", &["gal"]),
    ("Éphésiens", &["ep", "eph", "ephes"]),
    ("Philippiens", &["ph", "phil"]),
    ("Colossiens", &["col"]),
    ("1 Thessaloniciens", &["1th", "1thess"]),
    ("2 Thessaloniciens", &["2th", "2thess"]),
    ("1 Timothée", &["1tim"]),
    ("2 Timothée", &["2tim"]),
    ("Tite", &[]),
    ("Philémon", &["phm", "philem"]),
    ("Hébreux", &["hebr"]),
    ("Jacques", &["jac", "jacq", "jq"]),
    ("1 Pierre", &["1pi"]),
    ("2 Pierre", &["2pi"]),
    ("1 Jean", &["1je"]),
    ("2 Jean", &["2je"]),
    ("3 Jean", &["3je"]),
    ("Jude", &[]),
    ("Apocalypse", &["apoc"]),
];

/// El idioma de una Biblia: en ese se nombran sus libros.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Idioma {
    /// También el de las que no se reconocen.
    #[default]
    Espanol,
    Ingles,
    Frances,
}

impl Idioma {
    /// El de un texto, por las palabras que más se repiten en cada uno.
    pub fn de_textos<'a>(textos: impl Iterator<Item = &'a str>) -> Self {
        let mut veces = [0u32; 3];
        for p in textos.flat_map(str::split_whitespace) {
            match p.to_lowercase().as_str() {
                "y" | "el" | "los" | "del" | "las" | "por" => veces[0] += 1,
                "and" | "the" | "of" | "unto" | "to" | "was" => veces[1] += 1,
                "et" | "les" | "des" | "du" | "dans" | "une" => veces[2] += 1,
                _ => {}
            }
        }
        let [es, en, fr] = veces;
        if en > es && en > fr {
            Self::Ingles
        } else if fr > es {
            Self::Frances
        } else {
            Self::Espanol
        }
    }
}

/// El nombre del libro como se lo muestra junto a una Biblia en ese idioma.
pub fn nombre(libro: usize, idioma: Idioma) -> &'static str {
    match idioma {
        Idioma::Espanol => LIBROS[libro].nombre,
        Idioma::Ingles => EN_INGLES[libro].0,
        Idioma::Frances => EN_FRANCES[libro].0,
    }
}

/// Sus nombres en los otros idiomas, como `clave`.
pub(crate) fn nombres_de_afuera(libro: usize) -> [String; 2] {
    [&EN_INGLES, &EN_FRANCES].map(|t| clave(t[libro].0))
}

/// El libro que se llama o se abrevia exactamente así en inglés o en francés.
/// Sin el número pueden ser varios: «peter» son dos.
pub(crate) fn exactos_de_afuera(buscada: &str) -> Vec<usize> {
    let es = |f: &str| f == buscada || f.strip_prefix(['1', '2', '3']).is_some_and(|f| f == buscada);
    let hay = |t: &Nombres, es: &dyn Fn(&str) -> bool| -> Vec<usize> {
        (0..t.len()).filter(|&l| es(&clave(t[l].0)) || t[l].1.iter().any(|a| es(a))).collect()
    };
    // «john» es Juan, no además 1 Juan.
    let tablas = [&EN_INGLES, &EN_FRANCES];
    let justo = tablas.iter().map(|t| hay(t, &|f| f == buscada));
    let sin_numero = tablas.iter().map(|t| hay(t, &es));
    justo.chain(sin_numero).find(|h| !h.is_empty()).unwrap_or_default()
}

/// Índice del libro con ese código USFX.
pub fn por_codigo(codigo: &str) -> Option<usize> {
    LIBROS.iter().position(|l| l.codigo.eq_ignore_ascii_case(codigo))
}

/// Pasa a minúsculas y quita tildes y diéresis. Deja todo lo demás.
pub fn normalizar(texto: &str) -> String {
    texto
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            otro => otro,
        })
        .collect()
}

/// Clave de un nombre: normalizado y sin espacios (`"1 Corintios"` → `"1corintios"`).
pub fn clave(nombre: &str) -> String {
    normalizar(nombre).chars().filter(|c| c.is_alphanumeric()).collect()
}

/// Libro cuyo nombre completo o abreviatura es exactamente `clave`, en español
/// o, si en español no es ninguno, en inglés o en francés.
pub fn exacto(clave_buscada: &str) -> Option<usize> {
    exacto_en_espanol(clave_buscada).or_else(|| match exactos_de_afuera(clave_buscada)[..] {
        [l] => Some(l),
        _ => None,
    })
}

pub(crate) fn exacto_en_espanol(clave_buscada: &str) -> Option<usize> {
    LIBROS.iter().position(|l| clave(l.nombre) == clave_buscada || l.abreviaturas.contains(&clave_buscada))
}

/// Los libros de un solo capítulo («Judas 5»). Depende del libro, no de cuántos
/// capítulos traiga una Biblia importada: un archivo parcial con solo
/// Génesis 1 sigue citando «Génesis 1:2».
pub fn un_capitulo(libro: usize) -> bool {
    LIBROS.get(libro).is_some_and(|l| matches!(l.codigo, "OBA" | "PHM" | "2JN" | "3JN" | "JUD"))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn abreviaturas_unicas() {
        let mut vistas = std::collections::HashMap::new();
        for (i, libro) in LIBROS.iter().enumerate() {
            for a in libro.abreviaturas.iter().copied().chain([clave(libro.nombre).leak() as &str]) {
                if let Some(otro) = vistas.insert(a, i) {
                    assert_eq!(otro, i, "«{a}» repetida en {} y {}", LIBROS[otro].nombre, libro.nombre);
                }
            }
        }
    }

    /// Una forma de afuera no nombra dos libros, ni otro que en español.
    #[test]
    fn los_nombres_de_afuera_no_chocan() {
        let mut vistas: std::collections::HashMap<String, usize> = Default::default();
        for tabla in [&EN_INGLES, &EN_FRANCES] {
            for (l, (nombre, abreviaturas)) in tabla.iter().enumerate() {
                for a in abreviaturas.iter().map(|a| a.to_string()).chain([clave(nombre)]) {
                    assert_eq!(a, clave(&a), "«{a}» no está normalizada");
                    assert!(exacto_en_espanol(&a).is_none_or(|e| e == l), "«{a}» ya es otro en español");
                    assert_eq!(*vistas.entry(a.clone()).or_insert(l), l, "«{a}» es de dos libros");
                }
            }
        }
    }

    #[test]
    fn el_idioma_se_conoce_por_el_texto() {
        let de = |t: &str| Idioma::de_textos([t].into_iter());
        assert_eq!(de("Un renglón inventado que habla de los días y del pan."), Idioma::Espanol);
        assert_eq!(de("An invented line of the bread and the days."), Idioma::Ingles);
        assert_eq!(de("Une ligne inventée dans les jours et du pain."), Idioma::Frances);
        assert_eq!(de("Uno."), Idioma::Espanol);
    }

    #[test]
    fn normaliza() {
        assert_eq!(normalizar("Génesis ÁÑÜ"), "genesis anu");
        assert_eq!(clave("1 Corintios"), "1corintios");
        assert_eq!(exacto("jn"), Some(42));
        assert_eq!(exacto("1co"), Some(45));
    }
}
