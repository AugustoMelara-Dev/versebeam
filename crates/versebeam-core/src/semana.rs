//! El material de este sábado, entre lo que se bajó: el informativo misionero,
//! el repaso de la lección, Probad y Ved. Acá solo se propone: al programa
//! entra lo que el operador elige.

use crate::buscar::palabras;
use crate::programa::{Clase, Cosa, Medio, Programa};

/// Lo bajado hace más días que estos no es de esta semana, si el nombre no lo dice.
const DIAS_NUEVO: i64 = 8;
/// Cuánto de lo que no se reconoce se ofrece igual.
const MAX_OTROS: usize = 8;

/// Un archivo de la carpeta, con el día en que se bajó (desde 1970).
#[derive(Clone, Debug, PartialEq)]
pub struct Bajado {
    pub medio: Medio,
    pub dia: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(rename_all = "camelCase"))]
pub enum Que {
    Informativo,
    Repaso,
    /// Nuevo Horizonte, el minuto de salud: no siempre se pasan.
    Promocion,
    Probad,
    Otro,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Propuesta {
    pub que: Que,
    pub medio: Medio,
    /// Dónde iría en el programa.
    pub seccion: usize,
    /// El nombre dice esta semana.
    pub lo_dice: bool,
    pub dia: i64,
    /// Es la mejor de su clase: viene marcada.
    pub elegida: bool,
}

/// Días desde 1970 (calendario gregoriano).
pub fn dia(anio: i64, mes: u32, dia: u32) -> i64 {
    // Con marzo como primer mes, febrero queda al final y no molesta.
    let a = if mes <= 2 { anio - 1 } else { anio };
    let era = a.div_euclid(400);
    let de_la_era = a - era * 400;
    let del_anio = (153 * i64::from((mes + 9) % 12) + 2) / 5 + i64::from(dia) - 1;
    era * 146_097 + de_la_era * 365 + de_la_era / 4 - de_la_era / 100 + del_anio - 719_468
}

const MESES: [[&str; 3]; 12] = [
    ["enero", "january", "jan"],
    ["febrero", "february", "feb"],
    ["marzo", "march", "mar"],
    ["abril", "april", "apr"],
    ["mayo", "may", "may"],
    ["junio", "june", "jun"],
    ["julio", "july", "jul"],
    ["agosto", "august", "aug"],
    ["septiembre", "september", "sep"],
    ["octubre", "october", "oct"],
    ["noviembre", "november", "nov"],
    ["diciembre", "december", "dec"],
];

fn mes(p: &str) -> Option<u32> {
    let es = |nombres: &[&str; 3]| {
        nombres.contains(&p)
            || (p.len() == 3 && nombres[0].starts_with(p))
            || p == "setiembre" && nombres[0] == "septiembre"
    };
    MESES.iter().position(es).map(|i| i as u32 + 1)
}

/// El nombre entero de un mes: «mar» también es Marcos.
pub(crate) fn es_mes(p: &str) -> bool {
    p.len() > 3 && mes(p).is_some()
}

/// Las fechas que dice un nombre. Las que no traen año son las más cercanas a
/// `cerca`.
fn fechas(nombre: &str, cerca: i64) -> Vec<i64> {
    let mut hay = Vec::new();
    let mut anotar = |anio: Option<i64>, m: u32, d: u32| {
        if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
            return;
        }
        match anio {
            Some(a) if (2000..2100).contains(&a) => hay.push(dia(a, m, d)),
            Some(_) => {}
            None => {
                let base = 1970 + cerca.div_euclid(365);
                let x = (base - 1..=base + 1).map(|a| dia(a, m, d)).min_by_key(|x| (x - cerca).abs());
                hay.extend(x);
            }
        }
    };
    // «2027-01-02», «02_01_2027», «20270102», «02-01»: números de dos cifras o
    // más, con un separador entre ellos.
    let ps = palabras(nombre);
    let n = |i: usize| ps.get(i).filter(|p| p.len() <= 8 && p.bytes().all(|b| b.is_ascii_digit()));
    let num = |i: usize| n(i).and_then(|p| p.parse::<u32>().ok());
    let largo = |i: usize| n(i).map_or(0, String::len);
    let mut i = 0;
    while i < ps.len() {
        let (a, b, c) = (num(i), num(i + 1), num(i + 2));
        match (largo(i), largo(i + 1), largo(i + 2)) {
            (8, ..) => {
                let x = a.unwrap_or(0);
                if x > 20_000_000 {
                    anotar(Some((x / 10_000).into()), x / 100 % 100, x % 100);
                } else {
                    anotar(Some((x % 10_000).into()), x / 10_000 % 100, x / 1_000_000);
                }
                i += 1;
            }
            (4, 1..=2, 1..=2) => {
                anotar(a.map(i64::from), b.unwrap_or(0), c.unwrap_or(0));
                i += 3;
            }
            (1..=2, 1..=2, 4) => {
                anotar(c.map(i64::from), b.unwrap_or(0), a.unwrap_or(0));
                i += 3;
            }
            (2, 2, 2) => {
                anotar(c.map(|c| i64::from(c) + 2000), b.unwrap_or(0), a.unwrap_or(0));
                i += 3;
            }
            (2, 2, _) => {
                anotar(None, b.unwrap_or(0), a.unwrap_or(0));
                i += 2;
            }
            _ => i += 1,
        }
    }
    // «2 de enero», «2 ene 2027», «January 2».
    for (i, m) in ps.iter().enumerate().filter_map(|(i, p)| mes(p).map(|m| (i, m))) {
        let antes = i.checked_sub(1).map(|j| if ps[j] == "de" { j.wrapping_sub(1) } else { j });
        let anio = (i + 1..i + 4).filter(|j| largo(*j) == 4).find_map(num).map(i64::from);
        let corto = |j: usize| num(j).filter(|_| largo(j) <= 2);
        if let Some(d) = antes.and_then(corto).or_else(|| corto(i + 1)) {
            anotar(anio, m, d);
        }
    }
    hay
}

/// «Lección 5», «L05»: el número, si lo dice.
fn leccion(nombre: &str) -> Option<u32> {
    let ps = palabras(nombre);
    let junto = ps.iter().find_map(|p| p.strip_prefix('l')?.parse().ok());
    let dicho =
        ps.windows(2).find_map(|w| ["leccion", "lesson", "lecon"].contains(&&*w[0]).then(|| w[1].parse().ok())?);
    dicho.or(junto).filter(|n| (1..=14).contains(n))
}

fn que_es(nombre: &str) -> Que {
    let ps = palabras(nombre);
    let dice = |x: &str| ps.iter().any(|p| p == x);
    let empieza = |x: &str| ps.iter().any(|p| p.starts_with(x));
    // «Mundial de fútbol» no es el misionero mundial.
    let mundial = dice("mundial") && !dice("futbol") && !dice("copa");
    if empieza("probad")
        || empieza("provai")
        || (dice("prove") && dice("ved"))
        || dice("mayordomia")
        || (dice("siendo") && dice("fiel"))
    {
        Que::Probad
    } else if dice("nuevo") && dice("horizonte") || dice("salud") {
        Que::Promocion
    } else if dice("informativo")
        || empieza("misioner")
        || dice("mision")
        || dice("misiones")
        || dice("mission")
        || mundial
    {
        Que::Informativo
    } else if ["repaso", "leccion", "lesson", "lecon", "sabatica", "sabbat"].into_iter().any(dice) {
        Que::Repaso
    } else {
        Que::Otro
    }
}

/// La sección donde va cada cosa, por su nombre. Si no se reconoce ninguna, la
/// escuela sabática es la primera y el culto la que sigue.
fn seccion(que: Que, p: &Programa) -> usize {
    let con = |nombres: &[&str]| {
        p.secciones.iter().position(|s| palabras(&s.nombre).iter().any(|x| nombres.contains(&x.as_str())))
    };
    match que {
        Que::Informativo | Que::Repaso | Que::Promocion => con(&["sabatica", "sabbath", "sabbat"]).unwrap_or(0),
        Que::Probad | Que::Otro => con(&["culto", "adoracion", "divino", "worship", "culte"])
            .unwrap_or(1)
            .min(p.secciones.len().saturating_sub(1)),
    }
}

/// Lo que parece de este sábado, lo reconocido primero. `hoy` y `sabado`, en
/// días desde 1970; `semana`: qué sábado del trimestre es.
pub fn proponer(bajados: &[Bajado], hoy: i64, sabado: i64, semana: u32, p: &Programa) -> Vec<Propuesta> {
    let ya = |m: &Medio| p.filas().any(|f| matches!(&f.cosa, Cosa::Medio(x) if x.ruta == m.ruta));
    let mut hay: Vec<Propuesta> = bajados
        .iter()
        .filter(|b| !ya(&b.medio))
        .filter_map(|b| {
            let nombre = &b.medio.titulo;
            let que = que_es(nombre);
            let fs = fechas(nombre, sabado);
            let de_esta = |f: &i64| (sabado - 6..=sabado).contains(f);
            // Dice una fecha, y es otra: es de otra semana aunque se haya bajado hoy.
            // (En lo que no se reconoce, «Juan 10-12» no es una fecha.)
            if que != Que::Otro && !fs.is_empty() && !fs.iter().any(de_esta) {
                return None;
            }
            let numero = leccion(nombre).filter(|_| que == Que::Repaso && fs.is_empty());
            if numero.is_some_and(|n| n != semana) {
                return None;
            }
            let lo_dice = fs.iter().any(de_esta) || numero.is_some();
            let nuevo = hoy - b.dia <= DIAS_NUEVO;
            (nuevo || (lo_dice && hoy - b.dia < 90)).then(|| Propuesta {
                que,
                medio: b.medio.clone(),
                seccion: seccion(que, p),
                lo_dice,
                dia: b.dia,
                elegida: false,
            })
        })
        .collect();
    hay.sort_by_key(|x| (x.que, !x.lo_dice, x.medio.clase != Clase::Video, -x.dia));
    for que in [Que::Informativo, Que::Repaso, Que::Probad] {
        if let Some(x) = hay.iter_mut().find(|x| x.que == que) {
            x.elegida = true;
        }
    }
    let conocidas = hay.iter().filter(|x| x.que != Que::Otro).count();
    hay.truncate(conocidas + MAX_OTROS);
    hay
}

/// Qué sábado del trimestre es: el primero es 1.
pub fn semana_del_trimestre(anio: i64, mes: u32, d: u32) -> u32 {
    let desde = dia(anio, (mes - 1) / 3 * 3 + 1, 1);
    u32::try_from((dia(anio, mes, d) - desde) / 7 + 1).unwrap_or(1)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const SABADO: (i64, u32, u32) = (2027, 1, 2);

    fn sabado() -> i64 {
        dia(SABADO.0, SABADO.1, SABADO.2)
    }

    fn bajado(archivo: &str, hace: i64) -> Bajado {
        let clase = Clase::de_archivo(archivo).unwrap();
        let titulo = archivo.rsplit_once('.').unwrap().0.replace('_', " ");
        Bajado { medio: Medio { clase, titulo, ruta: archivo.into(), segundos: None }, dia: sabado() - 1 - hace }
    }

    fn programa() -> Programa {
        Programa::con_secciones(&[
            ("Escuela Sabática".to_owned(), String::new()),
            ("Culto de adoración".to_owned(), String::new()),
        ])
    }

    fn propone(archivos: &[(&str, i64)], p: &Programa) -> Vec<(Que, String, usize, bool)> {
        let hay: Vec<_> = archivos.iter().map(|(a, h)| bajado(a, *h)).collect();
        let s = semana_del_trimestre(SABADO.0, SABADO.1, SABADO.2);
        proponer(&hay, sabado() - 1, sabado(), s, p)
            .into_iter()
            .map(|x| (x.que, x.medio.ruta, x.seccion, x.elegida))
            .collect()
    }

    #[test]
    fn los_dias() {
        assert_eq!(dia(1970, 1, 1), 0);
        assert_eq!(dia(2000, 3, 1), 11_017);
        assert_eq!(dia(2024, 2, 29) + 1, dia(2024, 3, 1));
        assert_eq!(sabado().rem_euclid(7), 2, "el 2 de enero de 2027 es sábado, y el 1/1/1970 fue jueves");
        assert_eq!(semana_del_trimestre(2027, 1, 2), 1);
        assert_eq!(semana_del_trimestre(2027, 2, 6), 6);
        assert_eq!(semana_del_trimestre(2026, 12, 26), 13);
    }

    #[test]
    fn las_fechas_de_un_nombre() {
        let dos = sabado();
        for (nombre, f) in [
            ("Informativo 2027-01-02", vec![dos]),
            ("20270102_informativo", vec![dos]),
            ("Informativo_02.01.2027", vec![dos]),
            ("Informativo 02012027", vec![dos]),
            ("informativo 02-01-27", vec![dos]),
            ("Informativo 02-01", vec![dos]),
            ("Sábado 2 de enero", vec![dos]),
            ("Sábado 2 ene 2027 HD 1080p", vec![dos]),
            ("January 2, 2027", vec![dos]),
            ("26 diciembre al 1 enero", vec![dia(2026, 12, 26), dia(2027, 1, 1)]),
            ("Informativo 1080p", vec![]),
            ("Video 45", vec![]),
            ("himno 331", vec![]),
        ] {
            assert_eq!(fechas(nombre, dos), f, "{nombre}");
        }
    }

    #[test]
    fn se_propone_lo_de_este_sabado_en_su_seccion() {
        let hay = propone(
            &[
                ("Probad y Ved - 2 de enero.mp4", 2),
                ("Informativo_Misionero_02-01-2027.mp4", 3),
                ("Repaso de la leccion 1.mp4", 1),
                ("Leccion 01.pdf", 1),
                ("anuncio jovenes.png", 0),
            ],
            &programa(),
        );
        let nombres: Vec<_> = hay.iter().map(|(q, r, s, e)| (*q, &r[..8], *s, *e)).collect();
        assert_eq!(
            nombres,
            [
                (Que::Informativo, "Informat", 0, true),
                (Que::Repaso, "Repaso d", 0, true),
                (Que::Repaso, "Leccion ", 0, false),
                (Que::Probad, "Probad y", 1, true),
                (Que::Otro, "anuncio ", 1, false),
            ]
        );
    }

    /// Lo que también se baja cada semana, con los nombres que trae.
    #[test]
    fn se_reconocen_los_otros_nombres_de_la_semana() {
        let p = Programa::con_secciones(&[
            ("École du sabbat".to_owned(), String::new()),
            ("Culte d'adoration".to_owned(), String::new()),
        ]);
        for (archivo, que, seccion) in [
            ("Nuevo Horizonte - enero.mp4", Que::Promocion, 0),
            ("Minuto de salud.mp4", Que::Promocion, 0),
            ("Informe mundial.mp4", Que::Informativo, 0),
            ("Mayordomía cristiana.mp4", Que::Probad, 1),
            ("Siendo fiel 02-01-2027.mp4", Que::Probad, 1),
            ("École du sabbat.mp4", Que::Repaso, 0),
            ("Leçon 1.mp4", Que::Repaso, 0),
            // Palabras sueltas que no dicen nada de eso.
            ("Mundial de fútbol.mp4", Que::Otro, 1),
            ("Un nuevo canto.mp4", Que::Otro, 1),
            ("Dios es fiel.mp4", Que::Otro, 1),
        ] {
            let hay = propone(&[(archivo, 0)], &p);
            assert_eq!((hay[0].0, hay[0].2), (que, seccion), "{archivo}");
        }
        // «Salud» es una palabra de todos los días: se ofrece, sin marcar.
        assert!(!propone(&[("Minuto de salud.mp4", 0)], &p)[0].3);
        assert_eq!(propone(&[("Leçon 5.mp4", 0)], &p), [], "es la de otra semana");
    }

    #[test]
    fn lo_de_otra_semana_no() {
        for (archivo, hace) in [
            // Bajado hoy, pero dice otro sábado.
            ("Informativo Misionero 26-12-2026.mp4", 0),
            ("Informativo 9 de enero.mp4", 0),
            ("Repaso leccion 13.mp4", 1),
            // No dice nada y es viejo.
            ("Informativo Misionero.mp4", 12),
            ("Probad y Ved 2 enero 2026.mp4", 1),
        ] {
            assert_eq!(propone(&[(archivo, hace)], &programa()), [], "{archivo}");
        }
        assert_eq!(propone(&[("Juan 10-12.pdf", 0)], &programa()).len(), 1, "no es el 10 de diciembre");
        assert_eq!(propone(&[("Informativo 2 enero 2027.mp4", 30)], &programa()).len(), 1, "bajado con tiempo");
        assert_eq!(propone(&[("Informativo Misionero.mp4", 5)], &programa()).len(), 1);
    }

    #[test]
    fn lo_que_ya_esta_no_se_ofrece_otra_vez() {
        let mut p = programa();
        p.agregar(0, Cosa::Medio(bajado("Informativo.mp4", 0).medio)).unwrap();
        assert_eq!(propone(&[("Informativo.mp4", 0), ("Probad y ved.mp4", 0)], &p).len(), 1);
        // Con una sola sección, todo va ahí.
        let una = Programa::con_secciones(&[("Sábado".to_owned(), String::new())]);
        assert_eq!(propone(&[("Probad y ved.mp4", 0)], &una)[0].2, 0);
    }

    #[test]
    fn hay_un_limite_de_lo_que_no_se_reconoce() {
        let nombres: Vec<String> = (0..50).map(|i| format!("foto {i}.jpg")).collect();
        let hay: Vec<_> = nombres.iter().map(|n| (n.as_str(), 0)).chain([("Informativo.mp4", 0)]).collect();
        let x = propone(&hay, &programa());
        assert_eq!((x.len(), x[0].0), (MAX_OTROS + 1, Que::Informativo));
    }
}
