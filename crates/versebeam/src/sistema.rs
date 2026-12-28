//! Lo que la app de iced le pide al sistema: diálogos y avisos que llegan como
//! mensajes. Lo demás está en `versebeam_sistema`, que comparten las dos apps.

pub mod oido;

use crate::app::Msj;
use crate::imagen::{Foto, Logo};
use iced::futures::{SinkExt, Stream, channel::mpsc};
use iced::{Point, Task, window};
use std::path::PathBuf;
use std::time::Duration;
use versebeam_core::estado::{Estado, Mensaje, Pantalla};
use versebeam_core::iglesia::Paquete;
use versebeam_core::textos::t;
use versebeam_sistema::archivos::{self, leer_biblia};
use versebeam_sistema::ventanas::{Vigia, otra_copia, pantallas, poner_encima};
use versebeam_sistema::versiones;

pub use versebeam_sistema::archivos::{
    SegundaGuardada, copiar_segunda, elegir_idioma, guardar_canciones, guardar_foto, guardar_iglesia, guardar_lista,
    guardar_preferencias, guardar_segunda, iglesia_de_texto, leer_canciones, leer_iglesia, leer_lista,
    leer_preferencias, primera_vez, quitar_otras_fotos, segunda_guardada, traer_canciones, version_anterior,
};
pub use versebeam_sistema::arranque::{MARCAS, desde_el_inicio, empezar_reloj, marcar};
pub use versebeam_sistema::ventanas::{consola, elegir_dibujante, extender, pagina_de_codigos, recordar_panel, unica};
pub use versebeam_sistema::versiones::{Bajada, REPOSITORIO, actualizar_sin_abrir, instalar};

/// Mira las pantallas cada medio segundo y avisa cuando cambian.
pub fn vigilar_pantallas() -> impl Stream<Item = Msj> {
    iced::stream::channel(4, async |mut tx: mpsc::Sender<Msj>| {
        let (enviar, mut recibir) = mpsc::unbounded();
        std::thread::spawn(move || {
            let mut vigia = Vigia::default();
            loop {
                if let Some(p) = vigia.mirar(pantallas())
                    && enviar.unbounded_send(p).is_err()
                {
                    return;
                }
                // Con una duda se vuelve a mirar enseguida.
                std::thread::sleep(Duration::from_millis(if vigia.duda { 150 } else { 500 }));
            }
        });
        while let Some(p) = iced::futures::StreamExt::next(&mut recibir).await {
            if tx.send(Msj::Estado(Mensaje::Pantallas(p))).await.is_err() {
                return;
            }
        }
    })
}

/// Espera a que se abra otra copia: es el operador buscando esta ventana.
pub fn esperar_otra_copia() -> impl Stream<Item = Msj> {
    iced::stream::channel(1, async |mut tx: mpsc::Sender<Msj>| {
        let (enviar, mut recibir) = mpsc::unbounded();
        std::thread::spawn(move || {
            while otra_copia() {
                if enviar.unbounded_send(()).is_err() {
                    return;
                }
            }
        });
        while iced::futures::StreamExt::next(&mut recibir).await.is_some() {
            if tx.send(Msj::AlFrente).await.is_err() {
                return;
            }
        }
    })
}

pub fn leer_segunda() -> Task<Msj> {
    Task::perform(en_otro_hilo(segunda_guardada), |r| match r.flatten() {
        Some(Ok((g, b))) => Msj::SegundaGuardada(g, b),
        Some(Err(nombre)) => Msj::SegundaPerdida(nombre),
        None => Msj::Nada,
    })
}

pub fn elegir_canciones() -> Task<Msj> {
    Task::future(async {
        let archivos = rfd::AsyncFileDialog::new()
            .set_title(t("dialogo.canciones"))
            .add_filter(t("dialogo.texto_filtro"), &["txt"])
            .pick_files()
            .await;
        let Some(archivos) = archivos else { return Msj::Nada };
        let rutas: Vec<PathBuf> = archivos.iter().map(|a| a.path().to_path_buf()).collect();
        en_otro_hilo(move || Msj::CancionesTraidas(traer_canciones(&rutas))).await.unwrap_or(Msj::Nada)
    })
}

/// Abre el diálogo para elegir la segunda versión y la lee.
pub fn elegir_segunda() -> Task<Msj> {
    elegir_archivo_de_biblia(|ruta, datos| {
        let b = leer_biblia(datos);
        if b.is_ok() {
            copiar_segunda(datos);
        }
        Msj::SegundaElegida(ruta, b)
    })
}

/// Abre el diálogo para elegir una Biblia y la lee.
pub fn elegir_biblia() -> Task<Msj> {
    elegir_archivo_de_biblia(|_, datos| Msj::Estado(Mensaje::BibliaLeida(leer_biblia(datos))))
}

fn elegir_archivo_de_biblia(listo: fn(PathBuf, &[u8]) -> Msj) -> Task<Msj> {
    Task::future(async move {
        let archivo = rfd::AsyncFileDialog::new()
            .set_title(t("dialogo.biblia"))
            .add_filter(t("dialogo.biblia_filtro"), &["xml", "usfx", "txt"])
            .pick_file()
            .await;
        match archivo {
            None => Msj::Nada,
            Some(a) => {
                let (ruta, datos) = (a.path().to_owned(), a.read().await);
                en_otro_hilo(move || listo(ruta, &datos)).await.unwrap_or(Msj::Nada)
            }
        }
    })
}

/// Coloca la ventana de proyección sobre la pantalla, sin bordes y arriba de todo.
pub fn colocar(id: window::Id, p: &Pantalla) -> Task<Msj> {
    let p = p.clone();
    window::raw_id::<Msj>(id).then(move |raw| {
        if !poner_encima(raw, &p) {
            let e = f64::from(p.escala.max(0.5));
            let punto = Point::new((f64::from(p.x) / e) as f32, (f64::from(p.y) / e) as f32);
            return window::move_to(id, punto).chain(window::set_mode(id, window::Mode::Fullscreen));
        }
        window::set_mode(id, window::Mode::Windowed)
    })
}

/// Busca en segundo plano. Sin internet, sin instalación o al día: `None`.
pub fn buscar_novedades() -> Task<Msj> {
    Task::perform(en_otro_hilo(versiones::buscar), |v| Msj::Estado(Mensaje::Novedad(v.flatten())))
}

/// Baja la versión nueva, sin instalarla. Si algo falla, avisa y sigue todo
/// como estaba.
pub fn bajar_version() -> Task<Msj> {
    Task::perform(en_otro_hilo(versiones::bajar), |r| {
        Msj::Bajada(r.unwrap_or_else(|| Err(t("error.descarga").to_owned())))
    })
}

/// Guarda en un solo archivo la portada, el logo y las preferencias.
pub fn exportar(ruta: &std::path::Path, e: &Estado, logo: Option<&Logo>, foto: Option<&Foto>) -> Result<(), String> {
    archivos::exportar(ruta, e, logo.map(|l| l.ruta.as_path()), foto.map(|f| f.datos.as_slice()))
}

/// Lo que trajo un archivo exportado, ya guardado en esta computadora.
pub struct Importado {
    pub paquete: Paquete,
    pub logo: Option<PathBuf>,
    pub foto: Option<Foto>,
    /// Cuántas canciones de acá cambiaron por las del archivo, y dónde quedó
    /// la copia de las de antes.
    pub reemplazadas: Option<(usize, PathBuf)>,
}

/// Lee un archivo exportado y lo deja guardado en esta computadora: o entra
/// todo, o no cambia nada.
pub fn importar(ruta: &std::path::Path) -> Result<Importado, String> {
    let archivos::Importado { paquete, logo, foto, reemplazadas } = archivos::importar(ruta)?;
    Ok(Importado { paquete, logo, foto: foto.map(Foto::from), reemplazadas })
}

pub fn elegir_donde_exportar() -> Task<Msj> {
    Task::future(async {
        let archivo = rfd::AsyncFileDialog::new()
            .set_title(t("dialogo.exportar"))
            .set_file_name("versebeam.config")
            .add_filter(t("dialogo.config_filtro"), &["config"])
            .save_file()
            .await;
        Msj::Exportado(archivo.map(|a| a.path().to_path_buf()))
    })
}

pub fn elegir_que_importar() -> Task<Msj> {
    Task::future(async {
        let archivo = rfd::AsyncFileDialog::new()
            .set_title(t("dialogo.importar"))
            .add_filter(t("dialogo.config_filtro"), &["config"])
            .pick_file()
            .await;
        Msj::Importado(archivo.map(|a| a.path().to_path_buf()))
    })
}

/// Diálogo para elegir el logo de la iglesia.
pub fn elegir_logo() -> Task<Msj> {
    Task::future(async {
        let archivo = rfd::AsyncFileDialog::new()
            .set_title(t("dialogo.logo"))
            .add_filter(t("dialogo.imagen_filtro"), &crate::imagen::EXTENSIONES)
            .pick_file()
            .await;
        let Some(a) = archivo else { return Msj::Nada };
        let ruta = a.path().to_path_buf();
        en_otro_hilo(move || Msj::logo_elegido(ruta)).await.unwrap_or(Msj::Nada)
    })
}

/// La foto que nombran las preferencias, si está y es esa.
pub fn foto_guardada() -> Option<Foto> {
    archivos::foto_guardada().map(Foto::from)
}

/// Corre algo lento en otro hilo.
async fn en_otro_hilo<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (tx, rx) = iced::futures::channel::oneshot::channel();
    std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx.await.ok()
}

/// Al abrir: la foto se lee aparte, el panel no la espera.
pub fn leer_foto() -> Task<Msj> {
    Task::perform(en_otro_hilo(foto_guardada), |f| Msj::FotoLeida(f.flatten()))
}

pub fn elegir_foto() -> Task<Msj> {
    Task::future(async {
        let archivo = rfd::AsyncFileDialog::new()
            .set_title(t("dialogo.foto"))
            .add_filter(t("dialogo.imagen_filtro"), &crate::imagen::EXTENSIONES)
            .pick_file()
            .await;
        let Some(a) = archivo else { return Msj::FotoElegida(None) };
        let ruta = a.path().to_path_buf();
        Msj::FotoElegida(en_otro_hilo(move || Foto::leer(&ruta).map_err(str::to_owned)).await)
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    // Va acá y no en `versebeam_sistema`: el manifiesto lo pone este crate.
    /// Vosk abre sus archivos con la página de códigos del proceso: sin UTF-8,
    /// en la carpeta de un usuario «José» no encontraba el modelo.
    #[test]
    fn las_rutas_con_tilde_van_en_utf8() {
        assert_eq!(pagina_de_codigos(), 65001);
    }
}
