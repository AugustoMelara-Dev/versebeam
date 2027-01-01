//! Lo que cada iglesia elige. Se aplica y se guarda al tocarlo; lo que está en
//! el proyector no cambia hasta que se mande otra cosa.

use super::orden::en_hilo;
use super::*;
use crate::vista::AjustesVista;
use std::path::{Path, PathBuf};
use versebeam_core::estado::{Iglesia, revisar_iglesia};
use versebeam_core::himnario::Informe;
use versebeam_core::textos::tf;
use versebeam_sistema::archivos;
use versebeam_sistema::imagen::FotoLeida;

#[derive(Default)]
pub struct Ajustes {
    /// El panel muestra Ajustes: hacen falta las muestras.
    pub abiertos: bool,
    /// Se quiso mandar la portada y falta el nombre.
    pub falta_iglesia: bool,
    pub foto: Option<FotoLeida>,
    /// Lo que se encontró en la carpeta del himnario.
    pub informe: Option<Informe>,
    /// Cambió algo desde la última vez que se armó la vista.
    cambio: bool,
}

impl Ajustes {
    pub fn cambio(&mut self) {
        self.cambio = true;
    }

    pub fn abrir_en_la_iglesia(&mut self) {
        (self.abiertos, self.falta_iglesia, self.cambio) = (true, true, true);
    }
}

impl Culto {
    pub(super) fn cambio_ajustes(&mut self) {
        self.vuelta += 1;
        self.ajustes.cambio();
    }

    pub(super) fn vista_de_ajustes(&mut self) -> Option<AjustesVista> {
        let de_nuevo = !self.enviado.partes.contains_key(&(Para::Panel, "ajustes"));
        if !std::mem::take(&mut self.ajustes.cambio) && !de_nuevo {
            return None;
        }
        let con_muestra = self.ajustes.abiertos || self.guia.is_some();
        let fondo = self.mesa.fondo();
        let logo = self.logo.as_ref().map(|(_, l)| l.clone());
        let muestra = con_muestra.then(|| self.mesa.muestra()).flatten().map(|d| {
            let esquina = self.mesa.estado().logo_en_esquina;
            CuadroVista::de_texto(&d, fondo, logo.as_ref().filter(|_| esquina))
        });
        let iglesia = self.mesa.estado().iglesia.clone();
        let portada = iglesia.filter(|_| con_muestra).map(|i| self.de_cuadro(&Cuadro::Portada(i), fondo, logo, false));
        Some(AjustesVista::de(self, muestra, portada))
    }

    // ---- El nombre y la ciudad ----

    pub(super) fn poner_iglesia(&mut self, nombre: String, ciudad: String) {
        let i = Iglesia { nombre, ciudad };
        // Un nombre a medio borrar no pisa lo guardado: se dice y se espera.
        let Some(i) = self.mesa.guardar_iglesia(i) else { return self.cambio_ajustes() };
        let ruta = self.logo.as_ref().map(|(l, _)| l.ruta.clone());
        self.mesa.poner_iglesia(Some(i.clone()));
        self.ajustes.falta_iglesia = false;
        self.guardar_portada(&i, ruta.as_deref());
        self.cambio_ajustes();
    }

    fn guardar_portada(&mut self, i: &Iglesia, logo: Option<&Path>) {
        if !self.guardado.guarda {
            return;
        }
        match archivos::guardar_iglesia(i, logo) {
            Ok(ruta) => {
                if let (Some((l, _)), Some(r)) = (&mut self.logo, ruta) {
                    l.ruta = r;
                }
            }
            Err(e) => self.mesa.avisar_problema(tf("error.portada", &[&e])),
        }
    }

    // ---- El logo ----

    pub(super) fn leer_logo(ruta: PathBuf, turno: Turno) -> Tarea {
        en_hilo(move || {
            let l = std::fs::read(&ruta).map_err(|_| t("error.leer")).and_then(|d| LogoLeido::de(&d, ruta));
            Box::new(move |c| {
                match l {
                    _ if !turno.sigue() => {}
                    Ok(l) => {
                        c.poner_logo(l);
                        c.guardar_el_logo();
                    }
                    Err(e) => c.mesa.avisar_problema(tf("error.logo", &[&e])),
                }
                Vec::new()
            })
        })
    }

    fn guardar_el_logo(&mut self) {
        // Sin nombre todavía, la portada guardada queda vacía pero con su logo.
        let i = self.mesa.estado().iglesia.clone().unwrap_or_default();
        let ruta = self.logo.as_ref().map(|(l, _)| l.ruta.clone());
        self.guardar_portada(&i, ruta.as_deref());
    }

    pub(super) fn poner_logo(&mut self, l: LogoLeido) {
        let (w, h) = l.imagen.dimensions();
        let mut png = Vec::new();
        let como = image::codecs::png::PngEncoder::new(&mut png);
        if image::ImageEncoder::write_image(como, l.imagen.as_raw(), w, h, image::ExtendedColorType::Rgba8).is_err() {
            return;
        }
        let id = format!("logo-{:016x}", versebeam_sistema::imagen::huella(&png));
        self.medios.poner(&id, "image/png", png);
        let propio = self.propio().map(|p| match p {
            Propio::Color(c) => color::degradado(c),
            Propio::Foto(_) => [color::NOCHE; 2],
        });
        let placas = [Some(color::degradado(color::NOCHE)), Some(color::degradado([255; 3])), propio]
            .map(|f| f.and_then(|f| l.placa(f)));
        self.logo = Some((l, Logo { id, aspecto: w as f32 / h as f32, placas }));
        self.cambio_ajustes();
    }

    pub(super) fn quitar_logo(&mut self) {
        elegir(&self.elecciones.logo);
        self.logo = None;
        self.guardar_el_logo();
        self.cambio_ajustes();
    }

    // ---- El fondo propio ----

    pub(super) fn leer_foto(ruta: PathBuf, turno: Turno) -> Tarea {
        en_hilo(move || {
            let f = FotoLeida::leer(&ruta).map_err(str::to_owned).and_then(|f| {
                if turno.sigue() {
                    archivos::guardar_foto(&f)?;
                }
                Ok((jpg_de(&f), f))
            });
            Box::new(move |c| {
                match f {
                    _ if !turno.sigue() => {}
                    Ok((jpg, f)) => {
                        let p = Propio::Foto(f.huella);
                        c.poner_foto(f, jpg);
                        c.poner_fondo(Some(p));
                    }
                    Err(e) => c.mesa.avisar_problema(tf("error.foto", &[&e])),
                }
                Vec::new()
            })
        })
    }

    pub(super) fn poner_foto(&mut self, f: FotoLeida, jpg: Vec<u8>) {
        self.medios.poner(&vista::id_foto(f.huella), "image/jpeg", jpg);
        self.ajustes.foto = Some(f);
    }

    pub(super) fn poner_fondo(&mut self, p: Option<Propio>) {
        self.mesa.fondo_propio(p);
        // La placa del logo depende del fondo.
        if let Some((l, _)) = self.logo.take() {
            self.poner_logo(l);
        }
        self.cambio_ajustes();
    }

    // ---- Llevar la configuración a otra computadora ----

    pub(super) fn exportar(&mut self, ruta: &Path) {
        let logo = self.logo.as_ref().map(|(l, _)| l.ruta.as_path());
        let foto = self.ajustes.foto.as_ref().filter(|f| self.propio() == Some(Propio::Foto(f.huella)));
        match archivos::exportar(ruta, self.mesa.estado(), logo, foto.map(|f| f.datos.as_slice())) {
            Ok(()) => self.mesa.avisar(t("config.exportada")),
            Err(e) => self.mesa.avisar_problema(tf("error.exportar", &[&e])),
        }
    }

    pub(super) fn importar(&mut self, ruta: &Path) -> Vec<Tarea> {
        if self.mesa.al_aire() {
            self.mesa.avisar_problema(t("config.presentando"));
            return Vec::new();
        }
        // Lo que se está leyendo del disco pisaría lo importado.
        if self.leyendo {
            self.mesa.avisar_problema(t("biblia.cargando"));
            return Vec::new();
        }
        // Lo de hoy, primero al disco: lo que el archivo cambie queda en la copia.
        if let Err(e) = self.guardar_ya() {
            self.mesa.avisar_problema(tf("error.guardar", &[&e]));
            return Vec::new();
        }
        match archivos::importar(ruta) {
            Ok(x) => {
                elegir(&self.elecciones.fondo);
                elegir(&self.elecciones.logo);
                self.mesa.aplicar(&x.paquete.preferencias);
                let revisada = x.paquete.iglesia.as_ref().and_then(|i| revisar_iglesia(i).ok());
                let acortada = revisada.as_ref().is_some_and(|(_, a)| *a);
                if let Some(f) = x.foto {
                    let jpg = jpg_de(&f);
                    self.poner_foto(f, jpg);
                }
                // Sin portada en el paquete, la guardada y su logo quedan como estaban.
                if let Some((i, _)) = revisada {
                    self.mesa.poner_iglesia(Some(i));
                    self.logo = None;
                    if let Some(l) = x.logo.and_then(LogoLeido::leer) {
                        self.poner_logo(l);
                    }
                }
                self.mesa.sumar_canciones(x.paquete.canciones);
                let clave = if acortada { "config.importada_acortada" } else { "config.importada" };
                let mut aviso = t(clave).to_owned();
                if let Some((n, copia)) = x.reemplazadas {
                    aviso = format!("{aviso} {}", tf("config.canciones_reemplazadas", &[&n, &copia.display()]));
                }
                self.mesa.avisar(aviso);
                self.cambio_ajustes();
            }
            Err(e) => self.mesa.avisar_problema(tf("error.importar", &[&e])),
        }
        Vec::new()
    }

    /// Lo que se eligió, para dibujarlo en Ajustes.
    pub(crate) fn elegido_en_ajustes(&self) -> (&Ajustes, &Opciones, Option<&Logo>) {
        (&self.ajustes, &self.opciones, self.logo.as_ref().map(|(_, l)| l))
    }
}

/// La foto ya oscurecida, como la piden las páginas.
pub(super) fn jpg_de(f: &FotoLeida) -> Vec<u8> {
    let rgb = image::DynamicImage::ImageRgba8(f.cortar((1920, 1080))).to_rgb8();
    let mut jpg = Vec::new();
    // De memoria a memoria: no falla.
    let _ = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, 92).encode_image(&rgb);
    jpg
}
