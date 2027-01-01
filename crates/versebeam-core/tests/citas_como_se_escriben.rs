//! Las citas como las escribe la gente al pegar un bosquejo. Leer mal una
//! proyecta otro versículo: lo que se entiende sale justo, y lo que puede ser
//! dos cosas se nombra.

use versebeam_core::{
    Biblia,
    cita::{self, Lectura},
};

/// Lo que entra y lo que se nombra, en una línea: «Juan 3:16 ¿1ª: Juan 4:8?».
fn leido(texto: &str, b: &Biblia) -> String {
    let (hay, dudas) = cita::leer_texto(texto, b);
    let hay = hay.iter().map(|p| p.titulo());
    hay.chain(dudas.iter().map(|d| format!("¿{d}?"))).collect::<Vec<_>>().join(" ")
}

fn comprobar(tabla: &[(&str, &str)]) {
    let b = Biblia::rv1909();
    let mal: Vec<String> = tabla
        .iter()
        .map(|(texto, es)| (texto, es, leido(texto, &b)))
        .filter(|(_, es, salio)| salio != *es)
        .map(|(texto, es, salio)| format!("«{texto}»: {salio:?}, y es {es:?}"))
        .collect();
    assert!(mal.is_empty(), "{} mal:\n{}", mal.len(), mal.join("\n"));
}

const MARCAS: [(&str, &str); 3] = [
    (
        "1",
        "1|1ª|1.ª|1ª.|1º|1.º|1º.|1°|1.°|1a|1a.|1o|1o.|1ra|1ra.|1.ra|1ro|1ro.|1era|1era.|1er|1er.|1ᵃ|1 ª|1 ra|I|Primera|\
         Primero|Primera de|1ª de|1 de|1ª. de|1ra. de|1ª carta de|Primera carta de|Primera epístola de|1ª epístola de|\
         Primera Epístola del Apóstol|1ª San|1 San|1ª de San|la 1ª de|la primera de|1st|1st.|First|First Epistle of|1re|\
         1ère|1ère épître de|Première|Première de",
    ),
    (
        "2",
        "2|2ª|2.ª|2º|2°|2a|2da|2da.|2do|2do.|II|Segunda|Segunda de|2ª de|2ª carta de|2nd|2nd.|Second|2e|2ème|Deuxième",
    ),
    ("3", "3|3ª|3.ª|3º|3°|3ra|3ra.|3ro|III|Tercera|Tercera de|3ª de|3rd|Third|3e|3ème|Troisième"),
];

/// Con cualquier marca y cualquier cosa antes, el número es el del libro. Juan
/// es el que importa: sin el número también es un libro.
#[test]
fn el_numero_del_libro_no_se_pierde() {
    let b = Biblia::rv1909();
    let libros: [&[(&str, &str)]; 3] = [
        &[
            ("Juan 4:8", "1 Juan 4:8"),
            ("Jn 4:8", "1 Juan 4:8"),
            ("Pedro 5:7", "1 Pedro 5:7"),
            ("Cor. 13:4-7", "1 Corintios 13:4-7"),
            ("Tim 2:5", "1 Timoteo 2:5"),
            ("Tes 4:16", "1 Tesalonicenses 4:16"),
        ],
        &[("Juan 5", "2 Juan 5"), ("Pedro 1:3", "2 Pedro 1:3"), ("Tim. 3:16", "2 Timoteo 3:16")],
        &[("Juan 2", "3 Juan 2"), ("Jn 2", "3 Juan 2")],
    ];
    let antes = [
        ("", ""),
        ("- ", ""),
        ("Lectura: ", ""),
        ("Lectura bíblica: ", ""),
        ("Ver ", ""),
        ("Juan 3:16, ", "Juan 3:16 "),
        ("Juan 3:16 y ", "Juan 3:16 "),
        ("Juan 3:16; ", "Juan 3:16 "),
        ("Juan 3:16 / ", "Juan 3:16 "),
        ("Salmo 23, ", "Salmos 23 "),
    ];
    let mut mal = Vec::new();
    for ((_, marcas), libros) in MARCAS.iter().zip(libros) {
        for (marca, (libro, es)) in marcas.split('|').flat_map(|m| libros.iter().map(move |l| (m, l))) {
            for (antes, tambien) in antes {
                let texto = format!("{antes}{marca} {libro}");
                let salio = leido(&texto, &b);
                if salio != format!("{tambien}{es}") {
                    mal.push(format!("«{texto}»: {salio}"));
                }
            }
            // En el buscador también.
            let q = format!("{marca} {libro}");
            match cita::leer(&q, &b) {
                Lectura::Pasaje(p) if p.titulo() == *es => {}
                _ if q.starts_with("la ") => {}
                otra => mal.push(format!("buscar «{q}»: {otra:?}")),
            }
        }
    }
    assert!(mal.is_empty(), "{} mal:\n{}", mal.len(), mal.join("\n"));
}

#[test]
fn el_numero_pegado_o_entre_signos() {
    comprobar(&[
        ("Lectura: 1ªJuan 4:8", "1 Juan 4:8"),
        ("Lectura: 1ªJn4:8", "1 Juan 4:8"),
        ("Lectura: 1ra.Juan 4:8", "1 Juan 4:8"),
        ("Lectura: «1ª Juan 4:8»", "1 Juan 4:8"),
        ("Lectura (1ª Juan 4:8)", "1 Juan 4:8"),
        ("Juan 3:16,1 Juan 4:8", "Juan 3:16 1 Juan 4:8"),
        ("Juan 3:16/1ª Juan 4:8", "Juan 3:16 1 Juan 4:8"),
        ("Lectura: 1ª Juan 1:9 y 2:1", "1 Juan 1:9 1 Juan 2:1"),
        ("Lectura: 1ª Juan capítulo 4, versículo 8", "1 Juan 4:8"),
        ("Leer 2ª Juan 5 hoy", "2 Juan 5"),
        ("Lectura: 1ª S. 16:7", "1 Samuel 16:7"),
        ("Primera epístola del apóstol San Pablo a los Corintios 13:4", "1 Corintios 13:4"),
        ("2º Libro de los Reyes 2:11", "2 Reyes 2:11"),
        ("Texto: 1ª Jn. 4:7-8, 1ª Cor. 13:4-7 y 2ª Tim. 3:16-17.", "1 Juan 4:7-8 1 Corintios 13:4-7 2 Timoteo 3:16-17"),
    ]);
}

/// Un número antes de Juan que puede ser de otra cosa.
#[test]
fn lo_que_puede_ser_otro_libro_se_nombra() {
    comprobar(&[
        ("Lectura: 1* Juan 4:8", "¿1* Juan 4:8?"),
        ("Lectura: 1`a Juan 4:8", "¿1`a Juan 4:8?"),
        ("Lectura: 1- Juan 4:8", "¿1- Juan 4:8?"),
        ("En 1ª: Juan 3:16", "¿1ª: Juan 3:16?"),
        ("Lectura: I. Juan 4:8", "¿I. Juan 4:8?"),
        ("Sábado 1º Juan 3:16", "¿1º Juan 3:16?"),
        ("Día 2° Juan 3:16 y Mateo 5:3", "Mateo 5:3 ¿2° Juan 3:16?"),
        ("Lectura: 1.Juan 4", "¿1.Juan 4?"),
        ("El 1 Juan 3:16", "¿El 1 Juan 3:16?"),
        ("Oseas 2:1 - 3 Juan 1:8", "Oseas 2:1 ¿- 3 Juan 1:8?"),
    ]);
}

/// Estos ordinales no son de un libro.
#[test]
fn un_ordinal_de_otra_cosa_no_cambia_el_libro() {
    comprobar(&[
        ("1ª lectura: Juan 3:16", "Juan 3:16"),
        ("Primera lectura: Juan 3:16", "Juan 3:16"),
        ("Primera: Juan 3:16", "Juan 3:16"),
        ("1er texto, Juan 3:16", "Juan 3:16"),
        ("Segundo punto: Juan 3:16", "Juan 3:16"),
        ("La primera parte de Juan 3:16", "Juan 3:16"),
        ("Lectura: 1ª Mateo 5:3", "Mateo 5:3"),
        ("Salmo 1 Juan 3:16", "Salmos 1 Juan 3:16"),
        ("Salmo 2 San Juan 3:16", "Salmos 2 Juan 3:16"),
        ("San Juan 3:16", "Juan 3:16"),
        ("Evangelio según San Juan 3:16", "Juan 3:16"),
    ]);
}

#[test]
fn las_listas_con_ordinales_o_romanos() {
    comprobar(&[
        // El número es del libro.
        ("1º Juan 4:8\n2º Pedro 1:3", "1 Juan 4:8 2 Pedro 1:3"),
        ("1° Juan 4:8\n2° Pedro 1:3\n3° Juan 2", "1 Juan 4:8 2 Pedro 1:3 3 Juan 2"),
        ("1.º Corintios 13:4\n2.º Corintios 5:17", "1 Corintios 13:4 2 Corintios 5:17"),
        ("I Juan 4:8\nII Pedro 1:3", "1 Juan 4:8 2 Pedro 1:3"),
        ("I. Juan 4:8\nII. Pedro 1:3", "2 Pedro 1:3 ¿I. Juan 4:8?"),
        ("1.ª Juan 4:8\n2.ª Pedro 1:3", "1 Juan 4:8 2 Pedro 1:3"),
        ("1.ra Juan 4:8\n2.da Pedro 1:3", "1 Juan 4:8 2 Pedro 1:3"),
        ("- 1º Juan 4:8\n- 2º Juan 5", "1 Juan 4:8 2 Juan 5"),
        ("1º San Juan 4:8\n2º San Pedro 1:3", "1 Juan 4:8 2 Pedro 1:3"),
        ("*1º Juan 4:8*\n*2º Pedro 1:3*", "1 Juan 4:8 2 Pedro 1:3"),
        // El número es de la lista.
        ("- 1º Juan 3:16\n- 2º Mateo 5:3", "Juan 3:16 Mateo 5:3"),
        ("1.ª Juan 3:16\n2.ª Mateo 5:3", "Juan 3:16 Mateo 5:3"),
        ("1º Juan 3:16\n2º Mateo 5:3", "Juan 3:16 Mateo 5:3"),
        ("1° Mateo 5:3\n2° Juan 3:16\n3° Salmo 23", "Mateo 5:3 Juan 3:16 Salmos 23"),
        ("1º) Juan 3:16\n2º) Mateo 5:3", "Juan 3:16 Mateo 5:3"),
        ("1º Juan 3:16\n2º Juan 4:24", "Juan 3:16 Juan 4:24"),
        ("1. 1º Juan 4:8\n2. 2º Pedro 1:3", "1 Juan 4:8 2 Pedro 1:3"),
        ("I. Juan 3:16\nII. Mateo 5:3\nIII. Juan 1:1", "Juan 3:16 Mateo 5:3 Juan 1:1"),
        ("I. Juan 3:16\nII. Juan 4:24", "Juan 3:16 Juan 4:24"),
        ("I - Juan 3:16\nII - Mateo 5:3", "Juan 3:16 Mateo 5:3"),
        (
            "I. Creación\n1. Juan 3:16\n2. Mateo 5:3\nII. Caída\n1. Romanos 3:23\n2. Juan 1:1",
            "Juan 3:16 Mateo 5:3 Romanos 3:23 Juan 1:1",
        ),
    ]);
}

#[test]
fn varios_capitulos_no_son_un_versiculo() {
    comprobar(&[
        ("Daniel 2 y 7", "¿Daniel 2 y 7?"),
        ("Génesis 1 y 2", "¿Génesis 1 y 2?"),
        ("Romans 8 and 9", "¿Romans 8 and 9?"),
        ("Daniel 2 et 7", "¿Daniel 2 et 7?"),
        ("Estudiar Daniel 7 y 8", "¿Daniel 7 y 8?"),
        ("Lectura: Apocalipsis 13 y 14.", "¿Apocalipsis 13 y 14?"),
        ("Juan 14 y 15, Romanos 8 y 9", "¿Juan 14 y 15? ¿Romanos 8 y 9?"),
        ("Lectura: Mateo 5 al 7", "¿Mateo 5 al 7?"),
        ("Daniel 7 - 9", "¿Daniel 7 - 9?"),
        ("Daniel 2, y 7", "Daniel 2 ¿Daniel 2, y 7?"),
        ("Salmos 23 y 24", "Salmos 23 ¿Salmos 23 y 24?"),
        ("Judas 1 y 3", "Judas 1 ¿Judas 1 y 3?"),
        // Estas son de un versículo, como siempre.
        ("Juan 3, 16", "Juan 3:16"),
        ("Juan 3 16", "Juan 3:16"),
        ("Juan 3,16", "Juan 3:16"),
        ("Jean 3, 16", "Juan 3:16"),
        ("Juan capítulo 3 y versículo 16", "Juan 3:16"),
        ("Juan 3:16 y 17", "Juan 3:16-17"),
        ("Juan 3:16 y 4:24", "Juan 3:16 Juan 4:24"),
        ("Juan 3 y 1 Juan 4:8", "Juan 3 1 Juan 4:8"),
    ]);
    let b = Biblia::rv1909();
    assert!(matches!(cita::leer("Daniel 2 y 7", &b), Lectura::Problema(_)));
    // A medio escribir, lo de antes sigue estando.
    for (q, es) in [("juan 3 y", "Juan 3"), ("juan 3:16 y", "Juan 3:16"), ("juan 3, 16", "Juan 3:16")] {
        assert!(matches!(cita::leer(q, &b), Lectura::Pasaje(p) if p.titulo() == es), "{q}");
    }
}

#[test]
fn rangos() {
    comprobar(&[
        ("Mateo 24:36 - 25:13", "Mateo 24:36 ¿Mateo 24:36 - 25:13?"),
        ("Lectura: Mateo 24:36 – 25:13", "Mateo 24:36 ¿Mateo 24:36 – 25:13?"),
        ("Lectura: Mateo 24:36 al 25:13", "Mateo 24:36 ¿Mateo 24:36 al 25:13?"),
        ("Mateo 24:36- 25:13", "Mateo 24:36 ¿Mateo 24:36 - 25:13?"),
        ("Reading: John 3:16 to 4:2", "Juan 3:16 ¿John 3:16 to 4:2?"),
        ("Mateo 24:36-25:13", "¿Mateo 24:36-25:13?"),
        ("Mateo 24:36 - 25:13 y 26:1", "Mateo 24:36 Mateo 26:1 ¿Mateo 24:36 - 25:13?"),
        ("Lectura: Mateo 24:36 - 24:40", "Mateo 24:36-40"),
        ("Lectura: Juan 3:16 - 18", "Juan 3:16-18"),
        ("Lectura: Juan 3:16 — 18", "Juan 3:16-18"),
        ("Lectura: Juan 3:16 al 18", "Juan 3:16-18"),
        ("Reading: John 3:16 and 17", "Juan 3:16-17"),
        ("Lecture: Jean 3:16 à 18", "Juan 3:16-18"),
        ("Lectura: Juan 3:16 - 1 Juan 4:8", "Juan 3:16 1 Juan 4:8"),
        ("Oseas 1:1 - II Juan 10", "Oseas 1:1 2 Juan 10"),
        ("Juan 3:16 - 10:30 am", "Juan 3:16"),
        ("Repaso 9:45 - 10:30", ""),
    ]);
}

/// Un texto copiado en una Mac trae las tildes aparte de su letra.
#[test]
fn las_tildes_sueltas_de_una_mac() {
    comprobar(&[
        ("Ge\u{301}nesis 1:1", "Génesis 1:1"),
        ("Premie\u{300}re Corinthiens 13:4", "1 Corintios 13:4"),
        ("Leer E\u{301}xodo 20:8 y Juan capi\u{301}tulo 3, versi\u{301}culo 16", "Éxodo 20:8 Juan 3:16"),
    ]);
}

/// El número del libro pegado a un signo o a lo de antes: se perdía y entraba
/// Juan.
#[test]
fn el_numero_pegado_a_otra_cosa() {
    comprobar(&[
        ("Lectura:1ª Juan 4:8", "1 Juan 4:8"),
        ("Lectura:1 Juan 4:8", "1 Juan 4:8"),
        ("Lectura:I Juan 4:8", "1 Juan 4:8"),
        ("Lectura:Primera de Juan 4:8", "1 Juan 4:8"),
        ("Lectura—1 Juan 4:8", "1 Juan 4:8"),
        ("Lectura/1 Juan 4:8", "1 Juan 4:8"),
        ("Lectura:Mt 1", "Mateo 1"),
        // La negrita y los dibujos de WhatsApp.
        ("*1ª Juan 4:8*", "1 Juan 4:8"),
        ("Lectura: *1ª Juan 4:8*", "1 Juan 4:8"),
        ("Lectura: _1 Juan 4:8_", "1 Juan 4:8"),
        ("📖1ª Juan 4:8", "1 Juan 4:8"),
        ("Ver *Juan 3:16*, *1 Juan 4:8* y *2 Juan 5*", "Juan 3:16 1 Juan 4:8 2 Juan 5"),
        // Después de un capítulo o de un versículo.
        ("Juan 3:16+1 Juan 4:8", "Juan 3:16 1 Juan 4:8"),
        ("Juan 3:16.1ª Juan 4:8", "Juan 3:16 1 Juan 4:8"),
        ("Juan 3/1 Juan 4:8", "Juan 3 1 Juan 4:8"),
        ("2 Pedro 3/2ª Juan 5", "2 Pedro 3 2 Juan 5"),
        ("Juan 3:4 y 5,2ª Juan 4", "Juan 3:4-5 2 Juan 4"),
        // Estos números no son del libro.
        ("Salmo 23:1-3 Juan 3:16", "Salmos 23:1-3 Juan 3:16"),
        ("Salmo 23:1-3. Juan 3:16", "Salmos 23:1-3 Juan 3:16"),
        ("Salmo 23:1,3 Juan 3:16", "Salmos 23:1 Salmos 23:3 Juan 3:16"),
        ("Oseas 3:2 y 3 San Juan 2", "Oseas 3:2-3 Juan 2"),
        ("Domingo 12/1 Juan 3:16", "Juan 3:16"),
        ("De Mateo 1 a Juan 3", "Juan 3"),
        ("Ver 1. Ap 21:4", "Apocalipsis 21:4"),
    ]);
}

/// Otras formas de escribir el 1, que entraban como Juan.
#[test]
fn el_uno_que_no_es_un_uno() {
    comprobar(&[
        ("Lectura: Iª Juan 4:8", "1 Juan 4:8"),
        ("Lectura: I° Juan 4:8", "1 Juan 4:8"),
        ("Lectura: 1ª Ep. de Juan 4:8", "1 Juan 4:8"),
        ("Lectura: 1ra Epist. Juan 4:8", "1 Juan 4:8"),
        ("Lectura: Ira. Juan 4:8", "¿Ira. Juan 4:8?"),
        ("Lectura: l Juan 4:8", "¿l Juan 4:8?"),
        ("Lectura: ¹ Juan 4:8", "¿¹ Juan 4:8?"),
        ("Lectura: Uno de Juan 4:8", "¿Uno de Juan 4:8?"),
        ("La ira Juan 3:36", "Juan 3:36"),
    ]);
}

#[test]
fn en_mayusculas_y_con_coma() {
    comprobar(&[
        ("LECTURA: PRIMERA DE JUAN 4:8", "1 Juan 4:8"),
        ("DANIEL 2 Y 7", "¿DANIEL 2 Y 7?"),
        ("LECTURA: JUAN 3:16 AL 18", "Juan 3:16-18"),
        ("JUAN 3:16 Y 17", "Juan 3:16-17"),
        ("LECTURA: MATEO 24:36 AL 25:13", "Mateo 24:36 ¿MATEO 24:36 AL 25:13?"),
        ("Daniel 2 & 7", "¿Daniel 2 & 7?"),
        ("Leer Daniel capítulos 2 y 7", "¿Daniel 2 y 7?"),
        ("Lectura: Juan 3,16", "¿Juan 3,16?"),
        ("Daniel 2,7 y 8", "¿Daniel 2,7 y 8?"),
    ]);
}

/// «Ver» manda a otra cita, y «v.» puede ser el versículo 1 o la primera carta.
#[test]
fn el_numero_despues_de_ver_es_del_libro() {
    comprobar(&[
        ("Éxodo 20, ver 1 Juan 5:3", "Éxodo 20 1 Juan 5:3"),
        ("Éxodo 20 ver 1 Juan 5:3", "Éxodo 20 1 Juan 5:3"),
        ("Salmo 23, ver 1ª Juan 4:8", "Salmos 23 1 Juan 4:8"),
        ("Salmo 23 ver Primera de Juan 4:8", "Salmos 23 1 Juan 4:8"),
        ("Salmo 23, ver 2 Juan 5", "Salmos 23 2 Juan 5"),
        ("Salmo 23, ver 1 Corintios 13", "Salmos 23 1 Corintios 13"),
        ("Salmo 23 v. 1 Corintios 13", "Salmos 23 1 Corintios 13"),
        ("Éxodo 20, v. 1 Juan 5:3", "Éxodo 20 ¿v. 1 Juan 5:3?"),
        ("Éxodo 20 vs 1 Juan 5:3", "¿Éxodo 20? ¿vs 1 Juan 5:3?"),
        ("Salmo 23, versículo 1 Juan 3:16", "Salmos 23 ¿versículo 1 Juan 3:16?"),
        ("Salmo 23 y el 1 San Juan 4:8", "Salmos 23 ¿el 1 San Juan 4:8?"),
        ("Salmo 23 v. 1,1 San Juan 4:8", "Salmos 23:1 1 Juan 4:8"),
        ("Salmo 1:1-2 Juan 5", "Salmos 1:1-2 ¿Juan 5?"),
        ("Salmo 1:1,3 Juan 2", "Salmos 1:1 Salmos 1:3 ¿Juan 2?"),
        // Estos sí son el versículo.
        ("Salmo 23 ver 1", "Salmos 23:1"),
        ("Salmo 23, ver. 1 y Juan 3:16", "Salmos 23:1 Juan 3:16"),
        ("Salmo 23 versículo 1, Juan 3:16", "Salmos 23:1 Juan 3:16"),
        ("Salmo 23 versículo 2 Juan 3:16", "Salmos 23:2 Juan 3:16"),
        ("Salmo 23 v. 4 Juan 3:16", "Salmos 23:4 Juan 3:16"),
    ]);
}

#[test]
fn los_dos_puntos_con_espacio() {
    comprobar(&[
        ("Lectura: Salmo 119: 105 y 1 Corintios 13: 4-7", "Salmos 119:105 1 Corintios 13:4-7"),
        ("Texto: 1 Juan 4: 8", "1 Juan 4:8"),
        ("Juan 3: 16, Mateo 5: 3", "Juan 3:16 Mateo 5:3"),
        ("Juan 3: 16 NVI", "Juan 3:16"),
        ("Lectura: Éxodo 20 : 8 y Juan 3:16", "Éxodo 20:8 Juan 3:16"),
        ("Lectura: Juan 3 :16", "Juan 3:16"),
        ("Lectura: Juan 3: 16 y 4: 24", "Juan 3:16 Juan 4:24"),
        ("Lectura: Mateo 24: 36 - 25: 13", "Mateo 24:36 ¿Mateo 24:36 - 25:13?"),
        ("Lectura: Salmo 23: 2 y 3", "Salmos 23:2-3"),
        ("Lectura: Juan 3. 16", "Juan 3 ¿Juan 3. 16?"),
        ("Lectura: Salmo 119 105", "Salmos 119 ¿Salmo 119 105?"),
        // El número es del libro que sigue.
        ("Juan 3: 16,1 Juan 4:8", "Juan 3:16 1 Juan 4:8"),
        ("Éxodo 20 : 1-1 Juan 4:8", "Éxodo 20:1 1 Juan 4:8"),
        ("Salmo 23: 1 Juan 4:8", "Salmos 23 1 Juan 4:8"),
        ("Salmo 23 : 2 Juan 5", "Salmos 23 2 Juan 5"),
        ("Salmo 23. 1 Juan 4:8", "Salmos 23 1 Juan 4:8"),
        ("Juan 3: El nuevo nacimiento", "Juan 3"),
    ]);
}

#[test]
fn un_capitulo_entero_no_se_pierde_callado() {
    comprobar(&[
        ("Éxodo 20 e Isaías 53", "Éxodo 20 Isaías 53"),
        ("Génesis 1, Juan 1 e Isaías 65", "Génesis 1 Juan 1 Isaías 65"),
        ("Apocalipsis 12 y San Mateo 5:3", "Apocalipsis 12 Mateo 5:3"),
        ("Apocalipsis 12 y el Salmo 23", "Apocalipsis 12 Salmos 23"),
        ("Apocalipsis 12 y también la 1ª Juan 4:8", "Apocalipsis 12 1 Juan 4:8"),
        ("Éxodo 20 con Deuteronomio 5", "Éxodo 20 Deuteronomio 5"),
        ("Mateo 24 Marcos 13 Lucas 21", "Mateo 24 Marcos 13 Lucas 21"),
        ("Mateo 24/Marcos 13/Lucas 21", "Mateo 24 Marcos 13 Lucas 21"),
        ("Mateo 24-Marcos 13", "Mateo 24 Marcos 13"),
        ("Lectura: Juan 3 - El nuevo nacimiento\nSalmo 23", "Juan 3 Salmos 23"),
        ("Leer Génesis 3 la caída", "¿Génesis 3?"),
        ("Daniel 10 años y Juan 3:16", "Juan 3:16 ¿Daniel 10?"),
        // Ni un capítulo que no existe ni una palabra que no es un libro.
        ("Daniel 40 años y Juan 3:16", "Juan 3:16"),
        ("Pastor Daniel 7 pm, Juan 3:16", "Juan 3:16"),
        ("Son mi 3 hijos, Juan 3:16", "Juan 3:16"),
    ]);
}

#[test]
fn los_versiculos_del_uno_al_tres() {
    comprobar(&[
        ("Salmo 23, versículos del 1 al 3", "Salmos 23:1-3"),
        ("Salmo 23 del 1 al 6", "Salmos 23:1-6"),
        ("Lectura: Juan 3 del 16 al 18 y Mateo 5:3", "Juan 3:16-18 Mateo 5:3"),
        ("Lectura: Juan 3, desde el versículo 16 hasta el 18", "Juan 3:16-18"),
        ("Salmo 23, los versículos 1 al 3", "Salmos 23:1-3"),
        ("Salmo 23 del 1-3", "Salmos 23:1-3"),
        // Puede ser una fecha, u otro libro.
        ("Salmo 23 del 1 al 6 de enero", "Salmos 23 ¿Salmo 23 del 1 al 6?"),
        ("Salmo 23 del 1 al 3 Juan 2", "Salmos 23 3 Juan 2 ¿Salmo 23 del 1?"),
    ]);
}

/// Un número con lo que cuenta no es un versículo, ni «v. 1 Juan» la carta si
/// no hay cita.
#[test]
fn lo_que_cuenta_un_numero_no_es_un_versiculo() {
    comprobar(&[
        ("Juan 3: 5 minutos", "Juan 3"),
        ("Juan 3: 10 personas", "Juan 3"),
        ("Salmo 23: 7 pm", "Salmos 23"),
        ("Salmo 23 de 1 a 3 pm", "Salmos 23"),
        ("Salmo 23 del 1-3 de enero", "Salmos 23"),
        ("Salmo 23 del 5 al 10 enero", "Salmos 23 ¿Salmo 23 del 5 al 10?"),
        ("Salmo 23 5 min", "Salmos 23"),
        ("Juan 3:16, 10:30 hs", "Juan 3:16"),
        ("Salmo 23 v. 1 Juan lee", "Salmos 23:1"),
        ("Salmo 23, versículo 1 Samuel", "Salmos 23:1"),
        ("Salmo 23, ver 1 Juan", "Salmos 23 ¿ver 1 Juan?"),
        ("Romanos 8: 28 y Juan 3:16", "Romanos 8:28 Juan 3:16"),
    ]);
}

#[test]
fn pegado_con_san_o_con_otra_raya_tampoco_se_pierde() {
    comprobar(&[
        ("Mateo 5: 1Juan 4:8", "Mateo 5 1 Juan 4:8"),
        ("Salmo 23 ver 1Jn 4:8", "Salmos 23 1 Juan 4:8"),
        ("Salmo 23 v. 1Juan 4:8", "Salmos 23 1 Juan 4:8"),
        ("Salmo 1:1–2 Juan 5", "Salmos 1:1-2 ¿Juan 5?"),
        ("Salmo 1:1-2 San Juan 5", "Salmos 1:1-2 ¿San Juan 5?"),
        ("Sábado 1 San Juan 4:8", "¿Sábado 1 San Juan 4:8?"),
        ("Domingo 1 de Juan 4:8", "1 Juan 4:8"),
        ("Éxodo 20/San Juan 4:8", "Éxodo 20 Juan 4:8"),
        ("Éxodo 20- Los mandamientos", "Éxodo 20"),
        ("Éxodo 20- 1 Juan 5:3", "Éxodo 20 1 Juan 5:3"),
        ("Juan 3-El nuevo nacimiento", "Juan 3"),
        ("Juan 3:16-NVI", "Juan 3:16"),
        ("Salmo 23 del 1 al 3; 1 Juan 4:8", "Salmos 23:1-3 1 Juan 4:8"),
        ("Salmo 23, versículos 1 al 2 Juan 14", "Salmos 23:1 ¿2 Juan 14?"),
    ]);
}

/// «Martes» se parece a Marcos.
#[test]
fn un_dia_con_su_hora_no_es_un_libro() {
    comprobar(&[
        ("Martes 7:30\nJuan 3:16", "Juan 3:16"),
        ("Martes 15", ""),
        ("March 7", ""),
        ("Marcos 7:30", "Marcos 7:30"),
    ]);
    let b = Biblia::rv1909();
    for q in ["Martes 7:30", "martes 7"] {
        assert!(!matches!(cita::leer(q, &b), Lectura::Pasaje(_) | Lectura::Opciones(_)), "{q}");
    }
}

/// Un renglón larguísimo, o con signos en cualquier lugar, no frena ni tumba nada.
#[test]
fn lo_raro_no_frena() {
    let b = Biblia::rv1909();
    let desde = std::time::Instant::now();
    for raro in [
        "1ª a",
        "las s",
        "1ª ",
        "I. ",
        "1. de ",
        "3:16,1",
        "3:16-",
        "y 2 ",
        "ª",
        "Juan 3 y ",
        "Juan 3: ",
        "Salmo 2 y el ",
        "Juan 3 del 1 al ",
    ] {
        cita::leer_texto(&raro.repeat(500), &b);
        cita::leer(&format!("1ª{}", raro.replace(' ', "").repeat(500)), &b);
    }
    assert!(desde.elapsed().as_secs_f32() < 10.0, "{:?}", desde.elapsed());
    let piezas = [
        "1", "2", "ª", "º", "°", ".", ",", ":", "-", "–", "—", "/", " ", " ", "Juan", "Jn", "Pedro", "I", "de", "san",
        "y", "3:16", "é", "ᵃ", "\n", " ver ", " v. ", " del ", " al ",
    ];
    let mut n = 7u64;
    for _ in 0..20_000 {
        let mut texto = String::new();
        for _ in 0..12 {
            n = n.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            texto += piezas[(n >> 33) as usize % piezas.len()];
        }
        cita::leer_texto(&texto, &b);
        cita::leer(&texto, &b);
    }
}
