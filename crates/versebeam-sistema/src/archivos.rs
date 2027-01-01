//! Lo que queda guardado en esta computadora: preferencias, portada, canciones,
//! lista, Biblias y fotos.

use crate::imagen::FotoLeida;
use crate::{diapositivas, medios};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use versebeam_core::cancion::{self, Cancion, Item};
use versebeam_core::cita::citas_en;
use versebeam_core::estado::{MAX_LISTA, revisar_iglesia};
use versebeam_core::pegados::Pegados;
use versebeam_core::textos::{t, tf};
use versebeam_core::traer;
use versebeam_core::{
    Biblia,
    estado::{Estado, Iglesia, Propio},
    iglesia::Paquete,
    preferencias::Preferencias,
};

/// Carpeta donde esta computadora guarda todo: `%APPDATA%\Versebeam`, o
/// `~/Library/Application Support/Versebeam` en una Mac.
pub fn carpeta_config() -> Option<PathBuf> {
    let base = std::env::var_os("VERSEBEAM_CONFIG")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("Versebeam")))
        .or_else(|| cfg!(target_os = "macos").then(dirs::config_dir)?.map(|d| d.join("Versebeam")))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".versebeam")))?;
    Some(base)
}

/// Preferencias guardadas; si no hay o no se entienden, las de siempre.
pub fn leer_preferencias() -> Preferencias {
    carpeta_config()
        .and_then(|d| std::fs::read_to_string(d.join("preferencias.txt")).ok())
        .map_or_else(Preferencias::default, |t| Preferencias::de_texto(&t))
}

/// Por qué no se pudo, como se lo diría una persona a otra.
fn motivo(e: &std::io::Error) -> String {
    use std::io::ErrorKind::{PermissionDenied, QuotaExceeded, ReadOnlyFilesystem, StorageFull};
    // Lo tiene abierto el antivirus o una copia en la nube.
    let en_uso = cfg!(windows) && matches!(e.raw_os_error(), Some(32 | 33));
    let clave = match e.kind() {
        _ if en_uso => "error.en_uso",
        PermissionDenied | ReadOnlyFilesystem => "error.sin_permiso",
        StorageFull | QuotaExceeded => "error.disco_lleno",
        _ => return tf("error.sin_escribir", &[e]),
    };
    t(clave).to_owned()
}

/// Escribe varios archivos sin pisar ninguno hasta que todos estén enteros en
/// el disco: si falta lugar o se corta la luz, queda lo de antes.
pub fn escribir(archivos: &[(PathBuf, Vec<u8>)]) -> Result<(), String> {
    use std::io::Write as _;
    let nuevo = |r: &PathBuf| r.with_added_extension("nuevo");
    let r = (|| {
        for (ruta, datos) in archivos {
            let mut f = std::fs::File::create(nuevo(ruta))?;
            f.write_all(datos)?;
            f.sync_all()?;
        }
        archivos.iter().try_for_each(|(ruta, _)| std::fs::rename(nuevo(ruta), ruta))
    })();
    r.map_err(|e: std::io::Error| {
        for (ruta, _) in archivos {
            let _ = std::fs::remove_file(nuevo(ruta));
        }
        motivo(&e)
    })
}

/// La misma, creada si no estaba.
pub fn carpeta_lista() -> Result<PathBuf, String> {
    let dir = carpeta_config().ok_or(t("error.sin_carpeta"))?;
    std::fs::create_dir_all(&dir).map_err(|e| motivo(&e))?;
    Ok(dir)
}

fn de_preferencias(dir: &std::path::Path, p: &Preferencias) -> (PathBuf, Vec<u8>) {
    (dir.join("preferencias.txt"), p.a_texto().into_bytes())
}

pub fn guardar_preferencias(p: &Preferencias) -> Result<(), String> {
    escribir(&[de_preferencias(&carpeta_lista()?, p)])
}

/// Lee la portada guardada: nombre, ciudad y, si hay, la ruta del logo.
pub fn leer_iglesia() -> Option<(Iglesia, Option<PathBuf>)> {
    let dir = carpeta_config()?;
    let texto = std::fs::read_to_string(dir.join("portada.txt")).ok()?;
    let iglesia = iglesia_de_texto(&texto)?;
    let logo = logos(&dir).into_iter().find(|r| r.exists());
    Some((iglesia, logo))
}

pub fn iglesia_de_texto(texto: &str) -> Option<Iglesia> {
    let mut i = Iglesia::default();
    for linea in texto.lines() {
        match linea.split_once('\t') {
            Some(("nombre", v)) => i.nombre = v.trim().to_owned(),
            Some(("ciudad", v)) => i.ciudad = v.trim().to_owned(),
            _ => {}
        }
    }
    // Escrita a mano, también pasa por las reglas del formulario.
    (!i.nombre.is_empty()).then_some(i).and_then(|i| revisar_iglesia(&i).ok()).map(|(i, _)| i)
}

/// Guarda la portada y copia el logo elegido. Devuelve dónde quedó el logo.
pub fn guardar_iglesia(i: &Iglesia, logo: Option<&std::path::Path>) -> Result<Option<PathBuf>, String> {
    let dir = carpeta_lista()?;
    let (archivos, queda) = de_iglesia(&dir, i, logo.map(|r| (r, None)))?;
    escribir(&archivos)?;
    quitar_otros_logos(&dir, queda.as_ref());
    Ok(queda)
}

type Archivos = Vec<(PathBuf, Vec<u8>)>;

/// Lo que hay que escribir para guardar la portada, y dónde queda el logo.
/// `datos`: el logo que ya se leyó (si no, se lee de su ruta).
fn de_iglesia(
    dir: &std::path::Path,
    i: &Iglesia,
    logo: Option<(&std::path::Path, Option<&[u8]>)>,
) -> Result<(Archivos, Option<PathBuf>), String> {
    let mut archivos = Archivos::new();
    let queda = match logo {
        Some((r, None)) if logos(dir).iter().any(|v| v == r) => Some(r.to_path_buf()),
        Some((r, datos)) => {
            let datos = datos.map_or_else(|| std::fs::read(r).map_err(|_| t("error.leer")), |d| Ok(d.to_vec()))?;
            let (datos, ext) = crate::imagen::para_guardar(datos)?;
            let destino = dir.join(format!("logo.{ext}"));
            archivos.push((destino.clone(), datos));
            Some(destino)
        }
        None => None,
    };
    let limpio = |t: &str| t.replace(['\t', '\n', '\r'], " ");
    let texto = format!("nombre\t{}\nciudad\t{}\n", limpio(&i.nombre), limpio(&i.ciudad));
    archivos.push((dir.join("portada.txt"), texto.into_bytes()));
    Ok((archivos, queda))
}

fn logos(dir: &std::path::Path) -> [PathBuf; 2] {
    ["logo.png", "logo.svg"].map(|n| dir.join(n))
}

fn quitar_otros_logos(dir: &std::path::Path, queda: Option<&PathBuf>) {
    for v in logos(dir).iter().filter(|v| Some(*v) != queda) {
        let _ = std::fs::remove_file(v);
    }
}

/// Lee una Biblia y deja lista la búsqueda por palabras. Tarda: va en otro hilo.
pub fn leer_biblia(datos: &[u8]) -> Result<Arc<Biblia>, String> {
    let b = Biblia::leer(datos)?;
    b.indice();
    Ok(Arc::new(b))
}

/// Una de las que vienen en el programa, con la búsqueda lista.
pub fn leer_incluida(id: &str) -> Result<Arc<Biblia>, String> {
    let b = Biblia::incluida(id)?;
    b.indice();
    Ok(Arc::new(b))
}

/// En lugar de un archivo: una de las Biblias que vienen en el programa.
const INCLUIDA: &str = "incluida:";

pub fn ruta_incluida(id: &str) -> PathBuf {
    format!("{INCLUIDA}{id}").into()
}

/// La Biblia que la iglesia abrió de un archivo: queda copiada, y se puede
/// volver a ella aunque ahora se use otra.
pub fn leer_propia() -> Result<(Arc<Biblia>, PathBuf), String> {
    let ruta = carpeta_config().ok_or_else(|| t("error.leer").to_owned())?.join(COPIA_SEGUNDA);
    let datos = std::fs::read(&ruta).map_err(|_| t("error.leer").to_owned())?;
    Ok((leer_biblia(&datos)?, ruta))
}

pub fn hay_propia() -> bool {
    ruta_propia().is_some_and(|r| r.is_file())
}

/// Dónde va esa copia, aunque todavía se esté escribiendo.
pub fn ruta_propia() -> Option<PathBuf> {
    carpeta_config().map(|d| d.join(COPIA_SEGUNDA))
}

/// La segunda versión que se usó la última vez.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SegundaGuardada {
    pub ruta: PathBuf,
    /// Se estaba usando como primera (Ctrl B).
    pub primera: bool,
    /// Salían las dos a la vez.
    pub doble: bool,
}

/// La segunda versión de la última vez: la copia que guarda la app o, si no
/// está, el archivo que se eligió. `Err` lleva el nombre del que no se pudo leer.
pub fn segunda_guardada() -> Option<Result<(SegundaGuardada, Arc<Biblia>), String>> {
    let dir = carpeta_config()?;
    let texto = std::fs::read_to_string(dir.join("segunda.txt")).ok()?;
    let mut renglones = texto.lines();
    let ruta = PathBuf::from(renglones.next()?);
    let como = renglones.next().unwrap_or_default();
    let g = SegundaGuardada { ruta, primera: como.contains("primera"), doble: como.contains("doble") };
    if let Some(id) = g.ruta.to_str().and_then(|r| r.strip_prefix(INCLUIDA)) {
        return Some(leer_incluida(id).map(|b| (g, b)));
    }
    let leer = |r: &std::path::Path| {
        let datos = std::fs::read(r).ok()?;
        leer_biblia(&datos).ok().map(|b| (b, datos))
    };
    let b = leer(&dir.join(COPIA_SEGUNDA)).map(|(b, _)| b).or_else(|| {
        // Guardada por una versión que no copiaba, o se perdió la copia.
        let (b, datos) = leer(&g.ruta)?;
        copiar_segunda(&datos);
        Some(b)
    });
    let nombre = g.ruta.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    Some(b.map(|b| (g, b)).ok_or(nombre))
}

/// La copia de la segunda versión: el archivo elegido puede estar en una
/// memoria USB que mañana no está.
const COPIA_SEGUNDA: &str = "segunda-biblia.txt";

/// Si no se puede copiar no queda la de antes: sería otra Biblia.
pub fn guardar_copia(datos: &[u8]) -> Result<(), String> {
    let copia = carpeta_lista()?.join(COPIA_SEGUNDA);
    escribir(&[(copia.clone(), datos.to_vec())]).inspect_err(|_| {
        let _ = std::fs::remove_file(copia);
    })
}

pub fn copiar_segunda(datos: &[u8]) {
    let _ = guardar_copia(datos);
}

/// Ya no sale una segunda. La copia queda: el menú la sigue ofreciendo.
pub fn soltar_segunda() -> Result<(), String> {
    match std::fs::remove_file(carpeta_lista()?.join("segunda.txt")) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(motivo(&e)),
        _ => Ok(()),
    }
}

/// Con `None` se va también la copia: la app de antes no tiene cómo volver a ella.
pub fn guardar_segunda(g: Option<&SegundaGuardada>) -> Result<(), String> {
    let dir = carpeta_lista()?;
    let ruta = dir.join("segunda.txt");
    let era_incluida = std::fs::read_to_string(&ruta).is_ok_and(|t| t.starts_with(INCLUIDA));
    match g {
        Some(g) => {
            let como =
                [(g.primera, "primera"), (g.doble, "doble")].iter().filter(|x| x.0).map(|x| x.1).collect::<Vec<_>>();
            escribir(&[(ruta, format!("{}\n{}\n", g.ruta.display(), como.join(" ")).into_bytes())])
        }
        None => {
            soltar_segunda()?;
            // Se quitó una del programa: la de la iglesia no tiene la culpa.
            if !era_incluida {
                let _ = std::fs::remove_file(dir.join(COPIA_SEGUNDA));
            }
            Ok(())
        }
    }
}

const PEGADOS: &str = "versiculos.txt";

/// Los versículos que la iglesia pegó de otra versión, y cuántos no se
/// entendieron. De un archivo con errores queda una copia: al guardar se pisa.
pub fn leer_pegados() -> (Pegados, Result<usize, String>) {
    let Some(ruta) = carpeta_config().map(|d| d.join(PEGADOS)) else { return (Pegados::default(), Ok(0)) };
    let datos = match std::fs::read(&ruta) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (Pegados::default(), Ok(0)),
        Err(e) => return (Pegados::default(), Err(e.to_string())),
        Ok(d) => d,
    };
    let (p, malos) = Pegados::de_texto(&String::from_utf8_lossy(&datos));
    if malos > 0 {
        let _ = escribir(&[(ruta.with_file_name("versiculos-con-errores.txt"), datos)]);
    }
    (p, Ok(malos))
}

pub fn guardar_pegados(p: &Pegados) -> Result<(), String> {
    escribir(&[(carpeta_lista()?.join(PEGADOS), p.a_texto().into_bytes())])
}

const TIEMPOS: &str = "tiempos.txt";

/// En qué segundo empieza cada estrofa de la música de la iglesia, por la ruta
/// del audio. Si se pierde, se aprende de nuevo.
pub fn leer_tiempos() -> BTreeMap<String, Vec<f64>> {
    let texto = carpeta_config().and_then(|d| std::fs::read_to_string(d.join(TIEMPOS)).ok()).unwrap_or_default();
    let uno = |r: &str| {
        let (ruta, t) = r.split_once('\t')?;
        let t: Vec<f64> =
            t.split(' ').map(|x| x.parse().ok().filter(|x: &f64| x.is_finite())).collect::<Option<_>>()?;
        t.is_sorted().then(|| (ruta.to_owned(), t))
    };
    texto.lines().filter_map(uno).collect()
}

pub fn guardar_tiempos(t: &BTreeMap<String, Vec<f64>>) -> Result<(), String> {
    let uno = |(r, t): (&String, &Vec<f64>)| {
        format!("{r}\t{}\n", t.iter().map(|x| format!("{x:.1}")).collect::<Vec<_>>().join(" "))
    };
    escribir(&[(carpeta_lista()?.join(TIEMPOS), t.iter().map(uno).collect::<String>().into_bytes())])
}

/// Cómo está un archivo que escribe la app.
pub(crate) enum Guardado {
    /// No dice nada: vacío o en ceros, como queda a veces si se corta la luz.
    Vacio,
    /// `aparte`: otro programa lo guardó con otras letras, y al guardarlo de
    /// nuevo cambiaría.
    Dice { texto: String, aparte: bool },
}

impl Guardado {
    pub(crate) fn de(datos: &[u8]) -> Self {
        let marcas: [&[u8]; 3] = [&[0xEF, 0xBB, 0xBF], &[0xFF, 0xFE], &[0xFE, 0xFF]];
        let resto = marcas.iter().find_map(|m| datos.strip_prefix(*m)).unwrap_or(datos);
        if resto.iter().all(|b| *b == 0 || b.is_ascii_whitespace()) {
            return Self::Vacio;
        }
        Self::Dice { texto: cancion::texto_de_archivo(datos), aparte: std::str::from_utf8(datos).is_err() }
    }
}

/// Lo que no se entendió se perdería al guardar: antes, una copia al lado. Si
/// ya estaba, es esa.
pub(crate) fn dejar_copia(ruta: &std::path::Path, datos: &[u8]) -> Result<PathBuf, String> {
    let nombre = ruta.file_stem().unwrap_or_default().to_string_lossy();
    let copia = (1..100)
        .map(|n| ruta.with_file_name(format!("{nombre}-sin-leer-{n}.txt")))
        .find(|c| !c.exists() || std::fs::read(c).is_ok_and(|d| d == datos))
        .ok_or(t("error.leer"))?;
    if !copia.exists() {
        escribir(&[(copia.clone(), datos.to_vec())])?;
    }
    Ok(copia)
}

/// No se entiende y no se toca: qué hacer para salir de eso.
pub(crate) fn no_es(por: &str, ruta: &std::path::Path) -> String {
    tf("error.apartar", &[&por, &ruta.display()])
}

/// Donde quedan las canciones de la iglesia.
const CANCIONES: &str = "canciones.txt";

/// Las canciones guardadas, y qué avisar si alguna no se entendió. Que no haya
/// ninguna no es un error; que haya y no se puedan leer, sí: no hay que pisarlas.
pub fn leer_canciones() -> Result<(Vec<Arc<Cancion>>, Option<String>), String> {
    let Some(dir) = carpeta_config() else { return Ok(Default::default()) };
    let ruta = dir.join(CANCIONES);
    let datos = match std::fs::read(&ruta) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Default::default()),
        r => r.map_err(|e| e.to_string())?,
    };
    let Guardado::Dice { texto, aparte } = Guardado::de(&datos) else { return Ok(Default::default()) };
    let (canciones, malas) = cancion::de_texto(&texto).ok_or_else(|| no_es(t("error.no_canciones"), &ruta))?;
    let copia = if aparte || malas > 0 { Some(dejar_copia(&ruta, &datos)?) } else { None };
    let rotas = copia.filter(|_| malas > 0).map(|c| tf("canciones.rotas", &[&malas, &c.display()]));
    Ok((canciones, rotas))
}

fn de_canciones(dir: &std::path::Path, c: &[Arc<Cancion>]) -> (PathBuf, Vec<u8>) {
    (dir.join(CANCIONES), cancion::a_texto(c).into_bytes())
}

pub fn guardar_canciones(c: &[Arc<Cancion>]) -> Result<(), String> {
    escribir(&[de_canciones(&carpeta_lista()?, c)])
}

/// Lo que trajeron los archivos elegidos.
#[derive(Debug, Clone, Default)]
pub struct Traidas {
    pub canciones: Vec<Arc<Cancion>>,
    /// El archivo y por qué no entró.
    pub fallidas: Vec<(String, String)>,
}

/// Se puede traer como canción: una letra, una presentación o lo que exporta
/// otro programa. Las de OpenSong no llevan extensión.
pub fn es_de_canciones(r: &std::path::Path) -> bool {
    let ext = r.extension().map(|x| x.to_string_lossy().to_lowercase());
    !medios::oculto(r)
        && r.is_file()
        && (diapositivas::es(r) || ext.is_none_or(|x| traer::EXTENSIONES.contains(&x.as_str())))
}

/// Lee letras de archivos de texto, una canción en cada uno, y lo que exportan
/// otros programas (`traer`), con una o muchas. También sirve el archivo de
/// canciones de otra computadora.
pub fn traer_canciones(rutas: &[PathBuf]) -> Traidas {
    let mut x = Traidas::default();
    for r in rutas.iter().filter(|r| !medios::oculto(r)) {
        let nombre = |n: Option<&std::ffi::OsStr>| n.unwrap_or_default().to_string_lossy().into_owned();
        // Una letra pesa unos pocos KB; 32 MB alcanzan para miles juntas. De una
        // presentación, que puede traer fotos o un video, se lee solo la letra.
        let de_texto = || {
            let entra = std::fs::metadata(r).is_ok_and(|m| m.len() <= 32 << 20);
            entra.then(|| std::fs::read(r).ok()).flatten().ok_or_else(|| t("error.leer").to_owned())
        };
        let leida = if diapositivas::es(r) {
            diapositivas::letra_de(r).and_then(|l| Ok(vec![Ok(Cancion::de_archivo(&nombre(r.file_stem()), &l)?)]))
        } else {
            de_texto().and_then(|datos| {
                let texto = cancion::texto_de_archivo(&datos);
                match cancion::de_texto(&texto) {
                    Some((_, malas)) if malas > 0 => Err(t("error.canciones_rotas").to_owned()),
                    Some((c, _)) => Ok(c.into_iter().map(|c| Ok(Arc::unwrap_or_clone(c))).collect()),
                    None => traer::leer(&nombre(r.file_stem()), &nombre(r.extension()), &texto),
                }
            })
        };
        match leida {
            // Con una sola, el que no entró es el archivo.
            Ok(c) if c.len() == 1 => match c.into_iter().next() {
                Some(Err((_, e))) => x.fallidas.push((nombre(r.file_name()), e)),
                c => x.canciones.extend(c.into_iter().flatten().map(Arc::new)),
            },
            Ok(c) => {
                for c in c {
                    match c {
                        Ok(c) => x.canciones.push(Arc::new(c)),
                        Err(mala) => x.fallidas.push(mala),
                    }
                }
            }
            Err(e) => x.fallidas.push((nombre(r.file_name()), e)),
        }
    }
    x
}

/// La lista del culto, una cita o canción por renglón. Que no haya ninguna no es un
/// error; que haya una y no se pueda leer, sí: no hay que pisarla.
pub fn leer_lista(biblia: &Biblia) -> Result<Vec<Item>, String> {
    let Some(dir) = carpeta_config() else { return Ok(Vec::new()) };
    let texto = match std::fs::read_to_string(dir.join("lista.txt")) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        r => r.map_err(|e| e.to_string())?,
    };
    // Sin los números es de una versión anterior, o escrita a mano.
    let citas = |r: &str| match Item::de_renglon(r) {
        Some(i) => vec![i],
        None => citas_en(r, biblia).into_iter().map(Item::Pasaje).collect(),
    };
    Ok(texto.lines().flat_map(citas).take(MAX_LISTA).collect())
}

pub fn guardar_lista(lista: &[Item]) -> Result<(), String> {
    let texto: String = lista.iter().map(|p| p.renglon() + "\n").collect();
    escribir(&[(carpeta_lista()?.join("lista.txt"), texto.into_bytes())])
}

/// Cada foto de fondo se guarda con su huella en el nombre: la de antes sigue
/// ahí hasta que las preferencias nombran a la nueva.
fn ruta_foto(dir: &std::path::Path, huella: u64) -> PathBuf {
    dir.join(format!("fondo-{huella:016x}.jpg"))
}

pub fn guardar_foto(f: &FotoLeida) -> Result<(), String> {
    escribir(&[(ruta_foto(&carpeta_lista()?, f.huella), f.datos.clone())])
}

/// Borra las fotos que las preferencias guardadas ya no nombran.
pub fn quitar_otras_fotos(propio: Option<Propio>) {
    let Some(dir) = carpeta_config() else { return };
    let queda = if let Some(Propio::Foto(h)) = propio { Some(ruta_foto(&dir, h)) } else { None };
    for f in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
        let nombre = f.file_name();
        let nombre = nombre.to_string_lossy();
        let huella = nombre.strip_prefix("fondo-").and_then(|n| n.strip_suffix(".jpg"));
        if huella.is_some_and(|h| h.len() == 16) && Some(f.path()) != queda {
            let _ = std::fs::remove_file(f.path());
        }
    }
}

/// La foto que nombran las preferencias, si está y es esa.
pub fn foto_guardada() -> Option<FotoLeida> {
    let Some(Propio::Foto(h)) = leer_preferencias().propio else { return None };
    let datos = std::fs::read(ruta_foto(&carpeta_config()?, h)).ok()?;
    FotoLeida::de(datos).ok().filter(|f| f.huella == h)
}

/// La versión que se usó la última vez (y se anota la de ahora). La primera
/// vez, o con una versión vieja que no la anotaba, `None`.
pub fn version_anterior() -> Option<String> {
    let dir = carpeta_config()?;
    let archivo = dir.join("version.txt");
    let antes = std::fs::read_to_string(&archivo).ok().map(|t| t.trim().to_owned());
    let ahora = env!("CARGO_PKG_VERSION");
    if antes.as_deref() != Some(ahora) && std::fs::create_dir_all(&dir).is_ok() {
        let _ = std::fs::write(&archivo, ahora);
    }
    antes
}

/// El idioma de la interfaz: `VERSEBEAM_IDIOMA` o el de Windows. El español
/// y sus variantes, en español; cualquier otro, en inglés.
pub fn elegir_idioma() {
    let codigo = std::env::var("VERSEBEAM_IDIOMA").ok().or_else(sys_locale::get_locale).unwrap_or_default();
    versebeam_core::textos::elegir(&codigo);
}

/// Nunca se usó la app en esta computadora: no hay portada ni preferencias.
pub fn primera_vez() -> bool {
    carpeta_config().is_some_and(|d| !d.join("portada.txt").exists() && !d.join("preferencias.txt").exists())
}

/// Guarda en un solo archivo la portada, el logo y las preferencias.
/// `logo` es su ruta en esta computadora y `foto`, el JPG de la guardada.
pub fn exportar(
    ruta: &std::path::Path,
    e: &Estado,
    logo: Option<&std::path::Path>,
    foto: Option<&[u8]>,
) -> Result<(), String> {
    let logo = match logo {
        Some(l) => {
            let ext = if l.extension().is_some_and(|x| x.eq_ignore_ascii_case("svg")) { "svg" } else { "png" };
            Some((std::fs::read(l).map_err(|e| e.to_string())?, ext.to_owned()))
        }
        None => None,
    };
    let paquete = Paquete {
        iglesia: e.iglesia.clone(),
        preferencias: e.preferencias(),
        logo,
        foto: foto.map(<[u8]>::to_vec),
        canciones: e.canciones.clone(),
    };
    foto_completa(&paquete)?;
    escribir(&[(ruta.to_path_buf(), paquete.a_texto().into_bytes())])
}

/// La foto que nombran las preferencias tiene que venir, y ser esa.
fn foto_completa(p: &Paquete) -> Result<Option<FotoLeida>, String> {
    let foto = p.foto.clone().map(FotoLeida::de).transpose()?;
    match p.preferencias.propio {
        Some(Propio::Foto(h)) if foto.as_ref().is_none_or(|f| f.huella != h) => Err(t("error.foto_falta").to_owned()),
        _ => Ok(foto),
    }
}

/// Lo que trajo un archivo exportado, ya guardado en esta computadora.
pub struct Importado {
    pub paquete: Paquete,
    pub logo: Option<PathBuf>,
    pub foto: Option<FotoLeida>,
    /// Cuántas canciones de acá cambiaron por las del archivo, y dónde quedó
    /// la copia de las de antes.
    pub reemplazadas: Option<(usize, PathBuf)>,
}

/// Lee un archivo exportado y lo deja guardado en esta computadora: o entra
/// todo, o no cambia nada.
pub fn importar(ruta: &std::path::Path) -> Result<Importado, String> {
    let texto = std::fs::read_to_string(ruta).map_err(|_| t("error.leer").to_owned())?;
    // El Bloc de notas puede guardar con BOM.
    let paquete = Paquete::de_texto(texto.trim_start_matches('\u{feff}'))?;
    let foto = foto_completa(&paquete)?;
    // La portada pasa por las mismas reglas que el formulario: lo que no se
    // puede dibujar no se importa, y lo largo se guarda acortado.
    let iglesia = paquete.iglesia.as_ref().map(revisar_iglesia).transpose()?.map(|(i, _)| i);
    let dir = carpeta_lista()?;
    let mut archivos = Archivos::new();
    let mut logo = None;
    let mut reemplazadas = None;
    if let Some(i) = &iglesia {
        let elegido = paquete.logo.as_ref().map(|(bytes, _)| (ruta, Some(bytes.as_slice())));
        (archivos, logo) = de_iglesia(&dir, i, elegido)?;
    }
    if let Some(f) = &foto {
        archivos.push((ruta_foto(&dir, f.huella), f.datos.clone()));
    }
    if !paquete.canciones.is_empty() {
        // Se suman a las de esta computadora; con el mismo título, queda la
        // del archivo.
        let (mut canciones, _) = leer_canciones()?;
        let otra = |c: &&Arc<Cancion>| {
            let nueva = paquete.canciones.binary_search_by(|n| n.clave().cmp(c.clave()));
            nueva.is_ok_and(|i| paquete.canciones[i] != **c)
        };
        let cambian = canciones.iter().filter(otra).count();
        if cambian > 0 {
            // Acá podían estar corregidas: quedan en una copia.
            let copia = (1..1000).map(|n| dir.join(format!("canciones-de-antes-{n}.txt"))).find(|c| !c.exists());
            let copia = copia.ok_or(t("error.leer"))?;
            archivos.push((copia.clone(), cancion::a_texto(&canciones).into_bytes()));
            reemplazadas = Some((cambian, copia));
        }
        cancion::sumar(&mut canciones, paquete.canciones.clone());
        archivos.push(de_canciones(&dir, &canciones));
    }
    archivos.push(de_preferencias(&dir, &paquete.preferencias));
    escribir(&archivos)?;
    if iglesia.is_some() {
        quitar_otros_logos(&dir, logo.as_ref());
    }
    Ok(Importado { paquete, logo, foto, reemplazadas })
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::io::{Error, ErrorKind};

    #[test]
    fn el_motivo_en_palabras() {
        for (k, clave) in [
            (ErrorKind::PermissionDenied, "error.sin_permiso"),
            (ErrorKind::ReadOnlyFilesystem, "error.sin_permiso"),
            (ErrorKind::StorageFull, "error.disco_lleno"),
        ] {
            assert_eq!(motivo(&Error::from(k)), t(clave));
        }
        assert!(motivo(&Error::other("raro")).contains("(raro)"));
    }
}
