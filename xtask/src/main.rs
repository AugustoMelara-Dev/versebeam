//! Tareas del proyecto: `cargo xtask <tarea>`.

mod check;
mod imports;
mod laminas;

const USO: &str = "uso: cargo xtask <tarea>

  check              lo mismo que el CI: formato, clippy, pruebas, guion y capturas
  guion              un culto entero sin pantalla, en salida/guion
  capturas [--nuevas] rehace las capturas en target/capturas y las compara
                      (--nuevas: acepta las que faltan o cambiaron)
  laminas [id]       vuelve a armar los grabados desde laminas/laminas.toml";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let raiz = laminas::raiz();
    let r = match args.first().map(String::as_str) {
        Some("check") => check::check(&raiz),
        Some("guion") => check::guion(&raiz),
        Some("capturas") => check::capturas(&raiz, args.iter().any(|a| a == "--nuevas")),
        Some("laminas") => laminas::correr(&raiz, args.get(1).map(String::as_str)),
        _ => Err(USO.to_string()),
    };
    if let Err(e) = r {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
