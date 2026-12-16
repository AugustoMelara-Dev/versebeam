//! La línea de comandos hace lo que dice la ayuda, y lo que no entiende lo dice.

use std::path::PathBuf;
use std::process::{Command, Output};

fn correr(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_versebeam")).args(args).output().expect("lanzar versebeam")
}

fn carpeta(nombre: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("versebeam-cli-{nombre}-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&d);
    d
}

fn error(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

#[test]
fn linea_de_comandos_el_fondo_cambia_la_imagen() {
    let d = carpeta("fondo");
    let mut imagenes = Vec::new();
    for fondo in ["oscuro", "claro", "lamina"] {
        let png = d.join(format!("{fondo}.png"));
        let o =
            correr(&["--captura", "jn316", "--fondo", fondo, "--tam", "640x360", "--salida", png.to_str().unwrap()]);
        assert!(o.status.success(), "--fondo {fondo}: {}", error(&o));
        imagenes.push(std::fs::read(&png).unwrap());
    }
    let _ = std::fs::remove_dir_all(&d);
    assert_ne!(imagenes[0], imagenes[1], "oscuro y claro dan la misma imagen");
    assert_ne!(imagenes[0], imagenes[2], "oscuro y lámina dan la misma imagen");
}

#[test]
fn linea_de_comandos_lo_que_no_entiende_es_un_error() {
    let d = carpeta("raro");
    let png = d.join("x.png");
    let png = png.to_str().unwrap();
    for (args, dice) in [
        (vec!["--captura", "jn316", "--tema", "claro", "--salida", png], "--tema"),
        (vec!["--captura", "jn316", "--vista", "panle", "--salida", png], "panle"),
        (vec!["--captura", "jn316", "--tamaño", "640x360", "--salida", png], "--tamaño"),
    ] {
        let o = correr(&args);
        assert!(!o.status.success(), "{args:?} tendría que fallar");
        assert!(error(&o).contains(dice), "{args:?}: «{}» no nombra {dice}", error(&o));
    }
    let hizo = std::path::Path::new(png).exists();
    let _ = std::fs::remove_dir_all(&d);
    assert!(!hizo, "con una opción que no entiende no tiene que dibujar nada");
}

#[test]
fn linea_de_comandos_una_cita_que_no_se_puede_dice_por_que() {
    let d = carpeta("cita");
    let png = d.join("x.png");
    let o = correr(&["--captura", "jn 3:99", "--salida", png.to_str().unwrap()]);
    assert!(!o.status.success());
    assert!(error(&o).contains("Juan 3 tiene 36 versículos."), "«{}»", error(&o));
    let o = correr(&["--captura", "sal23", "--salida", png.to_str().unwrap()]);
    assert!(!o.status.success());
    assert!(error(&o).contains("Salmos 23") && error(&o).contains("Salmos 2:3"), "«{}»", error(&o));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn linea_de_comandos_la_ayuda_sale_bien_y_nombra_fondo() {
    let o = correr(&["--help"]);
    let ayuda = String::from_utf8_lossy(&o.stdout);
    assert!(o.status.success(), "--help terminó con {}", o.status);
    assert!(ayuda.contains("--fondo"), "{ayuda}");
    assert!(!ayuda.contains("--tema"), "{ayuda}");
}
