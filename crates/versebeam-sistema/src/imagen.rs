//! Imágenes que elige el operador: el logo de la iglesia y el fondo propio.
//! El formato se mira por dentro, no por el nombre del archivo.

use image::{DynamicImage, ImageDecoder, ImageReader, Limits, RgbaImage, imageops::FilterType};
use std::borrow::Cow;
use std::io::{Cursor, Read as _};
use std::path::{Path, PathBuf};
use versebeam_core::color::{self, Rgb};
use versebeam_core::iglesia::{self, Placa};
use versebeam_core::textos::t;

/// Los formatos que se entienden, para el diálogo de elegir.
pub const EXTENSIONES: [&str; 11] = ["png", "jpg", "jpeg", "svg", "svgz", "webp", "gif", "bmp", "ico", "tif", "tiff"];
/// Un SVG no trae tamaño de verdad: se dibuja a este alto.
const ALTO_SVG: f32 = 512.0;
/// El logo no necesita más: en 4K la portada le da 324 px de alto.
const LOGO_MAX: (u32, u32) = (2048, 1024);
/// Más que esto (unos 100 megapíxeles) no se abre: pediría gigas de memoria.
const PIXELES_MAX: u64 = 100_000_000;
/// Un SVG sin comprimir, como mucho: uno de pocos KB puede inflarse a gigas.
const SVG_MAX: u64 = 16 << 20;
/// Diferencia por canal que todavía es «el mismo color» (el JPEG ensucia).
const PARECIDO: u8 = 14;

/// ¿Es un SVG (o un SVG comprimido)? Se mira cómo empieza.
pub fn es_svg(datos: &[u8]) -> bool {
    let datos = datos.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(datos);
    let inicio = datos.iter().position(|b| !b.is_ascii_whitespace()).map_or(&[][..], |i| &datos[i..]);
    inicio.starts_with(b"<") || datos.starts_with(&[0x1F, 0x8B])
}

/// Abre una imagen como RGBA, derecha. El error es una frase para el operador.
pub fn abrir(datos: &[u8]) -> Result<RgbaImage, &'static str> {
    if es_svg(datos) {
        return abrir_svg(datos).ok_or(t("error.imagen_rota"));
    }
    if datos.get(4..8) == Some(b"ftyp") {
        return Err(t("error.imagen_heic"));
    }
    if datos.starts_with(b"%PDF") {
        return Err(t("error.imagen_pdf"));
    }
    let mut lector = ImageReader::new(Cursor::new(datos)).with_guessed_format().map_err(|_| t("error.imagen_rota"))?;
    if lector.format().is_none() {
        return Err(t("error.imagen_formato"));
    }
    let mut limites = Limits::default();
    limites.max_alloc = Some(PIXELES_MAX * 8);
    lector.limits(limites);
    let mut d = lector.into_decoder().map_err(|_| t("error.imagen_rota"))?;
    let (w, h) = d.dimensions();
    if w == 0 || h == 0 {
        return Err(t("error.imagen_rota"));
    }
    if u64::from(w) * u64::from(h) > PIXELES_MAX {
        return Err(t("error.imagen_enorme"));
    }
    let giro = d.orientation();
    let mut img = DynamicImage::from_decoder(d).map_err(|_| t("error.imagen_rota"))?;
    if let Ok(giro) = giro {
        img.apply_orientation(giro);
    }
    Ok(img.into_rgba8())
}

fn sin_comprimir(datos: &[u8]) -> Option<Cow<'_, [u8]>> {
    if !datos.starts_with(&[0x1F, 0x8B]) {
        return Some(Cow::Borrowed(datos));
    }
    let mut todo = Vec::new();
    flate2::read::GzDecoder::new(datos).take(SVG_MAX + 1).read_to_end(&mut todo).ok()?;
    (todo.len() as u64 <= SVG_MAX).then_some(Cow::Owned(todo))
}

/// Qué imágenes trae un SVG: las que lleva adentro, si no son enormes. Las que
/// nombra por su ruta no se abren: sería leer otro archivo de la computadora.
fn imagenes_del_svg() -> resvg::usvg::ImageHrefResolver<'static> {
    use resvg::usvg::ImageHrefResolver;
    let de_adentro = ImageHrefResolver::default_data_resolver();
    ImageHrefResolver {
        resolve_data: Box::new(move |tipo, datos, opciones| {
            if es_svg(&datos) {
                let datos = sin_comprimir(&datos)?.into_owned();
                return de_adentro(tipo, datos.into(), opciones);
            }
            let lector = ImageReader::new(Cursor::new(&**datos)).with_guessed_format().ok()?;
            let (w, h) = lector.into_dimensions().ok()?;
            if u64::from(w) * u64::from(h) > PIXELES_MAX { None } else { de_adentro(tipo, datos, opciones) }
        }),
        resolve_string: Box::new(|_, _| None),
    }
}

fn abrir_svg(datos: &[u8]) -> Option<RgbaImage> {
    use resvg::{tiny_skia, usvg};
    let mut opciones = usvg::Options {
        font_family: "Source Sans 3".into(),
        image_href_resolver: imagenes_del_svg(),
        ..Default::default()
    };
    // Leer las fuentes de Windows tarda: solo si el logo tiene letras (o va
    // comprimido y no se sabe).
    if datos.starts_with(&[0x1F, 0x8B]) || datos.windows(5).any(|v| v == b"<text") {
        let fuentes = opciones.fontdb_mut();
        fuentes.load_system_fonts();
        for f in versebeam_core::maqueta::fuentes::TODAS {
            fuentes.load_font_data(f.to_vec());
        }
    }
    let arbol = usvg::Tree::from_data(&sin_comprimir(datos)?, &opciones).ok()?;
    let t = arbol.size();
    let escala = (ALTO_SVG / t.height()).min(LOGO_MAX.0 as f32 / t.width());
    let (w, h) = ((t.width() * escala).ceil() as u32, (t.height() * escala).ceil() as u32);
    let mut lienzo = tiny_skia::Pixmap::new(w.max(1), h.max(1))?;
    resvg::render(&arbol, tiny_skia::Transform::from_scale(escala, escala), &mut lienzo.as_mut());
    // tiny-skia guarda el color multiplicado por la opacidad; las interfaces lo quieren sin multiplicar.
    let rgba = lienzo.pixels().iter().flat_map(|p| {
        let c = p.demultiply();
        [c.red(), c.green(), c.blue(), c.alpha()]
    });
    RgbaImage::from_raw(lienzo.width(), lienzo.height(), rgba.collect())
}

/// Achica hasta que entre (nunca agranda). El color se multiplica por la
/// opacidad mientras tanto: si no, lo transparente ensucia los bordes.
pub fn achicar(img: RgbaImage, (max_w, max_h): (u32, u32)) -> RgbaImage {
    let (w, h) = img.dimensions();
    let s = (max_w as f32 / w as f32).min(max_h as f32 / h as f32);
    if s >= 1.0 {
        return img;
    }
    let mut img = img;
    let opaca = img.pixels().all(|p| p[3] == 255);
    if !opaca {
        for p in img.pixels_mut() {
            let a = u16::from(p[3]);
            for c in 0..3 {
                p[c] = ((u16::from(p[c]) * a + 127) / 255) as u8;
            }
        }
    }
    let (nw, nh) = (((w as f32 * s) as u32).max(1), ((h as f32 * s) as u32).max(1));
    let mut chica = image::imageops::resize(&img, nw, nh, FilterType::Triangle);
    if !opaca {
        for p in chica.pixels_mut().filter(|p| p[3] > 0) {
            let a = u16::from(p[3]);
            for c in 0..3 {
                p[c] = (u16::from(p[c]) * 255 / a).min(255) as u8;
            }
        }
    }
    chica
}

fn parecidos(a: &[u8; 4], b: Rgb) -> bool {
    a[3] == 255 && (0..3).all(|k| a[k].abs_diff(b[k]) <= PARECIDO)
}

/// El color liso de todo el borde, si lo tiene (un logo guardado sobre una
/// hoja blanca).
fn color_del_borde(img: &RgbaImage) -> Option<Rgb> {
    let (w, h) = img.dimensions();
    let esquina = img.get_pixel(0, 0).0;
    let c = [esquina[0], esquina[1], esquina[2]];
    let mut borde = (0..w).flat_map(|x| [(x, 0), (x, h - 1)]).chain((0..h).flat_map(|y| [(0, y), (w - 1, y)]));
    borde.all(|(x, y)| parecidos(&img.get_pixel(x, y).0, c)).then_some(c)
}

/// Quita el margen vacío: transparente, o del mismo color que todo el borde.
/// Devuelve también ese color. `None` si no hay nada que se vea.
pub fn recortar(img: RgbaImage) -> Option<(RgbaImage, Option<Rgb>)> {
    let borde = color_del_borde(&img);
    let vacio = |p: &[u8; 4]| match borde {
        Some(c) => parecidos(p, c),
        None => p[3] < 8,
    };
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
    for (x, y, p) in img.enumerate_pixels() {
        if !vacio(&p.0) {
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
        }
    }
    if x0 > x1 {
        // Todo del mismo color: un logo que es un rectángulo. Transparente
        // entero, no hay logo.
        return borde.map(|_| (img, None));
    }
    let recorte = image::imageops::crop_imm(&img, x0, y0, x1 - x0 + 1, y1 - y0 + 1).to_image();
    Some((recorte, borde))
}

/// Más de 10 a 1 sería una raya y su placa pediría cientos de megas: se
/// centra en un marco vacío de 10 a 1.
pub fn enmarcar(img: RgbaImage) -> RgbaImage {
    let (w, h) = img.dimensions();
    let (mw, mh) = (w.max(h.div_ceil(10)), h.max(w.div_ceil(10)));
    if (mw, mh) == (w, h) {
        return img;
    }
    let mut marco = RgbaImage::new(mw, mh);
    image::imageops::replace(&mut marco, &img, i64::from((mw - w) / 2), i64::from((mh - h) / 2));
    marco
}

/// Lo que se guarda de un logo: el SVG tal cual y lo demás en PNG, derecho y
/// de un tamaño razonable. Devuelve los datos y su extensión.
pub fn para_guardar(datos: Vec<u8>) -> Result<(Vec<u8>, &'static str), &'static str> {
    // Se arma entero antes: si no sirve, se sabe ahora.
    let img = abrir(&datos)?;
    if es_svg(&datos) {
        return if recortar(img).is_some() { Ok((datos, "svg")) } else { Err(t("error.logo_vacio")) };
    }
    if recortar(img.clone()).is_none() {
        return Err(t("error.logo_vacio"));
    }
    let img = achicar(img, LOGO_MAX);
    let mut png = Cursor::new(Vec::new());
    img.write_to(&mut png, image::ImageFormat::Png).map_err(|_| t("error.imagen_rota"))?;
    Ok((png.into_inner(), "png"))
}

/// El logo de la iglesia, ya leído y recortado.
#[derive(Debug, Clone)]
pub struct LogoLeido {
    pub imagen: RgbaImage,
    pub ruta: PathBuf,
    /// El logo venía sobre una hoja de color: el color de esa hoja.
    pub hoja: Option<Rgb>,
    /// Copia chica, para decidir la placa.
    pub chico: RgbaImage,
}

/// Margen de la placa alrededor del logo, en fracción del alto del logo.
pub const MARGEN_PLACA: f32 = 0.14;

impl LogoLeido {
    pub fn leer(ruta: PathBuf) -> Option<Self> {
        let datos = std::fs::read(&ruta).ok()?;
        Self::de(&datos, ruta).ok()
    }

    pub fn de(datos: &[u8], ruta: PathBuf) -> Result<Self, &'static str> {
        let (img, hoja) = recortar(abrir(datos)?).ok_or(t("error.logo_vacio"))?;
        let imagen = enmarcar(achicar(img, LOGO_MAX));
        Ok(Self { chico: achicar(imagen.clone(), (320, 320)), imagen, ruta, hoja })
    }

    /// El color de la placa que necesita sobre un fondo que va de un color a
    /// otro, si necesita alguna. Con hoja, siempre es la hoja.
    pub fn placa(&self, fondos: [Rgb; 2]) -> Option<Rgb> {
        self.hoja.or_else(|| self.elegir_placa(fondos).map(Placa::color))
    }

    /// Lo mismo sin mirar la hoja: cuál de las tres. Recorre todo el logo;
    /// conviene recordar la respuesta.
    pub fn elegir_placa(&self, fondos: [Rgb; 2]) -> Option<Placa> {
        iglesia::placa(self.chico.as_raw(), self.chico.width() as usize, &fondos)
    }
}

/// Un rectángulo redondeado del color dado, con bordes suaves.
/// `aspecto`: ancho sobre alto del logo que va encima.
pub fn dibujar_placa(aspecto: f32, color: Rgb) -> RgbaImage {
    let alto_logo = 200.0;
    let m = alto_logo * MARGEN_PLACA;
    let (w, h) = ((alto_logo * aspecto + 2.0 * m).round().max(1.0) as u32, (alto_logo + 2.0 * m).round() as u32);
    let radio = m * 0.6;
    RgbaImage::from_fn(w, h, |x, y| {
        // Distancia al rectángulo interior: fuera de las esquinas es 0.
        let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
        let dx = (radio - cx).max(cx - (w as f32 - radio)).max(0.0);
        let dy = (radio - cy).max(cy - (h as f32 - radio)).max(0.0);
        let d = (dx * dx + dy * dy).sqrt();
        let a = (radio - d + 0.5).clamp(0.0, 1.0);
        image::Rgba([color[0], color[1], color[2], (a * 255.0).round() as u8])
    })
}

// ───────────────────────────── Fondo propio ─────────────────────────────

/// Una foto de fondo ya oscurecida: la letra se lee en cada píxel.
#[derive(Debug, Clone)]
pub struct FotoLeida {
    /// La de `datos`: con ella la encuentran las preferencias.
    pub huella: u64,
    /// El JPG que se guarda, ya derecho y de un tamaño razonable.
    pub datos: Vec<u8>,
    pub img: RgbaImage,
}

/// Lo que se guarda y se dibuja, como mucho.
const FOTO_MAX: (u32, u32) = (2560, 1600);

impl FotoLeida {
    /// Una imagen recién elegida: queda lista para guardar.
    pub fn leer(ruta: &Path) -> Result<Self, &'static str> {
        Self::de(foto_para_guardar(&std::fs::read(ruta).map_err(|_| t("error.leer"))?)?)
    }

    /// Una foto ya guardada, tal cual.
    pub fn de(datos: Vec<u8>) -> Result<Self, &'static str> {
        let mut img = achicar(abrir(&datos)?, FOTO_MAX);
        // Lo transparente deja ver el fondo oscuro.
        for p in img.pixels_mut().filter(|p| p[3] < 255) {
            let a = u16::from(p[3]);
            for c in 0..3 {
                p[c] = ((u16::from(p[c]) * a + u16::from(color::NOCHE[c]) * (255 - a)) / 255) as u8;
            }
        }
        color::oscurecer(&mut img);
        Ok(Self { huella: huella(&datos), datos, img })
    }

    /// Corta la foto a la forma de la pantalla (desde el centro, sin
    /// deformarla).
    pub fn cortar(&self, (w, h): (u32, u32)) -> RgbaImage {
        let (iw, ih) = self.img.dimensions();
        let s = (iw as f32 / w as f32).min(ih as f32 / h as f32);
        let (cw, ch) = (((w as f32 * s) as u32).clamp(1, iw), ((h as f32 * s) as u32).clamp(1, ih));
        let mut corte = image::imageops::crop_imm(&self.img, (iw - cw) / 2, (ih - ch) / 2, cw, ch).to_image();
        color::fundir(&mut corte, cw);
        corte
    }
}

/// Un número que cambia si cambia el archivo (FNV-1a de 64 bits).
pub fn huella(datos: &[u8]) -> u64 {
    datos.iter().fold(0xCBF2_9CE4_8422_2325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3))
}

/// La foto elegida, lista para guardar: derecha y de un tamaño razonable.
pub fn foto_para_guardar(datos: &[u8]) -> Result<Vec<u8>, &'static str> {
    let img = achicar(abrir(datos)?, FOTO_MAX);
    let mut plana = image::RgbImage::new(img.width(), img.height());
    for (p, q) in plana.pixels_mut().zip(img.pixels()) {
        let a = u16::from(q[3]);
        for c in 0..3 {
            p[c] = ((u16::from(q[c]) * a + u16::from(color::NOCHE[c]) * (255 - a)) / 255) as u8;
        }
    }
    let mut jpg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, 90)
        .encode_image(&plana)
        .map_err(|_| t("error.imagen_rota"))?;
    Ok(jpg)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::io::Write as _;

    fn base64(datos: &[u8]) -> String {
        const LETRAS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let tres = |c: &[u8]| {
            let n = (0..3).fold(0, |n, i| n << 8 | c.get(i).map_or(0, |b| usize::from(*b)));
            (0..4)
                .map(move |i| n >> (18 - 6 * i) & 63)
                .map(|i| char::from(LETRAS[i]))
                .take(c.len() + 1)
                .collect::<String>()
        };
        datos.chunks(3).map(|c| format!("{:=<4}", tres(c))).collect()
    }

    fn con_imagen(donde: &str) -> Vec<u8> {
        format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><image href="{donde}" width="40" height="40"/></svg>"#)
            .into_bytes()
    }

    fn comprimido(datos: &[u8]) -> Vec<u8> {
        let mut z = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        z.write_all(datos).unwrap();
        z.finish().unwrap()
    }

    /// Un PNG negro de un bit por punto: enorme, pesa unos pocos KB.
    fn png_negro(lado: u32) -> Vec<u8> {
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        z.write_all(&vec![0; (1 + lado.div_ceil(8) as usize) * lado as usize]).unwrap();
        let cabeza = [&lado.to_be_bytes()[..], &lado.to_be_bytes(), &[1, 0, 0, 0, 0]].concat();
        for (tipo, datos) in [(b"IHDR", cabeza), (b"IDAT", z.finish().unwrap()), (b"IEND", Vec::new())] {
            let parte = [&tipo[..], &datos].concat();
            let mut suma = flate2::Crc::new();
            suma.update(&parte);
            png.extend((datos.len() as u32).to_be_bytes());
            png.extend(parte);
            png.extend(suma.sum().to_be_bytes());
        }
        png
    }

    fn se_ve(svg: &[u8]) -> bool {
        LogoLeido::de(svg, PathBuf::new()).is_ok()
    }

    #[test]
    fn un_svg_no_abre_otros_archivos() {
        let png = png_negro(8);
        let ruta = std::env::temp_dir().join(format!("versebeam-logo-{}.png", std::process::id()));
        std::fs::write(&ruta, &png).unwrap();
        let r = LogoLeido::de(&con_imagen(&ruta.to_string_lossy()), PathBuf::new());
        std::fs::remove_file(&ruta).unwrap();
        assert_eq!(r.err(), Some(t("error.logo_vacio")));
        // La que lleva adentro sí se ve, también si es otro SVG.
        assert!(se_ve(&con_imagen(&format!("data:image/png;base64,{}", base64(&png)))));
        let otro = br#"<svg xmlns="http://www.w3.org/2000/svg" width="9" height="9"><path d="M1 1h5v5z"/></svg>"#;
        for otro in [otro.to_vec(), comprimido(otro)] {
            assert!(se_ve(&con_imagen(&format!("data:image/svg+xml;base64,{}", base64(&otro)))));
        }
    }

    #[test]
    fn un_svg_no_se_infla_sin_tope() {
        let con = |relleno: usize| {
            let aire = " ".repeat(relleno);
            let svg = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="9" height="9">{aire}<path d="M1 1h5v5z"/></svg>"#
            );
            comprimido(svg.as_bytes())
        };
        assert!(se_ve(&con(1000)));
        assert_eq!(abrir(&con(SVG_MAX as usize)).err(), Some(t("error.imagen_rota")));
        // Adentro, ni otro comprimido ni una imagen de más de 100 megapíxeles.
        for (tipo, datos) in [("svg+xml", con(SVG_MAX as usize)), ("png", png_negro(10_001))] {
            assert!(datos.len() < 200_000, "{}", datos.len());
            assert!(!se_ve(&con_imagen(&format!("data:image/{tipo};base64,{}", base64(&datos)))), "{tipo}");
        }
    }
}
