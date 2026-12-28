//! El logo de la iglesia y el fondo propio, listos para dibujar con iced. Lo
//! que se hace con la imagen está en `versebeam_sistema::imagen`.

use ::image::RgbaImage;
use iced::widget::image;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use versebeam_core::color::Rgb;
use versebeam_core::iglesia::Placa;
use versebeam_sistema::imagen::{FotoLeida, LogoLeido, dibujar_placa};

pub use versebeam_sistema::imagen::{EXTENSIONES, MARGEN_PLACA, abrir, achicar, es_svg, huella, para_guardar};

fn mango(img: RgbaImage) -> image::Handle {
    image::Handle::from_rgba(img.width(), img.height(), img.into_raw())
}

type Elegidas = HashMap<[Rgb; 2], Option<Placa>>;

/// El logo de la iglesia (opcional), ya leído.
#[derive(Debug, Clone)]
pub struct Logo {
    pub imagen: image::Handle,
    pub ancho: u32,
    pub alto: u32,
    pub ruta: PathBuf,
    /// Para decidir la placa. Su `imagen` está vacía: se la llevó la de arriba.
    leido: Arc<LogoLeido>,
    /// Una por `Placa`, ya con la forma del logo más su margen. Son imágenes y
    /// no trazos: así quedan encima de la lámina.
    placas: [image::Handle; 3],
    /// El logo venía sobre una hoja de color: esa hoja, con bordes redondeados.
    hoja: Option<image::Handle>,
    elegidas: Arc<Mutex<Elegidas>>,
}

impl Logo {
    pub fn leer(ruta: PathBuf) -> Option<Self> {
        LogoLeido::leer(ruta).map(Self::from)
    }

    pub fn de(datos: &[u8], ruta: PathBuf) -> Result<Self, &'static str> {
        LogoLeido::de(datos, ruta).map(Self::from)
    }

    /// La placa que necesita sobre un fondo que va de un color a otro, si
    /// necesita alguna.
    pub fn placa(&self, fondos: [Rgb; 2]) -> Option<&image::Handle> {
        if self.hoja.is_some() {
            return self.hoja.as_ref();
        }
        let elegida = {
            let mut e = self.elegidas.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            *e.entry(fondos).or_insert_with(|| self.leido.elegir_placa(fondos))
        };
        elegida.map(|p| &self.placas[p as usize])
    }
}

impl From<LogoLeido> for Logo {
    fn from(mut leido: LogoLeido) -> Self {
        let img = std::mem::take(&mut leido.imagen);
        let (ancho, alto) = img.dimensions();
        let aspecto = ancho as f32 / alto as f32;
        Self {
            imagen: mango(img),
            ancho,
            alto,
            ruta: leido.ruta.clone(),
            placas: Placa::TODAS.map(|p| mango(dibujar_placa(aspecto, p.color()))),
            hoja: leido.hoja.map(|c| mango(dibujar_placa(aspecto, c))),
            elegidas: Arc::default(),
            leido: Arc::new(leido),
        }
    }
}

/// Una foto de fondo ya oscurecida (la letra se lee en cada píxel) y cortada
/// a la forma de la pantalla.
#[derive(Debug, Clone)]
pub struct Foto {
    leida: Arc<FotoLeida>,
    corte: Option<((u32, u32), image::Handle, image::Handle)>,
}

/// Su huella y sus datos.
impl std::ops::Deref for Foto {
    type Target = FotoLeida;
    fn deref(&self) -> &FotoLeida {
        &self.leida
    }
}

impl From<FotoLeida> for Foto {
    fn from(f: FotoLeida) -> Self {
        Self { leida: Arc::new(f), corte: None }
    }
}

/// Alto de la copia para los monitores del panel.
const ALTO_CHICA: u32 = 480;

impl Foto {
    /// Una imagen recién elegida: queda lista para guardar.
    pub fn leer(ruta: &Path) -> Result<Self, &'static str> {
        FotoLeida::leer(ruta).map(Self::from)
    }

    /// Una foto ya guardada, tal cual.
    pub fn de(datos: Vec<u8>) -> Result<Self, &'static str> {
        FotoLeida::de(datos).map(Self::from)
    }

    /// Corta la foto a la forma de la pantalla (desde el centro, sin
    /// deformarla). Se hace una vez por forma.
    pub fn preparar(&mut self, forma: (u32, u32)) {
        if self.corte.as_ref().is_some_and(|(p, ..)| *p == forma) {
            return;
        }
        let corte = self.leida.cortar(forma);
        let chica = achicar(corte.clone(), (u32::MAX, ALTO_CHICA));
        self.corte = Some((forma, mango(corte), mango(chica)));
    }

    pub fn imagen(&self, chica: bool) -> Option<&image::Handle> {
        self.corte.as_ref().map(|(_, g, c)| if chica { c } else { g })
    }
}
