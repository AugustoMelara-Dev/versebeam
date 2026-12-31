//! El núcleo no depende de la interfaz ni del sistema operativo, ni directa ni
//! indirectamente: se recorre su árbol completo en `Cargo.lock`.

use std::collections::{HashMap, HashSet};

/// Bibliotecas de ventanas, dibujo en pantalla, diálogos o API del sistema.
const PROHIBIDAS: [&str; 17] = [
    "iced",
    "winit",
    "wgpu",
    "softbuffer",
    "raw-window-handle",
    "windows",
    "windows-sys",
    "winapi",
    "objc2",
    "cocoa",
    "rfd",
    "display-info",
    "velopack",
    "x11rb",
    "tauri",
    "wry",
    "tao",
];

fn prohibida(nombre: &str) -> bool {
    PROHIBIDAS
        .iter()
        .any(|p| nombre == *p || nombre.starts_with(&format!("{p}_")) || nombre.starts_with(&format!("{p}-")))
}

#[test]
fn nucleo_sin_interfaz() {
    let lock = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.lock")).expect("Cargo.lock");
    // nombre → dependencias (sin versión).
    let mut deps: HashMap<String, Vec<String>> = HashMap::new();
    for paquete in lock.split("[[package]]").skip(1) {
        let nombre =
            paquete.lines().find_map(|l| l.strip_prefix("name = \"")).map(|n| n.trim_end_matches('"').to_owned());
        let Some(nombre) = nombre else { continue };
        let lista = paquete
            .split_once("dependencies = [")
            .map(|(_, r)| r.split(']').next().unwrap_or(""))
            .unwrap_or("")
            .lines()
            .filter_map(|l| l.trim().trim_end_matches(',').strip_prefix('"'))
            .map(|d| d.trim_end_matches('"').split(' ').next().unwrap_or("").to_owned())
            .collect();
        deps.entry(nombre).or_default().extend::<Vec<String>>(lista);
    }
    let mut vistos = HashSet::new();
    let mut pendientes = vec![("versebeam-core".to_owned(), vec!["versebeam-core".to_owned()])];
    let mut malas = Vec::new();
    while let Some((n, camino)) = pendientes.pop() {
        if !vistos.insert(n.clone()) {
            continue;
        }
        if prohibida(&n) {
            malas.push(camino.join(" → "));
        }
        for d in deps.get(&n).into_iter().flatten() {
            let mut c = camino.clone();
            c.push(d.clone());
            pendientes.push((d.clone(), c));
        }
    }
    assert!(vistos.contains("cosmic-text"), "no se pudo leer el árbol de dependencias");
    assert!(malas.is_empty(), "el núcleo depende de la interfaz o del sistema:\n{}", malas.join("\n"));
}
