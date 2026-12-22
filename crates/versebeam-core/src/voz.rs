//! De lo que se oye al versículo: «vamos a primera de corintios trece,
//! versículo cuatro» → 1 Corintios 13:4. Recibe palabras; quién las reconoce
//! no importa acá. Si no está claro, no contesta nada.

use crate::{
    Biblia,
    buscar::{como_suena, palabras},
    cita::{self, Lectura, Pasaje},
    libros::{LIBROS, clave, un_capitulo},
};

/// Una frase citada de memoria tiene que parecerse al menos esto (1 es que
/// están todas las palabras; el resto, que están seguidas).
const SEGURO: f32 = 1.12;
/// Con menos palabras, contar una historia parece citarla: «Dios le dijo a
/// Josué», «Jesús les dijo a sus discípulos».
const MIN_FRASE: usize = 7;
const VENTANA: usize = 9;

/// El último versículo del que se habló en `texto`. `tema` guarda el libro y
/// el capítulo: «y en el versículo cinco» se entiende con lo anterior.
pub fn entender(texto: &str, tema: &mut Option<(usize, u16)>, b: &Biblia) -> Option<Pasaje> {
    let ps = palabras(texto);
    let mut ultimo = None;
    let mut i = 0;
    while i < ps.len() {
        let Some((n, p)) = cita_dicha(&ps[i..], *tema, b) else {
            i += 1;
            continue;
        };
        if libro_dicho(&ps[i..]).is_none() && !sigue_el_tema(&ps[..i]) {
            // Se nombró un libro que no se entendió: ni este versículo ni los
            // que vengan son del libro de antes.
            *tema = None;
            ultimo = None;
        } else {
            *tema = Some((p.libro, p.capitulo));
            ultimo = Some(p);
        }
        i += n;
    }
    ultimo.or_else(|| frase_dicha(&ps, b))
}

/// Un capítulo o versículo sin libro es del libro de antes solo si lo que se
/// dijo justo antes no parece un libro mal oído («en a un capítulo uno»).
fn sigue_el_tema(antes: &[String]) -> bool {
    const LIBRO: [&str; 6] = ["libro", "profeta", "carta", "epistola", "evangelio", "biblia"];
    const NEUTRAS: [&str; 27] = [
        "en",
        "el",
        "al",
        "del",
        "los",
        "y",
        "ahora",
        "leamos",
        "leemos",
        "lean",
        "leer",
        "este",
        "ese",
        "mismo",
        "siguiente",
        "tambien",
        "luego",
        "despues",
        "aqui",
        "vamos",
        "hermanos",
        "dice",
        "veamos",
        "vean",
        "ver",
        "su",
        "otro",
    ];
    let cerca = &antes[antes.len().saturating_sub(5)..];
    antes.last().is_none_or(|p| NEUTRAS.contains(&p.as_str())) && !cerca.iter().any(|p| LIBRO.contains(&p.as_str()))
}

/// Lo que se dice después de nombrar un capítulo entero («Mateo cinco dice…»).
/// Con cualquier otra cosa detrás, el número puede contarla: «Juan tres veces».
fn sigue_a_un_capitulo(p: &str) -> bool {
    matches!(p, "dice" | "dicen" | "nos" | "habla" | "donde" | "cuando" | "leemos" | "leamos" | "encontramos")
}

/// La parte de una frase a medio decir que ya no va a cambiar: sin las dos
/// últimas palabras, y nada si justo ahí se está diciendo un número («ocho
/// treinta… y ocho») o todavía no se sabe qué cuenta («Juan tres… veces»).
pub fn parte_firme(a_medias: &str) -> Option<String> {
    let ps: Vec<&str> = a_medias.split_whitespace().collect();
    let firmes = ps.len().checked_sub(2)?;
    let sigue = palabras(ps[firmes]).concat();
    let en_medio = numero(std::slice::from_ref(&sigue)).is_some()
        || matches!(sigue.as_str(), "y" | "al" | "del" | "hasta" | "capitulo" | "versiculo" | "versiculos" | "verso");
    // Después de «Mateo cinco hermanos» también puede venir cualquier cosa.
    let ultima = ps.get(firmes.wrapping_sub(1)).map(|p| palabras(p).concat()).unwrap_or_default();
    let cuenta = numero(std::slice::from_ref(&ultima)).is_some() || ultima == "hermanos";
    let en_medio = en_medio || cuenta && !sigue_a_un_capitulo(&sigue);
    (firmes >= 2 && !en_medio).then(|| ps[firmes.saturating_sub(14)..firmes].join(" "))
}

/// Una cita que empieza justo acá, y cuántas palabras ocupa.
fn cita_dicha(ps: &[String], tema: Option<(usize, u16)>, b: &Biblia) -> Option<(usize, Pasaje)> {
    let (con_libro, libro) = libro_dicho(ps).map_or((0, None), |(n, l)| (n, Some(l)));
    let mut i = con_libro;
    let (mut capitulo, mut desde, mut hasta) = (None, None, None);
    let (mut dijo_capitulo, mut toca_versiculo, mut toca_hasta) = (false, false, false);
    let mut fin = 0;
    while let Some(p) = ps.get(i) {
        match p.as_str() {
            "capitulo" | "cap" if capitulo.is_none() => dijo_capitulo = true,
            "versiculo" | "versiculos" | "verso" | "versos" if desde.is_none() => toca_versiculo = true,
            "al" | "hasta" | "a" if desde.is_some() && hasta.is_none() => toca_hasta = true,
            "y" if desde.is_some() && hasta.is_none() => toca_hasta = true,
            "el" | "en" | "del" | "de" | "los" | "la" | "y" | "numero" if i > 0 => {}
            _ => {
                let Some((n, v)) = numero(&ps[i..]) else { break };
                if capitulo.is_none() && desde.is_none() && !toca_versiculo {
                    // Sin libro, un número suelto no es una cita.
                    if libro.is_none() && !dijo_capitulo {
                        return None;
                    }
                    capitulo = Some(v);
                } else if desde.is_none() {
                    desde = Some(v);
                } else if toca_hasta && hasta.is_none() {
                    hasta = Some(v);
                } else {
                    break;
                }
                i += n;
                fin = i;
                continue;
            }
        }
        i += 1;
    }
    if fin == 0 {
        return None;
    }
    let l = libro.or(tema.map(|t| t.0))?;
    // «Judas cinco»: el único número es el versículo.
    if un_capitulo(l) && desde.is_none() {
        (capitulo, desde) = (Some(1), capitulo);
    }
    let c = match capitulo {
        Some(c) => c,
        None if libro.is_none() => tema?.1,
        None if un_capitulo(l) => 1,
        None => return None,
    };
    let nombre = LIBROS[l].nombre;
    let leer = |t: String| match cita::leer(&t, b) {
        Lectura::Pasaje(p) => Some(p),
        _ => None,
    };
    let Some(v) = desde else {
        // «Juan tres veces» no es Juan 3.
        let despues = match &ps[fin..] {
            [] => true,
            [p] if p == "hermanos" => true,
            [p, ..] => sigue_a_un_capitulo(p),
        };
        let claro = dijo_capitulo || LIBROS[l].codigo == "PSA" || despues;
        let entero = leer(format!("{nombre} {c}")).filter(|_| claro);
        // «Juan veinte, ocho» suena igual que «Juan veintiocho».
        let partido = || (c > 20 && c < 100 && c % 10 > 0).then(|| leer(format!("{nombre} {}:{}", c - c % 10, c % 10)));
        return entero.or_else(|| partido().flatten()).map(|p| (fin, p));
    };
    let uno = || leer(format!("{nombre} {c}:{v}"));
    hasta.and_then(|h| leer(format!("{nombre} {c}:{v}-{h}"))).or_else(uno).map(|p| (fin, p))
}

/// El libro que se nombra al comienzo, y cuántas palabras ocupa.
fn libro_dicho(ps: &[String]) -> Option<(usize, usize)> {
    let ordinal = match ps.first()?.as_str() {
        "primera" | "primero" | "primer" | "uno" | "1" | "1ra" => Some('1'),
        "segunda" | "segundo" | "dos" | "2" | "2da" => Some('2'),
        "tercera" | "tercero" | "tercer" | "tres" | "3" | "3ra" => Some('3'),
        _ => None,
    };
    let mut i = usize::from(ordinal.is_some());
    if ordinal.is_some() {
        while matches!(ps.get(i)?.as_str(), "de" | "a" | "los" | "del" | "carta" | "epistola" | "libro" | "san") {
            i += 1;
        }
    }
    (1..=4).rev().find_map(|n| {
        let dicho = ps.get(i..i + n)?.concat();
        let suena = como_suena(&dicho);
        LIBROS
            .iter()
            .position(|l| {
                // Las abreviaturas cortas («am», «os») son palabras de cualquier frase.
                let nombre = clave(l.nombre);
                let formas = l.abreviaturas.iter().copied().filter(|a| a.len() >= 5).chain([nombre.as_str()]);
                formas.into_iter().any(|f| match (ordinal, f.strip_prefix(|c: char| c.is_ascii_digit())) {
                    (Some(o), Some(resto)) => f.starts_with(o) && como_suena(resto) == suena,
                    (None, None) => como_suena(f) == suena,
                    _ => false,
                })
            })
            .map(|l| (i + n, l))
    })
}

/// Un número en palabras o en cifras, y cuántas palabras ocupa.
fn numero(ps: &[String]) -> Option<(usize, u16)> {
    const UNIDADES: [&str; 30] = [
        "cero",
        "uno",
        "dos",
        "tres",
        "cuatro",
        "cinco",
        "seis",
        "siete",
        "ocho",
        "nueve",
        "diez",
        "once",
        "doce",
        "trece",
        "catorce",
        "quince",
        "dieciseis",
        "diecisiete",
        "dieciocho",
        "diecinueve",
        "veinte",
        "veintiuno",
        "veintidos",
        "veintitres",
        "veinticuatro",
        "veinticinco",
        "veintiseis",
        "veintisiete",
        "veintiocho",
        "veintinueve",
    ];
    const DECENAS: [&str; 7] = ["treinta", "cuarenta", "cincuenta", "sesenta", "setenta", "ochenta", "noventa"];
    let p = ps.first()?.as_str();
    if let Ok(n) = p.parse::<u16>() {
        return Some((1, n));
    }
    let unidad = |p: &str| UNIDADES.iter().position(|u| *u == p).filter(|&n| n > 0).map(|n| n as u16);
    if p == "cien" {
        return Some((1, 100));
    }
    if p == "ciento" {
        return Some(match ps.get(1..).and_then(numero).filter(|&(_, r)| r < 100) {
            Some((n, r)) => (n + 1, 100 + r),
            None => (1, 100),
        });
    }
    if let Some(d) = DECENAS.iter().position(|d| *d == p) {
        let base = 30 + 10 * d as u16;
        let con_y = ps.get(1).filter(|y| *y == "y").and_then(|_| unidad(ps.get(2)?)).filter(|&u| u < 10);
        return Some(con_y.map_or((1, base), |u| (3, base + u)));
    }
    match p {
        "primero" | "primer" | "un" | "una" => Some((1, 1)),
        _ => unidad(p).map(|n| (1, n)),
    }
}

/// Un versículo dicho de memoria en medio de otra cosa.
fn frase_dicha(ps: &[String], b: &Biblia) -> Option<Pasaje> {
    if ps.len() < MIN_FRASE {
        return None;
    }
    let ventanas = (0..ps.len().saturating_sub(VENTANA - 3)).step_by(3).chain([ps.len().saturating_sub(VENTANA)]);
    let mejor = ventanas
        .filter_map(|i| {
            // El espacio final dice que la última palabra está entera.
            let trozo = ps[i..ps.len().min(i + VENTANA)].join(" ") + " ";
            let hay = b.indice().dicho(b, &trozo, 2);
            let (p, v) = *hay.first()?;
            // Dos versículos que dicen lo mismo («Pedid, y se os dará»):
            // no está claro de cuál se habla.
            let claro = hay.get(1).is_none_or(|&(_, otro)| v - otro > 0.12);
            (v >= SEGURO && claro).then_some((p, v))
        })
        .max_by(|a, b| a.1.total_cmp(&b.1));
    mejor.map(|(p, _)| p)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn oir(frases: &[&str]) -> Vec<String> {
        let b = Biblia::rv1909();
        let mut tema = None;
        frases.iter().map(|f| entender(f, &mut tema, &b).map_or("-".into(), |p| p.titulo())).collect()
    }

    #[test]
    fn citas_como_se_dicen() {
        for (dicho, cita) in [
            ("juan tres dieciséis", "Juan 3:16"),
            ("abramos nuestras biblias en juan capítulo catorce versículo tres", "Juan 14:3"),
            ("vamos a primera de corintios trece cuatro al siete", "1 Corintios 13:4-7"),
            ("la primera carta a los corintios capítulo trece", "1 Corintios 13"),
            ("salmo ciento diecinueve ciento cinco", "Salmos 119:105"),
            ("en el salmo veintitrés dice", "Salmos 23"),
            ("éxodo veinte versículos ocho al once", "Éxodo 20:8-11"),
            ("éxodo veinte ocho", "Éxodo 20:8"),
            ("apocalipsis catorce del seis al doce", "Apocalipsis 14:6-12"),
            ("hechos de los apóstoles dos treinta y ocho", "Hechos 2:38"),
            ("segunda de timoteo tres dieciséis", "2 Timoteo 3:16"),
            ("judas versículo veinticuatro", "Judas 24"),
            ("Juan 14:3", "Juan 14:3"),
            ("juan veintiocho", "Juan 20:8"),
            ("isaías cuarenta y uno diez", "Isaías 41:10"),
            ("proverbios veintidós seis", "Proverbios 22:6"),
            ("primero juan tres dieciséis y después romanos ocho veintiocho", "Romanos 8:28"),
        ] {
            assert_eq!(oir(&[dicho]), [cita], "{dicho}");
        }
    }

    #[test]
    fn sigue_el_tema() {
        assert_eq!(
            oir(&[
                "juan capítulo catorce",
                "leamos el versículo tres",
                "y ahora el versículo seis",
                "capítulo quince versículo uno"
            ]),
            ["Juan 14", "Juan 14:3", "Juan 14:6", "Juan 15:1"]
        );
        assert_eq!(oir(&["el versículo tres"]), ["-"]);
    }

    #[test]
    fn un_versiculo_dicho_de_memoria() {
        assert_eq!(
            oir(&[
                "porque como dice la palabra no se turbe vuestro corazón creéis en dios creed también en mí",
                "el señor dijo acordarte has del día del reposo para santificarlo hermanos"
            ]),
            ["Juan 14:1", "Éxodo 20:8"]
        );
    }

    #[test]
    fn un_libro_que_no_se_entendio_corta_el_tema() {
        assert_eq!(
            oir(&["juan catorce tres", "leamos emitidas capítulo siete versículo diecinueve", "el versículo veinte"]),
            ["Juan 14:3", "-", "-"]
        );
    }

    #[test]
    fn a_medio_decir_no_se_adelanta() {
        assert_eq!(parte_firme("juan catorce tres dice que").as_deref(), Some("juan catorce tres"));
        for f in ["", "juan", "juan catorce", "juan catorce tres dieciséis", "romanos ocho treinta y ocho"] {
            assert_eq!(parte_firme(f), None, "{f}");
        }
    }

    /// Contar una historia bíblica con palabras propias no es citarla.
    #[test]
    fn contar_no_es_citar() {
        let mal: Vec<_> = [
            "dios le dijo a josué",
            "jesús les dijo a sus discípulos",
            "entonces moisés le dijo al pueblo",
            "y dios creó los cielos y la tierra en seis días hermanos",
            "el pueblo de israel cruzó el mar rojo con moisés",
            "pablo y silas estaban en la cárcel cantando",
            "david mató a goliat con una piedra",
            "daniel estuvo en el foso de los leones toda la noche",
            "los discípulos estaban en la barca y vino una tormenta",
            "el señor jesús murió por nosotros en la cruz",
            "la hija de jairo estaba enferma y jesús fue a su casa",
            "abraham salió de su tierra sin saber a dónde iba",
            "el espíritu santo nos guía cada día de la semana",
            "la gracia de dios es para todos los que creen en él",
            "pedro caminó sobre el agua hasta que tuvo miedo",
            "jesús sanó a los enfermos y dio de comer a los pobres",
            "la iglesia tiene que ser la luz de este barrio",
            "nosotros creemos que jesús viene pronto",
            "el rey salomón construyó el templo en jerusalén",
            "que la paz de dios esté con todos ustedes",
        ]
        .into_iter()
        .filter_map(|f| Some((f, oir(&[f]).pop().filter(|p| p != "-")?)))
        .collect();
        assert!(mal.is_empty(), "{mal:#?}");
    }

    /// Lo que se dice en un sermón sin citar nada no prepara nada.
    #[test]
    fn lo_que_no_es_una_cita_no_contesta() {
        for f in [
            "buenos días hermanos bienvenidos a la escuela sabática",
            "la semana pasada fuimos tres familias a visitar a los enfermos",
            "juan tres veces me dijo que venía",
            "quiero que pensemos un momento en lo que significa esperar",
            "a las once y media tenemos el culto divino y después el almuerzo",
            "los números de la tesorería están en la cartelera",
            "mi hijo daniel tiene quince años y toca el piano",
            "vamos a cantar el himno número cien",
            "",
        ] {
            assert_eq!(oir(&[f]), ["-"], "{f}");
        }
    }
}
