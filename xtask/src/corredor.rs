//! Corre todas las pruebas a la vez, en procesos separados.
//!
//! `cargo test` corre un binario detrás de otro, y las capturas se turnan
//! dentro del suyo. Acá cada captura es un proceso, así que se dibujan en
//! paralelo sin compartir nada. Al final se comprueba que corrieron todas las
//! que el binario dice tener: ninguna se salta en silencio.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

/// Binarios que se reparten prueba por prueba. Los demás ya corren en
/// paralelo por dentro, o son una sola prueba.
const REPARTIR: [&str; 1] = ["capturas"];

/// Las que miden cuánto tarda algo: van al final y de a una. Con otras ocho
/// al lado miden qué tan ocupada está la computadora.
const CON_RELOJ: [(&str, &str); 2] = [
    ("preparar_y_mostrar", "una_frase_larga_no_traba"),
    ("versebeam_core", "maqueta::pruebas::versiculo_enorme_se_reparte_rapido"),
];

/// Cuántos procesos a la vez: cada captura ocupa unos 200 MB.
const MAX_PROCESOS: usize = 8;

/// Dónde se anota cuánto tardó cada una: las largas arrancan primero.
const TIEMPOS: &str = "target/informes/tiempos-pruebas.txt";

struct Binario {
    nombre: String,
    exe: PathBuf,
    carpeta: PathBuf,
}

struct Tanda<'a> {
    binario: &'a Binario,
    /// `None`: el binario entero, menos las de `CON_RELOJ`.
    prueba: Option<String>,
    /// Cuántas pruebas tienen que pasar.
    esperadas: usize,
}

impl Tanda<'_> {
    fn nombre(&self) -> String {
        self.prueba.as_ref().map_or_else(|| self.binario.nombre.clone(), |p| format!("{}::{p}", self.binario.nombre))
    }
}

/// Los binarios de prueba que anuncia `cargo test --no-run` en su salida JSON.
fn binarios(json: &str) -> Vec<Binario> {
    json.lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|v| v["profile"]["test"].as_bool() == Some(true))
        .filter_map(|v| {
            Some(Binario {
                nombre: v["target"]["name"].as_str()?.to_owned(),
                exe: v["executable"].as_str()?.into(),
                carpeta: Path::new(v["manifest_path"].as_str()?).parent()?.to_owned(),
            })
        })
        .collect()
}

/// Los nombres de `--list --format terse`: «modulo::prueba: test».
fn nombres(lista: &str) -> Vec<String> {
    lista.lines().filter_map(|l| l.trim().strip_suffix(": test")).map(str::to_owned).collect()
}

/// Cuántas pasaron, según el resumen «test result: ok. 3 passed; …».
fn pasaron(salida: &str) -> usize {
    salida.lines().filter_map(|l| l.strip_prefix("test result: ok. ")?.split(' ').next()?.parse::<usize>().ok()).sum()
}

/// Las que miden tiempo, y las demás.
fn separar(binario: &str, todas: Vec<String>) -> (Vec<String>, Vec<String>) {
    todas.into_iter().partition(|p| CON_RELOJ.contains(&(binario, p.as_str())))
}

fn comando(b: &Binario) -> Command {
    let mut c = Command::new(&b.exe);
    c.current_dir(&b.carpeta).env("CARGO_MANIFEST_DIR", &b.carpeta).env("ICED_TEST_BACKEND", "tiny-skia");
    c
}

/// Compila las pruebas sin correrlas.
fn compilar(raiz: &Path) -> Result<Vec<Binario>, String> {
    let salida = Command::new("cargo")
        .args(["test", "--workspace", "--release", "--locked", "--no-run", "--message-format=json-render-diagnostics"])
        .current_dir(raiz)
        .stderr(std::process::Stdio::inherit())
        .output()
        .map_err(|e| format!("cargo test --no-run: {e}"))?;
    if !salida.status.success() {
        return Err("las pruebas no compilan".into());
    }
    let b = binarios(&String::from_utf8_lossy(&salida.stdout));
    if b.is_empty() { Err("cargo no anunció ninguna prueba".into()) } else { Ok(b) }
}

pub struct Listas(Vec<Binario>);

pub fn preparar(raiz: &Path) -> Result<Listas, String> {
    compilar(raiz).map(Listas)
}

/// Corre todo lo compilado. Con `filtro`, solo los binarios que lo contienen.
pub fn correr(raiz: &Path, listas: &Listas, filtro: Option<&str>) -> Result<(), String> {
    let (mut tandas, mut con_reloj) = (Vec::new(), Vec::new());
    for b in listas.0.iter().filter(|b| filtro.is_none_or(|f| b.nombre.contains(f))) {
        let lista =
            comando(b).args(["--list", "--format", "terse"]).output().map_err(|e| format!("{}: {e}", b.nombre))?;
        let todas = nombres(&String::from_utf8_lossy(&lista.stdout));
        if todas.is_empty() {
            continue;
        }
        let (relojes, todas) = separar(&b.nombre, todas);
        con_reloj.extend(relojes.into_iter().map(|p| Tanda { binario: b, prueba: Some(p), esperadas: 1 }));
        if REPARTIR.contains(&b.nombre.as_str()) {
            tandas.extend(todas.into_iter().map(|p| Tanda { binario: b, prueba: Some(p), esperadas: 1 }));
        } else {
            tandas.push(Tanda { binario: b, prueba: None, esperadas: todas.len() });
        }
    }
    let antes = leer_tiempos(raiz);
    // Las largas primero; una nueva, antes que nada.
    tandas.sort_by(|a, b| {
        let t = |x: &Tanda| antes.get(&x.nombre()).copied().unwrap_or(f32::MAX);
        t(b).total_cmp(&t(a))
    });
    let hilos = std::thread::available_parallelism().map_or(4, std::num::NonZero::get).min(MAX_PROCESOS);
    let paralelas = tandas.len();
    tandas.extend(con_reloj);
    let hechas = Mutex::new(Vec::<(String, f32, usize, Option<String>)>::new());
    let una = |t: &Tanda| {
        let reloj = Instant::now();
        let mut c = comando(t.binario);
        if let Some(p) = &t.prueba {
            c.args([p.as_str(), "--exact"]);
        } else {
            c.args(CON_RELOJ.iter().filter(|(b, _)| *b == t.binario.nombre).flat_map(|(_, p)| ["--skip", p]));
        }
        let (n, falla) = match c.output() {
            Err(e) => (0, Some(e.to_string())),
            Ok(o) => {
                let texto = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
                let n = pasaron(&texto);
                (n, (!o.status.success() || n != t.esperadas).then_some(texto))
            }
        };
        if let Ok(mut h) = hechas.lock() {
            h.push((t.nombre(), reloj.elapsed().as_secs_f32(), n, falla));
        }
    };
    let siguiente = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..hilos {
            s.spawn(|| {
                while let Some(t) = tandas[..paralelas].get(siguiente.fetch_add(1, Ordering::Relaxed)) {
                    una(t);
                }
            });
        }
    });
    tandas[paralelas..].iter().for_each(una);
    let mut hechas = hechas.into_inner().map_err(|e| e.to_string())?;
    hechas.sort_by(|a, b| b.1.total_cmp(&a.1));
    if filtro.is_none() {
        let texto: String = hechas.iter().map(|(n, t, ..)| format!("{t:.2}\t{n}\n")).collect();
        let _ = std::fs::create_dir_all(raiz.join("target/informes"));
        let _ = std::fs::write(raiz.join(TIEMPOS), texto);
    }
    let mut malas = Vec::new();
    for (nombre, _, _, falla) in &hechas {
        if let Some(texto) = falla {
            println!("--- {nombre}\n{texto}");
            malas.push(nombre.as_str());
        }
    }
    let (esperadas, n): (usize, usize) =
        (tandas.iter().map(|t| t.esperadas).sum(), hechas.iter().map(|(_, _, n, _)| n).sum());
    let largas: Vec<String> = hechas.iter().take(3).map(|(n, t, ..)| format!("{n} {t:.1} s")).collect();
    println!("   {n} de {esperadas} pruebas en {} procesos; las más largas: {}", hechas.len(), largas.join(", "));
    if !malas.is_empty() {
        return Err(format!("{} con fallas: {}", malas.len(), malas.join(", ")));
    }
    if n != esperadas || hechas.len() != tandas.len() {
        return Err(format!("se esperaban {esperadas} pruebas y pasaron {n}"));
    }
    Ok(())
}

fn leer_tiempos(raiz: &Path) -> HashMap<String, f32> {
    std::fs::read_to_string(raiz.join(TIEMPOS))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split_once('\t').and_then(|(t, n)| Some((n.to_owned(), t.parse().ok()?))))
        .collect()
}

/// Los nombres repetidos: dos binarios iguales se pisarían los tiempos.
#[cfg(test)]
fn repetidos(b: &[Binario]) -> Vec<&str> {
    let mut vistos = std::collections::HashSet::new();
    b.iter().map(|b| b.nombre.as_str()).filter(|n| !vistos.insert(*n)).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lee_los_binarios_y_las_pruebas_de_cargo() {
        let json = r#"{"reason":"compiler-artifact","manifest_path":"C:/x/crates/a/Cargo.toml","target":{"name":"capturas"},"profile":{"test":true},"executable":"C:/x/a.exe"}
{"reason":"compiler-artifact","manifest_path":"C:/x/crates/a/Cargo.toml","target":{"name":"versebeam"},"profile":{"test":false},"executable":"C:/x/b.exe"}
{"reason":"build-finished","success":true}"#;
        let b = binarios(json);
        assert_eq!(b.len(), 1, "el .exe de la app no es una prueba");
        assert_eq!((b[0].nombre.as_str(), b[0].carpeta.ends_with("crates/a")), ("capturas", true));
        assert!(repetidos(&b).is_empty());
        assert_eq!(nombres("a::b: test\nbanco: benchmark\n\nc: test\n"), ["a::b", "c"]);
    }

    /// Una prueba que no corrió no cuenta como verde.
    #[test]
    fn cuenta_solo_las_que_pasaron() {
        assert_eq!(pasaron("test result: ok. 3 passed; 0 failed\nruido\ntest result: ok. 2 passed; 0 failed"), 5);
        assert_eq!(pasaron("test result: FAILED. 3 passed; 1 failed"), 0);
        assert_eq!(pasaron(""), 0);
    }

    #[test]
    fn las_que_miden_tiempo_van_aparte() {
        let (binario, reloj) = CON_RELOJ[0];
        let todas = vec!["otra".to_owned(), reloj.to_owned()];
        assert_eq!(separar(binario, todas.clone()), (vec![reloj.to_owned()], vec!["otra".to_owned()]));
        assert_eq!(separar("capturas", todas.clone()), (vec![], todas));
    }
}
