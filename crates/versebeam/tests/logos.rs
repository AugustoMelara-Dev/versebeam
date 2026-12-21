//! Cualquier logo funciona: el formato se mira por dentro (no por el nombre),
//! lo enorme se achica, los márgenes vacíos se quitan y lo girado se endereza.

use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use std::path::PathBuf;
use versebeam::app::Logo;

fn carpeta(nombre: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("versebeam-logos-{nombre}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("carpeta");
    d
}

/// Un cuadrado rojo de 60×30 en el medio de un fondo.
fn dibujo(w: u32, h: u32, fondo: Rgba<u8>) -> DynamicImage {
    RgbaImage::from_fn(w, h, |x, y| {
        let dentro = x.abs_diff(w / 2) < w / 5 && y.abs_diff(h / 2) < h / 10;
        if dentro { Rgba([200, 40, 30, 255]) } else { fondo }
    })
    .into()
}

#[test]
fn logos_en_cada_formato_y_con_cualquier_nombre() {
    let d = carpeta("formatos");
    for (ext, f) in [
        ("png", ImageFormat::Png),
        ("jpg", ImageFormat::Jpeg),
        ("webp", ImageFormat::WebP),
        ("gif", ImageFormat::Gif),
        ("bmp", ImageFormat::Bmp),
        ("tiff", ImageFormat::Tiff),
        ("ico", ImageFormat::Ico),
    ] {
        let dibujo = dibujo(200, 200, Rgba([255, 255, 255, 255]));
        let dibujo = if f == ImageFormat::Jpeg { DynamicImage::from(dibujo.to_rgb8()) } else { dibujo };
        // El nombre miente: lo que cuenta es lo que hay adentro.
        for nombre in [format!("logo.{ext}"), format!("{ext}-con-otro-nombre.png"), format!("{ext}-sin-extension")] {
            let r = d.join(nombre);
            dibujo.save_with_format(&r, f).expect("guardar");
            assert!(Logo::leer(r.clone()).is_some(), "{} no se pudo leer", r.display());
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn logos_enormes_se_achican() {
    let d = carpeta("enormes");
    let r = d.join("enorme.png");
    dibujo(6000, 3000, Rgba([0, 0, 0, 0])).save(&r).expect("guardar");
    let l = Logo::leer(r).expect("6000×3000 no entra");
    assert!(l.ancho <= 2048 && l.alto <= 1024, "{}×{}", l.ancho, l.alto);
    let _ = std::fs::remove_dir_all(&d);
}

/// El logo en el medio de una hoja vacía se veía chiquito.
#[test]
fn logos_con_margen_vacio_se_recortan() {
    let d = carpeta("margen");
    for (nombre, fondo) in [("transparente", Rgba([0, 0, 0, 0])), ("blanco", Rgba([255, 255, 255, 255]))] {
        let r = d.join(format!("{nombre}.png"));
        dibujo(500, 500, fondo).save(&r).expect("guardar");
        let l = Logo::leer(r).expect("leer");
        assert!(l.ancho.abs_diff(199) <= 2 && l.alto.abs_diff(99) <= 2, "{nombre}: {}×{}", l.ancho, l.alto);
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// Una foto del celular trae escrito cuánto hay que girarla (EXIF).
#[test]
fn logos_girados_por_el_celular_se_enderezan() {
    let d = carpeta("girados");
    let mut jpg = std::io::Cursor::new(Vec::new());
    let foto = image::RgbImage::from_fn(400, 200, |x, _| image::Rgb([if x < 200 { 220 } else { 20 }, 90, 60]));
    foto.write_to(&mut jpg, ImageFormat::Jpeg).expect("jpg");
    let mut jpg = jpg.into_inner();
    // APP1 con un solo dato: orientación 6 (girar 90° a la derecha).
    let exif = b"\xFF\xE1\x00\x22Exif\0\0II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0";
    jpg.splice(2..2, exif.iter().copied());
    let r = d.join("foto.jpg");
    std::fs::write(&r, jpg).expect("guardar");
    let l = Logo::leer(r).expect("leer");
    assert!(l.alto > l.ancho, "sigue acostado: {}×{}", l.ancho, l.alto);
    let _ = std::fs::remove_dir_all(&d);
}

/// Un SVG con letras salía sin ellas: no había ninguna fuente cargada.
#[test]
fn logos_svg_con_letras_las_muestran() {
    let d = carpeta("letras");
    let r = d.join("letras.svg");
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 300 80"><text x="10" y="60" font-size="60" font-family="Una que no existe" fill="#fff">Gracia</text></svg>"##;
    std::fs::write(&r, svg).expect("svg");
    let l = Logo::leer(r).expect("el texto no se dibujó");
    let iced::widget::image::Handle::Rgba { pixels, .. } = &l.imagen else { panic!("no es RGBA") };
    let tinta = pixels.chunks(4).filter(|p| p[3] > 200).count();
    assert!(tinta > 5_000, "las letras no se dibujaron ({tinta} píxeles)");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn logos_muy_alargados_se_enmarcan() {
    let d = carpeta("alargados");
    for (w, h) in [(4096, 8), (8, 400)] {
        let r = d.join(format!("{w}x{h}.png"));
        RgbaImage::from_pixel(w, h, Rgba([200, 200, 200, 255])).save(&r).expect("guardar");
        let l = Logo::leer(r).expect("se rechazó");
        assert!(l.ancho <= 10 * l.alto && l.alto <= 10 * l.ancho, "{}×{}", l.ancho, l.alto);
    }
    let _ = std::fs::remove_dir_all(&d);
}
