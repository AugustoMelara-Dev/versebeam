//! `cargo xtask laminas`: de `laminas/laminas.toml` a `laminas/img/*.jpg`.
//!
//! Baja cada grabado (una vez: queda en `target/laminas/fuentes`), lo recorta,
//! lo pasa a gris cálido sobre el fondo de la proyección, lo funde hacia la
//! izquierda y lo oscurece donde puede caer una letra, para que el texto tenga
//! contraste 7:1 o más. La app solo dibuja la imagen que sale.

use image::{GrayImage, ImageBuffer, Rgb, RgbImage, imageops};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use versebeam_core::maqueta::Estilo;

type Res<T> = Result<T, String>;

#[derive(Deserialize)]
pub struct Archivo {
    pub lamina: Vec<Lamina>,
}

#[derive(Deserialize)]
pub struct Lamina {
    pub id: String,
    pub titulo: String,
    pub autor: String,
    pub publicado: u16,
    pub fuente: String,
    pub archivo: String,
    /// Ancho de la miniatura que se baja (las páginas escaneadas necesitan más).
    #[serde(default = "ancho_normal")]
    pub miniatura: u32,
    pub licencia: String,
    pub encuadre: [f32; 4],
    pub caras_desde: f32,
    pub aureola: bool,
    pub usos: Vec<String>,
}

/// Alto de cada lámina procesada: el de una pantalla de 1080 líneas.
pub const ALTO: u32 = 1080;
/// Fondo de la proyección y color del texto (DESIGN.md).
pub const FONDO: [u8; 3] = [0x05, 0x09, 0x0d];
pub const TEXTO: [u8; 3] = [0xf3, 0xf1, 0xec];
/// El blanco del grabado: un gris cálido.
const CALIDO: [f32; 3] = [214.0, 205.0, 190.0];
/// Contraste que se busca al oscurecer (la prueba exige 7).
const CONTRASTE: f32 = 7.4;
/// Pantallas donde se calcula hasta dónde puede llegar el texto.
pub const PANTALLAS: [(u32, u32); 9] = [
    (1920, 1080),
    (1366, 768),
    (1024, 768),
    (1280, 1024),
    (1280, 800),
    (1440, 900),
    (1600, 900),
    (1280, 720),
    (800, 600),
];

fn ancho_normal() -> u32 {
    1920
}

pub fn leer(raiz: &Path) -> Res<Archivo> {
    let t = std::fs::read_to_string(raiz.join("laminas/laminas.toml")).map_err(|e| e.to_string())?;
    toml::from_str(&t).map_err(|e| e.to_string())
}

/// Fundido hacia la izquierda: opacidad de la lámina en `u` (0 a la izquierda, 1 a la derecha).
pub fn fundido(u: f32) -> f32 {
    const P: [(f32, f32); 5] = [(0.0, 0.0), (0.14, 0.1), (0.38, 0.42), (0.70, 0.9), (1.0, 1.0)];
    let u = u.clamp(0.0, 1.0);
    let i = P.windows(2).position(|w| u <= w[1].0).unwrap_or(P.len() - 2);
    let ((u0, a0), (u1, a1)) = (P[i], P[i + 1]);
    (a0 + (a1 - a0) * (u - u0) / (u1 - u0)) * 0.92
}

/// Luminancia relativa (WCAG) de un color sRGB.
pub fn luminancia(c: [f32; 3]) -> f32 {
    let f = |v: f32| {
        let v = v / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
}

pub fn contraste(a: f32, b: f32) -> f32 {
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Hasta qué fracción del ancho de una lámina de aspecto `a` puede llegar el texto.
pub fn hasta_texto(a: f32) -> f32 {
    let e = Estilo::default();
    PANTALLAS
        .iter()
        .map(|&(w, h)| {
            let (w, h) = (w as f32, h as f32);
            let (_, der, _, _) = e.caja(w, h, true);
            (der - (w - a * h)) / (a * h)
        })
        .fold(0.0, f32::max)
        + 0.01
}

fn mezclar(l: f32, alfa: f32) -> [f32; 3] {
    std::array::from_fn(|k| {
        let c = FONDO[k] as f32 + (CALIDO[k] - FONDO[k] as f32) * l;
        FONDO[k] as f32 + (c - FONDO[k] as f32) * alfa
    })
}

fn bajar(l: &Lamina, cache: &Path) -> Res<Vec<u8>> {
    let ext = l.archivo.rsplit('.').next().unwrap_or("jpg").to_lowercase();
    let f = cache.join(format!("{}.{ext}", l.id));
    if let Ok(b) = std::fs::read(&f) {
        return Ok(b);
    }
    println!("  bajando {}", l.archivo);
    // curl viene con Windows 10+ y macOS; Wikimedia rechaza otros clientes.
    std::fs::create_dir_all(cache).map_err(|e| e.to_string())?;
    let parcial = f.with_extension("parcial");
    // Si el original es más angosto que la miniatura, Wikimedia no la hace: se baja el original.
    let mut ok = false;
    for url in [miniatura(&l.archivo, l.miniatura), l.archivo.clone()] {
        ok = std::process::Command::new("curl")
            .args(["--fail", "--silent", "--show-error", "--location", "--retry", "5", "--retry-delay", "20"])
            .args(["--user-agent", "engraving-fetch/0.1 (public-domain image download)", "--output"])
            .arg(&parcial)
            .arg(&url)
            .status()
            .map_err(|e| format!("no se pudo correr curl: {e}"))?
            .success();
        std::thread::sleep(std::time::Duration::from_secs(2));
        if ok {
            break;
        }
    }
    if !ok {
        return Err(format!("{}: no se pudo bajar {}", l.id, l.archivo));
    }
    std::fs::rename(&parcial, &f).map_err(|e| e.to_string())?;
    std::fs::read(&f).map_err(|e| e.to_string())
}
/// Wikimedia limita los originales para clientes que no son navegadores; una
/// miniatura de tamaño estándar (1920 o 3840 px de ancho) alcanza para 1080
/// de alto después del recorte.
fn miniatura(original: &str, ancho: u32) -> String {
    const BASE: &str = "https://upload.wikimedia.org/wikipedia/commons/";
    match original.strip_prefix(BASE) {
        Some(resto) => {
            let nombre = resto.rsplit('/').next().unwrap_or(resto);
            format!("{BASE}thumb/{resto}/{ancho}px-{nombre}")
        }
        None => original.to_string(),
    }
}

/// El recorte en gris, al alto final.
fn recorte(l: &Lamina, bytes: &[u8]) -> Res<GrayImage> {
    let img = image::load_from_memory(bytes).map_err(|e| format!("{}: {e}", l.id))?.to_luma8();
    let (w, h) = (img.width() as f32, img.height() as f32);
    let [x0, y0, x1, y1] = l.encuadre;
    let (px, py) = ((x0 * w) as u32, (y0 * h) as u32);
    let (pw, ph) = (((x1 - x0) * w) as u32, ((y1 - y0) * h) as u32);
    let r = imageops::crop_imm(&img, px, py, pw, ph).to_image();
    let ancho = (ALTO as f32 * pw as f32 / ph as f32).round() as u32;
    Ok(imageops::resize(&r, ancho, ALTO, imageops::FilterType::Lanczos3))
}

/// Normaliza los grises: el 0,5 % más oscuro es negro y el 0,3 % más claro, blanco.
fn niveles(g: &GrayImage) -> Vec<f32> {
    let mut hist = [0usize; 256];
    for p in g.pixels() {
        hist[p[0] as usize] += 1;
    }
    let total = g.pixels().len();
    let corte = |frac: f32| {
        let mut acc = 0;
        for (v, n) in hist.iter().enumerate() {
            acc += n;
            if acc as f32 >= frac * total as f32 {
                return v as f32;
            }
        }
        255.0
    };
    let (lo, hi) = (corte(0.005), corte(0.997).max(corte(0.005) + 1.0));
    g.pixels().map(|p| ((p[0] as f32 - lo) / (hi - lo)).clamp(0.0, 1.0)).collect()
}

pub struct Hecha {
    pub id: String,
    pub jpg: Vec<u8>,
    pub ancho: u32,
    pub ganancia_min: f32,
    pub hasta_texto: f32,
    pub recorte: GrayImage,
    /// Contraste del texto contra lo más claro de la zona donde puede caer, ya en JPEG.
    pub contraste: f32,
}

pub fn procesar(l: &Lamina, bytes: &[u8]) -> Res<Hecha> {
    let g = recorte(l, bytes)?;
    let (w, h) = (g.width(), g.height());
    let niv = niveles(&g);
    let a = w as f32 / h as f32;
    let hasta = hasta_texto(a);
    let limite = (luminancia(TEXTO.map(f32::from)) + 0.05) / CONTRASTE - 0.05;
    // Lo más claro de cada columna, ya fundido.
    let mut maximo = vec![0f32; w as usize];
    for y in 0..h {
        for x in 0..w {
            let v = niv[(y * w + x) as usize];
            maximo[x as usize] = maximo[x as usize].max(v);
        }
    }
    // Ganancia por columna para que nada pase del límite donde puede haber texto.
    let mut ganancia: Vec<f32> = (0..w)
        .map(|x| {
            let u = (x as f32 + 0.5) / w as f32;
            if u > hasta {
                return 1.0;
            }
            let alfa = fundido(u);
            let (mut lo, mut hi) = (0.0f32, 1.0f32);
            if luminancia(mezclar(maximo[x as usize], alfa)) <= limite {
                return 1.0;
            }
            for _ in 0..30 {
                let m = (lo + hi) / 2.0;
                if luminancia(mezclar(maximo[x as usize], alfa * m)) <= limite { lo = m } else { hi = m }
            }
            lo
        })
        .collect();
    // Que no baje y vuelva a subir: de derecha a izquierda, nunca más que a la
    // derecha (lo hace `suavizar`).
    // Pasado el texto, sube suave hasta 1 (sin costura vertical).
    let borde = ((hasta * w as f32) as usize).min(w as usize - 1);
    let suavizar = |ganancia: &mut Vec<f32>| {
        for x in (0..w as usize - 1).rev() {
            ganancia[x] = ganancia[x].min(ganancia[x + 1]);
        }
        let g_borde = ganancia[borde];
        let rampa = 0.15 * w as f32;
        for (x, g) in ganancia.iter_mut().enumerate().skip(borde) {
            let t = ((x - borde) as f32 / rampa).clamp(0.0, 1.0);
            *g = g_borde + (1.0 - g_borde) * t * t * (3.0 - 2.0 * t);
        }
    };
    suavizar(&mut ganancia);
    // El JPEG deja un halo en las rayas finas del grabado que aclara algunos
    // píxeles: se mide la imagen ya comprimida y se oscurece otra vez cada
    // columna que se pase, hasta que ninguna pase.
    let mut vueltas = 0;
    let (jpg, mas_claro) = loop {
        let final_: RgbImage = ImageBuffer::from_fn(w, h, |x, y| {
            let u = (x as f32 + 0.5) / w as f32;
            let c = mezclar(niv[(y * w + x) as usize], fundido(u) * ganancia[x as usize]);
            Rgb(c.map(|v| v.round().clamp(0.0, 255.0) as u8))
        });
        let mut jpg = Vec::new();
        let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, 82);
        enc.encode_image(&final_).map_err(|e| e.to_string())?;
        let leida = image::load_from_memory(&jpg).map_err(|e| e.to_string())?.to_rgb8();
        let mut maximo = vec![0f32; w as usize];
        for (x, _, p) in leida.enumerate_pixels() {
            let m = &mut maximo[x as usize];
            *m = m.max(luminancia(p.0.map(f32::from)));
        }
        let mut cambio = false;
        for x in 0..=borde {
            if maximo[x] > limite {
                // La luminancia crece más o menos con el cuadrado de la ganancia.
                ganancia[x] *= ((limite + 0.05) / (maximo[x] + 0.05)).sqrt().min(0.97);
                cambio = true;
            }
        }
        if !cambio {
            break (jpg, maximo[..=borde].iter().copied().fold(0.0, f32::max));
        }
        vueltas += 1;
        if vueltas > 30 {
            return Err(format!("{}: no se pudo oscurecer lo bastante", l.id));
        }
        suavizar(&mut ganancia);
    };
    let ganancia_min = ganancia.iter().copied().fold(1.0, f32::min);
    let contraste = contraste(luminancia(TEXTO.map(f32::from)), mas_claro);
    Ok(Hecha { id: l.id.clone(), jpg, ancho: w, ganancia_min, hasta_texto: hasta, recorte: g, contraste })
}

/// Hoja de contacto para revisar los recortes: en rojo, `caras_desde`; en azul,
/// hasta dónde puede llegar el texto.
fn hoja(hechas: &[(Hecha, f32)], salida: &Path) -> Res<()> {
    const ALTO_MINI: u32 = 300;
    let por_fila = 8;
    let ancho_celda = 320;
    let filas = hechas.len().div_ceil(por_fila) as u32;
    let mut h = RgbImage::from_pixel(por_fila as u32 * ancho_celda, filas * (ALTO_MINI + 10), Rgb([255, 255, 255]));
    for (i, (hecha, caras)) in hechas.iter().enumerate() {
        let w = (hecha.recorte.width() * ALTO_MINI / hecha.recorte.height()).min(ancho_celda - 10);
        let m = imageops::resize(&hecha.recorte, w, ALTO_MINI, imageops::FilterType::Triangle);
        let (ox, oy) = ((i % por_fila) as u32 * ancho_celda, (i / por_fila) as u32 * (ALTO_MINI + 10));
        for (x, y, p) in m.enumerate_pixels() {
            h.put_pixel(ox + x, oy + y, Rgb([p[0]; 3]));
        }
        let linea = |h: &mut RgbImage, u: f32, c: [u8; 3]| {
            let x = ox + ((u * w as f32) as u32).min(w - 1);
            for y in 0..ALTO_MINI {
                h.put_pixel(x, oy + y, Rgb(c));
            }
        };
        linea(&mut h, *caras, [230, 30, 30]);
        linea(&mut h, hecha.hasta_texto, [30, 80, 230]);
    }
    h.save(salida).map_err(|e| e.to_string())
}

pub fn correr(raiz: &Path, solo: Option<&str>) -> Res<()> {
    let archivo = leer(raiz)?;
    let cache = raiz.join("target/laminas/fuentes");
    let destino = raiz.join("laminas/img");
    std::fs::create_dir_all(&destino).map_err(|e| e.to_string())?;
    // Lo que ya no está en la lista sale de laminas/img.
    if solo.is_none() {
        for f in std::fs::read_dir(&destino).map_err(|e| e.to_string())?.flatten() {
            let nombre = f.file_name().to_string_lossy().into_owned();
            if !archivo.lamina.iter().any(|l| format!("{}.jpg", l.id) == nombre) {
                std::fs::remove_file(f.path()).map_err(|e| e.to_string())?;
            }
        }
    }
    let mut hechas = Vec::new();
    let mut total = 0;
    for l in archivo.lamina.iter().filter(|l| solo.is_none_or(|s| s == l.id)) {
        let bytes = bajar(l, &cache)?;
        let h = procesar(l, &bytes)?;
        std::fs::write(destino.join(format!("{}.jpg", l.id)), &h.jpg).map_err(|e| e.to_string())?;
        // El recorte sin tratar, para revisar a ojo dónde hay caras.
        let recortes = raiz.join("target/laminas/recortes");
        std::fs::create_dir_all(&recortes).map_err(|e| e.to_string())?;
        h.recorte.save(recortes.join(format!("{}.png", l.id))).map_err(|e| e.to_string())?;
        total += h.jpg.len();
        println!(
            "{:<18} {:>4}x{ALTO} {:>4} KB  oscurecida hasta {:>3.0} %  contraste {:.1}:1  texto hasta {:.2}  caras desde {:.2}{}",
            h.id,
            h.ancho,
            h.jpg.len() / 1024,
            (1.0 - h.ganancia_min) * 100.0,
            h.contraste,
            h.hasta_texto,
            l.caras_desde,
            if l.aureola { "  (aureola)" } else { "" }
        );
        hechas.push((h, l.caras_desde));
    }
    if solo.is_none() {
        std::fs::write(raiz.join("laminas/CREDITOS.md"), creditos(&archivo)).map_err(|e| e.to_string())?;
    }
    let hojas = raiz.join("target/laminas");
    for (n, trozo) in hechas.chunks(24).enumerate() {
        hoja(trozo, &hojas.join(format!("hoja-{n}.png")))?;
    }
    println!("{} láminas, {:.1} MB. Hojas en {}", hechas.len(), total as f64 / 1048576.0, hojas.display());
    Ok(())
}

/// Lista de procedencia de cada lámina, para leer sin abrir el TOML.
fn creditos(archivo: &Archivo) -> String {
    let mut t = String::from(
        "# Láminas\n\nGrabados del siglo XIX en dominio público. Este archivo lo escribe \
         `cargo xtask laminas` a partir de `laminas.toml`; no se edita a mano.\n\n\
         | Lámina | Autor | Año | Dónde se usa | Licencia | Fuente |\n|---|---|---|---|---|---|\n",
    );
    for l in &archivo.lamina {
        let aureola = if l.aureola { " (con aureola)" } else { "" };
        t.push_str(&format!(
            "| {}{aureola} | {} | {} | {} | {} | [ver]({}) |\n",
            l.titulo,
            l.autor,
            l.publicado,
            l.usos.join(", "),
            l.licencia,
            l.fuente
        ));
    }
    t
}

pub fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().map(Path::to_path_buf).unwrap_or_default()
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use image::Luma;

    #[test]
    fn el_fundido_sube_de_cero_a_casi_uno() {
        assert_eq!(fundido(0.0), 0.0);
        assert!((fundido(1.0) - 0.92).abs() < 1e-6);
        assert!((0..100).all(|i| fundido(i as f32 / 100.0) <= fundido((i + 1) as f32 / 100.0)));
    }

    #[test]
    fn contraste_de_blanco_y_negro_es_21() {
        assert!((contraste(luminancia([255.0; 3]), luminancia([0.0; 3])) - 21.0).abs() < 0.01);
    }

    #[test]
    fn la_lamina_mas_ancha_deja_la_mitad_sin_texto() {
        assert!(hasta_texto(1.0) <= 0.5, "{}", hasta_texto(1.0));
    }

    #[test]
    fn niveles_estira_los_grises() {
        let g = ImageBuffer::from_fn(10, 10, |x, _| Luma([50 + x as u8 * 10]));
        let n = niveles(&g);
        assert_eq!(n.iter().copied().fold(1.0, f32::min), 0.0);
        assert_eq!(n.iter().copied().fold(0.0, f32::max), 1.0);
    }
}
