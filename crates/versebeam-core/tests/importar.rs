//! Ola 4: importar otra Biblia. Los dos formatos entran; un archivo dañado no
//! toca la Biblia que funciona ni lo que está en el proyector.

use std::sync::Arc;
use versebeam_core::{
    Biblia,
    estado::{Cuadro, Estado, Mensaje, Pantalla, Pantallas},
};

const USFX: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<usfx><book id="JHN"><h>Juan</h><c id="3"/><v id="16"/>Texto de prueba &amp; más.<ve/><v id="17"/>Sigue.<ve/></book></usfx>"#;

fn presentando_jn316() -> Estado {
    let mut e = Estado::new(Arc::new(Biblia::rv1909()));
    let p = |id, x| Pantalla { id, x, y: 0, ancho: 1920, alto: 1080, escala: 1.0 };
    e.actualizar(Mensaje::Pantallas(Pantallas { lista: vec![p(1, 0), p(2, 1920)], duplicadas: false, panel: Some(1) }));
    e.actualizar(Mensaje::Presentar);
    e.actualizar(Mensaje::Escribir("jn316".into()));
    e.actualizar(Mensaje::Enter);
    e
}

#[test]
fn importar_usfx_y_texto() {
    let u = Biblia::leer(USFX.as_bytes()).expect("USFX");
    assert_eq!(u.total_versiculos(), 2);
    let t = Biblia::leer("\u{feff}#nombre: Mi versión\nJuan 3:16\tUno.\nJuan 3:17\tDos.\n".as_bytes()).expect("texto");
    assert_eq!(t.nombre, "Mi versión");
    assert_eq!(t.total_versiculos(), 2);
}

#[test]
fn importar_archivos_danados_dan_un_error_claro() {
    let casos: [&[u8]; 6] = [
        b"",
        b"\xff\xfe\x00basura",
        b"esto no es una Biblia",
        b"Juan 3:16\tUno.\nJuan 3:16\tOtra vez.\n",
        b"<usfx><book id=\"JHN\"></book></usfx>",
        b"Libro Inventado 1:1\tAlgo.\n",
    ];
    for c in casos {
        let e = Biblia::leer(c).expect_err("tendría que fallar");
        assert!(e.len() > 10 && e.ends_with('.'), "error poco claro para {:?}: {e}", String::from_utf8_lossy(c));
    }
}

#[test]
fn importar_un_archivo_danado_no_toca_nada() {
    let mut e = presentando_jn316();
    let antes = e.visible().cloned();
    e.actualizar(Mensaje::BibliaLeida(Err("Línea 1: dañado.".into())));
    assert_eq!(e.biblia.nombre, "Reina-Valera 1909");
    assert_eq!(e.visible().cloned(), antes);
    assert!(e.aviso.as_deref().is_some_and(|a| a.contains("Se sigue usando Reina-Valera 1909")));
}

#[test]
fn importar_otra_biblia_no_cambia_lo_que_ya_se_ve() {
    let mut e = presentando_jn316();
    let antes = e.visible().cloned();
    let otra = Biblia::leer(USFX.as_bytes()).unwrap();
    e.actualizar(Mensaje::BibliaLeida(Ok(Arc::new(otra))));
    assert_eq!(e.visible().cloned(), antes, "lo que está en vivo sigue igual hasta el próximo Enter");
    e.actualizar(Mensaje::Escribir("jn316".into()));
    e.actualizar(Mensaje::Enter);
    match e.visible() {
        Some(Cuadro::Diapositiva(d)) => assert_eq!(d.texto(), "Texto de prueba & más."),
        otro => panic!("{otro:?}"),
    }
    // Un libro que la nueva versión no tiene: aviso claro, nada en el proyector cambia.
    let antes = e.visible().cloned();
    e.actualizar(Mensaje::Escribir("gn11".into()));
    e.actualizar(Mensaje::Enter);
    assert_eq!(e.visible().cloned(), antes);
}

/// Ronda 2 de la ola 5: un versículo de decenas de miles de palabras congelaba
/// la app. Ningún versículo real pasa de unas 600 letras: el archivo se rechaza
/// con un error claro y sigue la Biblia que funciona.
#[test]
fn importar_versiculo_enorme_se_rechaza() {
    let t = format!("Juan 3:16\t{}\n", "palabra ".repeat(2000));
    let e = Biblia::leer(t.as_bytes()).expect_err("se tenía que rechazar");
    assert!(e.contains("Juan 3:16") && e.ends_with('.'), "{e}");
    assert!(Biblia::leer(format!("Juan 3:16\t{}\n", "palabra ".repeat(200)).as_bytes()).is_ok());
}

/// Ronda 2 de la ola 5: letras que las fuentes de la app no tienen (chino,
/// emoji) se dibujaban con otra fuente, más ancha que la medida, y salían de la
/// pantalla. El archivo se rechaza con un error claro; griego y cirílico entran.
#[test]
fn importar_letras_sin_fuente_se_rechazan() {
    for malo in ["Juan 3:16\t神爱世人。\n", "Juan 3:16\tAmor 🙏.\n"] {
        let e = Biblia::leer(malo.as_bytes()).expect_err(malo);
        assert!(e.contains("Juan 3:16") && e.ends_with('.'), "{e}");
    }
    assert!(Biblia::leer("Juan 3:16\tΟὕτως γὰρ ἠγάπησεν ὁ θεὸς — Ибо так возлюбил «Dios».\n".as_bytes()).is_ok());
}

/// Ronda 3: un nombre de versión enorme congelaba cada diapositiva; con letras
/// que la fuente no tiene se dibujaba con otra. Y marcas apiladas o letras que
/// invierten el texto salían de la pantalla o lo mostraban al revés.
#[test]
fn importar_nombre_y_marcas_raras_se_rechazan() {
    let malos = [
        format!("#nombre: {}\nJuan 3:16\tUno.\n", "Versión larga ".repeat(1000)),
        "#nombre: 聖經\nJuan 3:16\tUno.\n".to_owned(),
        "Juan 3:16\tPorque \u{202e}al revés.\n".to_owned(),
        format!("Juan 3:16\ta{}.\n", "\u{301}".repeat(30)),
    ];
    for m in &malos {
        let e = Biblia::leer(m.as_bytes()).expect_err(&m.chars().take(40).collect::<String>());
        assert!(e.ends_with('.'), "{e}");
    }
    assert!(Biblia::leer("#nombre: Reina-Valera 1909\nJuan 3:16\tÁ é ü ñ — «hola».\n".as_bytes()).is_ok());
}
