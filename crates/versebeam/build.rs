//! Pone el ícono en el .exe de Windows. Si falta, la prueba `icono` lo avisa.
fn main() {
    println!("cargo:rerun-if-changed=assets/versebeam.ico");
    #[cfg(windows)]
    {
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
