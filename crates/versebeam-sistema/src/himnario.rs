//! Lee la carpeta del himnario que eligió la iglesia.

use crate::{diapositivas, medios};
use std::path::{Path, PathBuf};
use versebeam_core::himnario::{Archivo, Himnario, Informe};
use versebeam_core::programa::Clase;
use versebeam_core::textos::t;

/// Una letra pesa unos pocos KB.
const MAX_LETRA: u64 = 1 << 20;
const MAX_ARCHIVOS: usize = 10_000;

/// Los archivos de la carpeta y de sus subcarpetas («Letras», «Audios»).
fn archivos(dir: &Path, hondo: usize, hay: &mut Vec<PathBuf>) {
    let Ok(lista) = std::fs::read_dir(dir) else { return };
    let mut lista: Vec<PathBuf> = lista.flatten().map(|f| f.path()).collect();
    lista.sort();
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

pub fn leer(carpeta: &Path) -> Result<(Himnario, Informe), String> {
    if !carpeta.is_dir() {
        return Err(t("himnario.sin_carpeta").to_owned());
    }
    let mut rutas = Vec::new();
    archivos(carpeta, 2, &mut rutas);
    let hay = rutas.into_iter().filter_map(|r| {
        let es_txt = r.extension().is_some_and(|x| x.eq_ignore_ascii_case("txt"));
        let clase = medios::clase(&r);
        let video = clase == Some(Clase::Video);
        if !es_txt && !diapositivas::es(&r) && !video && clase != Some(Clase::Audio) {
            return None;
        }
        let nombre = r.file_stem()?.to_string_lossy().into_owned();
        if diapositivas::es(&r) {
            let texto = std::fs::read(&r).ok().and_then(|d| diapositivas::letra(&nombre, &d).ok()).unwrap_or_default();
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
    let (h, informe) = Himnario::de_archivos(hay.collect());
    if h.himnos().is_empty() && informe.rotas.is_empty() {
        return Err(t("himnario.nada").to_owned());
    }
    Ok((h, informe))
}
