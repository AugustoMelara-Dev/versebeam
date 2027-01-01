//! Lee la carpeta del himnario que eligió la iglesia.

use crate::{diapositivas, medios};
use std::path::{Path, PathBuf};
use versebeam_core::buscar::palabras;
use versebeam_core::himnario::{Archivo, Himnario, Informe};
use versebeam_core::programa::Clase;
use versebeam_core::textos::t;

/// Una letra pesa unos pocos KB.
const MAX_LETRA: u64 = 1 << 20;
/// Una presentación puede traer fotos y hasta la música.
const MAX_PPTX: u64 = 256 << 20;
const MAX_ARCHIVOS: usize = 10_000;
/// Cuántas carpetas, una adentro de otra. El tope corta un acceso directo que
/// da vueltas.
const MAX_HONDO: usize = 8;
/// No los puso nadie: no se cuentan entre los que no se usaron.
const DE_WINDOWS: [&str; 2] = ["desktop.ini", "thumbs.db"];

/// Los archivos de la carpeta y de sus subcarpetas («Letras», «Audios»).
fn archivos(dir: &Path, hondo: usize, hay: &mut Vec<PathBuf>) {
    let Ok(lista) = std::fs::read_dir(dir) else { return };
    let mut lista: Vec<PathBuf> = lista.flatten().map(|f| f.path()).collect();
    lista.retain(|r| !medios::oculto(r));
    // Sin la extensión: «300» va antes que «300 instrumental».
    lista.sort_by_cached_key(|r| (r.is_dir(), r.file_stem().map(|n| n.to_string_lossy().to_lowercase()), r.clone()));
    for r in lista {
        if hay.len() >= MAX_ARCHIVOS {
            return;
        }
        if r.is_dir() {
            if hondo > 0 {
                archivos(&r, hondo - 1, hay);
            }
        } else {
            hay.push(r);
        }
    }
}

/// «Canto - copia.txt» o la carpeta «Respaldo»: valen si no hay otro.
fn es_copia(r: &Path, carpeta: &Path) -> bool {
    const DICE: [&str; 8] = ["copia", "copias", "copy", "backup", "respaldo", "viejo", "viejos", "antiguo"];
    let adentro = r.strip_prefix(carpeta).unwrap_or(r).with_extension("");
    palabras(&adentro.to_string_lossy()).iter().any(|p| DICE.contains(&p.as_str()))
}

fn es_ppt(nombre: &str) -> bool {
    Path::new(nombre).extension().is_some_and(|x| x.eq_ignore_ascii_case("ppt") || x.eq_ignore_ascii_case("pps"))
}

/// De lo que no se usó, hay presentaciones viejas: se dice cómo guardarlas.
pub fn hay_ppt(i: &Informe) -> bool {
    i.sin_usar.iter().any(|n| es_ppt(n))
}

pub fn leer(carpeta: &Path) -> Result<(Himnario, Informe), String> {
    if !carpeta.is_dir() {
        return Err(t("himnario.sin_carpeta").to_owned());
    }
    let mut rutas = Vec::new();
    archivos(carpeta, MAX_HONDO, &mut rutas);
    rutas.sort_by_cached_key(|r| es_copia(r, carpeta));
    let mut otros = Vec::new();
    let hay = rutas.into_iter().filter_map(|r| {
        let es_txt = r.extension().is_some_and(|x| x.eq_ignore_ascii_case("txt"));
        let clase = medios::clase(&r);
        let video = clase == Some(Clase::Video);
        if !es_txt && !diapositivas::es(&r) && !video && clase != Some(Clase::Audio) {
            let n = r.file_name()?.to_string_lossy().into_owned();
            if !DE_WINDOWS.contains(&n.to_lowercase().as_str()) {
                otros.push(n);
            }
            return None;
        }
        let nombre = r.file_stem()?.to_string_lossy().into_owned();
        if diapositivas::es(&r) {
            let entra = std::fs::metadata(&r).is_ok_and(|m| m.len() <= MAX_PPTX);
            let datos = if entra { std::fs::read(&r).unwrap_or_default() } else { Vec::new() };
            let texto = diapositivas::letra(&nombre, &datos).unwrap_or_default();
            let ruta = r.to_string_lossy().into_owned();
            return Some(Archivo { nombre, ruta, letra: Some(texto.into_bytes()), video: false });
        }
        let letra = es_txt.then(|| {
            // Lo que no se puede leer entra vacío: el informe lo nombra.
            let entra = std::fs::metadata(&r).is_ok_and(|m| m.len() <= MAX_LETRA);
            if entra { std::fs::read(&r).unwrap_or_default() } else { Vec::new() }
        });
        Some(Archivo { nombre, ruta: r.to_string_lossy().into_owned(), letra, video })
    });
    let (h, mut informe) = Himnario::de_archivos(hay.collect());
    // Primero los de PowerPoint viejo: con esos se puede hacer algo.
    otros.sort_by_key(|n| !es_ppt(n));
    informe.sin_usar.splice(0..0, otros);
    if h.himnos().is_empty() && informe.rotas.is_empty() {
        return Err(t(if hay_ppt(&informe) { "himnario.solo_ppt" } else { "himnario.nada" }).to_owned());
    }
    Ok((h, informe))
}
