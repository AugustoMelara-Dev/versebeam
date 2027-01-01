//! El programa del culto en el disco: el de hoy, que se guarda solo, y los
//! guardados con nombre para repetirlos otra semana.

use crate::archivos::{Guardado, carpeta_config, carpeta_lista, dejar_copia, escribir, leer_lista, no_es};
use crate::reloj;
use std::path::{Path, PathBuf};
use versebeam_core::Biblia;
use versebeam_core::programa::Programa;
use versebeam_core::textos::{t, tf};

/// El programa de la última vez, y lo que haya que avisar. Sin uno, la lista
/// de la versión anterior, que queda como está. Que haya un archivo y no se
/// pueda leer es un error: no hay que pisarlo.
pub fn leer(biblia: &Biblia) -> Result<(Programa, Option<String>), String> {
    let Some(ruta) = carpeta_config().map(|d| d.join("programa.txt")) else { return Ok(Default::default()) };
    match std::fs::read(&ruta) {
        Ok(datos) => match Guardado::de(&datos) {
            Guardado::Vacio => Ok(Default::default()),
            Guardado::Dice { texto, aparte } => {
                let leido = abrir_texto(&texto, &ruta)?;
                if aparte {
                    dejar_copia(&ruta, &datos)?;
                }
                Ok(leido)
            }
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok((Programa::de_lista(leer_lista(biblia)?), None)),
        Err(e) => Err(e.to_string()),
    }
}

/// Lo que se entiende; de lo que no, queda una copia al lado.
fn abrir_texto(texto: &str, ruta: &Path) -> Result<(Programa, Option<String>), String> {
    let (p, malos) = Programa::de_texto(texto).ok_or_else(|| no_es(t("programa.no_es"), ruta))?;
    if malos == 0 {
        return Ok((p, None));
    }
    let copia = ruta.with_file_name("programa-con-errores.txt");
    escribir(&[(copia.clone(), texto.as_bytes().to_vec())])?;
    let aviso = match malos {
        1 => tf("programa.renglon_roto", &[&copia.display()]),
        n => tf("programa.renglones_rotos", &[&n, &copia.display()]),
    };
    Ok((p, Some(aviso)))
}

pub fn guardar(p: &Programa) -> Result<(), String> {
    escribir(&[(carpeta_lista()?.join("programa.txt"), p.a_texto().into_bytes())])
}

fn carpeta() -> Result<PathBuf, String> {
    let dir = carpeta_lista()?.join("programas");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

/// El nombre como archivo: sin lo que Windows no acepta.
fn archivo(nombre: &str) -> Option<String> {
    let limpio: String =
        nombre.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { ' ' } else { c }).take(80).collect();
    let limpio = limpio.split_whitespace().collect::<Vec<_>>().join(" ");
    let limpio = limpio.trim_matches(['.', ' ']);
    let base = limpio.split('.').next().unwrap_or_default().trim_end().to_ascii_uppercase();
    // «con», «nul», «com1»… son de Windows, con cualquier extensión.
    let reservado = matches!(&*base, "CON" | "PRN" | "AUX" | "NUL")
        || (base.len() == 4 && (base.starts_with("COM") || base.starts_with("LPT")));
    (!limpio.is_empty()).then(|| if reservado { format!("_{limpio}") } else { limpio.to_owned() })
}

/// El que ya está guardado con ese nombre, como se llama en el disco: «9/1» y
/// «9:1» son el mismo, y en Windows también con otras mayúsculas.
pub fn ya_hay(nombre: &str) -> Option<String> {
    let n = archivo(nombre)?.to_lowercase();
    guardados().into_iter().map(|(x, _)| x).find(|x| x.to_lowercase() == n)
}

/// Guarda el programa con un nombre. Devuelve con cuál quedó.
pub fn guardar_como(p: &Programa, nombre: &str) -> Result<String, String> {
    let nombre = archivo(nombre).ok_or(t("programa.sin_nombre"))?;
    escribir(&[(carpeta()?.join(format!("{nombre}.txt")), p.a_texto().into_bytes())])?;
    Ok(nombre)
}

/// Con qué nombre se guarda solo otro programa de ese día: «2027-01-02» o, si
/// ya está, «2027-01-02 (2)». `dado`: lo tiene otro que todavía se escribe.
pub fn libre(fecha: &str, dado: impl Fn(&str) -> bool) -> String {
    let esta = |n: &String| dado(n) || carpeta().is_ok_and(|d| d.join(format!("{n}.txt")).exists());
    let otros = (2..1000).map(|i| format!("{fecha} ({i})"));
    std::iter::once(fecha.to_owned()).chain(otros).find(|n| !esta(n)).unwrap_or_else(|| fecha.to_owned())
}

/// El que se guardó solo ese día, no uno con un nombre parecido.
pub fn es_del_dia(nombre: &str, fecha: &str) -> bool {
    reloj::con_numero(nombre).0 == fecha
}

/// Los guardados, el más nuevo primero: nombre y fecha en que se guardó.
pub fn guardados() -> Vec<(String, String)> {
    let Ok(dir) = carpeta() else { return Vec::new() };
    let mut hay: Vec<(std::time::SystemTime, String, String)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|f| {
            let r = f.path();
            let nombre =
                r.extension().is_some_and(|x| x == "txt").then(|| r.file_stem()?.to_str().map(str::to_owned))??;
            let cuando = f.metadata().and_then(|m| m.modified()).ok()?;
            Some((cuando, nombre, reloj::fecha_de(&r)?))
        })
        .collect();
    hay.sort_by(|a, b| b.cmp(a));
    hay.into_iter().map(|(_, n, f)| (n, f)).collect()
}

pub fn abrir(nombre: &str) -> Result<(Programa, Option<String>), String> {
    let ruta = ruta_de(nombre)?;
    let datos = std::fs::read(&ruta).map_err(|_| t("error.leer"))?;
    abrir_texto(&versebeam_core::cancion::texto_de_archivo(&datos), &ruta)
}

pub fn borrar(nombre: &str) -> Result<(), String> {
    std::fs::remove_file(ruta_de(nombre)?).map_err(|e| e.to_string())
}

/// Solo adentro de la carpeta de programas.
fn ruta_de(nombre: &str) -> Result<PathBuf, String> {
    let limpio = archivo(nombre).filter(|n| n == nombre).ok_or(t("error.leer"))?;
    Ok(carpeta()?.join(format!("{limpio}.txt")))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_nombre_sirve_de_archivo() {
        for (nombre, queda) in [
            ("Sábado 2 de enero", Some("Sábado 2 de enero")),
            ("Culto 9:00 / mañana", Some("Culto 9 00 mañana")),
            ("../../fuera", Some("fuera")),
            ("nul", Some("_nul")),
            ("Com1.x", Some("_Com1.x")),
            (" . ", None),
            ("", None),
        ] {
            assert_eq!(archivo(nombre).as_deref(), queda, "{nombre}");
        }
        assert!(ruta_de("../secreto").is_err());
    }

    #[test]
    fn los_del_mismo_dia() {
        for (n, si) in
            [("2027-01-02", true), ("2027-01-02 (3)", true), ("2027-01-02 jóvenes", false), ("2027-01-0", false)]
        {
            assert_eq!(es_del_dia(n, "2027-01-02"), si, "{n}");
        }
    }
}
