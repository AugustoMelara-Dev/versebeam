//! Soltar o elegir archivos: lo que sirve entra, y de lo que no, se dice cuál
//! es y qué hacer.

use std::path::PathBuf;
use std::sync::Arc;
use versebeam_app::culto::{Culto, Que};
use versebeam_core::Biblia;

fn soltar(nombres: &[&str]) -> (usize, String, bool, bool) {
    let mut c = Culto::new(Arc::new(Biblia::rv1909()));
    c.elegido(Que::Archivos(None), nombres.iter().map(PathBuf::from).collect());
    let a = c.mesa.aviso().unwrap();
    (c.mesa.programa.len(), a.texto.clone(), a.problema, a.deshace)
}

#[test]
fn lo_que_no_sirve_se_nombra_aunque_lo_demas_entre() {
    let (entraron, dice, problema, deshace) = soltar(&["/Cartel.png", "/Sermon.PPTX", "/Llamado.mp3", "/Bautismo.avi"]);
    assert_eq!((entraron, problema, deshace), (2, true, true), "{dice}");
    for x in ["2", "«Sermon.PPTX»", "como PDF", "«Bautismo.avi»", "MP4"] {
        assert!(dice.contains(x), "falta {x}: {dice}");
    }
    assert!(!dice.contains("Cartel"), "{dice}");
}

#[test]
fn cada_clase_dice_en_que_guardarlo() {
    for (nombre, que) in [
        ("/Lección.docx", "PDF"),
        ("/Programa.odp", "PDF"),
        ("/Coro.MKV", "MP4"),
        ("/Coro.wmv", "MP4"),
        ("/Pista.wma", "MP3"),
        ("/Nota de voz.opus", "MP3"),
        ("/Foto.heic", "JPG"),
        ("/Algo.xyz", "no puede mostrar"),
        ("/SinPunto", "no puede mostrar"),
    ] {
        let (entraron, dice, problema, _) = soltar(&[nombre]);
        assert_eq!((entraron, problema), (0, true), "{nombre}");
        assert!(dice.contains(que) && dice.contains(&nombre[1..]), "{nombre}: {dice}");
    }
}

#[test]
fn una_carpeta_pide_lo_de_adentro() {
    let dir = std::env::temp_dir().join(format!("versebeam-carpeta-{}.mp4", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (entraron, dice, ..) = soltar(&[dir.to_str().unwrap()]);
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(entraron == 0 && dice.contains("adentro"), "{dice}");
}

#[test]
fn muchos_se_resumen() {
    let (_, dice, ..) = soltar(&["/a.ppt", "/b.ppt", "/c.ppt", "/d.ppt", "/e.ppt"]);
    assert!(dice.contains("«c.ppt» y 2 más") && !dice.contains("d.ppt"), "{dice}");
}
