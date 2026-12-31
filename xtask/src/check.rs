//! `cargo xtask check`, `guion` y `capturas`: lo mismo que el CI, sin abrir
//! ventanas. Termina en 0 solo si todo está en verde.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

/// Archivos que un clon limpio necesita.
const NECESARIOS: [&str; 20] = [
    "README.md",
    "deny.toml",
    "_typos.toml",
    "README.en.md",
    "LICENSE",
    "LICENCIAS-DE-TERCEROS.md",
    "CHANGELOG.md",
    "CONTRIBUTING.md",
    "CODE_OF_CONDUCT.md",
    "SECURITY.md",
    "AGENTS.md",
    ".cargo/config.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    "guiones/culto.txt",
    "laminas/laminas.toml",
    "laminas/CREDITOS.md",
    "docs/adr",
    "docs/estado.md",
    "comparacion/RESULTADOS.md",
];

/// Notas de trabajo que se quedan en el disco de quien las escribe.
const PRIVADOS: [&str; 8] =
    ["PROMPT.md", "CLAUDE.md", "bible.md", "ESTADO.md", "tareas.json", "informe.md", ".claude", ".trabajo"];

/// Límite del `.exe`, con las láminas adentro. Se mide solo en Windows, que es
/// donde se publica: el de Linux pesa más y no lo baja nadie.
const MAX_MB: f64 = 45.0;

fn exe(raiz: &Path) -> PathBuf {
    raiz.join("target/release").join(format!("versebeam{}", std::env::consts::EXE_SUFFIX))
}

fn correr(raiz: &Path, programa: &str, args: &[&str]) -> Result<(), String> {
    let estado = Command::new(programa)
        .args(args)
        .current_dir(raiz)
        .env("ICED_TEST_BACKEND", "tiny-skia")
        .status()
        .map_err(|e| format!("no se pudo correr {programa}: {e}"))?;
    if estado.success() { Ok(()) } else { Err(format!("{programa} {} terminó con {estado}", args.join(" "))) }
}

fn paso(nombre: &str, f: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    println!("== {nombre}");
    let t = Instant::now();
    f().map_err(|e| format!("FALLÓ: {nombre}: {e}"))?;
    println!("   ok en {:.1} s", t.elapsed().as_secs_f32());
    Ok(())
}

/// Herramientas opcionales en local y obligatorias en el CI (`CI=true`).
fn herramienta(raiz: &Path, nombre: &str, cargo_sub: Option<&str>, args: &[&str]) -> Result<(), String> {
    let (programa, mut todo) = match cargo_sub {
        Some(sub) => ("cargo", vec![sub]),
        None => (nombre, vec![]),
    };
    todo.extend_from_slice(args);
    if !instalada(nombre, cargo_sub) {
        if std::env::var_os("CI").is_some() {
            return Err(format!("falta {nombre}"));
        }
        println!("   {nombre} no está instalado: se salta (en el CI es obligatorio)");
        return Ok(());
    }
    correr(raiz, programa, &todo)
}

/// Se pregunta al programa mismo, no a `cargo <sub>`: dentro de cargo
/// (`CARGO_MANIFEST_DIR` definido) `cargo machete --version` toma los
/// argumentos como carpetas y falla.
fn instalada(nombre: &str, _cargo_sub: Option<&str>) -> bool {
    Command::new(nombre).arg("--version").output().is_ok_and(|o| o.status.success())
}

fn archivos(raiz: &Path) -> Result<(), String> {
    let faltan: Vec<_> = NECESARIOS.iter().filter(|f| !raiz.join(f).exists()).collect();
    if !faltan.is_empty() {
        return Err(format!("faltan {faltan:?}"));
    }
    let salida =
        Command::new("git").arg("ls-files").current_dir(raiz).output().map_err(|e| format!("git ls-files: {e}"))?;
    let lista = String::from_utf8_lossy(&salida.stdout).into_owned();
    let privados: Vec<_> =
        lista.lines().filter(|f| PRIVADOS.iter().any(|p| *f == *p || f.starts_with(&format!("{p}/")))).collect();
    if !privados.is_empty() {
        return Err(format!("están en el repo y no deben: {privados:?}"));
    }
    let guia = std::fs::read_to_string(raiz.join("AGENTS.md")).map_err(|e| e.to_string())?;
    if guia.lines().count() > 30 {
        return Err("AGENTS.md pasa de 30 líneas".into());
    }
    Ok(())
}

/// Lo de Node es opcional en local y obligatorio en el CI, como las herramientas.
fn sin_paginas(que: &str) -> Result<(), String> {
    if std::env::var_os("CI").is_some() {
        return Err(que.into());
    }
    println!("   {que}: se salta (en el CI es obligatorio)");
    Ok(())
}

/// Las páginas de `interfaz/`. Hace falta Node y haber corrido `pnpm install`.
fn tipos_de_la_interfaz(raiz: &Path) -> Result<(), String> {
    let tsc = "interfaz/node_modules/typescript/bin/tsc";
    if !raiz.join(tsc).exists() {
        return sin_paginas("falta `pnpm install` en interfaz/");
    }
    correr(raiz, "node", &[tsc, "--noEmit", "--project", "interfaz"])
}

/// La app nueva usada entera en un Chrome, con las mismas páginas y el mismo
/// Rust. Hace falta Node, `pnpm install` y Playwright con su Chromium.
fn la_app_en_un_navegador(raiz: &Path) -> Result<(), String> {
    let vite = "interfaz/node_modules/vite/bin/vite.js";
    let playwright = Command::new("node")
        .args(["-e", "require('playwright')"])
        .current_dir(raiz.join("interfaz/pruebas"))
        .output()
        .is_ok_and(|o| o.status.success());
    if !raiz.join(vite).exists() || !playwright {
        return sin_paginas("falta `pnpm install` en interfaz/ o Playwright");
    }
    correr(raiz, "cargo", &["build", "--release", "--locked", "-p", "versebeam-app", "--example", "navegador"])?;
    correr(&raiz.join("interfaz"), "node", &["node_modules/vite/bin/vite.js", "build", "--mode", "navegador"])?;
    correr(raiz, "node", &["interfaz/pruebas/todas.cjs"])
}

/// La app nueva como se publica: con las páginas adentro.
fn ejecutable_nuevo(raiz: &Path) -> Result<(), String> {
    let vite = "node_modules/vite/bin/vite.js";
    if !raiz.join("interfaz").join(vite).exists() {
        return sin_paginas("falta `pnpm install` en interfaz/");
    }
    correr(&raiz.join("interfaz"), "node", &[vite, "build"])?;
    correr(raiz, "cargo", &["build", "--release", "--locked", "-p", "versebeam-app"])?;
    let exe = raiz.join("target/release").join(format!("versebeam-app{}", std::env::consts::EXE_SUFFIX));
    if cfg!(windows) {
        sin_runtime(&exe)?;
    }
    // Contesta sin abrir ninguna ventana.
    correr(raiz, &exe.to_string_lossy(), &["--version"])
}

/// El `.exe` abre en una PC sin el «Visual C++ Redistributable».
fn sin_runtime(exe: &Path) -> Result<(), String> {
    let b = std::fs::read(exe).map_err(|e| e.to_string())?;
    let dlls = crate::imports::dlls(&b)?;
    let malas = crate::imports::del_runtime(&dlls);
    if !malas.is_empty() {
        return Err(format!("el .exe necesita el runtime de C de Visual Studio: {malas:?}"));
    }
    println!("   {} DLL del sistema, sin VCRUNTIME140.dll", dlls.len());
    Ok(())
}

/// Un paso que solo mira la carpeta del proyecto.
type Paso = fn(&Path) -> Result<(), String>;

/// Lo que no compila nada corre al mismo tiempo; su salida se muestra al final.
fn a_la_vez(raiz: &Path, pasos: &[(&str, Paso)]) -> Result<(), String> {
    let t = Instant::now();
    let fallas: Vec<String> = std::thread::scope(|s| {
        let hilos: Vec<_> = pasos
            .iter()
            .map(|(nombre, f)| {
                s.spawn(move || {
                    let t = Instant::now();
                    let r = f(raiz);
                    println!(
                        "== {nombre}: {} en {:.1} s",
                        if r.is_ok() { "ok" } else { "MAL" },
                        t.elapsed().as_secs_f32()
                    );
                    r.map_err(|e| format!("FALLÓ: {nombre}: {e}"))
                })
            })
            .collect();
        hilos.into_iter().filter_map(|h| h.join().unwrap_or_else(|_| Err("se cayó un paso".into())).err()).collect()
    });
    println!("   todo junto: {:.1} s", t.elapsed().as_secs_f32());
    if fallas.is_empty() { Ok(()) } else { Err(fallas.join("\n")) }
}

/// Los pasos que solo leen.
const LECTURAS: [(&str, Paso); 8] = [
    ("Archivos del proyecto", archivos),
    ("Formato", |r| correr(r, "cargo", &["fmt", "--all", "--", "--check"])),
    ("Reglas del proyecto", crate::reglas::reglas),
    ("Comparación al día", crate::comparar::al_dia),
    ("Tipos de la interfaz (tsc)", tipos_de_la_interfaz),
    ("Erratas (typos)", |r| herramienta(r, "typos", None, &[])),
    ("Dependencias sin usar (cargo machete)", |r| herramienta(r, "cargo-machete", None, &[])),
    ("Licencias y avisos de seguridad (cargo deny)", |r| {
        herramienta(r, "cargo-deny", Some("deny"), &["--locked", "check"])
    }),
];

/// `rapido`: para mientras se trabaja. Corre todas las pruebas, pero no arma
/// el ejecutable ni lo prueba, y termina diciendo que falta el check entero.
pub fn check(raiz: &Path, rapido: bool) -> Result<(), String> {
    let reloj = Instant::now();
    let exe = exe(raiz);
    // Las lecturas van mientras lo demás compila y prueba: no se pelean por
    // `target`, y la que baja los avisos de seguridad es lenta.
    std::thread::scope(|s| {
        let lecturas = s.spawn(|| a_la_vez(raiz, &LECTURAS));
        let resto = compilar_y_probar(raiz, &exe, rapido);
        let lecturas = lecturas.join().unwrap_or_else(|_| Err("se cayeron las lecturas".into()));
        match (lecturas, resto) {
            (Err(a), Err(b)) => Err(format!("{a}\n{b}")),
            (a, b) => a.and(b),
        }
    })?;
    let s = reloj.elapsed().as_secs_f32();
    if rapido {
        println!("RÁPIDO EN VERDE en {s:.0} s. Antes del commit: cargo xtask check");
    } else {
        println!("TODO EN VERDE en {s:.0} s");
    }
    Ok(())
}

fn compilar_y_probar(raiz: &Path, exe: &Path, rapido: bool) -> Result<(), String> {
    paso("Clippy", || {
        correr(raiz, "cargo", &["clippy", "--workspace", "--all-targets", "--locked", "--", "-D", "warnings"])
    })?;
    let mut pruebas = None;
    paso("Compilar las pruebas (release)", || {
        pruebas = Some(crate::corredor::preparar(raiz)?);
        Ok(())
    })?;
    // El ejecutable se arma antes de probar: la línea de comandos se prueba
    // con el mismo que se publica.
    if !rapido {
        paso("Ejecutable (release)", || correr(raiz, "cargo", &["build", "--release", "--locked", "-p", "versebeam"]))?;
    }
    let Some(pruebas) = pruebas else { return Err("no hay pruebas compiladas".into()) };
    paso("Pruebas y capturas de referencia (release)", || crate::corredor::correr(raiz, &pruebas, None))?;
    paso("Lo que no tiene que compilar (doctest)", || {
        correr(raiz, "cargo", &["test", "--workspace", "--release", "--locked", "--doc"])
    })?;
    paso("La app nueva en un navegador", || la_app_en_un_navegador(raiz))?;
    if rapido {
        return Ok(());
    }
    paso("Ejecutable de la app nueva", || ejecutable_nuevo(raiz))?;
    paso("Guion de culto", || guion(raiz))?;
    paso("Modo captura", || modo_captura(raiz, exe))?;
    if cfg!(windows) {
        paso("Imports del ejecutable (sin VCRUNTIME140.dll)", || sin_runtime(exe))?;
        paso(&format!("Tamaño del ejecutable (menos de {MAX_MB} MB)"), || {
            let mb = std::fs::metadata(exe).map_err(|e| e.to_string())?.len() as f64 / 1024.0 / 1024.0;
            println!("   {mb:.1} MB");
            if mb < MAX_MB { Ok(()) } else { Err(format!("{mb:.1} MB")) }
        })?;
    }
    Ok(())
}

/// Un culto entero sin pantalla: 22 capturas en `salida/guion` y los tiempos.
pub fn guion(raiz: &Path) -> Result<(), String> {
    let exe = exe(raiz);
    if !exe.exists() {
        correr(raiz, "cargo", &["build", "--release", "--locked", "-p", "versebeam"])?;
    }
    let salida = raiz.join("salida/guion");
    let _ = std::fs::remove_dir_all(&salida);
    correr(raiz, &exe.to_string_lossy(), &["--guion", "guiones/culto.txt", "--salida", "salida/guion"])?;
    let n = contar_png(&salida);
    if n == 22 { Ok(()) } else { Err(format!("se esperaban 22 capturas y hay {n}")) }
}

fn modo_captura(raiz: &Path, exe: &Path) -> Result<(), String> {
    let dir = raiz.join("salida/captura");
    let _ = std::fs::remove_dir_all(&dir);
    let exe = exe.to_string_lossy();
    for tam in ["1920x1080", "1366x768", "1024x768"] {
        for fondo in ["oscuro", "claro"] {
            let s = format!("salida/captura/jn316-{tam}-{fondo}.png");
            correr(raiz, &exe, &["--captura", "jn 3:16", "--fondo", fondo, "--tam", tam, "--salida", &s])?;
        }
        let leer = |f: &str| std::fs::read(dir.join(format!("jn316-{tam}-{f}.png"))).map_err(|e| e.to_string());
        if leer("oscuro")? == leer("claro")? {
            return Err(format!("en {tam}, --fondo oscuro y --fondo claro dan la misma imagen"));
        }
    }
    correr(
        raiz,
        &exe,
        &["--captura", "jn316", "--vista", "panel", "--tam", "1366x768", "--salida", "salida/captura/panel.png"],
    )?;
    correr(
        raiz,
        &exe,
        &[
            "--captura",
            "jn 3:17",
            "--antes",
            "jn 3:16",
            "--momento",
            "120",
            "--salida",
            "salida/captura/transicion.png",
        ],
    )?;
    let mala = Command::new(exe.as_ref())
        .args(["--captura", "xyz", "--salida", "salida/captura/mal.png"])
        .current_dir(raiz)
        .output()
        .map_err(|e| e.to_string())?;
    if mala.status.success() {
        return Err("una cita inválida tendría que fallar".into());
    }
    let n = contar_png(&dir);
    if n == 8 { Ok(()) } else { Err(format!("se esperaban 8 capturas y hay {n}")) }
}

fn contar_png(dir: &Path) -> usize {
    std::fs::read_dir(dir)
        .map(|d| d.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "png")).count())
        .unwrap_or(0)
}

/// Rehace las capturas en `target/capturas` y las compara con las referencias.
/// Con `--nuevas`, crea las referencias que falten y reemplaza las que cambiaron
/// (después de mirarlas en `target/capturas`).
pub fn capturas(raiz: &Path, nuevas: bool) -> Result<(), String> {
    let _ = std::fs::remove_dir_all(raiz.join("target/capturas"));
    let mut c = Command::new("cargo");
    c.args(["test", "--release", "--locked", "-p", "versebeam", "--test", "capturas"]).current_dir(raiz);
    if nuevas {
        c.env("VERSEBEAM_NUEVAS_CAPTURAS", "1");
    }
    let estado = c.status().map_err(|e| e.to_string())?;
    println!("Capturas en {}", raiz.join("target/capturas").display());
    if estado.success() { Ok(()) } else { Err("hay capturas distintas de su referencia".into()) }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Corriendo dentro de cargo (como `cargo xtask`), una herramienta que está
    /// en el PATH se tiene que reconocer como instalada.
    #[test]
    fn reconoce_las_herramientas_instaladas_aun_dentro_de_cargo() {
        assert!(std::env::var_os("CARGO_MANIFEST_DIR").is_some(), "la prueba corre dentro de cargo");
        for (nombre, sub) in [("cargo-machete", "machete"), ("cargo-deny", "deny"), ("typos", "")] {
            let en_el_path = Command::new(nombre).arg("--version").output().is_ok_and(|o| o.status.success());
            if en_el_path {
                let sub = (!sub.is_empty()).then_some(sub);
                assert!(instalada(nombre, sub), "{nombre} está en el PATH y no se reconoce");
            }
        }
    }
}
