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

/// Lo que sobra en la línea de comandos de una tarea.
fn sobra(args: &[String]) -> Option<String> {
    // Una tarea que no existe también se nombra.
    if let Some(t) = args.first().filter(|t| !["check", "guion", "capturas", "laminas"].contains(&t.as_str())) {
        return Some(t.clone());
    }
    let libres = match args.first().map(String::as_str) {
        Some("laminas") => 2,
        _ => 1,
    };
    let capturas = args.first().is_some_and(|a| a == "capturas");
    args.iter().skip(libres).find(|a| !(capturas && *a == "--nuevas")).cloned()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let raiz = laminas::raiz();
    if let Some(x) = sobra(&args) {
        eprintln!("No entiendo «{x}».\n\n{USO}");
        std::process::exit(1);
    }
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

#[cfg(test)]
mod pruebas {
    use super::sobra;

    /// Ronda 14: una opción mal escrita («--nuvas») no se ignora.
    #[test]
    fn xtask_lo_que_sobra_es_un_error() {
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(sobra(&a(&["capturas", "--nuevas"])), None);
        assert_eq!(sobra(&a(&["capturas", "--nuvas"])).as_deref(), Some("--nuvas"));
        assert_eq!(sobra(&a(&["check", "x"])).as_deref(), Some("x"));
        assert_eq!(sobra(&a(&["laminas", "jn", "y"])).as_deref(), Some("y"));
        assert_eq!(sobra(&a(&["laminas", "jn"])), None);
    }

    /// Ronda 15: una tarea que no existe se nombra, como lo que sobra.
    #[test]
    fn xtask_una_tarea_que_no_existe_se_nombra() {
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(sobra(&a(&["foo"])).as_deref(), Some("foo"));
        assert_eq!(sobra(&a(&["revisar", "x"])).as_deref(), Some("revisar"));
        assert_eq!(sobra(&[]), None);
        for t in ["check", "guion", "capturas", "laminas"] {
            assert_eq!(sobra(&a(&[t])), None, "{t}");
        }
    }
}
