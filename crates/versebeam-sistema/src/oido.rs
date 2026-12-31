//! Escuchar al predicador: el micrófono y el reconocedor (Vosk), que corre en
//! esta computadora. El audio no se guarda ni sale de acá.
//!
//! El programa no trae el reconocedor: se baja una vez, si el operador lo pide.

use crate::vosk::{self, Vosk};
use cpal::traits::{DeviceTrait as _, HostTrait as _, StreamTrait as _};
use sha2::{Digest as _, Sha256};
use std::collections::VecDeque;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};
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
    /// Los archivos del reconocedor no sirven: hay que bajarlos otra vez.
    Roto(String),
    /// No pasó nada: solo pregunta si hay que seguir. No es para mostrar.
    Sigue,
}

/// Recibe los avisos, y contesta `false` cuando ya no interesa seguir.
type Avisar<'a> = &'a mut dyn FnMut(Aviso) -> bool;

struct Archivo<'a> {
    url: &'a str,
    bytes: u64,
    sha256: &'a str,
    /// Los que hacen falta (vacío: todos).
    solo: &'a [&'a str],
}

const ARCHIVOS: [Archivo<'static>; 2] = [
    #[cfg(target_os = "macos")]
    Archivo {
        // La última que publicaron para Mac: sirve en las dos clases de procesador.
        url: "https://github.com/alphacep/vosk-api/releases/download/v0.3.42/vosk-osx-0.3.42.zip",
        bytes: 4_702_506,
        sha256: "65395f196c9d0583d79949142b25560acaf9c295f36284e18433097f3adb0ea1",
        solo: &["libvosk.dylib"],
    },
    #[cfg(not(target_os = "macos"))]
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

/// El reconocedor en este sistema.
pub const BIBLIOTECA: &str = if cfg!(target_os = "macos") { "libvosk.dylib" } else { "libvosk.dll" };

/// Lo que tiene que haber en la carpeta, y cuánto mide.
pub const PIEZAS: [(&str, u64); if cfg!(target_os = "macos") { 13 } else { 16 }] = [
    #[cfg(target_os = "macos")]
    (BIBLIOTECA, 12_533_472),
    #[cfg(not(target_os = "macos"))]
    ("libgcc_s_seh-1.dll", 606_425),
    #[cfg(not(target_os = "macos"))]
    ("libstdc++-6.dll", 26_619_146),
    #[cfg(not(target_os = "macos"))]
    (BIBLIOTECA, 26_447_872),
    #[cfg(not(target_os = "macos"))]
    ("libwinpthread-1.dll", 366_907),
    ("modelo/am/final.mdl", 16_098_256),
    ("modelo/conf/mfcc.conf", 155),
    ("modelo/conf/model.conf", 289),
    ("modelo/graph/disambig_tid.int", 50),
    ("modelo/graph/Gr.fst", 21_818_215),
    ("modelo/graph/HCLr.fst", 12_226_498),
    ("modelo/graph/phones/word_boundary.int", 1_131),
    ("modelo/ivector/final.dubm", 168_048),
    ("modelo/ivector/final.ie", 9_927_287),
    ("modelo/ivector/final.mat", 44_975),
    ("modelo/ivector/global_cmvn.stats", 1_081),
    ("modelo/ivector/splice.conf", 35),
];

/// Cuánto se espera a una red que dejó de responder.
const ESPERA_RED: Duration = Duration::from_secs(20);
/// Sin sonido tanto tiempo, algo pasa. Y lo que se dijo hace más que esto ya
/// no sirve: si el reconocedor se atrasa, se lo saltea.
const TRES_SEGUNDOS: Duration = Duration::from_secs(3);

fn carpeta() -> Option<PathBuf> {
    crate::archivos::carpeta_config().map(|d| d.join("voz"))
}

fn completa(dir: &Path) -> bool {
    PIEZAS.iter().all(|(ruta, bytes)| std::fs::metadata(dir.join(ruta)).is_ok_and(|m| m.len() == *bytes))
}

/// El reconocedor ya se bajó y está entero.
pub fn instalada() -> bool {
    carpeta().is_some_and(|d| completa(&d))
}

/// Baja el reconocedor en un hilo propio y lo deja listo. Si `avisar` contesta
/// `false`, deja de bajar.
pub fn bajar(mut avisar: impl FnMut(Aviso) -> bool + Send + 'static) {
    std::thread::spawn(move || {
        let mut antes = 0;
        let todo: u64 = ARCHIVOS.iter().map(|a| a.bytes).sum();
        let r = bajar_todo(&mut |bytes| {
            let p = (bytes * 100 / todo).min(99) as u8;
            avisar(if p == std::mem::replace(&mut antes, p) { Aviso::Sigue } else { Aviso::Bajado(p) })
        });
        avisar(r.map_or_else(Aviso::Fallo, |()| Aviso::Listo));
    });
}

/// Baja los dos paquetes, los revisa y arma la carpeta. `seguir` recibe los
/// bytes que van y dice si se sigue.
pub fn bajar_todo(seguir: &mut dyn FnMut(u64) -> bool) -> Result<(), String> {
    let destino = carpeta().ok_or(t("error.sin_carpeta"))?;
    bajar_en(&ARCHIVOS, &destino, ESPERA_RED, seguir)?;
    if completa(&destino) { Ok(()) } else { Err(t("voz.archivo_cambiado").to_owned()) }
}

fn bajar_en(
    archivos: &[Archivo],
    destino: &Path,
    espera: Duration,
    seguir: &mut dyn FnMut(u64) -> bool,
) -> Result<(), String> {
    // Cada intento arma la suya: el anterior puede estar terminando de cortarse.
    static INTENTO: AtomicU32 = AtomicU32::new(0);
    let n = INTENTO.fetch_add(1, Ordering::Relaxed);
    let nueva = destino.with_extension(format!("nueva-{}-{n}", std::process::id()));
    let r = bajar_paquetes(archivos, &nueva, espera, seguir).and_then(|()| {
        let vieja = nueva.with_extension("vieja");
        if destino.exists() {
            std::fs::rename(destino, &vieja).map_err(|e| e.to_string())?;
        }
        let r = std::fs::rename(&nueva, destino).map_err(|e| e.to_string());
        let _ = std::fs::remove_dir_all(&vieja);
        r
    });
    let _ = std::fs::remove_dir_all(&nueva);
    r
}

fn bajar_paquetes(
    archivos: &[Archivo],
    dir: &Path,
    espera: Duration,
    seguir: &mut dyn FnMut(u64) -> bool,
) -> Result<(), String> {
    let agente: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(espera))
        .timeout_recv_response(Some(espera))
        .timeout_per_read(Some(espera))
        .build()
        .into();
    let sin_red = |_: String| t("voz.sin_red").to_owned();
    let mut bajados = 0;
    for a in archivos {
        let mut cuerpo =
            agente.get(a.url).call().map_err(|e| sin_red(e.to_string()))?.into_body().into_reader().take(a.bytes + 1);
        let mut datos = Vec::with_capacity(a.bytes as usize);
        let mut trozo = vec![0; 1 << 16];
        loop {
            let n = cuerpo.read(&mut trozo).map_err(|e| sin_red(e.to_string()))?;
            datos.extend_from_slice(&trozo[..n]);
            if !seguir(bajados + datos.len() as u64) {
                return Err(String::new());
            }
            if n == 0 {
                break;
            }
        }
        // Se cortó a la mitad: no es un archivo cambiado, es la red.
        if (datos.len() as u64) < a.bytes {
            return Err(sin_red(String::new()));
        }
        bajados += a.bytes;
        desempacar(&datos, a, dir)?;
    }
    Ok(())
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

/// Escucha el micrófono en un hilo propio hasta que `avisar`
/// contesta `false`. Se le pregunta varias veces por segundo, haya o no algo
/// que decir: así el micrófono se cierra enseguida al apagarlo.
pub fn escuchar(mut avisar: impl FnMut(Aviso) -> bool + Send + 'static) {
    std::thread::spawn(move || {
        let mut reconocer = |frecuencia| {
            let mut oido = Oido::nuevo(frecuencia)?;
            Ok(Box::new(move |sonido: &[i16]| oido.oir(sonido)) as Reconocer)
        };
        if let Err(a) = escuchar_en(&mut avisar, &mut abrir_microfono, &mut reconocer) {
            avisar(a);
        }
    });
}

/// Recibe sonido y dice lo que se oye, y la parte que ya se puede entender.
type Reconocer = Box<dyn FnMut(&[i16]) -> Option<(String, Option<String>)>>;

enum Sonido {
    Datos(Vec<i16>),
    /// El micrófono dejó de servir: hay que abrirlo otra vez.
    Corte,
}

struct Microfono {
    recibir: Receiver<Sonido>,
    frecuencia: u32,
    /// Mientras vive, el micrófono está abierto.
    _flujo: Option<cpal::Stream>,
}

/// ¿Con este error el micrófono sigue andando solo?
fn pasajero(e: cpal::ErrorKind) -> bool {
    matches!(e, cpal::ErrorKind::DeviceChanged | cpal::ErrorKind::Xrun | cpal::ErrorKind::RealtimeDenied)
}

fn abrir_microfono() -> Result<Microfono, String> {
    let sin_microfono = |e: cpal::Error| tf("voz.microfono", &[&e]);
    let microfono = cpal::default_host().default_input_device().ok_or(t("voz.sin_microfono"))?;
    let config = microfono.default_input_config().map_err(sin_microfono)?;
    let (canales, frecuencia) = (usize::from(config.channels()).max(1), config.sample_rate());
    let (mandar, recibir) = std::sync::mpsc::channel();
    let corte = mandar.clone();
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
                    let _ = mandar.send(Sonido::Datos(d.chunks(canales).map(uno).collect()));
                },
                move |e: cpal::Error| {
                    if !pasajero(e.kind()) {
                        let _ = corte.send(Sonido::Corte);
                    }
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
    Ok(Microfono { recibir, frecuencia, _flujo: Some(flujo) })
}

/// Abre el micrófono y escucha; si se corta, lo vuelve a abrir. Que no se
/// pueda la primera vez se dice y termina.
fn escuchar_en(
    avisar: Avisar,
    abrir: &mut dyn FnMut() -> Result<Microfono, String>,
    reconocer: &mut dyn FnMut(u32) -> Result<Reconocer, String>,
) -> Result<(), Aviso> {
    let (mut anduvo, mut avisado) = (false, false);
    while avisar(Aviso::Sigue) {
        match abrir() {
            Ok(m) => {
                let mut oir = reconocer(m.frecuencia).map_err(Aviso::Roto)?;
                if !std::mem::replace(&mut anduvo, true) {
                    avisar(Aviso::Oido(String::new(), None));
                }
                oir_de(&m, avisar, &mut oir, &mut avisado);
            }
            Err(e) if !anduvo => return Err(Aviso::Fallo(e)),
            Err(_) => avisar_sin_sonido(avisar, &mut avisado),
        }
        if avisar(Aviso::Sigue) {
            std::thread::sleep(Duration::from_millis(500));
        }
    }
    Ok(())
}

/// Una vez por cada silencio, no una por intento.
fn avisar_sin_sonido(avisar: Avisar, avisado: &mut bool) {
    if !std::mem::replace(avisado, true) {
        avisar(Aviso::SinSonido);
    }
}

/// Escucha un micrófono abierto hasta que se corta o deja de mandar.
fn oir_de(m: &Microfono, avisar: Avisar, oir: &mut Reconocer, avisado: &mut bool) {
    let tope = m.frecuencia as usize * TRES_SEGUNDOS.as_secs() as usize;
    let mut cola: VecDeque<Vec<i16>> = VecDeque::new();
    let mut ultimo = Instant::now();
    // Windows da silencio perfecto si la privacidad bloquea el micrófono. Solo
    // cuenta al empezar: con cancelación de ruido, una pausa también es cero.
    let mut mudo = Some(0);
    while avisar(Aviso::Sigue) {
        if cola.is_empty() {
            match m.recibir.recv_timeout(Duration::from_millis(300)) {
                Ok(Sonido::Datos(d)) => cola.push_back(d),
                Ok(Sonido::Corte) | Err(RecvTimeoutError::Disconnected) => return,
                Err(RecvTimeoutError::Timeout) if ultimo.elapsed() >= TRES_SEGUNDOS => {
                    return avisar_sin_sonido(avisar, avisado);
                }
                Err(RecvTimeoutError::Timeout) => continue,
            }
        }
        for s in m.recibir.try_iter() {
            match s {
                Sonido::Datos(d) => cola.push_back(d),
                Sonido::Corte => return,
            }
        }
        let mut atraso: usize = cola.iter().map(Vec::len).sum();
        while atraso > tope {
            atraso -= cola.pop_front().map_or(atraso, |d| d.len());
        }
        let Some(datos) = cola.pop_front() else { continue };
        ultimo = Instant::now();
        if datos.iter().any(|x| *x != 0) {
            (mudo, *avisado) = (None, false);
        } else if let Some(n) = &mut mudo {
            *n += datos.len();
            if *n >= tope {
                avisar_sin_sonido(avisar, avisado);
            }
        }
        if let Some((se_oye, firme)) = oir(&datos) {
            avisar(Aviso::Oido(se_oye, firme));
        }
    }
}

/// El reconocedor en marcha.
pub struct Oido {
    vosk: Vosk,
    antes: String,
    firme: Option<String>,
}

impl Oido {
    pub fn nuevo(frecuencia: u32) -> Result<Self, String> {
        let dir = carpeta().filter(|d| completa(d)).ok_or(t("voz.archivo_cambiado"))?;
        Ok(Self { vosk: Vosk::nuevo(vosk::modelo(&dir)?, frecuencia)?, antes: String::new(), firme: None })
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

    /// Un micrófono de mentira que manda lo que se le dé.
    fn de_mentira() -> (std::sync::mpsc::Sender<Sonido>, Microfono) {
        let (mandar, recibir) = std::sync::mpsc::channel();
        (mandar, Microfono { recibir, frecuencia: 1000, _flujo: None })
    }

    fn vacio(_: u32) -> Result<Reconocer, String> {
        Ok(Box::new(|d: &[i16]| Some((format!("{} {}", d[0], d.len()), None))))
    }

    fn oidos(avisos: Vec<Aviso>) -> Vec<String> {
        avisos
            .into_iter()
            .map(|a| match a {
                Aviso::Oido(t, _) => t,
                otro => format!("{otro:?}"),
            })
            .collect()
    }

    /// Junta los avisos; los que solo preguntan si se sigue, no.
    fn juntar(avisos: &mut Vec<Aviso>) -> impl FnMut(Aviso) -> bool {
        |a| {
            if !matches!(a, Aviso::Sigue) {
                avisos.push(a);
            }
            true
        }
    }

    /// Se desenchufa el micrófono en medio del culto y vuelve: se sigue
    /// escuchando, sin que nadie toque nada.
    #[test]
    fn el_microfono_que_se_corta_se_vuelve_a_abrir() {
        let (mut avisos, cerrado) = (Vec::new(), std::cell::Cell::new(false));
        let mut avisar = |a| !cerrado.get() && juntar(&mut avisos)(a);
        let mut veces = 0;
        let mut abrir = || {
            veces += 1;
            let (mandar, m) = de_mentira();
            let datos = |x| mandar.send(Sonido::Datos(vec![x; 10])).expect("abierto");
            match veces {
                1 => {
                    datos(1);
                    Ok(m)
                }
                2 => Err("desenchufado".into()),
                3 => {
                    datos(3);
                    Ok(m)
                }
                _ => {
                    cerrado.set(true);
                    Err("fin".into())
                }
            }
        };
        assert!(escuchar_en(&mut avisar, &mut abrir, &mut vacio).is_ok());
        assert_eq!(oidos(avisos), ["", "1 10", "SinSonido", "3 10"]);
    }

    /// Que no haya micrófono al empezar se dice, y no se insiste.
    #[test]
    fn sin_microfono_al_empezar_se_dice() {
        let mut avisar = |_| true;
        let r = escuchar_en(&mut avisar, &mut || Err("no hay".into()), &mut vacio);
        assert!(matches!(r, Err(Aviso::Fallo(e)) if e == "no hay"));
        let r = escuchar_en(&mut avisar, &mut || Ok(de_mentira().1), &mut |_| Err("roto".into()));
        assert!(matches!(r, Err(Aviso::Roto(e)) if e == "roto"));
    }

    /// Un sonido perdido o un cambio de parlantes no apaga nada.
    #[test]
    fn los_errores_chicos_del_microfono_no_cortan() {
        use cpal::ErrorKind::{DeviceChanged, DeviceNotAvailable, RealtimeDenied, StreamInvalidated, Xrun};
        assert!([DeviceChanged, Xrun, RealtimeDenied].into_iter().all(pasajero));
        assert!(![DeviceNotAvailable, StreamInvalidated].into_iter().any(pasajero));
    }

    /// Si la computadora se atrasa, se saltea lo viejo: el versículo de hace
    /// un minuto ya no sirve.
    #[test]
    fn lo_que_quedo_atras_se_saltea() {
        let mut avisos = Vec::new();
        let (mandar, m) = de_mentira();
        for i in 1..=100 {
            mandar.send(Sonido::Datos(vec![i; 100])).expect("abierto");
        }
        drop(mandar);
        oir_de(&m, &mut juntar(&mut avisos), &mut vacio(1000).expect("reconocedor"), &mut false);
        let o = oidos(avisos);
        // 3 s de 1.000 muestras por segundo son los últimos 30 trozos.
        assert_eq!((o.first().map(String::as_str), o.len()), (Some("71 100"), 30));
    }

    /// Silencio perfecto tres segundos (Windows lo bloquea) o ningún dato.
    #[test]
    fn tres_segundos_sin_sonido_se_dicen_una_vez() {
        let mut avisos = Vec::new();
        let (mandar, m) = de_mentira();
        for _ in 0..80 {
            mandar.send(Sonido::Datos(vec![0; 50])).expect("abierto");
        }
        let mut avisado = false;
        let empezo = Instant::now();
        let mut nada: Reconocer = Box::new(|_| None);
        // Cuatro segundos de ceros, y después ni un dato más.
        oir_de(&m, &mut juntar(&mut avisos), &mut nada, &mut avisado);
        assert!(empezo.elapsed() >= TRES_SEGUNDOS && avisado);
        assert_eq!(oidos(avisos), ["SinSonido"]);
    }

    /// Apagar la voz mientras nadie habla cierra el micrófono enseguida.
    #[test]
    fn apagar_en_silencio_no_espera_a_que_alguien_hable() {
        let (_mandar, m) = de_mentira();
        let mut quedan = 2;
        let mut avisar = |a| {
            assert!(matches!(a, Aviso::Sigue), "{a:?}");
            quedan -= 1;
            quedan > 0
        };
        let empezo = Instant::now();
        oir_de(&m, &mut avisar, &mut vacio(1000).expect("reconocedor"), &mut false);
        assert!(empezo.elapsed() < TRES_SEGUNDOS);
    }

    /// Falta un archivo, o quedó cortado: no está instalado.
    #[test]
    fn una_carpeta_a_medias_no_cuenta() {
        let dir = carpeta_de_prueba("a-medias");
        assert!(!completa(&dir));
        for (ruta, bytes) in PIEZAS {
            let ruta = dir.join(ruta);
            std::fs::create_dir_all(ruta.parent().expect("carpeta")).expect("crear");
            std::fs::File::create(ruta).and_then(|f| f.set_len(bytes)).expect("archivo");
        }
        assert!(completa(&dir));
        std::fs::File::create(dir.join(BIBLIOTECA)).and_then(|f| f.set_len(9)).expect("cortar");
        assert!(!completa(&dir));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn carpeta_de_prueba(nombre: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("versebeam-oido-{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("carpeta");
        dir
    }

    /// Un servidor en esta computadora: manda `datos` y, si `cuelga`, se queda
    /// callado con la mitad.
    fn servidor(datos: Vec<u8>, cuelga: bool) -> String {
        use std::io::Write as _;
        let s = std::net::TcpListener::bind("127.0.0.1:0").expect("puerto");
        let url = format!("http://{}/voz.zip", s.local_addr().expect("dirección"));
        std::thread::spawn(move || {
            for c in s.incoming().flatten() {
                let mut c = c;
                let _ = c.read(&mut [0; 2048]);
                let _ = write!(c, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", datos.len());
                let _ = c.write_all(&datos[..if cuelga { datos.len() / 2 } else { datos.len() }]);
                let _ = c.flush();
                if cuelga {
                    std::thread::sleep(Duration::from_secs(5));
                }
            }
        });
        url
    }

    fn paquete() -> (Vec<u8>, String) {
        use std::io::Write as _;
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (n, t) in [("vosk-1/libvosk.dll", "la que sirve"), ("vosk-1/vosk_api.h", "sobra")] {
            z.start_file(n, zip::write::SimpleFileOptions::default()).expect("zip");
            z.write_all(t.as_bytes()).expect("zip");
        }
        let datos = z.finish().expect("zip").into_inner();
        let huella = Sha256::digest(&datos).iter().map(|b| format!("{b:02x}")).collect();
        (datos, huella)
    }

    /// La bajada entera, de verdad, contra un servidor local.
    #[test]
    fn se_baja_se_corta_y_se_reemplaza() {
        let dir = carpeta_de_prueba("bajar");
        let destino = dir.join("voz");
        let (datos, huella) = paquete();
        let bytes = datos.len() as u64;
        let sirve = servidor(datos.clone(), false);
        let a = [Archivo { url: &sirve, bytes, sha256: &huella, solo: &["libvosk.dll"] }];
        // Había una a medias: se reemplaza.
        std::fs::create_dir_all(&destino).expect("carpeta");
        std::fs::write(destino.join("resto"), "viejo").expect("resto");
        let mut van = 0;
        let mut seguir = |n| {
            van = n;
            true
        };
        bajar_en(&a, &destino, ESPERA_RED, &mut seguir).expect("bajar");
        assert_eq!(van, bytes);
        assert_eq!(std::fs::read_to_string(destino.join("libvosk.dll")).expect("dll"), "la que sirve");
        assert!(!destino.join("vosk_api.h").exists() && !destino.join("resto").exists());
        // Cancelar no toca lo que había ni deja nada tirado.
        assert!(bajar_en(&a, &destino, ESPERA_RED, &mut |_| false).is_err());
        // Una red que se queda callada no espera media hora.
        let cuelga = servidor(datos, true);
        let b = [Archivo { url: &cuelga, bytes, sha256: &huella, solo: &[] }];
        let empezo = Instant::now();
        let e = bajar_en(&b, &destino, Duration::from_millis(300), &mut |_| true).expect_err("colgada");
        assert!(empezo.elapsed() < Duration::from_secs(4), "{:?}", empezo.elapsed());
        assert_eq!(e, t("voz.sin_red"));
        assert!(destino.join("libvosk.dll").exists());
        assert_eq!(std::fs::read_dir(&dir).expect("carpeta").count(), 1, "quedó algo tirado");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
