//! Dónde queda lo que se baja, y qué hay ahí.

use crate::{medios, reloj};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use versebeam_core::semana::Bajado;

/// Más archivos que estos no se miran: la carpeta es otra cosa.
const MAX_ARCHIVOS: usize = 5_000;
/// Lo que cambió recién todavía se está copiando.
const QUIETO: Duration = Duration::from_secs(3);

/// La carpeta de descargas de quien usa la computadora.
pub fn descargas() -> Option<PathBuf> {
    // Las pruebas ponen la suya.
    std::env::var_os("VERSEBEAM_DESCARGAS").map(PathBuf::from).or_else(dirs::download_dir)
}

/// Los videos, audios, imágenes y PDF de la carpeta. No entra en las de
/// adentro ni abre ningún archivo.
pub fn mirar(carpeta: &Path) -> Vec<Bajado> {
    let Ok(lista) = std::fs::read_dir(carpeta) else { return Vec::new() };
    let ahora = SystemTime::now();
    let bajado = |f: std::fs::DirEntry| {
        let medio = medios::medio(&f.path())?;
        let m = f.metadata().ok().filter(|m| m.is_file() && m.len() > 0)?;
        let cambio = m.modified().ok()?;
        let quieto = ahora.duration_since(cambio).map_or(true, |x| x > QUIETO);
        quieto.then_some(Bajado { medio, dia: reloj::dia_de(cambio)? })
    };
    lista.flatten().take(MAX_ARCHIVOS).filter_map(bajado).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn mira_lo_que_se_puede_proyectar_y_ya_termino_de_bajar() {
        let dir = std::env::temp_dir().join(format!("versebeam-semana-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("adentro")).unwrap();
        let viejo = SystemTime::now() - Duration::from_secs(60);
        for (nombre, datos, cuando) in [
            ("Informativo.mp4", "x", viejo),
            ("a medias.mp4.crdownload", "x", viejo),
            ("vacio.mp4", "", viejo),
            ("notas.txt", "x", viejo),
            ("recien.mp4", "x", SystemTime::now()),
            ("adentro/otro.mp4", "x", viejo),
        ] {
            let r = dir.join(nombre);
            std::fs::write(&r, datos).unwrap();
            std::fs::File::options().write(true).open(&r).unwrap().set_modified(cuando).unwrap();
        }
        let hay = mirar(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        let nombres: Vec<_> = hay.iter().map(|b| b.medio.titulo.as_str()).collect();
        assert_eq!(nombres, ["Informativo"]);
        assert!(hay[0].dia > 20_000);
        assert_eq!(mirar(Path::new("/no/existe")), []);
    }
}
