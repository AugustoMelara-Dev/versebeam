//! `cargo xtask reglas`: las reglas del proyecto que una máquina puede
//! vigilar. Se mira el árbol de sintaxis, no el texto: un comentario o una
//! cadena que nombra algo prohibido no molesta.

use std::path::{Path, PathBuf};
use syn::visit::Visit;

/// Un camino de Rust que solo se puede usar en ciertos archivos.
struct Limite {
    camino: &'static [&'static str],
    /// Dónde vale: el comienzo de la ruta del archivo.
    en: &'static str,
    /// Dónde sí se puede.
    salvo: &'static [&'static str],
    motivo: &'static str,
}

/// Los diálogos de la app de iced.
const SISTEMA: &str = "crates/versebeam/src/sistema.rs";
const MAIN: &str = "crates/versebeam/src/main.rs";
/// Las ventanas y los diálogos de la app de Tauri.
const CASA: &str = "crates/versebeam-app/src/casa.rs";
const MAIN_TAURI: &str = "crates/versebeam-app/src/main.rs";
const NUCLEO: &str = "crates/versebeam-core/src/";
const COMPARTIDO: &str = "crates/versebeam-sistema/src/";
const ARCHIVOS: &str = "crates/versebeam-sistema/src/archivos.rs";
/// El celular y la tablet de la plataforma, por el wifi de la iglesia.
const RED: &str = "crates/versebeam-app/src/red.rs";
const OIDO: &str = "crates/versebeam-sistema/src/oido.rs";
/// `--medir`: se abre a sí misma para tomarse el tiempo.
const MEDICION: &str = "crates/versebeam-sistema/src/medicion.rs";
const VENTANAS: &str = "crates/versebeam-sistema/src/ventanas.rs";
const VERSIONES: &str = "crates/versebeam-sistema/src/versiones.rs";
const VOSK: &str = "crates/versebeam-sistema/src/vosk.rs";

const DEL_SISTEMA: &str = "lo que toca el sistema operativo va en crates/versebeam-sistema (ventanas.rs o vosk.rs)";
const DEL_IDIOMA: &str = "el idioma se elige en crates/versebeam-sistema/src/archivos.rs";
const DIALOGOS: &str = "los diálogos van en sistema.rs o casa.rs";
const SIN_INTERFAZ: &str = "versebeam-sistema lo usan las dos apps: no conoce ninguna interfaz";
const PURO: &str = "el núcleo es lógica pura: lo mismo de entrada da lo mismo de salida";
const SIN_RED: &str =
    "afuera de la iglesia la app solo busca versiones nuevas (docs/adr/0006); el wifi va en red.rs (0011)";
const RED_LOCAL: &str = "lo que se atiende por el wifi va solo en red.rs, con su PIN (docs/adr/0011)";
const RED_DE_LA_VOZ: &str = "solo la voz baja algo, una vez y si se pide (docs/adr/0007)";

const LIMITES: &[Limite] = &[
    Limite { camino: &["windows"], en: "crates/", salvo: &[VENTANAS, VOSK], motivo: DEL_SISTEMA },
    Limite { camino: &["display_info"], en: "crates/", salvo: &[VENTANAS, VOSK], motivo: DEL_SISTEMA },
    Limite {
        camino: &["std", "process", "Command"],
        en: "crates/",
        salvo: &[VENTANAS, VOSK, MEDICION],
        motivo: DEL_SISTEMA,
    },
    Limite { camino: &["sys_locale"], en: "crates/", salvo: &[ARCHIVOS], motivo: DEL_IDIOMA },
    Limite { camino: &["rfd"], en: "crates/", salvo: &[SISTEMA, CASA], motivo: DIALOGOS },
    Limite { camino: &["iced"], en: COMPARTIDO, salvo: &[], motivo: SIN_INTERFAZ },
    Limite { camino: &["tauri"], en: COMPARTIDO, salvo: &[], motivo: SIN_INTERFAZ },
    Limite { camino: &["velopack"], en: "crates/", salvo: &[VERSIONES, MAIN, MAIN_TAURI], motivo: SIN_RED },
    Limite { camino: &["ureq"], en: "crates/", salvo: &[OIDO], motivo: RED_DE_LA_VOZ },
    Limite { camino: &["std", "net"], en: "crates/", salvo: &[RED], motivo: SIN_RED },
    Limite { camino: &["tokio", "net"], en: "crates/", salvo: &[RED], motivo: RED_LOCAL },
    Limite { camino: &["axum"], en: "crates/", salvo: &[RED], motivo: RED_LOCAL },
    Limite { camino: &["if_addrs"], en: "crates/", salvo: &[RED], motivo: RED_LOCAL },
    Limite { camino: &["std", "fs"], en: NUCLEO, salvo: &[], motivo: PURO },
    Limite { camino: &["std", "env"], en: NUCLEO, salvo: &[], motivo: PURO },
    Limite { camino: &["std", "thread"], en: NUCLEO, salvo: &[], motivo: PURO },
    Limite { camino: &["std", "process"], en: NUCLEO, salvo: &[], motivo: PURO },
    Limite { camino: &["std", "time"], en: NUCLEO, salvo: &[], motivo: PURO },
];

struct Mirada<'a> {
    archivo: &'a str,
    fallas: Vec<String>,
}

impl Mirada<'_> {
    fn camino(&mut self, partes: &[String], linea: usize) {
        for l in LIMITES {
            if self.archivo.starts_with(l.en)
                && !l.salvo.contains(&self.archivo)
                && partes.len() >= l.camino.len()
                && partes.iter().zip(l.camino).all(|(a, b)| a == b)
            {
                self.fallas.push(format!("{}:{linea}: usa `{}`; {}", self.archivo, l.camino.join("::"), l.motivo));
            }
        }
    }

    /// `use a::{b, c::d}` abierto en sus caminos.
    fn uso(&mut self, arbol: &syn::UseTree, antes: &mut Vec<String>) {
        use syn::UseTree::*;
        match arbol {
            Path(p) => {
                antes.push(p.ident.to_string());
                self.uso(&p.tree, antes);
                antes.pop();
            }
            Group(g) => g.items.iter().for_each(|a| self.uso(a, antes)),
            Name(syn::UseName { ident }) | Rename(syn::UseRename { ident, .. }) => {
                antes.push(ident.to_string());
                self.camino(antes, ident.span().start().line);
                antes.pop();
            }
            Glob(g) => self.camino(antes, g.star_token.spans[0].start().line),
        }
    }
}

/// `#[cfg(test)]`: lo de las pruebas no llega al programa.
fn es_de_prueba(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| a.path().is_ident("cfg") && a.parse_args::<syn::Path>().is_ok_and(|p| p.is_ident("test")))
}

impl<'ast> Visit<'ast> for Mirada<'_> {
    fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
        if !es_de_prueba(&m.attrs) {
            syn::visit::visit_item_mod(self, m);
        }
    }

    fn visit_item_use(&mut self, u: &'ast syn::ItemUse) {
        self.uso(&u.tree, &mut Vec::new());
    }

    fn visit_path(&mut self, p: &'ast syn::Path) {
        let partes: Vec<String> = p.segments.iter().map(|s| s.ident.to_string()).collect();
        let linea = p.segments.first().map_or(0, |s| s.ident.span().start().line);
        self.camino(&partes, linea);
        syn::visit::visit_path(self, p);
    }

    fn visit_expr_unsafe(&mut self, u: &'ast syn::ExprUnsafe) {
        if self.archivo.starts_with("crates/")
            && self.archivo.contains("/src/")
            && ![VENTANAS, VOSK].contains(&self.archivo)
        {
            self.fallas.push(format!(
                "{}:{}: `unsafe` fuera de ventanas.rs y vosk.rs",
                self.archivo,
                u.unsafe_token.span.start().line
            ));
        }
        syn::visit::visit_expr_unsafe(self, u);
    }
}

fn mirar(archivo: &str, codigo: &str) -> Vec<String> {
    match syn::parse_file(codigo) {
        Err(e) => vec![format!("{archivo}: no se pudo leer: {e}")],
        Ok(f) => {
            let mut m = Mirada { archivo, fallas: Vec::new() };
            m.visit_file(&f);
            m.fallas.dedup();
            m.fallas
        }
    }
}

/// Toda acción nueva entra en `nada_sale_por_error`: cada mensaje
/// del estado tiene que aparecer en el generador al azar de esa prueba.
fn mensajes_sin_probar(estado: &str, prueba: &str) -> Result<Vec<String>, String> {
    let estado = syn::parse_file(estado).map_err(|e| e.to_string())?;
    let prueba = syn::parse_file(prueba).map_err(|e| e.to_string())?;
    let variantes: Vec<String> = estado
        .items
        .iter()
        .find_map(|i| match i {
            syn::Item::Enum(e) if e.ident == "Mensaje" => {
                Some(e.variants.iter().map(|v| v.ident.to_string()).collect())
            }
            _ => None,
        })
        .ok_or("no está el enum Mensaje")?;
    struct Nombrados(Vec<String>);
    impl<'ast> Visit<'ast> for Nombrados {
        fn visit_path(&mut self, p: &'ast syn::Path) {
            let s: Vec<_> = p.segments.iter().map(|s| s.ident.to_string()).collect();
            if let [.., e, v] = s.as_slice()
                && e == "Mensaje"
            {
                self.0.push(v.clone());
            }
            syn::visit::visit_path(self, p);
        }
        // `r.de(&[Mensaje::A, …])` son expresiones comunes; una macro
        // (`vec![…]`) no se abre, así que ahí no contaría.
    }
    let mut n = Nombrados(Vec::new());
    for i in &prueba.items {
        if let syn::Item::Fn(f) = i
            && f.sig.ident == "mensaje"
        {
            n.visit_item_fn(f);
        }
    }
    if n.0.is_empty() {
        return Err("no está la función `mensaje` en nada_sale_por_error.rs".into());
    }
    Ok(variantes.into_iter().filter(|v| !n.0.contains(v)).collect())
}

fn archivos_rs(dir: &Path, lista: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let r = e.path();
        if r.is_dir() {
            archivos_rs(&r, lista);
        } else if r.extension().is_some_and(|x| x == "rs") {
            lista.push(r);
        }
    }
}

/// Las acciones de GitHub que no van por su código exacto: una etiqueta la
/// puede mover quien se quede con la cuenta de su autor, y con ella saldría una
/// versión nuestra cambiada.
fn acciones_sueltas(yml: &str) -> Vec<&str> {
    yml.lines()
        .filter_map(|l| l.trim().trim_start_matches("- ").strip_prefix("uses:"))
        .map(|u| u.split('#').next().unwrap_or("").trim())
        .filter(|u| {
            let codigo = u.split_once('@').map_or("", |(_, c)| c);
            codigo.len() != 40 || !codigo.bytes().all(|b| b.is_ascii_hexdigit())
        })
        .collect()
}

/// Los renglones de `git log` (autor, committer y trailers) que nombran a una
/// herramienta. Los commits son de personas: es una regla fija del dueño.
fn herramienta_como_autora(historial: &str) -> Vec<&str> {
    historial
        .lines()
        .filter(|l| {
            let l = l.to_lowercase();
            ["claude", "anthropic"].iter().any(|n| l.contains(n))
        })
        .collect()
}

pub fn reglas(raiz: &Path) -> Result<(), String> {
    let leer = |r: &str| std::fs::read_to_string(raiz.join(r)).map_err(|e| format!("{r}: {e}"));
    let mut lista = Vec::new();
    for d in [
        "crates/versebeam/src",
        "crates/versebeam-app/src",
        "crates/versebeam-core/src",
        "crates/versebeam-sistema/src",
    ] {
        archivos_rs(&raiz.join(d), &mut lista);
    }
    if lista.len() < 15 {
        return Err(format!("solo encontré {} archivos: ¿se movieron las carpetas?", lista.len()));
    }
    let mut fallas = Vec::new();
    for r in &lista {
        let nombre = r.strip_prefix(raiz).unwrap_or(r).to_string_lossy().replace('\\', "/");
        fallas.extend(mirar(&nombre, &leer(&nombre)?));
    }
    let sin = mensajes_sin_probar(
        &leer("crates/versebeam-core/src/estado.rs")?,
        &leer("crates/versebeam-core/tests/nada_sale_por_error.rs")?,
    )?;
    fallas.extend(sin.iter().map(|v| format!("`Mensaje::{v}` no está en la prueba nada_sale_por_error")));
    for e in std::fs::read_dir(raiz.join(".github/workflows")).map_err(|e| e.to_string())?.flatten() {
        let nombre = format!(".github/workflows/{}", e.file_name().to_string_lossy());
        for u in acciones_sueltas(&leer(&nombre)?) {
            fallas.push(format!("{nombre}: `{u}` va por su código de 40 letras, no por etiqueta"));
        }
    }
    let log = std::process::Command::new("git")
        .args(["log", "--format=%h %an %ae %cn %ce%n%(trailers)"])
        .current_dir(raiz)
        .output()
        .map_err(|e| format!("git log: {e}"))?;
    if !log.status.success() || log.stdout.is_empty() {
        return Err(format!("no se pudo leer el historial: {}", String::from_utf8_lossy(&log.stderr)));
    }
    for l in herramienta_como_autora(&String::from_utf8_lossy(&log.stdout)) {
        fallas.push(format!("un commit lleva a una herramienta como autora o coautora: «{l}»"));
    }
    // Cada imagen del repo dice de dónde viene.
    let fuentes = leer("laminas/laminas.toml")?;
    for e in std::fs::read_dir(raiz.join("laminas/img")).map_err(|e| e.to_string())?.flatten() {
        let r = e.path();
        let id = r.file_stem().unwrap_or_default().to_string_lossy();
        if !fuentes.contains(&format!("id = \"{id}\"")) {
            fallas.push(format!("laminas/img/{id}: no está en laminas.toml con su fuente"));
        }
    }
    if fallas.is_empty() { Ok(()) } else { Err(format!("{} reglas rotas:\n{}", fallas.len(), fallas.join("\n"))) }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Cada regla, rota a propósito, cae; y donde se permite, no.
    #[test]
    fn cada_regla_cae_al_romperla() {
        let app = "crates/versebeam/src/vista.rs";
        let tauri = "crates/versebeam-app/src/culto/orden.rs";
        let nucleo = "crates/versebeam-core/src/cita.rs";
        for (archivo, codigo) in [
            (app, "use windows::Win32::Foundation::HWND;"),
            (app, "fn f() { display_info::DisplayInfo::all(); }"),
            (app, "use rfd::{AsyncFileDialog, FileDialog};"),
            (app, "fn f() { std::process::Command::new(\"x\"); }"),
            (app, "use std::{fs, process::Command};"),
            (app, "fn f() { velopack::VelopackApp::build(); }"),
            (app, "use std::net::*;"),
            (app, "fn f() { unsafe { g() } }"),
            (nucleo, "use std::{fs::read, sync::Arc};"),
            (nucleo, "fn f() -> std::time::Instant { todo!() }"),
            (nucleo, "fn f() { std::thread::spawn(|| {}); }"),
            (nucleo, "#[cfg(windows)] mod a { use std::time::Instant; }"),
            (SISTEMA, "use std::net::TcpStream;"),
            (SISTEMA, "use windows::Win32::Foundation::HWND;"),
            (SISTEMA, "fn f() { unsafe { g() } }"),
            (SISTEMA, "fn f() { std::process::Command::new(\"x\"); }"),
            (SISTEMA, "fn f() { velopack::VelopackApp::build(); }"),
            (tauri, "fn f() { unsafe { g() } }"),
            (tauri, "use windows::core::HSTRING;"),
            (tauri, "use sys_locale::get_locale;"),
            (tauri, "use ureq::Agent;"),
            (tauri, "use rfd::AsyncFileDialog;"),
            (tauri, "fn f() { velopack::VelopackApp::build(); }"),
            (CASA, "fn f() { std::process::Command::new(\"x\"); }"),
            (CASA, "use std::net::TcpListener;"),
            (CASA, "use tokio::net::TcpListener;"),
            (tauri, "use axum::Router;"),
            (tauri, "fn f() { if_addrs::get_if_addrs(); }"),
            (RED, "fn f() { std::process::Command::new(\"x\"); }"),
            (RED, "use ureq::Agent;"),
            (ARCHIVOS, "fn f() { std::process::Command::new(\"x\"); }"),
            (ARCHIVOS, "use rfd::AsyncFileDialog;"),
            (ARCHIVOS, "fn f() { unsafe { g() } }"),
            (VENTANAS, "use iced::window;"),
            (VENTANAS, "fn f(v: tauri::Window) {}"),
            (VENTANAS, "use velopack::UpdateManager;"),
            (VERSIONES, "fn f() { ureq::get(\"x\"); }"),
            (OIDO, "use std::net::TcpStream;"),
        ] {
            assert_eq!(mirar(archivo, codigo).len(), 1, "{archivo}: {codigo}: {:?}", mirar(archivo, codigo));
        }
        for (archivo, codigo) in [
            (VENTANAS, "use windows::Win32::Foundation::HWND; fn f() { unsafe { g() } }"),
            (VENTANAS, "fn f() { display_info::DisplayInfo::all(); std::process::Command::new(\"x\"); }"),
            (VOSK, "fn f() { unsafe { g() } }"),
            (MEDICION, "fn f() { std::process::Command::new(\"x\"); }"),
            (VERSIONES, "use velopack::UpdateManager;"),
            (ARCHIVOS, "fn f() { sys_locale::get_locale(); }"),
            (OIDO, "use ureq::Agent;"),
            (SISTEMA, "use rfd::AsyncFileDialog;"),
            (CASA, "use rfd::AsyncFileDialog;"),
            (RED, "use {axum::Router, std::net::IpAddr, tokio::net::TcpListener};"),
            (MAIN_TAURI, "fn f() { velopack::VelopackApp::build(); }"),
            (MAIN, "fn f() { velopack::VelopackApp::build(); }"),
            (app, "// std::net::TcpStream\nconst A: &str = \"std::process::Command\";"),
            (app, "use std::process::ExitCode;"),
            (nucleo, "use std::sync::Arc;"),
            (nucleo, "#[cfg(test)] mod pruebas { use std::time::Instant; }"),
        ] {
            assert!(mirar(archivo, codigo).is_empty(), "{archivo}: {codigo}: {:?}", mirar(archivo, codigo));
        }
    }

    #[test]
    fn un_mensaje_nuevo_sin_probar_se_nombra() {
        let estado = "pub enum Mensaje { Enter, Clic { n: u16 }, Nuevo(u8) }";
        let prueba = "fn mensaje() -> Mensaje { if a { Mensaje::Enter } else { Mensaje::Clic { n: 1 } } }\n\
                      fn otra() { Mensaje::Nuevo(1); }";
        assert_eq!(mensajes_sin_probar(estado, prueba), Ok(vec!["Nuevo".to_owned()]));
        assert!(mensajes_sin_probar("enum X {}", prueba).is_err());
        assert!(mensajes_sin_probar(estado, "fn x() {}").is_err());
    }

    #[test]
    fn una_herramienta_como_autora_se_nombra() {
        let limpio =
            "abc123 Ana Pérez ana@ejemplo.org GitHub noreply@github.com\nCo-authored-by: Luis <l@ejemplo.org>\n";
        assert!(herramienta_como_autora(limpio).is_empty());
        for malo in [
            "abc Claude noreply@anthropic.com GitHub noreply@github.com",
            "Co-Authored-By: Claude <noreply@anthropic.com>",
            "claude-session: https://ejemplo.org/x",
        ] {
            assert_eq!(herramienta_como_autora(&format!("{limpio}{malo}\n")), [malo]);
        }
    }

    #[test]
    fn una_accion_por_etiqueta_se_nombra() {
        let yml =
            "steps:\n  - uses: a/b@v7\n  - uses: a/c@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\n    uses: a/d\n";
        assert_eq!(acciones_sueltas(yml), ["a/b@v7", "a/d"]);
    }
}
