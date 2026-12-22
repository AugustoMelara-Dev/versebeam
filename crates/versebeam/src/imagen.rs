//! Imágenes que elige el operador: el logo de la iglesia y el fondo propio.
//! El formato se mira por dentro, no por el nombre del archivo.

use ::image::{DynamicImage, ImageDecoder, ImageReader, Limits, RgbaImage, imageops::FilterType};
use iced::widget::image;
use std::collections::HashMap;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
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

fn abrir_svg(datos: &[u8]) -> Option<RgbaImage> {
    use resvg::{tiny_skia, usvg};
    let mut opciones = usvg::Options { font_family: "Source Sans 3".into(), ..Default::default() };
    // Leer las fuentes de Windows tarda: solo si el logo tiene letras (o va
    // comprimido y no se sabe).
    if datos.starts_with(&[0x1F, 0x8B]) || datos.windows(5).any(|v| v == b"<text") {
        let fuentes = opciones.fontdb_mut();
        fuentes.load_system_fonts();
        for f in versebeam_core::maqueta::fuentes::TODAS {
            fuentes.load_font_data(f.to_vec());
        }
    }
    let arbol = usvg::Tree::from_data(datos, &opciones).ok()?;
    let t = arbol.size();
    let escala = (ALTO_SVG / t.height()).min(LOGO_MAX.0 as f32 / t.width());
    let (w, h) = ((t.width() * escala).ceil() as u32, (t.height() * escala).ceil() as u32);
    let mut lienzo = tiny_skia::Pixmap::new(w.max(1), h.max(1))?;
    resvg::render(&arbol, tiny_skia::Transform::from_scale(escala, escala), &mut lienzo.as_mut());
    // tiny-skia guarda el color multiplicado por la opacidad; iced lo quiere sin multiplicar.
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
    let mut chica = ::image::imageops::resize(&img, nw, nh, FilterType::Triangle);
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
fn recortar(img: RgbaImage) -> Option<(RgbaImage, Option<Rgb>)> {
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
    let recorte = ::image::imageops::crop_imm(&img, x0, y0, x1 - x0 + 1, y1 - y0 + 1).to_image();
    Some((recorte, borde))
}

/// Más de 10 a 1 sería una raya y su placa pediría cientos de megas: se
/// centra en un marco vacío de 10 a 1.
fn enmarcar(img: RgbaImage) -> RgbaImage {
    let (w, h) = img.dimensions();
    let (mw, mh) = (w.max(h.div_ceil(10)), h.max(w.div_ceil(10)));
    if (mw, mh) == (w, h) {
        return img;
    }
    let mut marco = RgbaImage::new(mw, mh);
    ::image::imageops::replace(&mut marco, &img, i64::from((mw - w) / 2), i64::from((mh - h) / 2));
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
    img.write_to(&mut png, ::image::ImageFormat::Png).map_err(|_| t("error.imagen_rota"))?;
    Ok((png.into_inner(), "png"))
}

type Elegidas = HashMap<[Rgb; 2], Option<Placa>>;

/// El logo de la iglesia (opcional), ya leído.
#[derive(Debug, Clone)]
pub struct Logo {
    pub imagen: image::Handle,
    pub ancho: u32,
    pub alto: u32,
    pub ruta: PathBuf,
    /// Copia chica, para decidir la placa.
    chico: Arc<RgbaImage>,
    /// Una por `Placa`, ya con la forma del logo más su margen. Son imágenes y
    /// no trazos: así quedan encima de la lámina.
    placas: [image::Handle; 3],
    /// El logo venía sobre una hoja de color: esa hoja, con bordes redondeados.
    hoja: Option<image::Handle>,
    elegidas: Arc<Mutex<Elegidas>>,
}

/// Margen de la placa alrededor del logo, en fracción del alto del logo.
pub const MARGEN_PLACA: f32 = 0.14;

impl Logo {
    pub fn leer(ruta: PathBuf) -> Option<Self> {
        let datos = std::fs::read(&ruta).ok()?;
        Self::de(&datos, ruta).ok()
    }

    pub fn de(datos: &[u8], ruta: PathBuf) -> Result<Self, &'static str> {
        let (img, borde) = recortar(abrir(datos)?).ok_or(t("error.logo_vacio"))?;
        let img = enmarcar(achicar(img, LOGO_MAX));
        let (ancho, alto) = img.dimensions();
        let aspecto = ancho as f32 / alto as f32;
        Ok(Self {
            chico: Arc::new(achicar(img.clone(), (320, 320))),
            imagen: image::Handle::from_rgba(ancho, alto, img.into_raw()),
            ancho,
            alto,
            ruta,
            placas: Placa::TODAS.map(|p| placa(aspecto, p.color())),
            hoja: borde.map(|c| placa(aspecto, c)),
            elegidas: Arc::default(),
        })
    }

    /// La placa que necesita sobre un fondo que va de un color a otro, si
    /// necesita alguna.
    pub fn placa(&self, fondos: [Rgb; 2]) -> Option<&image::Handle> {
        if self.hoja.is_some() {
            return self.hoja.as_ref();
        }
        let elegida = {
            let mut e = self.elegidas.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            *e.entry(fondos)
                .or_insert_with(|| iglesia::placa(self.chico.as_raw(), self.chico.width() as usize, &fondos))
        };
        elegida.map(|p| &self.placas[p as usize])
    }
}

/// Un rectángulo redondeado del color dado, con bordes suaves.
fn placa(aspecto: f32, color: Rgb) -> image::Handle {
    let alto_logo = 200.0;
    let m = alto_logo * MARGEN_PLACA;
    let (w, h) = ((alto_logo * aspecto + 2.0 * m).round().max(1.0) as u32, (alto_logo + 2.0 * m).round() as u32);
    let radio = m * 0.6;
    let mut px = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            // Distancia al rectángulo interior: fuera de las esquinas es 0.
            let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
            let dx = (radio - cx).max(cx - (w as f32 - radio)).max(0.0);
            let dy = (radio - cy).max(cy - (h as f32 - radio)).max(0.0);
            let d = (dx * dx + dy * dy).sqrt();
            let a = (radio - d + 0.5).clamp(0.0, 1.0);
            px.extend_from_slice(&[color[0], color[1], color[2], (a * 255.0).round() as u8]);
        }
    }
    image::Handle::from_rgba(w, h, px)
}

// ───────────────────────────── Fondo propio ─────────────────────────────

/// Una foto de fondo ya oscurecida (la letra se lee en cada píxel) y cortada
/// a la forma de la pantalla.
#[derive(Debug, Clone)]
pub struct Foto {
    /// La de `datos`: con ella la encuentran las preferencias.
    pub huella: u64,
    /// El JPG que se guarda, ya derecho y de un tamaño razonable.
    pub datos: Arc<Vec<u8>>,
    img: Arc<RgbaImage>,
    corte: Option<((u32, u32), image::Handle, image::Handle)>,
}

/// Lo que se guarda y se dibuja, como mucho.
const FOTO_MAX: (u32, u32) = (2560, 1600);
/// Alto de la copia para los monitores del panel.
const ALTO_CHICA: u32 = 480;

impl Foto {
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
        Ok(Self { huella: huella(&datos), datos: Arc::new(datos), img: Arc::new(img), corte: None })
    }

    /// Corta la foto a la forma de la pantalla (desde el centro, sin
    /// deformarla). Se hace una vez por forma.
    pub fn preparar(&mut self, (w, h): (u32, u32)) {
        if self.corte.as_ref().is_some_and(|(p, ..)| *p == (w, h)) {
            return;
        }
        let (iw, ih) = self.img.dimensions();
        let s = (iw as f32 / w as f32).min(ih as f32 / h as f32);
        let (cw, ch) = (((w as f32 * s) as u32).clamp(1, iw), ((h as f32 * s) as u32).clamp(1, ih));
        let mut corte = ::image::imageops::crop_imm(&*self.img, (iw - cw) / 2, (ih - ch) / 2, cw, ch).to_image();
        color::fundir(&mut corte, cw);
        let chica = achicar(corte.clone(), (u32::MAX, ALTO_CHICA));
        let (kw, kh) = chica.dimensions();
        self.corte = Some((
            (w, h),
            image::Handle::from_rgba(cw, ch, corte.into_raw()),
            image::Handle::from_rgba(kw, kh, chica.into_raw()),
        ));
    }

    pub fn imagen(&self, chica: bool) -> Option<&image::Handle> {
        self.corte.as_ref().map(|(_, g, c)| if chica { c } else { g })
    }
}

/// Un número que cambia si cambia el archivo (FNV-1a de 64 bits).
pub fn huella(datos: &[u8]) -> u64 {
    datos.iter().fold(0xCBF2_9CE4_8422_2325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3))
}

/// La foto elegida, lista para guardar: derecha y de un tamaño razonable.
fn foto_para_guardar(datos: &[u8]) -> Result<Vec<u8>, &'static str> {
    let img = achicar(abrir(datos)?, FOTO_MAX);
    let mut plana = ::image::RgbImage::new(img.width(), img.height());
    for (p, q) in plana.pixels_mut().zip(img.pixels()) {
        let a = u16::from(q[3]);
        for c in 0..3 {
            p[c] = ((u16::from(q[c]) * a + u16::from(color::NOCHE[c]) * (255 - a)) / 255) as u8;
        }
    }
    let mut jpg = Vec::new();
    ::image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, 90)
        .encode_image(&plana)
        .map_err(|_| t("error.imagen_rota"))?;
    Ok(jpg)
}
