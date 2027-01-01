//! Los libros como se los escribe en inglés y en francés. Las dos tablas son de
//! esta prueba: no se copian de `libros.rs`, que es lo que se comprueba.

use versebeam_core::{
    Biblia,
    cita::{self, Lectura},
    libros::LIBROS,
};

/// El nombre y, después, abreviaturas que se ven en boletines y Biblias.
const INGLES: &str = "Genesis Gen Gn|Exodus Exod Ex|Leviticus Lev Lv|Numbers Num Nm|Deuteronomy Deut Dt|Joshua Josh Jos|\
Judges Judg Jdg|Ruth Ru Rth|1 Samuel 1 Sam|2 Samuel 2 Sam|1 Kings 1 Kgs 1 Ki|2 Kings 2 Kgs 2 Ki|1 Chronicles 1 Chr 1 Chron|\
2 Chronicles 2 Chr 2 Chron|Ezra Ezr|Nehemiah Neh|Esther Esth Est|Job Jb|Psalms Psalm Ps Psa|Proverbs Prov Pr|\
Ecclesiastes Eccl Ecc|Song of Solomon Song Song of Songs|Isaiah Isa Is|Jeremiah Jer|Lamentations Lam|Ezekiel Ezek|\
Daniel Dan Dn|Hosea Hos|Joel Jl|Amos Am|Obadiah Obad|Jonah Jon|Micah Mic|Nahum Nah|Habakkuk Hab|Zephaniah Zeph|\
Haggai Hag|Zechariah Zech|Malachi Mal|Matthew Matt Mt|Mark Mk|Luke Lk|John Jn|Acts|Romans Rom|1 Corinthians 1 Cor|\
2 Corinthians 2 Cor|Galatians Gal|Ephesians Eph|Philippians Phil|Colossians Col|1 Thessalonians 1 Thess 1 Thes|\
2 Thessalonians 2 Thess 2 Thes|1 Timothy 1 Tim|2 Timothy 2 Tim|Titus Tit|Philemon Phlm Phm|Hebrews Heb|James Jas|\
1 Peter 1 Pet 1 Pt|2 Peter 2 Pet 2 Pt|1 John 1 Jn|2 John 2 Jn|3 John 3 Jn|Jude|Revelation Rev Rv";
const FRANCES: &str = "Genèse Gn Gen|Exode Ex|Lévitique Lv Lev|Nombres Nb Nbr|Deutéronome Dt Deut|Josué Jos|Juges Jg Jug|\
Ruth Rt|1 Samuel 1 S 1 Sam|2 Samuel 2 S 2 Sam|1 Rois 1 R|2 Rois 2 R|1 Chroniques 1 Ch|2 Chroniques 2 Ch|Esdras Esd|\
Néhémie Ne Neh|Esther Est|Job Jb|Psaumes Psaume Ps|Proverbes Pr Prov|Ecclésiaste Ec Eccl|Cantique des Cantiques Ct Cant|\
Ésaïe Isaïe Esa|Jérémie Jr Jer|Lamentations Lm Lam|Ézéchiel Ez Ezéch|Daniel Dn Dan|Osée Os|Joël Jl|Amos Am|Abdias Ab|\
Jonas Jon|Michée Mi Mich|Nahum Na Nah|Habacuc Hab|Sophonie So Soph|Aggée Ag|Zacharie Za Zach|Malachie Ml Mal|\
Matthieu Mt Matt|Marc Mc|Luc Lc|Jean Jn|Actes Ac|Romains Rm Rom|1 Corinthiens 1 Co|2 Corinthiens 2 Co|Galates Ga Gal|\
Éphésiens Ep Eph|Philippiens Ph|Colossiens Col|1 Thessaloniciens 1 Th|2 Thessaloniciens 2 Th|1 Timothée 1 Tm 1 Tim|\
2 Timothée 2 Tm 2 Tim|Tite Tt|Philémon Phm|Hébreux He Hébr|Jacques Jac Jacq|1 Pierre 1 P|2 Pierre 2 P|1 Jean 1 Jn|\
2 Jean 2 Jn|3 Jean 3 Jn|Jude|Apocalypse Ap Apoc";

/// Parte «1 Kings 1 Kgs 1 Ki» en sus formas: el número va con lo que sigue.
fn formas(renglon: &str) -> Vec<String> {
    for entero in ["Song of Solomon", "Cantique des Cantiques"] {
        if let Some(resto) = renglon.strip_prefix(entero) {
            let resto = resto.trim().replace("Song of Songs", "");
            return [entero].into_iter().chain(resto.split_whitespace()).map(str::to_owned).collect();
        }
    }
    let (mut hay, mut numero) = (Vec::new(), "");
    for p in renglon.split_whitespace() {
        if p.len() == 1 && p.starts_with(|c: char| c.is_ascii_digit()) {
            numero = p;
        } else {
            hay.push(format!("{numero} {p}").trim().to_owned());
            numero = "";
        }
    }
    hay
}

fn ninguno_se_confunde(tabla: &str) {
    let b = Biblia::rv1909();
    let libros: Vec<&str> = tabla.split('|').collect();
    assert_eq!(libros.len(), LIBROS.len());
    let mut mal = Vec::new();
    for (l, renglon) in libros.iter().enumerate() {
        for f in formas(renglon) {
            // Con minúsculas y pegado al número, como se escribe de apuro.
            for q in [format!("{f} 1:2"), format!("{} 1 2", f.to_lowercase()), format!("{f}1:2")] {
                match cita::leer(&q, &b) {
                    Lectura::Pasaje(p) if (p.libro, p.capitulo, p.desde) == (l, 1, 2) => {}
                    otra => mal.push(format!("«{q}», que es {}: {otra:?}", LIBROS[l].nombre)),
                }
            }
        }
    }
    assert!(mal.is_empty(), "{} mal:\n{}", mal.len(), mal.join("\n"));
}

#[test]
fn los_66_en_ingles() {
    ninguno_se_confunde(INGLES);
}

#[test]
fn los_66_en_frances() {
    ninguno_se_confunde(FRANCES);
}

fn titulos(q: &str) -> Vec<String> {
    match cita::leer(q, &Biblia::rv1909()) {
        Lectura::Pasaje(p) => vec![p.titulo()],
        Lectura::Opciones(o) => o.iter().map(|p| p.titulo()).collect(),
        _ => Vec::new(),
    }
}

#[test]
fn un_libro_lejano_no_se_ofrece() {
    // «james» daba Amós, «peter» Ester y «judit» Judas: dos letras de cinco no
    // es un error de dedo.
    assert_eq!(titulos("james 1:5"), ["Santiago 1:5"]);
    assert_eq!(titulos("peter 1:1"), ["1 Pedro 1:1", "2 Pedro 1:1"]);
    for q in ["judit 1:5", "tobias 1:5", "baruc 1:5", "enoc 1:5", "moises 1:5", "pablo 1:5"] {
        assert_eq!(titulos(q), [""; 0], "{q}");
    }
}

#[test]
fn los_errores_de_dedo_se_siguen_perdonando() {
    for (q, es) in [
        ("genis 1:1", "Génesis 1:1"),
        ("jhon 3:16", "Juan 3:16"),
        ("mathew 5:3", "Mateo 5:3"),
        ("phillipians 4:13", "Filipenses 4:13"),
        ("revelations 14:12", "Apocalipsis 14:12"),
        ("first corinthians 13:4", "1 Corintios 13:4"),
        ("2nd timothy 3:16", "2 Timoteo 3:16"),
        ("1st john 4:8", "1 Juan 4:8"),
        ("premier pierre 5:7", "1 Pedro 5:7"),
        ("john chapter 3 verse 16", "Juan 3:16"),
        ("jean chapitre 3 verset 16", "Juan 3:16"),
        ("john 3:16 to 18", "Juan 3:16-18"),
        ("acts of the apostles 1:8", "Hechos 1:8"),
        ("saint john 3:16", "Juan 3:16"),
    ] {
        assert_eq!(titulos(q), [es], "{q}");
    }
    // Una letra de menos, o dos cambiadas de lugar, en cualquier libro.
    let b = Biblia::rv1909();
    for (l, libro) in LIBROS.iter().enumerate() {
        let n: Vec<char> = libro.nombre.chars().collect();
        for i in (2..n.len()).filter(|_| n.len() > 5) {
            let (mut menos, mut vuelta) = (n.clone(), n.clone());
            menos.remove(i);
            vuelta.swap(i - 1, i);
            for x in
                [menos, vuelta].iter().filter(|x| x[1] != ' ' || n[1] == ' ').filter(|x| n[1] != ' ' || x[1] == ' ')
            {
                let q = format!("{} 1:1", x.iter().collect::<String>());
                let bien = match cita::leer(&q, &b) {
                    Lectura::Pasaje(p) => p.libro == l,
                    Lectura::Opciones(o) => o.iter().any(|p| p.libro == l),
                    _ => false,
                };
                assert!(bien, "«{q}»: {:?}", titulos(&q));
            }
        }
    }
}

/// Lo que ya se entendía en español no cambia porque en otro idioma quiera
/// decir otra cosa.
#[test]
fn si_choca_gana_el_espanol() {
    for (q, es) in
        [("jud 5", "Judas 5"), ("ez 1:1", "Ezequiel 1:1"), ("jc 1:1", "Jueces 1:1"), ("mar 1:1", "Marcos 1:1")]
    {
        assert_eq!(titulos(q), [es], "{q}");
    }
    // Dos letras que en español empiezan varios siguen siendo esos.
    assert_eq!(titulos("re 1:1"), ["1 Reyes 1:1", "2 Reyes 1:1", "Apocalipsis 1:1"]);
    assert_eq!(titulos("ha 1:1"), ["Habacuc 1:1", "Hageo 1:1"]);
    assert_eq!(titulos("es 1:1"), ["Esdras 1:1", "Ester 1:1"]);
    // «nombres» y «actes» no tapan la búsqueda por palabras en una Biblia en español.
    assert!(matches!(cita::leer("nombres", &Biblia::rv1909()), Lectura::Frases(_)));
}
