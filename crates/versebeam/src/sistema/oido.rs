//! Escuchar al predicador: el micrófono y el reconocedor (Vosk), que corre en
//! esta computadora. El audio no se guarda ni sale de acá.
//!
//! El programa no trae el reconocedor: se baja una vez, si el operador lo pide.

use super::vosk::Vosk;
use crate::app::Msj;
use cpal::traits::{DeviceTrait as _, HostTrait as _, StreamTrait as _};
use iced::Task;
use iced::futures::{SinkExt as _, Stream, StreamExt as _, channel::mpsc};
use sha2::{Digest as _, Sha256};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::time::Duration;
use versebeam_core::{
    textos::{t, tf},
    voz,
};

/// Qué está haciendo la app con la voz.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Voz {
    #[default]
    Apagada,
    /// Falta bajar el reconocedor: se pregunta antes.
    Pregunta,
    Bajando(u8),
    /// Encendida, con lo último que oyó.
    Escuchando(String),
}

/// Lo que avisa este módulo.
#[derive(Clone, Debug)]
pub enum Aviso {
    Bajado(u8),
    /// El reconocedor ya está en su carpeta.
    Listo,
    /// Lo que se va oyendo, y la parte que ya se puede entender.
    Oido(String, Option<String>),
    SinSonido,
    Fallo(String),
}

struct Archivo {
    url: &'static str,
    bytes: u64,
    sha256: &'static str,
    /// Los que hacen falta (vacío: todos).
    solo: &'static [&'static str],
}

const ARCHIVOS: [Archivo; 2] = [
    Archivo {
        url: "https://github.com/alphacep/vosk-api/releases/download/v0.3.45/vosk-win64-0.3.45.zip",
        bytes: 14_882_445,
        sha256: "f1dcc9cca460630f81ea8f71794f69c80bed6556d2a4e6237b5785e1d2dff34b",
        solo: &["libvosk.dll", "libstdc++-6.dll", "libwinpthread-1.dll", "libgcc_s_seh-1.dll"],
    },
    Archivo {
        url: "https://alphacephei.com/vosk/models/vosk-model-small-es-0.42.zip",
        bytes: 39_817_833,
        sha256: "09b239888f633ef2f0b4e09736e3d9936acfd810bc65d53fad45261762c6511f",
        solo: &[],
    },
];

fn carpeta() -> Option<PathBuf> {
    super::carpeta_config().map(|d| d.join("voz"))
}

/// El reconocedor ya se bajó. La carpeta aparece entera o no aparece.
pub fn instalada() -> bool {
    carpeta().is_some_and(|d| d.is_dir())
}

/// Baja el reconocedor y lo deja listo.
pub fn bajar() -> Task<Msj> {
    Task::stream(desde_un_hilo(|tx| {
        let mut antes = 0;
        let todo: u64 = ARCHIVOS.iter().map(|a| a.bytes).sum();
        let r = bajar_todo(&mut |bytes| {
            let p = (bytes * 100 / todo).min(99) as u8;
            if p != antes {
                antes = p;
                let _ = tx.unbounded_send(Aviso::Bajado(p));
            }
        });
        let _ = tx.unbounded_send(r.map_or_else(Aviso::Fallo, |()| Aviso::Listo));
    }))
}

/// Baja los dos paquetes, los revisa y arma la carpeta. Avisa los bytes.
pub fn bajar_todo(avisar: &mut dyn FnMut(u64)) -> Result<(), String> {
    let destino = carpeta().ok_or(t("error.sin_carpeta"))?;
    let nueva = destino.with_extension("nueva");
    let _ = std::fs::remove_dir_all(&nueva);
    let agente: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_recv_body(Some(Duration::from_secs(1800)))
        .build()
        .into();
    let sin_red = |_: String| t("voz.sin_red").to_owned();
    let mut bajados = 0;
    for a in &ARCHIVOS {
        let mut cuerpo =
            agente.get(a.url).call().map_err(|e| sin_red(e.to_string()))?.into_body().into_reader().take(a.bytes + 1);
        let mut datos = Vec::with_capacity(a.bytes as usize);
        let mut trozo = vec![0; 1 << 16];
        loop {
            let n = cuerpo.read(&mut trozo).map_err(|e| sin_red(e.to_string()))?;
            if n == 0 {
                break;
            }
            datos.extend_from_slice(&trozo[..n]);
            avisar(bajados + datos.len() as u64);
        }
        bajados += a.bytes;
        desempacar(&datos, a, &nueva)?;
    }
    std::fs::rename(&nueva, &destino).map_err(|e| e.to_string())
}

/// Saca los archivos de un paquete, solo si es exactamente el esperado.
fn desempacar(datos: &[u8], a: &Archivo, dir: &Path) -> Result<(), String> {
    let huella: String = Sha256::digest(datos).iter().map(|b| format!("{b:02x}")).collect();
    if huella != a.sha256 {
        return Err(t("voz.archivo_cambiado").to_owned());
    }
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(datos)).map_err(|e| e.to_string())?;
    for i in 0..z.len() {
        let mut f = z.by_index(i).map_err(|e| e.to_string())?;
        // Sin la carpeta de arriba, que lleva la versión en el nombre.
        let Some(ruta) = f.enclosed_name().map(|r| r.components().skip(1).collect::<PathBuf>()) else { continue };
        let sobra = !a.solo.is_empty() && !a.solo.iter().any(|s| Path::new(s) == ruta);
        if f.is_dir() || sobra {
            continue;
        }
        let ruta = dir.join(if a.solo.is_empty() { Path::new("modelo").join(ruta) } else { ruta });
        std::fs::create_dir_all(ruta.parent().unwrap_or(dir))
            .and_then(|()| std::fs::File::create(&ruta))
            .and_then(|mut destino| std::io::copy(&mut f, &mut destino))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Corre `f` en un hilo y pasa lo que avisa a la app. Si la app deja de
/// escuchar, el canal se cierra y el hilo termina.
fn desde_un_hilo(f: impl FnOnce(mpsc::UnboundedSender<Aviso>) + Send + 'static) -> impl Stream<Item = Msj> {
    iced::stream::channel(8, async move |mut tx: mpsc::Sender<Msj>| {
        let (enviar, mut recibir) = mpsc::unbounded();
        std::thread::spawn(move || f(enviar));
        while let Some(a) = recibir.next().await {
            if tx.send(Msj::Voz(a)).await.is_err() {
                return;
            }
        }
    })
}

/// Escucha el micrófono de Windows hasta que la app deja de mirar.
pub fn escuchar() -> impl Stream<Item = Msj> {
    desde_un_hilo(|tx| {
        if let Err(e) = escuchar_en(&tx) {
            let _ = tx.unbounded_send(Aviso::Fallo(e));
        }
    })
}

fn escuchar_en(tx: &mpsc::UnboundedSender<Aviso>) -> Result<(), String> {
    let sin_microfono = |e: cpal::Error| tf("voz.microfono", &[&e]);
    let microfono = cpal::default_host().default_input_device().ok_or(t("voz.sin_microfono"))?;
    let config = microfono.default_input_config().map_err(sin_microfono)?;
    let (canales, frecuencia) = (usize::from(config.channels()).max(1), config.sample_rate());
    let mut oido = Oido::nuevo(frecuencia)?;
    let (mandar, recibir) = std::sync::mpsc::channel::<Result<Vec<i16>, String>>();
    let roto = mandar.clone();
    // cpal convierte cualquier formato del micrófono a través de `f32`.
    macro_rules! abrir {
        ($t:ty) => {
            microfono.build_input_stream(
                config.config(),
                move |d: &[$t], _: &cpal::InputCallbackInfo| {
                    let uno = |c: &[$t]| {
                        let suma: f32 = c.iter().map(|&x| <f32 as cpal::FromSample<$t>>::from_sample_(x)).sum();
                        (suma / canales as f32 * 32767.0).clamp(-32767.0, 32767.0) as i16
                    };
                    let _ = mandar.send(Ok(d.chunks(canales).map(uno).collect()));
                },
                move |e| {
                    let _ = roto.send(Err(tf("voz.microfono", &[&e])));
                },
                None,
            )
        };
    }
    let flujo = match config.sample_format() {
        cpal::SampleFormat::F32 => abrir!(f32),
        cpal::SampleFormat::I16 => abrir!(i16),
        cpal::SampleFormat::I32 => abrir!(i32),
        cpal::SampleFormat::U16 => abrir!(u16),
        otro => return Err(tf("voz.microfono", &[&otro])),
    }
    .map_err(sin_microfono)?;
    flujo.play().map_err(sin_microfono)?;
    let _ = tx.unbounded_send(Aviso::Oido(String::new(), None));
    // Windows da silencio perfecto si la privacidad bloquea el micrófono.
    let mut mudo = Some(0);
    while !tx.is_closed() {
        let datos = match recibir.recv_timeout(Duration::from_millis(300)) {
            Ok(d) => d?,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
            Err(e) => return Err(tf("voz.microfono", &[&e])),
        };
        if let Some(n) = mudo {
            mudo = if datos.iter().all(|x| *x == 0) { Some(n + datos.len()) } else { None };
            if n > frecuencia as usize * 5 {
                let _ = tx.unbounded_send(Aviso::SinSonido);
                mudo = None;
            }
        }
        if let Some((se_oye, firme)) = oido.oir(&datos) {
            let _ = tx.unbounded_send(Aviso::Oido(se_oye, firme));
        }
    }
    Ok(())
}

/// El reconocedor en marcha.
pub struct Oido {
    vosk: Vosk,
    antes: String,
    firme: Option<String>,
}

impl Oido {
    pub fn nuevo(frecuencia: u32) -> Result<Self, String> {
        let dir = carpeta().filter(|d| d.is_dir()).ok_or(t("voz.archivo_cambiado"))?;
        Ok(Self { vosk: Vosk::nuevo(&dir, frecuencia)?, antes: String::new(), firme: None })
    }

    /// Más sonido (un canal). Si se oye algo nuevo: el texto, y la parte que
    /// ya se puede entender.
    pub fn oir(&mut self, sonido: &[i16]) -> Option<(String, Option<String>)> {
        let (termino, json) = self.vosk.oir(sonido);
        self.contar(&json, termino)
    }

    /// Lo que quedó sin decir al terminar un audio.
    pub fn terminar(&mut self) -> Option<(String, Option<String>)> {
        let json = self.vosk.terminar();
        self.contar(&json, true)
    }

    fn contar(&mut self, json: &str, termino: bool) -> Option<(String, Option<String>)> {
        let texto = texto_de(json);
        if texto.is_empty() || (!termino && texto == self.antes) {
            return None;
        }
        let firme = if termino { Some(texto.clone()) } else { voz::parte_firme(&texto) };
        let nuevo = firme.clone().filter(|_| termino || firme != self.firme);
        self.firme = if termino { None } else { firme };
        self.antes = if termino { String::new() } else { texto.clone() };
        Some((texto, nuevo))
    }
}

/// El texto de `{"text" : "juan catorce tres"}` (o `partial`). El modelo solo
/// escribe palabras: no hay comillas adentro.
fn texto_de(json: &str) -> String {
    json.split_once(':').and_then(|(_, v)| v.split('"').nth(1)).unwrap_or_default().trim().to_owned()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_texto_sale_del_json() {
        assert_eq!(texto_de("{\n  \"text\" : \"juan catorce tres\"\n}"), "juan catorce tres");
        assert_eq!(texto_de("{\n  \"partial\" : \"\"\n}"), "");
        assert_eq!(texto_de("roto"), "");
    }

    /// Un paquete que no es el esperado no escribe nada.
    #[test]
    fn un_paquete_cambiado_no_se_abre() {
        let dir = std::env::temp_dir().join(format!("versebeam-voz-{}", std::process::id()));
        for a in &ARCHIVOS {
            assert!(desempacar(b"PK otra cosa", a, &dir).is_err());
        }
        assert!(!dir.exists());
    }
}
