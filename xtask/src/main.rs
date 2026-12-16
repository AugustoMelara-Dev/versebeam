//! Tareas del proyecto: `cargo xtask <tarea>`.

mod laminas;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let raiz = laminas::raiz();
    let r = match args.first().map(String::as_str) {
        Some("laminas") => laminas::correr(&raiz, args.get(1).map(String::as_str)),
        _ => Err("uso: cargo xtask laminas [id]".to_string()),
    };
    if let Err(e) = r {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
