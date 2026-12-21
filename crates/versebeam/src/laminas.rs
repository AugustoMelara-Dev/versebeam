//! Las láminas ya decodificadas. Cada JPEG se decodifica una sola vez, antes
//! de que haga falta: cuando un versículo pasa a «Sigue» o a la portada.

use iced::widget::image;
use std::collections::HashMap;
use versebeam_core::color::{self, Rgb};
use versebeam_core::estado::{Cuadro, Estado, Fondo, Propio, lamina_de};
use versebeam_core::laminas::Lamina;

#[derive(Default)]
pub struct Laminas {
    /// Para el proyector y, achicada, para los monitores del panel.
    listas: HashMap<&'static str, (image::Handle, image::Handle, f32)>,
    /// Los fondos lisos con su degradado, para la pantalla de ahora.
    lisos: HashMap<[Rgb; 2], ((u32, u32), image::Handle, image::Handle)>,
}

/// De qué color a qué color va el degradado de un fondo sin imagen.
pub fn degradado(f: Fondo) -> Option<[Rgb; 2]> {
    match f {
        Fondo::Lamina | Fondo::Oscuro => Some(color::degradado(color::NOCHE)),
        Fondo::Claro => Some(color::degradado([255; 3])),
        Fondo::Propio(Propio::Color(c)) => Some(color::degradado(c)),
        Fondo::Propio(Propio::Foto(_)) => None,
    }
}

/// Alto de la copia para los monitores del panel. Achicar con un buen filtro
/// antes evita las ondas (moiré) que salen al achicar un grabado en la GPU.
const ALTO_CHICA: u32 = 480;

impl Laminas {
    /// La imagen y su proporción (ancho / alto), si ya está decodificada.
    pub fn de(&self, c: &Cuadro, fondo: Fondo, chica: bool) -> Option<(&image::Handle, f32)> {
        let (grande, achicada, aspecto) = self.listas.get(lamina_de(c, fondo)?.id)?;
        Some((if chica { achicada } else { grande }, *aspecto))
    }

    pub fn liso(&self, f: Fondo, chica: bool) -> Option<&image::Handle> {
        let (_, grande, achicado) = self.lisos.get(&degradado(f)?)?;
        Some(if chica { achicado } else { grande })
    }

    /// Pinta los degradados que se pueden ver y suelta los demás.
    pub fn preparar_lisos(&mut self, fondos: impl IntoIterator<Item = Fondo>, pantalla: (u32, u32)) {
        let usados: Vec<[Rgb; 2]> = fondos.into_iter().filter_map(degradado).collect();
        let de_siempre = [Fondo::Oscuro, Fondo::Claro].map(degradado);
        self.lisos.retain(|c, (p, ..)| *p == pantalla && (usados.contains(c) || de_siempre.contains(&Some(*c))));
        let (w, h) = pantalla;
        // En 4K se estira: un degradado no pierde nada.
        let s = (2560.0 / w.max(h).max(1) as f32).min(1.0);
        let (gw, gh) = (((w as f32 * s) as u32).max(1), ((h as f32 * s) as u32).max(1));
        let (cw, ch) = ((gw * ALTO_CHICA / gh).max(1), ALTO_CHICA);
        for c in usados {
            self.lisos.entry(c).or_insert_with(|| {
                let pintar = |w, h| image::Handle::from_rgba(w, h, color::pintar_degradado(c, w, h));
                (pantalla, pintar(gw, gh), pintar(cw, ch))
            });
        }
    }

    pub fn cargar(&mut self, l: &'static Lamina) {
        if self.listas.contains_key(l.id) {
            return;
        }
        let Ok(img) = ::image::load_from_memory_with_format(l.jpg, ::image::ImageFormat::Jpeg) else { return };
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        let ancho_chica = (w * ALTO_CHICA / h.max(1)).max(1);
        let chica = ::image::imageops::resize(&rgba, ancho_chica, ALTO_CHICA, ::image::imageops::FilterType::Triangle);
        let aspecto = w as f32 / h.max(1) as f32;
        self.listas.insert(
            l.id,
            (
                image::Handle::from_rgba(w, h, rgba.into_raw()),
                image::Handle::from_rgba(ancho_chica, ALTO_CHICA, chica.into_raw()),
                aspecto,
            ),
        );
    }

    /// Decodifica lo que está o puede estar en el proyector: lo que se ve, lo
    /// que sigue y la portada.
    pub fn preparar(&mut self, e: &Estado, sigue: Option<&Cuadro>) {
        let (cuadro, anterior) = e.proyeccion();
        let portada = Cuadro::Portada(Default::default());
        let cuadros = [Some(cuadro), anterior.map(|(c, _)| c), sigue, Some(&portada)];
        for c in cuadros.into_iter().flatten() {
            if let Some(l) = lamina_de(c, e.fondo) {
                self.cargar(l);
            }
        }
    }
}
