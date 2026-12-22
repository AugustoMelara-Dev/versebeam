//! Pone el ícono en el .exe de Windows (si falta, la prueba `icono` lo avisa)
//! y el manifiesto que hace que las DLL lean las rutas en UTF-8. El manifiesto
//! va también en las pruebas y los ejemplos: así se prueba lo mismo que se usa.
fn main() {
    println!("cargo:rerun-if-changed=assets/versebeam.ico");
    println!("cargo:rerun-if-changed=assets/versebeam.manifest");
    #[cfg(windows)]
    {
        let manifiesto = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/versebeam.manifest");
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}", manifiesto.display());
        let ico = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/versebeam.ico");
        if !ico.exists() {
            println!("cargo:warning=falta assets/versebeam.ico: correr cargo run -p versebeam --example icono");
            return;
        }
        let mut r = winresource::WindowsResource::new();
        r.set_icon(&ico.to_string_lossy());
        r.set("FileDescription", "Versebeam");
        r.set("ProductName", "Versebeam");
        r.compile().expect("no se pudo poner el ícono en el .exe");
    }
}
