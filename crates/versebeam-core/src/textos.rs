//! Textos de la interfaz, un archivo por idioma en `textos/`. El español es
//! el de siempre; si a otro idioma le falta una clave, se usa la española.

use std::collections::HashMap;
use std::fmt::Display;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

const ARCHIVOS: [&str; 2] = [include_str!("../textos/es.toml"), include_str!("../textos/en.toml")];

/// Los idiomas, en el orden de `ARCHIVOS`.
pub const IDIOMAS: [&str; 2] = ["es", "en"];

static ACTUAL: AtomicU8 = AtomicU8::new(0);
static TABLAS: OnceLock<Vec<HashMap<&'static str, &'static str>>> = OnceLock::new();

fn leer(texto: &'static str) -> HashMap<&'static str, &'static str> {
    texto
        .lines()
        .filter_map(|l| {
            let (clave, valor) = l.split_once(" = ")?;
            Some((clave.trim(), valor.trim().strip_prefix('"')?.strip_suffix('"')?))
        })
        .collect()
}

fn tablas() -> &'static [HashMap<&'static str, &'static str>] {
    TABLAS.get_or_init(|| ARCHIVOS.iter().map(|a| leer(a)).collect())
}

/// Elige el idioma por su código («es», «en», «es-HN»…). Uno que no hay deja
/// el inglés, salvo las variantes del español.
pub fn elegir(codigo: &str) {
    ACTUAL.store(indice(codigo) as u8, Ordering::Relaxed);
}

fn indice(codigo: &str) -> usize {
    let base = codigo.split(['-', '_']).next().unwrap_or("").to_ascii_lowercase();
    IDIOMAS.iter().position(|&x| x == base).unwrap_or(1)
}

pub fn actual() -> &'static str {
    IDIOMAS[ACTUAL.load(Ordering::Relaxed) as usize % IDIOMAS.len()]
}

/// El texto de una clave en el idioma elegido.
pub fn t(clave: &str) -> &'static str {
    en(ACTUAL.load(Ordering::Relaxed) as usize, clave)
}

fn en(idioma: usize, clave: &str) -> &'static str {
    let tablas = tablas();
    tablas[idioma % tablas.len()].get(clave).or_else(|| tablas[0].get(clave)).copied().unwrap_or("")
}

/// Una plantilla con `{}`, completada en orden.
pub fn tf(clave: &str, valores: &[&dyn Display]) -> String {
    let mut partes = t(clave).split("{}");
    let mut s = partes.next().unwrap_or("").to_owned();
    for (i, p) in partes.enumerate() {
        if let Some(v) = valores.get(i) {
            s.push_str(&visible(&v.to_string()));
        }
        s.push_str(p);
    }
    s
}

/// ¿Este texto salió de esta plantilla? Con lo que sea en cada `{}`.
pub fn sale_de(texto: &str, clave: &str) -> bool {
    let mut partes = t(clave).split("{}");
    let Some(mut resto) = partes.next().and_then(|p| texto.strip_prefix(p)) else { return false };
    let mut ultima = "";
    let mut huecos = false;
    for p in partes {
        let Some(i) = resto.find(p) else { return false };
        if !p.is_empty() {
            resto = &resto[i + p.len()..];
        }
        (ultima, huecos) = (p, true);
    }
    resto.is_empty() || (huecos && (ultima.is_empty() || texto.ends_with(ultima)))
}

/// Lo que se repite en un aviso, con los caracteres invisibles (de control,
/// de formato o que cambian la dirección del texto) escritos por su código:
/// metidos tal cual no se ven o dan vuelta lo que sigue.
pub fn visible(texto: &str) -> String {
    let mut s = String::with_capacity(texto.len());
    for c in texto.chars() {
        let n = u32::from(c);
        let invisible = c.is_control()
            || matches!(n, 0xAD | 0x34F | 0x61C | 0x115F | 0x1160 | 0x17B4 | 0x17B5 | 0x180B..=0x180F)
            || matches!(n, 0x200B..=0x200F | 0x2028..=0x202E | 0x2060..=0x206F | 0xFE00..=0xFE0F | 0xFEFF)
            || matches!(n, 0xFFF0..=0xFFFB | 0xE0000..=0xE0FFF);
        if invisible {
            s.push_str(&format!("U+{n:04X}"));
        } else {
            s.push(c);
        }
    }
    s
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Ronda 13: un carácter invisible que cambia la dirección del texto
    /// (U+202E) metido en un aviso daba vuelta todo lo que seguía. Lo que se
    /// repite en un aviso muestra esos caracteres por su código.
    #[test]
    fn los_invisibles_se_nombran_por_su_codigo() {
        let a = tf("cita.no_entiendo", &[&"jn\u{202e} 3:16\u{93}\t"]);
        assert!(!a.chars().any(|c| c == '\u{202e}' || c == '\u{93}' || c == '\t'), "{a:?}");
        assert!(a.contains("U+202E") && a.contains("U+0093") && a.contains("U+0009"), "{a}");
        assert!(tf("cita.no_entiendo", &[&"Jesús «Rey» — ἀγάπη"]).contains("Jesús «Rey» — ἀγάπη"));
    }

    #[test]
    fn todos_los_idiomas_tienen_las_mismas_claves_y_huecos() {
        let tablas = tablas();
        for (i, tabla) in tablas.iter().enumerate().skip(1) {
            for (clave, es) in &tablas[0] {
                let otro = tabla.get(clave).unwrap_or_else(|| panic!("a «{}» le falta {clave}", IDIOMAS[i]));
                assert_eq!(es.matches("{}").count(), otro.matches("{}").count(), "{clave} en «{}»", IDIOMAS[i]);
                assert!(!otro.is_empty());
            }
            assert_eq!(tabla.len(), tablas[0].len(), "«{}» tiene claves de más", IDIOMAS[i]);
        }
    }

    #[test]
    fn cada_clave_que_usa_el_codigo_existe() {
        let fuentes = [
            include_str!("estado.rs"),
            include_str!("estado/preparar.rs"),
            include_str!("estado/cantos.rs"),
            include_str!("cancion.rs"),
            include_str!("cita.rs"),
            include_str!("mesa.rs"),
            include_str!("mesa/medios.rs"),
            include_str!("mesa/buscador.rs"),
            include_str!("mesa/cantar.rs"),
            include_str!("programa.rs"),
            include_str!("himnario.rs"),
            include_str!("traer.rs"),
            include_str!("../../versebeam/src/vista.rs"),
            include_str!("../../versebeam/src/vista/botones.rs"),
            include_str!("../../versebeam/src/vista/formularios.rs"),
            include_str!("../../versebeam/src/app.rs"),
            include_str!("../../versebeam/src/sistema.rs"),
            include_str!("../../versebeam-app/src/casa.rs"),
            include_str!("../../versebeam-app/src/culto.rs"),
            include_str!("../../versebeam-app/src/culto/ajustes.rs"),
            include_str!("../../versebeam-app/src/culto/guardar.rs"),
            include_str!("../../versebeam-app/src/culto/orden.rs"),
            include_str!("../../versebeam-app/src/vista.rs"),
            include_str!("../../versebeam-sistema/src/himnario.rs"),
            include_str!("../../versebeam-sistema/src/diapositivas.rs"),
            include_str!("../../versebeam-sistema/src/programas.rs"),
        ];
        let tablas = tablas();
        let mut usadas = 0;
        for f in fuentes {
            for pre in ["t(\"", "tf(\""] {
                let trozos: Vec<&str> = f.split(pre).collect();
                for (antes, trozo) in trozos.iter().zip(trozos.iter().skip(1)) {
                    // `t(` suelto, no la cola de otra palabra (`expect(`).
                    if antes.chars().last().is_some_and(|c| c.is_alphanumeric() || c == '_') {
                        continue;
                    }
                    let clave = trozo.split('"').next().unwrap_or("");
                    if clave.chars().all(|c| c.is_ascii_lowercase() || c == '.' || c == '_') && !clave.is_empty() {
                        assert!(tablas[0].contains_key(clave), "falta la clave {clave} en es.toml");
                        usadas += 1;
                    }
                }
            }
        }
        assert!(usadas > 80, "solo {usadas} textos usan la tabla");
    }

    /// Lo mismo para las páginas: en ellas una clave que falta se vería tal
    /// cual, en medio del culto.
    #[test]
    fn cada_clave_que_usan_las_paginas_existe() {
        fn juntar(carpeta: &std::path::Path, todo: &mut String) {
            for a in std::fs::read_dir(carpeta).expect("la carpeta de las páginas").flatten() {
                let ruta = a.path();
                if ruta.is_dir() && !ruta.ends_with("propuestas") {
                    juntar(&ruta, todo);
                } else if ruta.extension().is_some_and(|e| e == "tsx" || e == "ts") {
                    todo.push_str(&std::fs::read_to_string(&ruta).expect("una página"));
                }
            }
        }
        let mut todo = String::new();
        juntar(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../interfaz/src"), &mut todo);
        let tabla = &tablas()[0];
        let clases = ["biblia", "cancion", "himno", "portada", "aviso", "cuenta", "video", "audio", "imagen", "pdf"];
        for c in clases {
            assert!(tabla.contains_key(format!("clase.{c}").as_str()), "falta clase.{c}");
        }
        let mut usadas = 0;
        for trozo in todo.split('"').skip(1) {
            // Con un punto adentro y sin nada más, es una clave.
            let letras = trozo.chars().all(|c| c.is_ascii_lowercase() || c == '.' || c == '_');
            if letras && trozo.contains('.') && !trozo.starts_with('.') && !trozo.ends_with('.') {
                assert!(tabla.contains_key(trozo), "falta la clave {trozo} en es.toml");
                usadas += 1;
            }
        }
        assert!(usadas > 150, "solo {usadas} textos de las páginas usan la tabla");
        for (i, llama) in todo.match_indices("t(\"") {
            // `createElement("canvas")` también termina en `t("`.
            if todo[..i].ends_with(char::is_alphanumeric) {
                continue;
            }
            let trozo = &todo[i + llama.len()..];
            let clave = trozo.split('"').next().unwrap_or("");
            if !clave.is_empty()
                && clave.chars().all(|c| c.is_ascii_lowercase())
                && trozo[clave.len()..].starts_with("\")")
            {
                assert!(tabla.contains_key(clave), "falta la clave {clave} en es.toml");
            }
        }
    }

    #[test]
    fn plantillas_y_cambio_de_idioma() {
        // Sin tocar el idioma de todo el proceso: las otras pruebas corren a la vez.
        assert_eq!(actual(), "es");
        assert_eq!(tf("cita.capitulos", &[&"Juan", &21]), "Juan tiene 21 capítulos.");
        assert_eq!((indice("en-US"), indice("es-HN"), indice("es"), indice("pt-BR")), (1, 0, 0, 1));
        assert_eq!((en(1, "presentar"), en(0, "presentar")), ("Present", "Presentar"));
    }

    #[test]
    fn se_sabe_de_que_plantilla_salio() {
        assert!(sale_de(&tf("lista.sumado", &[&"Juan 3:16"]), "lista.sumado"));
        assert!(sale_de(&tf("aviso.biblia_nueva", &[&"Mi Biblia", &31102]), "aviso.biblia_nueva"));
        assert!(sale_de(t("config.exportada"), "config.exportada"));
        assert!(!sale_de(t("config.importada_acortada"), "config.importada"));
        assert!(!sale_de(t("lista.sin_citas"), "lista.sumado"));
        assert!(!sale_de("", "lista.sumado"));
    }
}
