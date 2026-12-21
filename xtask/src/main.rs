//! Tareas del proyecto: `cargo xtask <tarea>`.

mod check;
mod comparar;
mod corredor;
mod imports;
mod laminas;
mod reglas;

const USO: &str = "uso: cargo xtask <tarea>

  check [--rapido]   lo mismo que el CI: formato, reglas, clippy, pruebas, guion y capturas
                      (--rapido: sin el ejecutable; sirve mientras se trabaja, no para el commit)
  pruebas [binario]  todas las pruebas en paralelo, o solo las de un binario
  reglas             límites entre módulos y otras reglas que se vigilan solas
  guion              un culto entero sin pantalla, en salida/guion
  capturas [--nuevas] rehace las capturas en target/capturas y las compara
                      (--nuevas: acepta las que faltan o cambiaron)
  comparar [--medir]  Versebeam al lado de otros programas, en comparacion/RESULTADOS.md
                      (--medir: vuelve a medir tiempos y tamaño; o el comando de otro lector de citas)
  laminas [id]       vuelve a armar los grabados desde laminas/laminas.toml";

const TAREAS: [&str; 7] = ["check", "pruebas", "reglas", "guion", "capturas", "comparar", "laminas"];

/// Lo que sobra en la línea de comandos de una tarea.
fn sobra(args: &[String]) -> Option<String> {
    // Una tarea que no existe también se nombra.
    if let Some(t) = args.first().filter(|t| !TAREAS.contains(&t.as_str())) {
        return Some(t.clone());
    }
    let libres = match args.first().map(String::as_str) {
        Some("laminas" | "pruebas" | "comparar") => 2,
        _ => 1,
    };
    let opcion = match args.first().map(String::as_str) {
        Some("capturas") => "--nuevas",
        Some("check") => "--rapido",
        _ => "",
    };
    args.iter().skip(libres).find(|a| *a != opcion).cloned()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let raiz = laminas::raiz();
    if let Some(x) = sobra(&args) {
        eprintln!("No entiendo «{x}».\n\n{USO}");
        std::process::exit(1);
    }
    let r = match args.first().map(String::as_str) {
        Some("check") => check::check(&raiz, args.iter().any(|a| a == "--rapido")),
        Some("pruebas") => {
            corredor::preparar(&raiz).and_then(|l| corredor::correr(&raiz, &l, args.get(1).map(String::as_str)))
        }
        Some("reglas") => reglas::reglas(&raiz),
        Some("guion") => check::guion(&raiz),
        Some("capturas") => check::capturas(&raiz, args.iter().any(|a| a == "--nuevas")),
        Some("comparar") => comparar::comparar(&raiz, args.get(1).map(String::as_str)),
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
    use super::{TAREAS, sobra};

    /// Ronda 14: una opción mal escrita («--nuvas») no se ignora.
    #[test]
    fn xtask_lo_que_sobra_es_un_error() {
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(sobra(&a(&["capturas", "--nuevas"])), None);
        assert_eq!(sobra(&a(&["capturas", "--nuvas"])).as_deref(), Some("--nuvas"));
        assert_eq!(sobra(&a(&["check", "--rapido"])), None);
        assert_eq!(sobra(&a(&["check", "--nuevas"])).as_deref(), Some("--nuevas"));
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
        for t in TAREAS {
            assert_eq!(sobra(&a(&[t])), None, "{t}");
        }
    }
}
