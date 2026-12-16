//! Si quien lanzó el programa ya no lee su salida (una canalización cerrada),
//! el programa termina bien igual: imprimir el resumen nunca lo hace caer.

use std::process::{Command, Stdio};

#[test]
fn salida_cerrada_no_hace_caer_el_programa() {
    let dir = std::env::temp_dir().join(format!("versebeam-salida-{}", std::process::id()));
    let png = dir.join("jn316.png");
    let mut hijo = Command::new(env!("CARGO_BIN_EXE_versebeam"))
        .args(["--captura", "jn316", "--tam", "640x360", "--salida"])
        .arg(&png)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("lanzar versebeam");
    // Se cierra la salida antes de que el programa llegue a imprimir.
    drop(hijo.stdout.take());
    drop(hijo.stderr.take());
    let estado = hijo.wait().expect("esperar");
    let hizo_la_captura = png.exists();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(estado.success(), "terminó con {estado}");
    assert!(hizo_la_captura);
}
