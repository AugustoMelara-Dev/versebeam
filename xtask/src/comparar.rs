//! `cargo xtask comparar`: Versebeam al lado de otros programas, como las
//! tablas de los modelos de IA. Lo nuestro se mide acá; lo de los demás sale de
//! `comparacion/programas.toml`, con su fuente. Lo que no se sabe dice
//! «sin dato» y no cuenta para nadie.
//!
//! `cargo xtask comparar "programa args"` pasa los mismos casos por el lector
//! de citas de otro programa: recibe una consulta por renglón y contesta la
//! cita («Juan 3:16») o «-», también una por renglón.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};
use versebeam_core::{
    Biblia,
    cita::{self, Lectura},
    estado::{Estado, Pantalla, Pantallas},
    mesa::{Accion, Mesa, Visible},
};

#[derive(Deserialize)]
struct Programa {
    id: String,
    nombre: String,
    version: String,
    sitio: String,
}

#[derive(Deserialize, Clone)]
struct Celda {
    #[serde(default)]
    valor: String,
    #[serde(default)]
    como: String,
    #[serde(default)]
    fuente: String,
    #[serde(default)]
    mide: String,
}

#[derive(Deserialize)]
struct Fila {
    grupo: String,
    nombre: String,
    /// «menor», «si», «no» o vacío (no hay un mejor).
    mejor: String,
    #[serde(flatten)]
    celdas: BTreeMap<String, Celda>,
}

#[derive(Deserialize)]
struct Datos {
    leido: String,
    programas: Vec<Programa>,
    filas: Vec<Fila>,
}

#[derive(Deserialize)]
struct Medido {
    fecha: String,
    exe_mb: f64,
    p95_ms: f64,
    contraste: f64,
}

struct Caso {
    grupo: String,
    escrito: String,
    /// `None`: tiene que decir que no existe.
    esperado: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Nota {
    Bien,
    /// La cita está entre las opciones que ofrece.
    Opciones,
    Mal,
}

fn leer(raiz: &Path, f: &str) -> Result<String, String> {
    std::fs::read_to_string(raiz.join("comparacion").join(f))
        .map(|t| t.replace('\r', ""))
        .map_err(|e| format!("comparacion/{f}: {e}"))
}

fn casos(texto: &str) -> Result<Vec<Caso>, String> {
    let mut grupo = String::new();
    let mut r = Vec::new();
    for l in texto.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if let Some(g) = l.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            g.clone_into(&mut grupo);
            continue;
        }
        let (a, b) = l.split_once('|').ok_or_else(|| format!("casos.txt: falta «|» en «{l}»"))?;
        let b = b.trim();
        r.push(Caso { grupo: grupo.clone(), escrito: a.trim().into(), esperado: (b != "-").then(|| b.to_owned()) });
    }
    Ok(r)
}

fn nota(c: &Caso, l: &Lectura) -> Nota {
    match (&c.esperado, l) {
        (Some(e), Lectura::Pasaje(p)) if p.titulo() == *e => Nota::Bien,
        (Some(e), Lectura::Opciones(o)) if o.iter().any(|p| p.titulo() == *e) => Nota::Opciones,
        (None, Lectura::Problema(_)) => Nota::Bien,
        _ => Nota::Mal,
    }
}

/// El control: un lector que solo entiende «Libro capítulo:versículo», con el
/// nombre completo. Dice cuánto vale cada caso.
fn estricto(escrito: &str) -> Option<String> {
    let (libro, resto) = escrito.rsplit_once(' ')?;
    let nombre = versebeam_core::libros::LIBROS.iter().map(|l| l.nombre).find(|n| *n == libro)?;
    let (c, v) = resto.split_once(':')?;
    let numero = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    let (d, h) = v.split_once('-').unwrap_or((v, v));
    (numero(c) && numero(d) && numero(h)).then(|| format!("{nombre} {c}:{v}"))
}

/// Teclas desde la app recién abierta hasta ver Juan 3:16 en el
/// proyector.
fn teclas(biblia: &std::sync::Arc<Biblia>) -> Result<usize, String> {
    let mut m = Mesa::new(Estado::new(biblia.clone()));
    let p = |id: u32| Pantalla { id, x: id as i32 * 1920, y: 0, ancho: 1920, alto: 1080, escala: 1.0 };
    m.pantallas(Pantallas { lista: vec![p(1), p(2)], duplicadas: false, panel: Some(1) });
    let texto = "jn316";
    for n in 1..=texto.len() {
        m.hacer(Accion::Escribir { texto: texto[..n].into() });
    }
    m.hacer(Accion::Enter);
    let visto = match m.visible() {
        Visible::Texto(c) => c.contenido(),
        _ => None,
    };
    match visto {
        Some((_, c)) if c.starts_with("Juan 3:16") => Ok(texto.len() + 1),
        otro => Err(format!("«jn316» y Enter no proyectan Juan 3:16: {otro:?}")),
    }
}

fn valor(c: Option<&Celda>, teclas: usize) -> String {
    let Some(c) = c else { return "sin dato".into() };
    match c.mide.as_str() {
        "" => c.valor.clone(),
        "pegado" => "sí".into(),
        "pasos" => format!("cita, Enter ({teclas} teclas con «jn316»)"),
        otro => format!("«{otro}» no se sabe medir"),
    }
}

/// Quiénes ganan una fila. Lo que no tiene dato no gana ni pierde.
fn ganadores(mejor: &str, valores: &[String]) -> Vec<bool> {
    let numero = |v: &String| v.parse::<f64>().ok();
    match mejor {
        "menor" => {
            let min = valores.iter().filter_map(numero).fold(f64::MAX, f64::min);
            valores.iter().map(|v| numero(v) == Some(min)).collect()
        }
        "si" => valores.iter().map(|v| v == "sí").collect(),
        "no" => valores.iter().map(|v| v == "no").collect(),
        _ => vec![false; valores.len()],
    }
}

/// El informe entero y cuántas citas salieron bien.
fn informe(raiz: &Path) -> Result<String, String> {
    let datos: Datos = toml::from_str(&leer(raiz, "programas.toml")?).map_err(|e| e.to_string())?;
    let medido: Medido = toml::from_str(&leer(raiz, "medido.toml")?).map_err(|e| e.to_string())?;
    let casos = casos(&leer(raiz, "casos.txt")?)?;
    let biblia = std::sync::Arc::new(Biblia::rv1909());
    let teclas = teclas(&biblia)?;

    let notas: Vec<Nota> = casos.iter().map(|c| nota(c, &cita::leer(&c.escrito, &biblia))).collect();
    let control: Vec<bool> = casos.iter().map(|c| estricto(&c.escrito) == c.esperado).collect();
    // Entender una cita y rechazar una que no existe son dos cosas: un lector
    // que no entiende nada también rechaza todo.
    let (existen, no_existen): (Vec<usize>, Vec<usize>) = (0..casos.len()).partition(|&k| casos[k].esperado.is_some());
    let bien = |de: &[usize]| de.iter().filter(|&&k| notas[k] == Nota::Bien).count();

    let mut t = String::from(
        "# Versebeam y otros programas\n\n\
         Lo arma `cargo xtask comparar`; no se edita a mano. Lo de Versebeam se mide; lo de los demás se leyó en su \
         sitio, su manual o su código, **sin instalarlos**. En negrita, lo mejor de cada fila. «sin dato»: no lo \
         encontramos, y no cuenta ni a favor ni en contra. ᶜ: leído en su código, no probado.\n",
    );
    let _ = writeln!(t, "\nDatos de los demás: {}.\n", datos.leido);
    let cargo = std::fs::read_to_string(raiz.join("Cargo.toml")).map_err(|e| e.to_string())?;
    let version = cargo.lines().find_map(|l| l.strip_prefix("version = ")).ok_or("Cargo.toml sin versión")?;
    let version = version.trim_matches('"');
    let ids: Vec<&str> = std::iter::once("versebeam").chain(datos.programas.iter().map(|p| p.id.as_str())).collect();
    let _ = write!(t, "| | Versebeam {version} |");
    for p in &datos.programas {
        let _ = write!(t, " [{}]({}) {} |", p.nombre, p.sitio, p.version);
    }
    let _ = writeln!(t, "\n|---|{}", "---|".repeat(ids.len()));
    let (mut ganamos, mut perdemos) = (Vec::new(), Vec::new());
    let mut grupo = "";
    for f in &datos.filas {
        if let Some(raro) = f.celdas.keys().find(|k| !ids.contains(&k.as_str())) {
            return Err(format!("programas.toml: «{}» tiene una celda de «{raro}», que no está en la lista", f.nombre));
        }
        if f.grupo != grupo {
            grupo = &f.grupo;
            let _ = writeln!(t, "| **{grupo}** |{}", " |".repeat(ids.len()));
        }
        let valores: Vec<String> = ids.iter().map(|i| valor(f.celdas.get(*i), teclas)).collect();
        let gana = ganadores(&f.mejor, &valores);
        let _ = write!(t, "| {} |", f.nombre);
        for ((id, v), g) in ids.iter().zip(&valores).zip(&gana) {
            let marca = if f.celdas.get(*id).is_some_and(|c| c.como == "codigo") { "ᶜ" } else { "" };
            let _ = if *g { write!(t, " **{v}**{marca} |") } else { write!(t, " {v}{marca} |") };
        }
        t.push('\n');
        let conocidos = valores.iter().skip(1).any(|v| v != "sin dato");
        match (gana[0], gana[1..].iter().any(|g| *g)) {
            (true, false) if conocidos => {
                let faltan = valores.iter().filter(|v| *v == "sin dato").count();
                let codigo = f.celdas.values().any(|c| c.como == "codigo");
                let mut n = format!("{}{}", f.nombre, if codigo { "ᶜ" } else { "" });
                if faltan > 0 {
                    let _ = write!(n, " (sin dato de {faltan})");
                }
                ganamos.push(n);
            }
            // Lo que no medimos tampoco nos hace perder.
            (false, true) if valores[0] != "sin dato" => perdemos.push(f.nombre.clone()),
            _ => {}
        }
    }
    let lista = |v: &[String]| if v.is_empty() { "nada".to_owned() } else { v.join("; ") };
    let _ = writeln!(t, "\n- **Solo Versebeam, entre los datos que hay:** {}.", lista(&ganamos));
    let _ = writeln!(t, "- **Otros lo tienen y Versebeam no:** {}.", lista(&perdemos));

    let _ = writeln!(
        t,
        "\n## Medido en Versebeam\n\n| Prueba | Resultado |\n|---|---|\n\
         | Citas entendidas a la primera | {} de {} |\n\
         | Las mismas, con un lector estricto («Juan 3:16» exacto) | {} de {} |\n\
         | Citas que no existen, avisadas | {} de {} |\n\
         | Teclas desde la app recién abierta hasta ver Juan 3:16 | {teclas} |\n\
         | De Enter a la diapositiva dibujada, p95 (0.5.0) | {:.1} ms |\n\
         | Contraste mínimo de la letra sobre los grabados, en los 31.102 versículos | {:.2} a 1 |\n\
         | Ejecutable, con la Biblia y los grabados adentro (0.5.0) | {:.1} MB |",
        bien(&existen),
        existen.len(),
        existen.iter().filter(|&&k| control[k]).count(),
        existen.len(),
        bien(&no_existen),
        no_existen.len(),
        medido.p95_ms,
        medido.contraste,
        medido.exe_mb
    );
    let _ = writeln!(
        t,
        "\nLas citas y las teclas se miden en cada `cargo xtask check`. Los otros tres números son del {}, en una \
         sola computadora con Windows 11 y dibujando sin placa de video.\n",
        medido.fecha
    );
    let _ = writeln!(
        t,
        "| Citas de `casos.txt` | A la primera | Entre las opciones | Mal | Lector estricto |\n|---|---|---|---|---|"
    );
    let mut grupos: Vec<&str> = casos.iter().map(|c| c.grupo.as_str()).collect();
    grupos.dedup();
    for g in grupos {
        let de = |n: Nota| casos.iter().zip(&notas).filter(|(c, x)| c.grupo == g && **x == n).count();
        let k = casos.iter().zip(&control).filter(|(c, x)| c.grupo == g && **x).count();
        let _ = writeln!(t, "| {g} | {} | {} | {} | {k} |", de(Nota::Bien), de(Nota::Opciones), de(Nota::Mal));
    }
    for (que, n) in [("Quedan entre las opciones", Nota::Opciones), ("Todavía no se entienden", Nota::Mal)] {
        let v: Vec<String> =
            casos.iter().zip(&notas).filter(|(_, x)| **x == n).map(|(c, _)| format!("«{}»", c.escrito)).collect();
        if !v.is_empty() {
            let _ = writeln!(t, "\n{que}: {}.", v.join(", "));
        }
    }

    t.push_str(
        "\n## Qué no dice esta comparación\n\n\
         - No instalamos los otros programas. No hay tiempos ni aciertos de ellos, y por eso no los comparamos en eso.\n\
         - Los casos de citas los escribimos nosotros, en español: sirven para no empeorar, no para decir quién gana.\n\
         - Los pasos no parten todos del mismo lugar: cada manual empieza donde quiere. Los de Versebeam se cuentan \
         desde la app recién abierta.\n\
         - Lo que dice (0.5.0) se midió en la app de antes. La 1.0 usa WebView2 y su instalador todavía no se midió.\n\
         - Algunas fuentes son la rama principal de un repositorio: pueden cambiar después de la fecha de arriba.\n\
         - No hay un puntaje total: una iglesia que pone videos de fondo detrás de la letra necesita otro programa, por bien que nos vaya acá.\n\n\
         ## Fuentes\n",
    );
    for f in &datos.filas {
        let v: Vec<String> = datos
            .programas
            .iter()
            .filter_map(|p| f.celdas.get(&p.id).map(|c| format!("[{}]({})", p.nombre, c.fuente)))
            .collect();
        let _ = writeln!(t, "- {}: {}.", f.nombre, v.join(", "));
    }
    Ok(t)
}

/// Mide de nuevo lo que depende de la máquina y reescribe el informe.
pub fn comparar(raiz: &Path, arg: Option<&str>) -> Result<(), String> {
    match arg {
        Some("--medir") => {
            medir(raiz)?;
        }
        Some(orden) => return adaptador(raiz, orden),
        None => {}
    }
    std::fs::write(raiz.join("comparacion/RESULTADOS.md"), informe(raiz)?).map_err(|e| e.to_string())?;
    println!("Listo: comparacion/RESULTADOS.md");
    Ok(())
}

/// En el check: el informe del repo es el que sale hoy. Si una cita deja de
/// entenderse, cambia y no pasa.
pub fn al_dia(raiz: &Path) -> Result<(), String> {
    if leer(raiz, "RESULTADOS.md")? == informe(raiz)? {
        return Ok(());
    }
    Err("comparacion/RESULTADOS.md no es lo que se mide hoy: corré `cargo xtask comparar` y mirá qué cambió".into())
}

fn medir(raiz: &Path) -> Result<(), String> {
    let texto = |f: &str| std::fs::read_to_string(raiz.join(f)).map_err(|e| format!("{f}: {e}"));
    let entre = |t: &str, a: &str, b: &str| -> Result<f64, String> {
        t.split_once(a)
            .and_then(|(_, r)| r.split_once(b))
            .and_then(|(n, _)| n.trim().parse().ok())
            .ok_or_else(|| format!("no encuentro el número entre «{a}» y «{b}»"))
    };
    crate::check::guion(raiz)?;
    let p95 = entre(&texto("salida/guion/tiempos.txt")?, "p95", "ms")?;
    let contraste = entre(&texto("target/informes/contraste.txt")?, "mínimo", ":1")?;
    let exe = raiz.join("target/release").join(format!("versebeam{}", std::env::consts::EXE_SUFFIX));
    let mb = std::fs::metadata(&exe).map_err(|e| e.to_string())?.len() as f64 / 1024.0 / 1024.0;
    let viejo = leer(raiz, "medido.toml")?;
    let nuevo: String = viejo
        .lines()
        .map(|l| match l.split_once(" = ").map(|(k, _)| k) {
            Some("exe_mb") => format!("exe_mb = {mb:.1}\n"),
            Some("p95_ms") => format!("p95_ms = {p95:.1}\n"),
            Some("contraste") => format!("contraste = {contraste:.2}\n"),
            _ => format!("{l}\n"),
        })
        .collect();
    std::fs::write(raiz.join("comparacion/medido.toml"), nuevo).map_err(|e| e.to_string())?;
    println!("Medido: {mb:.1} MB, p95 {p95:.1} ms, contraste {contraste:.2}. Poné la fecha de hoy en medido.toml.");
    Ok(())
}

/// Pasa los casos por el lector de citas de otro programa.
fn adaptador(raiz: &Path, orden: &str) -> Result<(), String> {
    let casos = casos(&leer(raiz, "casos.txt")?)?;
    let mut partes = orden.split_whitespace();
    let programa = partes.next().ok_or("falta el programa")?;
    let mut hijo = Command::new(programa)
        .args(partes)
        .current_dir(raiz)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{programa}: {e}"))?;
    let entrada: String = casos.iter().map(|c| format!("{}\n", c.escrito)).collect();
    // Se escribe en otro hilo: si el programa contesta mientras lee, no se traba.
    let mut tubo = hijo.stdin.take().ok_or("sin entrada")?;
    let escribe = std::thread::spawn(move || tubo.write_all(entrada.as_bytes()));
    let salida = hijo.wait_with_output().map_err(|e| e.to_string())?;
    let _ = escribe.join();
    let texto = String::from_utf8_lossy(&salida.stdout).into_owned();
    let respuestas: Vec<&str> = texto.lines().map(str::trim).collect();
    if respuestas.len() != casos.len() {
        return Err(format!("contestó {} renglones y los casos son {}", respuestas.len(), casos.len()));
    }
    let mut bien = 0;
    for (c, r) in casos.iter().zip(respuestas) {
        let esperado = c.esperado.as_deref().unwrap_or("-");
        if r == esperado {
            bien += 1;
        } else {
            println!("«{}»: esperaba {esperado}, contestó {r}", c.escrito);
        }
    }
    println!("{programa}: {bien} de {}", casos.len());
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Un dato que falta no gana, ni hace perder a los demás.
    #[test]
    fn comparar_sin_dato_no_compite() {
        let v = |x: &[&str]| x.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert_eq!(ganadores("menor", &v(&["33.6", "sin dato", "128.8"])), [true, false, false]);
        assert_eq!(ganadores("si", &v(&["no", "sin dato", "sí"])), [false, false, true]);
        assert_eq!(ganadores("no", &v(&["no", "sin dato", "sí"])), [true, false, false]);
        assert_eq!(ganadores("", &v(&["a", "b"])), [false, false]);
    }

    /// Cada dato ajeno tiene su enlace y dice cómo se sabe.
    #[test]
    fn comparar_todo_dato_ajeno_tiene_fuente() {
        let raiz = crate::laminas::raiz();
        let d: Datos = toml::from_str(&leer(&raiz, "programas.toml").unwrap()).unwrap();
        for f in &d.filas {
            for p in &d.programas {
                let Some(c) = f.celdas.get(&p.id) else { continue };
                assert!(c.fuente.starts_with("https://"), "{} / {}", f.nombre, p.nombre);
                assert!(["documentado", "codigo"].contains(&c.como.as_str()), "{} / {}", f.nombre, p.nombre);
                assert!(!c.valor.is_empty() && c.mide.is_empty(), "{} / {}", f.nombre, p.nombre);
            }
        }
    }

    /// Contestar siempre «no existe» no es entender citas.
    #[test]
    fn comparar_no_entender_nada_no_suma() {
        let t = informe(&crate::laminas::raiz()).unwrap();
        assert!(t.contains("con un lector estricto («Juan 3:16» exacto) | 0 de "), "{t}");
        assert!(t.contains("desde la app recién abierta"));
        // El instalador de la 1.0 no se midió: no es algo que «otros tienen».
        let falta = t.lines().find(|l| l.contains("Otros lo tienen y Versebeam no")).unwrap();
        assert!(!falta.contains("Instalador"), "{falta}");
    }

    #[test]
    fn comparar_el_lector_estricto_es_estricto() {
        assert_eq!(estricto("Juan 3:16").as_deref(), Some("Juan 3:16"));
        for x in ["jn316", "juan 3:16", "Juan 3", "Juan 3:", "Juan a:1"] {
            assert_eq!(estricto(x), None, "{x}");
        }
    }
}
