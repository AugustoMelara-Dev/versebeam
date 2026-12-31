//! Tauri mete las páginas de `interfaz/dist` en el ejecutable, con el ícono y
//! el manifiesto de la app de siempre.

use std::path::Path;

fn main() {
    let aca = Path::new(env!("CARGO_MANIFEST_DIR"));
    // Sin Node también tiene que compilar (`cargo xtask check` en un clon
    // limpio): si la interfaz no está armada, va una página que lo dice.
    let dist = aca.join("../../interfaz/dist");
    if !dist.join("index.html").exists() {
        let aviso = "<!doctype html><meta charset=\"utf-8\"><p>Falta armar la interfaz: pnpm install y pnpm build, en interfaz/.";
        let r = std::fs::create_dir_all(&dist).and_then(|()| std::fs::write(dist.join("index.html"), aviso));
        if let Err(e) = r {
            println!("cargo::warning=no se pudo escribir {}: {e}", dist.display());
        }
    }
    println!("cargo::rerun-if-changed=../../interfaz/dist");
    // El manifiesto de Tauri más las rutas en UTF-8: sin eso, Vosk no encuentra
    // su modelo en la carpeta de un usuario «José».
    let manifiesto = "versebeam.manifest";
    println!("cargo::rerun-if-changed={manifiesto}");
    let manifiesto = std::fs::read_to_string(aca.join(manifiesto)).expect("el manifiesto");
    // El runtime de C entero va adentro por `.cargo/config.toml`. Lo que hace
    // Tauri por su cuenta deja una parte afuera.
    let windows = tauri_build::WindowsAttributes::new().app_manifest(manifiesto).static_vc_runtime(false);
    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(windows)).expect("tauri-build");
}
