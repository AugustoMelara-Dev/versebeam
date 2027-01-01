//! La RV1909 incluida: versificación de Wikisource y texto corrido.

use versebeam_core::{Biblia, libros};

fn empieza(b: &Biblia, codigo: &str, cap: u16, vers: u16, inicio: &str) {
    let l = libros::por_codigo(codigo).unwrap();
    let t = b.versiculo(l, cap, vers).unwrap_or_else(|| panic!("falta {codigo} {cap}:{vers}"));
    assert!(t.starts_with(inicio), "{codigo} {cap}:{vers} empieza «{}», se esperaba «{inicio}»", &t[..t.len().min(60)]);
}

fn termina(b: &Biblia, codigo: &str, cap: u16, vers: u16, fin: &str) {
    let l = libros::por_codigo(codigo).unwrap();
    let t = b.versiculo(l, cap, vers).unwrap();
    assert!(t.ends_with(fin), "{codigo} {cap}:{vers} termina «{t}»");
}

#[test]
fn total_y_nombre() {
    let b = Biblia::rv1909();
    assert_eq!(b.nombre, "Reina-Valera 1909");
    assert_eq!(b.total_versiculos(), 31_102);
    assert!(b.libros.iter().all(|l| !l.is_empty()), "faltan libros");
    // Sin huecos: cada capítulo va del 1 al último.
    for (l, caps) in b.libros.iter().enumerate() {
        for (c, vs) in caps.iter().enumerate() {
            assert!(vs.iter().all(|t| !t.is_empty()), "hueco en {} {}", libros::LIBROS[l].nombre, c + 1);
        }
    }
}

/// Límites de versículos contrastados con es.wikisource.org (Biblia_Reina-Valera_1909).
#[test]
fn versificacion_de_wikisource() {
    let b = Biblia::rv1909();
    let caps = |c: &str, n: u16| b.capitulo(libros::por_codigo(c).unwrap(), n).unwrap().len();
    assert_eq!(caps("NUM", 13), 33);
    empieza(&b, "NUM", 13, 1, "Y Jehová habló á Moisés");
    empieza(&b, "NUM", 13, 32, "Y vituperaron entre los hijos de Israel");
    empieza(&b, "NUM", 13, 33, "También vimos allí gigantes");
    assert_eq!(caps("NUM", 30), 16);
    empieza(&b, "NUM", 30, 1, "Y habló Moisés á los príncipes");
    empieza(&b, "NUM", 30, 15, "Mas si las anulare");
    empieza(&b, "NUM", 30, 16, "Estas son las ordenanzas");
    assert_eq!(caps("1SA", 24), 22);
    empieza(&b, "1SA", 24, 1, "Y como Saúl volvió de los Filisteos");
    empieza(&b, "1SA", 24, 22, "Entonces David juró á Saúl");
    assert_eq!(caps("2CH", 33), 25);
    termina(&b, "2CH", 33, 10, "mas ellos no escucharon:");
    empieza(&b, "2CH", 33, 11, "por lo cual Jehová trajo");
    empieza(&b, "2CH", 33, 12, "Mas luego que fué puesto en angustias");
    empieza(&b, "2CH", 33, 25, "Mas el pueblo de la tierra hirió");
    assert_eq!(caps("HOS", 12), 14);
    empieza(&b, "HOS", 12, 1, "Ephraim se apacienta del viento");
    empieza(&b, "HOS", 12, 13, "Y por profeta hizo subir Jehová");
    empieza(&b, "HOS", 12, 14, "Enojado ha Ephraim");
    assert_eq!(caps("JON", 2), 10);
    empieza(&b, "JON", 2, 1, "Y oró Jonás desde el vientre del pez");
    empieza(&b, "JON", 2, 9, "Yo empero con voz de alabanza");
    empieza(&b, "JON", 2, 10, "Y mandó Jehová al pez");
    assert_eq!(caps("JOB", 39), 30);
    empieza(&b, "JOB", 39, 1, "¿Sabes tú el tiempo en que paren");
    empieza(&b, "JOB", 39, 29, "Desde allí acecha la comida");
    empieza(&b, "JOB", 39, 30, "Sus pollos chupan la sangre");
    assert_eq!(caps("JOB", 40), 24);
    empieza(&b, "JOB", 40, 1, "A más de eso respondió Jehová á Job");
    empieza(&b, "JOB", 40, 2, "¿Es sabiduría contender con el Omnipotente?");
    assert_eq!(caps("JDG", 14), 20);
    empieza(&b, "JDG", 14, 18, "Y al séptimo día, antes que el sol");
    empieza(&b, "JDG", 14, 19, "Y el espíritu de Jehová cayó sobre él");
    empieza(&b, "JDG", 14, 20, "Y la mujer de Samsón fué dada");
    assert_eq!(caps("1CH", 21), 30);
    empieza(&b, "1CH", 21, 20, "Y volviéndose Ornán vió al ángel");
    empieza(&b, "1CH", 21, 24, "Entonces el rey David dijo á Ornán: No");
    empieza(&b, "1CH", 21, 25, "Y dió David á Ornán por el lugar");
    empieza(&b, "1CH", 21, 30, "Mas David no pudo ir allá");
    assert_eq!(caps("1KI", 22), 53);
    empieza(&b, "1KI", 22, 43, "Y anduvo en todo el camino de Asa");
    empieza(&b, "1KI", 22, 44, "Y Josaphat hizo paz con el rey");
    empieza(&b, "1KI", 22, 52, "E hizo lo malo en los ojos de");
    empieza(&b, "1KI", 22, 53, "Porque sirvió á Baal");
    assert_eq!(caps("2CO", 13), 14);
    termina(&b, "2CO", 13, 12, "con ósculo santo.");
    empieza(&b, "2CO", 13, 13, "Todos los santos os saludan.");
    empieza(&b, "2CO", 13, 14, "La gracia del Señor Jesucristo");
}

#[test]
fn ortografia_de_1909_y_texto_corrido() {
    let b = Biblia::rv1909();
    let jn = libros::por_codigo("JHN").unwrap();
    assert_eq!(
        b.versiculo(jn, 3, 16),
        Some(
            "Porque de tal manera amó Dios al mundo, que ha dado á su Hijo unigénito, para que todo aquel que en él cree, no se pierda, mas tenga vida eterna."
        )
    );
    empieza(&b, "GEN", 1, 1, "En el principio crió Dios");
    for t in b.libros.iter().flatten().flatten() {
        assert!(!t.contains('<') && !t.contains('>') && !t.contains("  ") && t.trim() == &**t, "texto sucio: {t}");
    }
}

/// Todas las que vienen en el programa: enteras, con los mismos versículos que
/// la de siempre y sin restos de otro formato.
#[test]
fn biblias_incluidas() {
    use versebeam_core::biblia::{BASE, INCLUIDAS};
    let rv = Biblia::rv1909();
    for i in INCLUIDAS {
        let b = Biblia::incluida(i.id).unwrap_or_else(|e| panic!("{}: {e}", i.id));
        assert_eq!((b.nombre.as_str(), b.total_versiculos()), (i.nombre, 31_102));
        let mut de_la_1909 = 0;
        for (l, caps) in rv.libros.iter().enumerate() {
            assert_eq!(b.libros[l].len(), caps.len(), "{} {}", i.id, libros::LIBROS[l].nombre);
            for (c, vs) in (1..).zip(caps) {
                let otros = b.capitulo(l, c).unwrap();
                assert_eq!(otros.len(), vs.len(), "{} {} {c}", i.id, libros::LIBROS[l].nombre);
                for (v, t) in (1..).zip(otros) {
                    let bien = t.chars().any(char::is_alphabetic) && !t.contains(['<', '>', '\\', '|', '&', '¶', '*']);
                    assert!(bien && !t.contains("  "), "{} {} {c}:{v}: {t}", i.id, libros::LIBROS[l].nombre);
                    de_la_1909 += usize::from(i.nombre != BASE && b.nombre_en(l, c, v) == BASE);
                }
            }
        }
        // Lo que esa versión no trae sale de la 1909, y lo dice.
        let espera = match i.id {
            "sencilla" => 1,
            "libre" => 16,
            _ => 0,
        };
        assert_eq!(de_la_1909, espera, "{}", i.id);
    }
    let de = |id| Biblia::incluida(id).unwrap();
    empieza(&de("sencilla"), "EXO", 20, 8, "Recuerda el sábado");
    empieza(&de("sencilla"), "JHN", 14, 1, "No se turbe el corazón de ustedes");
    termina(&de("sencilla"), "REV", 14, 12, "los que guardan los mandamientos de Dios y la fe de Jesús.");
    termina(&de("gomez"), "REV", 14, 12, "los que guardan los mandamientos de Dios y la fe de Jesús.");
    empieza(&de("gomez"), "PSA", 23, 1, "Jehová es mi pastor; nada me faltará.");
    empieza(&de("libre"), "GEN", 1, 1, "En el principio, Dios creó");
    empieza(&de("kjv"), "JHN", 3, 16, "For God so loved the world");
}

/// Erratas de las fuentes que se vieron contra otra copia: dos de puntuación
/// en la 1909 y un espacio de más en la Libre.
#[test]
fn sin_las_erratas_de_la_fuente() {
    let rv = Biblia::rv1909();
    empieza(&rv, "JOB", 32, 2, "Entonces Eliú hijo de Barachêl, Bucita, de la familia de Ram");
    termina(&rv, "JOB", 16, 11, "me hizo estremecer.");
    assert!(rv.libros.iter().flatten().flatten().all(|t| !t.contains(",,")));
    termina(&Biblia::incluida("libre").unwrap(), "GEN", 30, 35, "los mandó lejos");
}
