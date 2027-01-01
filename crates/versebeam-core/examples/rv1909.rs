//! Convierte `spa-rv1909.usfx.xml` (github.com/seven1m/open-bibles) en
//! `datos/rv1909.txt`, con la versificación de la RV1909 de Wikisource.
//!
//! Uso: cargo run -p versebeam-core --example rv1909 -- fuente.usfx.xml datos/rv1909.txt
//!
//! La fuente trae once capítulos con versículos pegados, partidos o con el
//! límite de capítulo corrido. Cada corrección se contrastó con
//! es.wikisource.org/wiki/Biblia_Reina-Valera_1909 (ver docs/adr/0003-biblia-y-citas.md).

use versebeam_core::{Biblia, libros};

type Caps = Vec<Vec<Box<str>>>;

fn libro<'a>(b: &'a mut Biblia, codigo: &str) -> &'a mut Caps {
    &mut b.libros[libros::por_codigo(codigo).expect("código")]
}

/// Pasa el primer versículo del capítulo `cap` al final del anterior.
fn al_anterior(b: &mut Biblia, codigo: &str, cap: usize) {
    let caps = libro(b, codigo);
    let v = caps[cap - 1].remove(0);
    caps[cap - 2].push(v);
}

/// Pasa los últimos `n` versículos del capítulo `cap` al principio del siguiente.
fn al_siguiente(b: &mut Biblia, codigo: &str, cap: usize, n: usize) {
    let caps = libro(b, codigo);
    let largo = caps[cap - 1].len();
    let movidos: Vec<_> = caps[cap - 1].drain(largo - n..).collect();
    caps[cap].splice(0..0, movidos);
}

/// Parte el versículo `vers` justo antes de `desde`.
fn partir(b: &mut Biblia, codigo: &str, cap: usize, vers: usize, desde: &str) {
    let vs = &mut libro(b, codigo)[cap - 1];
    let t = vs[vers - 1].to_string();
    let i = t.find(desde).unwrap_or_else(|| panic!("{codigo} {cap}:{vers} no contiene «{desde}»"));
    assert!(i > 0, "{codigo} {cap}:{vers}: el corte no puede estar al principio");
    vs[vers - 1] = t[..i].trim().into();
    vs.insert(vers, t[i..].trim().into());
}

/// Une el versículo `vers` con el siguiente.
fn unir(b: &mut Biblia, codigo: &str, cap: usize, vers: usize) {
    let vs = &mut libro(b, codigo)[cap - 1];
    let siguiente = vs.remove(vers);
    vs[vers - 1] = format!("{} {siguiente}", vs[vers - 1]).into();
}

fn corregir(b: &mut Biblia) {
    al_anterior(b, "NUM", 13);
    partir(b, "NUM", 13, 32, "También vimos allí gigantes");
    al_anterior(b, "NUM", 30);
    partir(b, "NUM", 30, 15, "Estas son las ordenanzas");
    al_anterior(b, "1SA", 24);
    partir(b, "1SA", 24, 21, "Entonces David juró");
    partir(b, "2CH", 33, 10, "por lo cual Jehová trajo");
    for _ in 0..3 {
        al_anterior(b, "JOB", 39);
    }
    for (v, desde) in [
        (27, "Ella habita"),
        (28, "Desde allí acecha"),
        (29, "Sus pollos chupan"),
        (30, "A más de eso respondió"),
        (31, "¿Es sabiduría contender"),
        (32, "Y respondió Job"),
        (33, "He aquí que yo soy vil"),
        (34, "Una vez hablé"),
    ] {
        partir(b, "JOB", 39, v, desde);
    }
    al_siguiente(b, "JOB", 39, 5);
    al_anterior(b, "HOS", 12);
    partir(b, "HOS", 12, 13, "Enojado ha Ephraim");
    al_anterior(b, "JON", 2);
    partir(b, "JON", 2, 9, "Y mandó Jehová al pez");
    unir(b, "JDG", 14, 18);
    partir(b, "JDG", 14, 19, "Y la mujer de Samsón");
    unir(b, "1CH", 21, 15);
    partir(b, "1CH", 21, 29, "Mas David no pudo");
    unir(b, "1KI", 22, 43);
    partir(b, "1KI", 22, 52, "Porque sirvió á Baal");
    partir(b, "2CO", 13, 12, "Todos los santos os saludan");
}

/// Dos erratas de la fuente, solo de puntuación; otra copia pública de la 1909 las trae bien.
fn erratas(b: &mut Biblia) {
    for (codigo, cap, vers, mal, bien) in
        [("JOB", 32, 2, "Bucita,,", "Bucita,"), ("JOB", 16, 11, "me hizo estremecer", "me hizo estremecer.")]
    {
        let v = &mut libro(b, codigo)[cap - 1][vers - 1];
        assert!(v.contains(mal), "{codigo} {cap}:{vers} no contiene «{mal}»");
        *v = v.replace(mal, bien).into();
    }
}

/// La edición impresa abre cada capítulo con versalitas («EN el principio»).
/// En pantalla eso parece un error, así que el primer grupo de palabras en
/// mayúsculas del versículo que abre el capítulo pasa a caja normal: conserva
/// la inicial si empieza oración, y el resto queda en minúscula salvo los
/// nombres propios, que se reconocen por su uso en el resto de la Biblia.
/// La letra hebrea del acróstico (ALEPH) y las mayúsculas del texto (JAH,
/// EFESO, TEKEL) no se tocan. La ortografía de 1909 no cambia.
fn versalitas(b: &mut Biblia) {
    use std::collections::HashMap;
    let mut usos: HashMap<String, (u32, u32)> = HashMap::new();
    for t in b.libros.iter().flatten().flatten() {
        for p in t.split_whitespace() {
            let p: String = p.chars().filter(|c| c.is_alphabetic()).collect();
            let mut cs = p.chars();
            let Some(primera) = cs.next() else { continue };
            let e = usos.entry(p.to_lowercase()).or_default();
            if p.chars().all(char::is_lowercase) {
                e.0 += 1;
            } else if primera.is_uppercase() && cs.all(char::is_lowercase) {
                e.1 += 1;
            }
        }
    }
    let lucas = libros::por_codigo("LUK").expect("LUK");
    let movidos = [
        ("NUM", 12, 16),
        ("NUM", 29, 40),
        ("1SA", 23, 29),
        ("JOB", 38, 39),
        ("JOB", 40, 6),
        ("HOS", 11, 12),
        ("JON", 1, 17),
    ];
    for (l, caps) in b.libros.iter_mut().enumerate() {
        for (c, vs) in caps.iter_mut().enumerate() {
            for (v, t) in vs.iter_mut().enumerate() {
                let abre = v == 0
                    || (l == lucas && c == 0 && v == 4)
                    || movidos
                        .iter()
                        .any(|&(cod, mc, mv)| libros::por_codigo(cod) == Some(l) && mc == c + 1 && mv == v + 1);
                if !abre || t.is_empty() {
                    continue;
                }
                let palabras: Vec<&str> = t.split(' ').collect();
                let mayus = |p: &str| {
                    let letras: Vec<char> = p.chars().filter(|c| c.is_alphabetic()).collect();
                    !letras.is_empty() && letras.iter().all(|c| c.is_uppercase())
                };
                let Some(inicio) = palabras
                    .iter()
                    .position(|p| *p != "ALEPH." && mayus(p) && p.chars().filter(|c| c.is_alphabetic()).count() >= 2)
                else {
                    continue;
                };
                let oracion = inicio == 0
                    || palabras[inicio - 1].ends_with(['.', '?', '!'])
                    || palabras[inicio].starts_with(['¡', '¿']);
                let mut nuevo: Vec<String> = palabras[..inicio].iter().map(|p| p.to_string()).collect();
                for (i, palabra) in palabras[inicio..].iter().enumerate() {
                    let letras: String = palabra.chars().filter(|c| c.is_alphabetic()).collect();
                    if !mayus(palabra) || i > 0 && nuevo.len() > inicio && !mayus(palabras[inicio + i - 1]) {
                        nuevo.extend(palabras[inicio + i..].iter().map(|p| p.to_string()));
                        break;
                    }
                    let (minus, capit) = usos.get(&letras.to_lowercase()).copied().unwrap_or_default();
                    let mut primera = (i == 0 && oracion) || capit > minus;
                    nuevo.push(
                        palabra
                            .chars()
                            .map(|ch| {
                                if !ch.is_alphabetic() {
                                    return ch.to_string();
                                }
                                let r = if primera { ch.to_string() } else { ch.to_lowercase().to_string() };
                                primera = false;
                                r
                            })
                            .collect(),
                    );
                }
                *t = nuevo.join(" ").into();
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let [_, fuente, salida] = &args[..] else {
        eprintln!("uso: rv1909 <fuente.usfx.xml> <salida.txt>");
        std::process::exit(2);
    };
    let xml = std::fs::read_to_string(fuente).expect("leer la fuente");
    let mut b = Biblia::leer_usfx(&xml).expect("USFX válido");
    eprintln!("fuente: {} versículos", b.total_versiculos());
    corregir(&mut b);
    erratas(&mut b);
    versalitas(&mut b);
    b.nombre = "Reina-Valera 1909".into();
    eprintln!("corregida: {} versículos", b.total_versiculos());
    std::fs::write(salida, b.escribir_texto()).expect("escribir la salida");
}
