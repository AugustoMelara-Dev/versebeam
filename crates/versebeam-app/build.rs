//! Tauri mete las páginas de `interfaz/dist` en el ejecutable.

use std::path::Path;

fn main() {
    // Sin Node también tiene que compilar (`cargo xtask check` en un clon
    // limpio): si la interfaz no está armada, va una página que lo dice.
    let dist = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../interfaz/dist");
    if !dist.join("index.html").exists() {
        let aviso = "<!doctype html><meta charset=\"utf-8\"><p>Falta armar la interfaz: pnpm install y pnpm build, en interfaz/.";
        let r = std::fs::create_dir_all(&dist).and_then(|()| std::fs::write(dist.join("index.html"), aviso));
        if let Err(e) = r {
            println!("cargo::warning=no se pudo escribir {}: {e}", dist.display());
        }
    }
    println!("cargo::rerun-if-changed=../../interfaz/dist");
    tauri_build::build();
}
