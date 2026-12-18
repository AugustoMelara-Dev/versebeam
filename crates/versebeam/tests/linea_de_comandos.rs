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

/// Una opción sin su valor, repetida o que no va sola es un error que la
/// nombra: no se adivina ni se usa un valor por defecto en silencio.
#[test]
fn linea_de_comandos_opcion_sin_valor_repetida_o_suelta_es_un_error() {
    let d = carpeta("estricta");
    let png = d.join("x.png");
    let png = png.to_str().unwrap();
    let guion = d.join("g.txt");
    std::fs::write(&guion, "pantallas 1366x768 1920x1080\n").unwrap();
    let guion = guion.to_str().unwrap();
    for (args, dice) in [
        (vec!["--captura", "jn316", "--salida"], "--salida"),
        (vec!["--captura", "jn316", "--tam", "--salida", png], "--tam"),
        (vec!["--captura", "jn316", "--fondo", "--salida", png], "--fondo"),
        (vec!["--captura", "jn316", "--fondo", "oscuro", "--fondo", "claro", "--salida", png], "--fondo"),
        (vec!["--captura", "jn316", "--captura", "jn317", "--salida", png], "--captura"),
        (vec!["--captura", "jn316", "--momento", "200", "--salida", png], "--antes"),
        (vec!["--captura", "jn316", "--salida", "x.jpg"], ".png"),
        (vec!["--guion", guion, "--otra"], "--otra"),
        (vec!["--guion", guion, "--salida"], "--salida"),
    ] {
        let o = correr(&args);
        assert!(!o.status.success(), "{args:?} tendría que fallar");
        assert!(error(&o).contains(dice), "{args:?}: «{}» no nombra {dice}", error(&o));
    }
    // Un número negativo es un valor, no una opción.
    let o = correr(&["--captura", "jn316", "--letra", "-2", "--tam", "640x360", "--salida", png]);
    assert!(o.status.success(), "--letra -2: {}", error(&o));
    // 1920X1080 con X mayúscula, como 1920x1080 y 1920×1080.
    let o = correr(&["--captura", "jn316", "--tam", "640X360", "--salida", png]);
    assert!(o.status.success(), "--tam 640X360: {}", error(&o));
    let _ = std::fs::remove_dir_all(&d);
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

/// En una pantalla vertical no hay lugar para la lámina: sale igual que el
/// fondo oscuro, que es el mismo color.
#[test]
fn linea_de_comandos_en_vertical_la_lamina_no_entra() {
    let d = carpeta("vertical");
    let mut imagenes = Vec::new();
    for fondo in ["lamina", "oscuro"] {
        let png = d.join(format!("{fondo}.png"));
        let o =
            correr(&["--captura", "est 8:9", "--fondo", fondo, "--tam", "768x1366", "--salida", png.to_str().unwrap()]);
        assert!(o.status.success(), "{}", error(&o));
        imagenes.push(std::fs::read(&png).unwrap());
    }
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(imagenes[0], imagenes[1], "en 768x1366 la lámina se dibuja igual");
}

/// CONTRIBUTING nombra cada orden de guion que el programa entiende, y
/// explica cómo esperar el código de salida en PowerShell (el ejecutable es de
/// ventana y PowerShell no lo espera solo).
#[test]
fn linea_de_comandos_contributing_esta_al_dia() {
    let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let guia = std::fs::read_to_string(raiz.join("CONTRIBUTING.md")).unwrap();
    let codigo = std::fs::read_to_string(raiz.join("crates/versebeam/src/captura.rs")).unwrap();
    let bloque = codigo.split("let m = match orden {").nth(1).unwrap().split("otra =>").next().unwrap();
    let mut faltan = Vec::new();
    for linea in bloque.lines() {
        let linea = linea.trim_start();
        // Solo los brazos del match: `"f5" =>` o `"clic" | "shift-clic" =>`.
        if !linea.starts_with('"') || !linea.contains("\" =>") {
            continue;
        }
        let antes = linea.split("=>").next().unwrap();
        for orden in antes.split('|').map(|o| o.trim().trim_matches('"')) {
            if !guia.contains(&format!("`{orden}")) {
                faltan.push(orden.to_owned());
            }
        }
    }
    assert!(faltan.is_empty(), "CONTRIBUTING no nombra: {faltan:?}");
    assert!(guia.contains("Out-Default") && guia.contains("$LASTEXITCODE"), "falta cómo esperar en PowerShell");
    // Los ejemplos guardan en salida/, que git ignora.
    for l in guia.lines().filter(|l| l.contains("--salida")) {
        assert!(l.contains("--salida salida/"), "ejemplo que guarda fuera de salida/: {l}");
    }
}

/// `--letra` va de -3 a 3, como dice la ayuda: siete tamaños distintos, y lo
/// que queda fuera es un error.
#[test]
fn linea_de_comandos_letra_da_siete_tamanos() {
    let d = carpeta("letra");
    let mut imagenes = Vec::new();
    for l in -3..=3 {
        let png = d.join(format!("l{l}.png"));
        let l = l.to_string();
        let o =
            correr(&["--captura", "jn 11:35", "--fondo", "oscuro", "--letra", &l, "--salida", png.to_str().unwrap()]);
        assert!(o.status.success(), "{}", error(&o));
        imagenes.push(std::fs::read(&png).unwrap());
    }
    for (i, a) in imagenes.iter().enumerate() {
        for (j, b) in imagenes.iter().enumerate().skip(i + 1) {
            assert_ne!(a, b, "--letra {} y --letra {} dan la misma imagen", i as i32 - 3, j as i32 - 3);
        }
    }
    let png = d.join("mal.png");
    let o = correr(&["--captura", "jn 11:35", "--letra", "9", "--salida", png.to_str().unwrap()]);
    assert!(!o.status.success() && !png.exists(), "--letra 9 se aceptó");
    let _ = std::fs::remove_dir_all(&d);
}

/// La ayuda nombra todo lo que la app acepta, con lo que hace sin opciones, y
/// `--version` o `--help` con algo de más es un error (antes salía con 0).
#[test]
fn linea_de_comandos_la_ayuda_dice_todo_y_no_acepta_de_mas() {
    let o = correr(&["--help"]);
    assert!(o.status.success());
    let ayuda = String::from_utf8_lossy(&o.stdout).into_owned();
    for dice in ["--help", "captura.png", "salida/guion"] {
        assert!(ayuda.contains(dice), "la ayuda no dice «{dice}»:\n{ayuda}");
    }
    for de_mas in [&["--version", "extra"][..], &["--help", "--captura", "x"], &["-h", "y"]] {
        let o = correr(de_mas);
        assert!(!o.status.success(), "{de_mas:?} salió con 0");
        assert!(!error(&o).is_empty(), "{de_mas:?} no dijo qué pasó");
    }
}

/// Ronda 13: el guion no recorta ni acepta en silencio lo que no entiende, y
/// un archivo que falta se nombra.
#[test]
fn linea_de_comandos_el_guion_dice_lo_que_no_puede_hacer() {
    let d = carpeta("guion-estricto");
    for (linea, dice) in [
        ("biblia noexiste.txt", "noexiste.txt"),
        ("letra 5", "letra"),
        ("capitulo -4", "capitulo"),
        ("pantallas", "pantallas"),
    ] {
        let g = d.join("g.txt");
        std::fs::write(&g, format!("pantallas 1366x768 1920x1080\n{linea}\n")).unwrap();
        let o = correr(&["--guion", g.to_str().unwrap(), "--salida", d.join("out").to_str().unwrap()]);
        assert!(!o.status.success(), "«{linea}» salió con 0");
        assert!(error(&o).contains(dice), "«{linea}»: {}", error(&o));
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// Ronda 14: más órdenes del guion que recortaban o aceptaban en silencio, y
/// lo visto antes de una línea con error no se pierde.
#[test]
fn linea_de_comandos_el_guion_no_recorta_ni_escribe_fuera() {
    let d = carpeta("guion-ronda14");
    for (linea, dice) in [
        ("esperar -5", "esperar"),
        ("clic 0", "clic"),
        ("opcion 0", "opcion"),
        ("elegir-pantalla -1", "elegir-pantalla"),
        ("captura", "captura"),
        ("captura ../../x", "captura"),
    ] {
        let g = d.join("g.txt");
        std::fs::write(&g, format!("pantallas 1366x768 1920x1080\nver antes\n{linea}\n")).unwrap();
        let out = d.join("out");
        let _ = std::fs::remove_dir_all(&out);
        let o = correr(&["--guion", g.to_str().unwrap(), "--salida", out.to_str().unwrap()]);
        assert!(!o.status.success(), "«{linea}» salió con 0");
        assert!(error(&o).contains(dice), "«{linea}»: {}", error(&o));
        let ver = std::fs::read_to_string(out.join("ver.txt")).unwrap_or_default();
        assert!(ver.contains("antes"), "«{linea}»: se perdió ver.txt");
    }
    assert!(!d.parent().unwrap().join("x-panel.png").exists() && !d.join("x-panel.png").exists());
    // «duplicadas» vale en cualquier lugar de la línea.
    let g = d.join("g.txt");
    std::fs::write(&g, "pantallas duplicadas 1366x768 1366x768\nf5\n").unwrap();
    let o = correr(&["--guion", g.to_str().unwrap(), "--salida", d.join("out2").to_str().unwrap()]);
    assert!(o.status.success(), "{}", error(&o));
    let _ = std::fs::remove_dir_all(&d);
}

/// Ronda 14: un primer argumento que no es una opción de la app dice qué
/// está mal antes de la ayuda.
#[test]
fn linea_de_comandos_lo_primero_que_no_entiende_lo_nombra() {
    for primero in [&["--fondo", "oscuro", "--captura", "jn316"][..], &["--ayuda"], &[""]] {
        let o = correr(primero);
        assert!(!o.status.success());
        assert!(error(&o).contains("No entiendo"), "{primero:?}: {}", error(&o));
    }
}
