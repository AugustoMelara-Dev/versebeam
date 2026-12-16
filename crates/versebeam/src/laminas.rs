//! Las láminas ya decodificadas. Cada JPEG se decodifica una sola vez, antes
//! de que haga falta: cuando un versículo pasa a «Sigue» o a la portada.

use iced::widget::image;
use std::collections::HashMap;
use versebeam_core::estado::{Cuadro, Estado, Fondo, lamina_de};
use versebeam_core::laminas::Lamina;

#[derive(Default)]
pub struct Laminas {
    /// Para el proyector y, achicada, para los monitores del panel.
    listas: HashMap<&'static str, (image::Handle, image::Handle, f32)>,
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
