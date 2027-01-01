//! `versebeam --medir`: cuánto tarda la app en esta computadora, con el
//! programa y las canciones de una iglesia grande. Abre la app de verdad varias
//! veces, con una configuración aparte, y arma una tabla. No toca lo guardado.

use crate::{arranque, ventanas};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use versebeam_core::cancion::{self, Cancion};
use versebeam_core::programa::{Clase, Cosa, MAX_FILAS, Medio, Programa};

/// Dónde anota la app lo que midió.
pub const DONDE: &str = "VERSEBEAM_MEDIR";
const VECES: usize = 5;
const PACIENCIA: Duration = Duration::from_secs(180);

/// Una cosa medida muchas veces.
#[derive(Clone, Debug, PartialEq)]
pub struct Medido {
    pub que: String,
    /// `ms`: mejor cuanto menos. `cps`, cuadros por segundo: cuanto más.
    pub unidad: String,
    /// Sin meta, va para saber de dónde sale otro número.
    pub meta: Option<f64>,
    pub valores: Vec<f64>,
}

impl Medido {
    fn es_tiempo(&self) -> bool {
        self.unidad == "ms"
    }

    /// El valor que deja atrás a esa parte de los demás, del mejor al peor.
    fn hasta(&self, parte: f64) -> Option<f64> {
        let mut v: Vec<f64> = self.valores.iter().copied().filter(|x| x.is_finite()).collect();
        v.sort_by(f64::total_cmp);
        if !self.es_tiempo() {
            v.reverse();
        }
        let i = (v.len() as f64 * parte).ceil() as usize;
        v.get(i.max(1) - 1).copied()
    }

    /// Se mira el 95 %, no el promedio: lo que molesta es la vez que tarda.
    /// Una pantalla de 60 cuadros da 59,9.
    pub fn llega(&self) -> Option<bool> {
        let (meta, v) = (self.meta?, self.hasta(0.95)?);
        Some(if self.es_tiempo() { v < meta } else { v >= meta - 1.0 })
    }

    pub fn a_renglon(&self) -> String {
        let meta = self.meta.map(|m| m.to_string()).unwrap_or_default();
        let v: Vec<String> = self.valores.iter().map(f64::to_string).collect();
        format!("{}\t{}\t{meta}\t{}", self.que.replace(['\t', '\n'], " "), self.unidad, v.join(" "))
    }

    pub fn de_renglon(r: &str) -> Option<Self> {
        let mut p = r.split('\t');
        let (que, unidad, meta, v) = (p.next()?, p.next()?, p.next()?, p.next()?);
        let valores = v.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        Some(Self { que: que.into(), unidad: unidad.into(), meta: meta.parse().ok(), valores })
    }
}

fn numero(x: Option<f64>) -> String {
    match x {
        None => "—".into(),
        Some(x) if x < 100.0 => format!("{x:.1}").replace('.', ","),
        Some(x) => format!("{x:.0}"),
    }
}

/// La tabla, para leer en la consola y para pegar en un mensaje.
pub fn tabla(filas: &[Medido]) -> String {
    let mut t = vec![["Qué", "Meta", "La mitad", "95 de 100", "La peor", "Veces", "¿Llega?"].map(str::to_owned)];
    for f in filas {
        let meta = match (f.meta, f.es_tiempo()) {
            (None, _) => String::new(),
            (Some(m), true) => format!("< {m} ms"),
            (Some(m), false) => format!("{m} por s"),
        };
        let llega = match (f.llega(), f.meta) {
            (Some(true), _) => "sí",
            (Some(false), _) => "NO",
            (None, Some(_)) => "no se midió",
            (None, None) => "",
        };
        t.push([
            f.que.clone(),
            meta,
            numero(f.hasta(0.5)),
            numero(f.hasta(0.95)),
            numero(f.hasta(1.0)),
            f.valores.len().to_string(),
            llega.into(),
        ]);
    }
    let ancho = |i: usize| t.iter().map(|f| f[i].chars().count()).max().unwrap_or(0);
    let anchos: Vec<usize> = (0..7).map(ancho).collect();
    let renglon = |f: &[String; 7]| {
        let c: Vec<String> = f.iter().zip(&anchos).map(|(x, a)| format!("{x:a$}")).collect();
        format!("| {} |\n", c.join(" | "))
    };
    let raya: String = anchos.iter().map(|a| format!("|{}", "-".repeat(a + 2))).collect::<String>() + "|\n";
    t.iter().enumerate().map(|(i, f)| if i == 0 { renglon(f) + &raya } else { renglon(f) }).collect()
}

/// Lo de una iglesia grande: 5.000 canciones y un programa lleno. Todo
/// inventado; el video, si hay, es el que se eligió para medir.
pub fn preparar(carpeta: &Path, video: Option<&Path>) -> Result<(), String> {
    let error = |e: std::io::Error| e.to_string();
    std::fs::create_dir_all(carpeta).map_err(error)?;
    let letra = "Un renglón para medir\ny otro que lo acompaña\n\nCoro\nEste es el coro {n}\nque vuelve a sonar\n\nLa segunda estrofa {n}\ntermina acá";
    let canciones: Vec<Arc<Cancion>> = (1..=cancion::MAX_CANCIONES)
        .filter_map(|n| Cancion::new(&format!("Canto {n}"), "", &letra.replace("{n}", &n.to_string()), true).ok())
        .map(Arc::new)
        .collect();
    let mut p = Programa::default();
    if let Some(v) = video {
        let v = std::fs::canonicalize(v).map_err(|_| format!("No está el video {}.", v.display()))?;
        let nombre = v.file_name().unwrap_or_default().to_string_lossy().into_owned();
        if Clase::de_archivo(&nombre) != Some(Clase::Video) {
            return Err(format!("«{nombre}» no es un video."));
        }
        let ruta = v.to_string_lossy().trim_start_matches(r"\\?\").to_owned();
        p.agregar(
            0,
            Cosa::Medio(Medio { clase: Clase::Video, titulo: "Video de la medición".into(), ruta, segundos: None }),
        );
    }
    for n in p.len()..MAX_FILAS {
        p.agregar(n % 2, Cosa::Canto(format!("Canto {}", n + 1)));
    }
    for (archivo, texto) in [
        ("canciones.txt", cancion::a_texto(&canciones)),
        ("programa.txt", p.a_texto()),
        ("preferencias.txt", String::new()),
    ] {
        std::fs::write(carpeta.join(archivo), texto).map_err(error)?;
    }
    Ok(())
}

/// Abre la app `veces` veces, la deja medirse y devuelve la tabla.
pub fn medir(video: Option<&Path>) -> Result<String, String> {
    let carpeta = std::env::temp_dir().join(format!("versebeam-medicion-{}", std::process::id()));
    let r = preparar(&carpeta, video).and_then(|()| medir_en(&carpeta, video.is_some()));
    let _ = std::fs::remove_dir_all(&carpeta);
    r
}

fn medir_en(carpeta: &Path, hay_video: bool) -> Result<String, String> {
    let anota = |n: &str| carpeta.join(n);
    let mut abrir =
        Medido { que: "Abrir hasta poder escribir".into(), unidad: "ms".into(), meta: Some(1000.0), valores: vec![] };
    // De dónde sale ese número: cada paso, contado desde el principio.
    let mut pasos: Vec<Medido> = Vec::new();
    for n in 0..VECES {
        let donde = anota(&format!("arranque-{n}"));
        let t = correr(carpeta, "VERSEBEAM_ARRANQUE", &donde)?;
        anotar(&t, &mut abrir, &mut pasos);
    }
    let t = correr(carpeta, DONDE, &anota("medidas"))?;
    let mut filas = vec![abrir];
    filas.extend(pasos);
    filas.extend(t.lines().filter_map(Medido::de_renglon));
    let pantallas = ventanas::pantallas().map(|p| {
        let v: Vec<String> = p.lista.iter().map(|p| format!("{}×{}", p.ancho, p.alto)).collect();
        v.join(" y ")
    });
    let hilos = std::thread::available_parallelism().map_or(0, usize::from);
    let procesador = std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| std::env::consts::ARCH.into());
    let mut s = format!(
        "Versebeam {} en {} · {procesador}, {hilos} hilos · pantallas: {}\n\n",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        pantallas.unwrap_or_else(|| "no se pudieron leer".into()),
    );
    s += &tabla(&filas);
    s += "\nCon 5.000 canciones y 500 elementos en el programa. Manda la columna «95 de 100».\n";
    let sin_video = filas.iter().any(|f| f.que.contains("video") && f.valores.is_empty());
    if !hay_video {
        s += "El video no se midió: para eso, versebeam --medir y la ruta de un video.\n";
    } else if sin_video {
        s += "Ese video no se pudo reproducir en esta computadora: probá con un MP4 (H.264).\n";
    }
    Ok(s)
}

/// Abre esta misma app con esa variable y espera a que anote y se cierre.
/// Una apertura: el total, y debajo cada paso con cuándo llegó.
fn anotar(informe: &str, total: &mut Medido, pasos: &mut Vec<Medido>) {
    let mut renglones = informe.lines();
    total.valores.extend(renglones.next().and_then(|r| r.trim().parse::<f64>().ok()));
    for (que, ms) in renglones.filter_map(|r| r.split_once('\t')) {
        let (que, ms) = (format!("· {que}"), ms.trim().parse::<f64>().ok());
        match pasos.iter_mut().find(|p| p.que == que) {
            Some(p) => p.valores.extend(ms),
            None => pasos.push(Medido { que, unidad: "ms".into(), meta: None, valores: ms.into_iter().collect() }),
        }
    }
}

fn correr(carpeta: &Path, variable: &str, donde: &PathBuf) -> Result<String, String> {
    let yo = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut hija = std::process::Command::new(yo)
        .env("VERSEBEAM_CONFIG", carpeta)
        .env("VERSEBEAM_DESCARGAS", carpeta)
        .env(variable, donde)
        .env(arranque::PEDIDO, arranque::ahora_ms().to_string())
        .spawn()
        .map_err(|e| e.to_string())?;
    let desde = Instant::now();
    loop {
        if hija.try_wait().map_err(|e| e.to_string())?.is_some() {
            return std::fs::read_to_string(donde).map_err(|_| "La app se cerró antes de terminar de medir.".into());
        }
        if desde.elapsed() > PACIENCIA {
            let _ = hija.kill();
            return Err("La medición no terminó en tres minutos.".into());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cada_apertura_dice_sus_pasos() {
        let (mut total, mut pasos) = (de("ms", 1000.0, &[]), Vec::new());
        anotar("900\nTauri listo\t100\nla página empieza\t400\n", &mut total, &mut pasos);
        anotar("1100\nTauri listo\t300\n", &mut total, &mut pasos);
        assert_eq!(total.valores, [900.0, 1100.0]);
        let v: Vec<_> = pasos.iter().map(|p| (p.que.as_str(), p.valores.clone(), p.llega())).collect();
        assert_eq!(v, [("· Tauri listo", vec![100.0, 300.0], None), ("· la página empieza", vec![400.0], None)]);
    }

    fn de(unidad: &str, meta: f64, valores: &[f64]) -> Medido {
        Medido { que: "Algo".into(), unidad: unidad.into(), meta: Some(meta), valores: valores.to_vec() }
    }

    #[test]
    fn se_juzga_por_lo_que_molesta() {
        // Veinte veces rápido y dos lento: no llega.
        let mut v = vec![10.0; 20];
        assert_eq!(de("ms", 50.0, &v).llega(), Some(true));
        v.extend([80.0, 90.0]);
        assert_eq!(de("ms", 50.0, &v).llega(), Some(false));
        assert_eq!(de("cps", 60.0, &[59.9, 60.0, 59.94]).llega(), Some(true));
        assert_eq!(de("cps", 60.0, &[60.0, 41.0]).llega(), Some(false));
        // Lo que no se pudo medir no llega ni deja de llegar.
        assert_eq!(de("ms", 50.0, &[]).llega(), None);
        assert_eq!(de("ms", 50.0, &[f64::NAN]).llega(), None);
        assert!(tabla(&[de("ms", 50.0, &[])]).contains("no se midió"));
    }

    #[test]
    fn va_y_vuelve_y_se_lee() {
        let m = de("ms", 16.0, &[3.5, 120.0]);
        assert_eq!(Medido::de_renglon(&m.a_renglon()), Some(m.clone()));
        let sin = Medido { meta: None, ..m.clone() };
        assert_eq!(Medido::de_renglon(&sin.a_renglon()), Some(sin));
        let t = tabla(&[m]);
        let anchos: Vec<usize> = t.lines().map(|l| l.chars().count()).collect();
        assert!(anchos.iter().all(|a| *a == anchos[0]), "{t}");
        assert!(t.contains("| 3,5 ") && t.contains("| 120 ") && t.contains("NO"), "{t}");
    }

    #[test]
    fn lo_preparado_es_una_iglesia_grande() {
        let d = std::env::temp_dir().join(format!("versebeam-medir-prueba-{}", std::process::id()));
        preparar(&d, None).unwrap();
        let leer = |n: &str| std::fs::read_to_string(d.join(n)).unwrap();
        let (c, malas) = cancion::de_texto(&leer("canciones.txt")).unwrap();
        assert_eq!((c.len(), malas), (cancion::MAX_CANCIONES, 0));
        let (p, malos) = Programa::de_texto(&leer("programa.txt")).unwrap();
        assert_eq!((p.len(), malos), (MAX_FILAS, 0));
        assert!(preparar(&d, Some(&d.join("no está.mp4"))).is_err());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
