//! Los videos, audios, imágenes y PDF que eligió el operador. Las páginas los
//! piden por un número: nunca ven ni nombran una ruta.

use std::collections::HashMap;
use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::Path;
use versebeam_core::programa::{Clase, Medio, nombrar};
use versebeam_core::textos::tf;

/// Lo que se manda de una vez de un archivo grande.
const TROZO: u64 = 1_000 * 1024;

fn extension(r: &Path) -> String {
    r.extension().map(|x| x.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()
}

/// No son de la iglesia: «._005.mp3» lo deja una Mac al copiar a una memoria,
/// y «~$005.pptx», un Office abierto.
pub fn oculto(r: &Path) -> bool {
    r.file_name().is_some_and(|n| {
        let n = n.to_string_lossy();
        n.starts_with('.') || n.starts_with("~$")
    })
}

pub fn clase(r: &Path) -> Option<Clase> {
    Clase::de_archivo(&r.to_string_lossy())
}

/// Un archivo elegido, con su nombre como título.
pub fn medio(r: &Path) -> Option<Medio> {
    if oculto(r) {
        return None;
    }
    let titulo = r.file_stem()?.to_string_lossy().replace('_', " ").trim().to_owned();
    Some(Medio { clase: clase(r)?, titulo, ruta: r.to_string_lossy().into_owned(), segundos: None })
}

/// En qué hay que guardar un archivo que no se puede mostrar.
fn consejo(r: &Path) -> &'static str {
    if r.is_dir() {
        return "medio.carpeta";
    }
    match &*extension(r) {
        "ppt" | "pptx" | "pps" | "ppsx" | "pptm" | "odp" | "key" | "doc" | "docx" | "odt" | "rtf" | "txt" | "pages"
        | "pub" | "xls" | "xlsx" => "medio.a_pdf",
        "avi" | "mkv" | "wmv" | "flv" | "mpg" | "mpeg" | "vob" | "3gp" | "ts" | "mts" | "m2ts" | "ogv" | "divx" => {
            "medio.a_mp4"
        }
        "wma" | "aif" | "aiff" | "amr" | "opus" | "oga" | "mid" | "midi" | "mp2" | "ac3" => "medio.a_mp3",
        "heic" | "heif" | "tif" | "tiff" | "avif" | "svg" | "psd" | "raw" => "medio.a_jpg",
        _ => "medio.no_se_muestra",
    }
}

/// Lo que se puede agregar, y de lo que no, cuál es y qué hacer.
pub fn separar(rutas: &[std::path::PathBuf]) -> (Vec<Medio>, Option<String>) {
    let mut sirven = Vec::new();
    let mut no: Vec<(&str, Vec<String>)> = Vec::new();
    // Los que deja una Mac al lado de cada archivo no se nombran: nadie los ve.
    for r in rutas.iter().filter(|r| !oculto(r) || rutas.len() == 1) {
        match medio(r).filter(|_| !r.is_dir()) {
            Some(m) => sirven.push(m),
            None => {
                let (que, nombre) = (consejo(r), r.file_name().unwrap_or_default().to_string_lossy().into_owned());
                match no.iter_mut().find(|(q, _)| *q == que) {
                    Some((_, n)) => n.push(nombre),
                    None => no.push((que, vec![nombre])),
                }
            }
        }
    }
    let dicen = no.iter().map(|(que, n)| tf(que, &[&nombrar(&n.iter().map(|x| &**x).collect::<Vec<_>>())]));
    let dice = dicen.collect::<Vec<_>>().join(" ");
    (sirven, (!dice.is_empty()).then(|| tf("medio.no_se_agrego", &[&dice])))
}

fn tipo(r: &Path) -> &'static str {
    match &*extension(r) {
        "mp4" | "m4v" => "video/mp4",
        "mov" => "video/quicktime",
        "webm" => "video/webm",
        "mp3" => "audio/mpeg",
        "m4a" | "aac" => "audio/mp4",
        "wav" => "audio/wav",
        "ogg" | "oga" | "opus" => "audio/ogg",
        "flac" => "audio/flac",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    }
}

/// Algo que una página puede pedir.
#[derive(Clone, Debug)]
pub enum Fuente {
    Archivo(std::path::PathBuf),
    /// Algo armado acá: el logo, un fondo, la música de un himno del programa.
    Datos(&'static str, std::sync::Arc<Vec<u8>>),
}

/// Los números con que las páginas piden cada cosa.
#[derive(Default)]
pub struct Tabla {
    archivos: HashMap<String, u64>,
    fuentes: HashMap<String, Fuente>,
}

impl Tabla {
    /// El número de un archivo: el mismo cada vez.
    /// La música de los himnos del programa se arma la primera vez.
    pub fn de_archivo(&mut self, ruta: &str) -> String {
        let nuevo = self.archivos.len() as u64;
        let n = *self.archivos.entry(ruta.to_owned()).or_insert(nuevo);
        let id = format!("a{n}");
        self.fuentes.entry(id.clone()).or_insert_with(|| match versebeam_core::clasicos::mp3(ruta) {
            Some(m) => Fuente::Datos("audio/mpeg", std::sync::Arc::new(m)),
            None => Fuente::Archivo(ruta.into()),
        });
        id
    }

    pub fn tiene(&self, id: &str) -> bool {
        self.fuentes.contains_key(id)
    }

    pub fn poner(&mut self, id: &str, tipo: &'static str, datos: Vec<u8>) {
        self.fuentes.insert(id.to_owned(), Fuente::Datos(tipo, std::sync::Arc::new(datos)));
    }

    pub fn sacar(&mut self, id: &str) {
        self.fuentes.remove(id);
    }

    pub fn fuente(&self, id: &str) -> Option<Fuente> {
        self.fuentes.get(id).cloned()
    }
}

/// Una respuesta HTTP, para el protocolo de la app.
#[derive(Debug, PartialEq, Eq)]
pub struct Respuesta {
    pub estado: u16,
    pub tipo: &'static str,
    /// `Content-Range`, si es una parte.
    pub rango: Option<String>,
    pub cuerpo: Vec<u8>,
}

impl Respuesta {
    pub fn no_esta() -> Self {
        Self { estado: 404, tipo: "text/plain", rango: None, cuerpo: Vec::new() }
    }
}

/// `bytes=100-` o `bytes=100-199` o `bytes=-50`: desde y hasta, incluidos.
fn rango(pedido: &str, total: u64) -> Option<(u64, u64)> {
    let (desde, hasta) = pedido.trim().strip_prefix("bytes=")?.split(',').next()?.split_once('-')?;
    let (desde, hasta) = match (desde.trim(), hasta.trim()) {
        ("", n) => (total.saturating_sub(n.parse().ok().filter(|n| *n > 0)?), total.checked_sub(1)?),
        (d, "") => (d.parse().ok()?, total.checked_sub(1)?),
        (d, h) => (d.parse().ok()?, h.parse::<u64>().ok()?.min(total.checked_sub(1)?)),
    };
    (desde <= hasta && desde < total).then_some((desde, hasta))
}

/// Sin `Range` no se puede mover la música a otro punto.
fn de_datos(tipo: &'static str, d: &[u8], pedido: Option<&str>) -> Respuesta {
    let total = d.len() as u64;
    let Some((desde, hasta)) = pedido.and_then(|p| rango(p, total)) else {
        return Respuesta { estado: 200, tipo, rango: None, cuerpo: d.to_vec() };
    };
    let cuerpo = d.get(desde as usize..=hasta as usize).unwrap_or_default().to_vec();
    Respuesta { estado: 206, tipo, rango: Some(format!("bytes {desde}-{hasta}/{total}")), cuerpo }
}

/// Lee lo pedido. Con `Range`, de a un trozo por vez: un video entero no entra
/// en la memoria. Sin `Range` va entero (las páginas lo piden solo con fotos).
pub fn servir(f: &Fuente, pedido: Option<&str>) -> Respuesta {
    let (tipo, total) = match f {
        Fuente::Datos(tipo, d) => return de_datos(tipo, d, pedido),
        Fuente::Archivo(r) => match std::fs::metadata(r) {
            Ok(m) if m.is_file() => (tipo(r), m.len()),
            _ => return Respuesta::no_esta(),
        },
    };
    let Fuente::Archivo(ruta) = f else { return Respuesta::no_esta() };
    let entero = pedido.is_none();
    let (desde, hasta) = match pedido {
        None => (0, total.saturating_sub(1)),
        Some(p) => match rango(p, total) {
            Some((d, h)) => (d, h.min(d + TROZO - 1)),
            None => {
                return Respuesta { estado: 416, tipo, rango: Some(format!("bytes */{total}")), cuerpo: Vec::new() };
            }
        },
    };
    let cuanto = if total == 0 { 0 } else { hasta - desde + 1 };
    let leer = || {
        let mut a = std::fs::File::open(ruta)?;
        a.seek(SeekFrom::Start(desde))?;
        let mut cuerpo = Vec::with_capacity(cuanto as usize);
        a.take(cuanto).read_to_end(&mut cuerpo)?;
        std::io::Result::Ok(cuerpo)
    };
    match leer() {
        Ok(cuerpo) if entero => Respuesta { estado: 200, tipo, rango: None, cuerpo },
        Ok(cuerpo) => Respuesta { estado: 206, tipo, rango: Some(format!("bytes {desde}-{hasta}/{total}")), cuerpo },
        Err(_) => Respuesta::no_esta(),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn los_rangos() {
        for (pedido, esperado) in [
            ("bytes=0-", Some((0, 999))),
            ("bytes=100-199", Some((100, 199))),
            ("bytes=-50", Some((950, 999))),
            ("bytes=900-5000", Some((900, 999))),
            ("bytes=-5000", Some((0, 999))),
            ("bytes=1000-", None),
            ("bytes=5-2", None),
            ("bytes=-0", None),
            ("otra cosa", None),
        ] {
            assert_eq!(rango(pedido, 1000), esperado, "{pedido}");
        }
        assert_eq!(rango("bytes=0-", 0), None);
    }

    #[test]
    fn un_archivo_se_sirve_por_partes_y_solo_por_su_numero() {
        let dir = std::env::temp_dir().join(format!("versebeam-medios-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ruta = dir.join("canción 1.mp4");
        let datos: Vec<u8> = (0..3_000_000u32).map(|i| i as u8).collect();
        std::fs::write(&ruta, &datos).unwrap();
        let mut t = Tabla::default();
        let id = t.de_archivo(ruta.to_str().unwrap());
        assert_eq!(id, t.de_archivo(ruta.to_str().unwrap()));
        assert!(t.fuente(ruta.to_str().unwrap()).is_none(), "una ruta no es un número");
        let f = t.fuente(&id).unwrap();
        let r = servir(&f, Some("bytes=1000-"));
        assert_eq!((r.estado, r.tipo, r.cuerpo.len()), (206, "video/mp4", TROZO as usize));
        assert_eq!(r.rango.unwrap(), format!("bytes 1000-{}/3000000", 1000 + TROZO - 1));
        assert_eq!(r.cuerpo[..], datos[1000..1000 + TROZO as usize]);
        assert_eq!(servir(&f, Some("bytes=9999999-")).estado, 416);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(servir(&f, None).estado, 404, "el archivo ya no está");
    }
}
