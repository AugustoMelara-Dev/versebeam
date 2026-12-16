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
    l("PHP", "Filipenses", &["fil", "flp", "filip"]),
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

/// Libro cuyo nombre completo o abreviatura es exactamente `clave`.
pub fn exacto(clave_buscada: &str) -> Option<usize> {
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

    #[test]
    fn normaliza() {
        assert_eq!(normalizar("Génesis ÁÑÜ"), "genesis anu");
        assert_eq!(clave("1 Corintios"), "1corintios");
        assert_eq!(exacto("jn"), Some(42));
        assert_eq!(exacto("1co"), Some(45));
    }
}
