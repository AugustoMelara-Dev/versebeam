#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;
use versebeam::{app, captura, sistema};

const AYUDA: &str = "Versebeam: proyecta versículos de la Biblia.

  versebeam                         abre el panel
  versebeam --captura \"jn 3:16\" [--fondo lamina|oscuro|claro|#1a2b3c|foto.jpg]
            [--tam 1920x1080] [--salida x.png] [--vista proyeccion|panel] [--antes \"jn 3:15\" --momento 200] [--letra -3..3] [--negro]
                                    dibuja sin ventana; sin --salida, en captura.png
  versebeam --guion culto.txt [--salida carpeta]
                                    corre un guion sin ventana; sin --salida, en salida/guion
  versebeam --version
  versebeam --help (-h, /?)         esta ayuda
  versebeam --actualizar            instala la versión nueva sin abrir el panel";

fn main() -> ExitCode {
    // Lo primero: el instalador llama a la app al instalar, actualizar y
    // desinstalar; en esos casos hace lo suyo y sale.
    velopack::VelopackApp::build().run();
    sistema::empezar_reloj();
    sistema::elegir_dibujante();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let resultado = match args.first().map(String::as_str) {
        None => {
            sistema::elegir_idioma();
            if !sistema::unica() {
                return ExitCode::SUCCESS;
            }
            return app::correr().map_or(ExitCode::FAILURE, |()| ExitCode::SUCCESS);
        }
        Some("--captura") => captura::captura(&args),
        Some("--guion") => match args.get(1).filter(|g| !g.starts_with("--")) {
            Some(g) => captura::opciones(&args[2..], &["--salida"], &[]).and_then(|o| {
                let salida = o.get("--salida").map_or("salida/guion", String::as_str);
                captura::guion(g.as_ref(), &PathBuf::from(salida))
            }),
            None => Err("Falta el archivo del guion.".to_owned()),
        },
        Some("--help" | "-h" | "/?" | "--version") if args.len() > 1 => {
            Err(format!("«{}» va sola; sobra «{}».\n\n{AYUDA}", args[0], args[1]))
        }
        Some("--help" | "-h" | "/?") => Ok(AYUDA.to_owned()),
        Some("--version") => Ok(format!("Versebeam {}", env!("CARGO_PKG_VERSION"))),
        Some("--actualizar") => sistema::actualizar_sin_abrir().map(|v| match v {
            Some(v) => format!("Versebeam {v} instalada: se usa la próxima vez que se abra."),
            None => format!("Versebeam {} está al día.", env!("CARGO_PKG_VERSION")),
        }),
        Some(x) => Err(format!("No entiendo «{x}»: lo primero va --captura, --guion, --version o --help.\n\n{AYUDA}")),
    };
    sistema::consola();
    match resultado {
        Ok(t) => {
            // Si quien lo lanzó ya no lee la salida, no importa: el trabajo está hecho.
            let _ = writeln!(std::io::stdout(), "{t}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            let _ = writeln!(std::io::stderr(), "{e}");
            ExitCode::FAILURE
        }
    }
}
