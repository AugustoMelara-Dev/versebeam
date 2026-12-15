//! Capturas de referencia con iced_test y tiny-skia.
//!
//! Cada vista se dibuja y se compara con su imagen en `tests/capturas`. Si la
//! referencia no está, la prueba FALLA: una referencia nueva se crea a mano con
//! `VERSEBEAM_NUEVAS_CAPTURAS=1`, después de mirarla.

use iced::{Element, Settings, Size};
use iced_test::Simulator;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use versebeam::app::{App, Msj};
use versebeam::{captura::Ensayo, vista};
use versebeam_core::{
    Biblia,
    estado::{Estado, Mensaje, Pantalla, Pantallas, Tema},
    maqueta::fuentes,
};

/// Píxeles que pueden diferir (bordes suavizados entre procesadores).
const TOLERANCIA: f64 = 0.002;

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/capturas")
}

fn leer_png(ruta: &Path) -> (u32, u32, Vec<u8>) {
    let dec = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(ruta).expect("abrir png")));
    let mut r = dec.read_info().expect("png válido");
    let mut px = vec![0; r.output_buffer_size().expect("tamaño")];
    let info = r.next_frame(&mut px).expect("cuadro");
    px.truncate(info.buffer_size());
    (info.width, info.height, px)
}

/// Dibuja la vista con iced_test a escala 2 (el tamaño lógico es la mitad de los píxeles).
fn sacar(vista: Element<'_, Msj>, w: u32, h: u32, nombre: &str) -> Result<(), String> {
    let ajustes = Settings {
        fonts: fuentes::TODAS.iter().map(|f| (*f).into()).collect(),
        default_font: vista::INTER,
        ..Settings::default()
    };
    let mut sim = Simulator::with_size(ajustes, Size::new(w as f32 / 2.0, h as f32 / 2.0), vista);
    let foto = sim.snapshot(&vista::tema_iced()).map_err(|e| e.to_string())?;
    let nueva = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/capturas").join(nombre);
    let archivo = nueva.with_file_name(format!("{nombre}-tiny-skia.png"));
    let _ = std::fs::remove_file(&archivo);
    foto.matches_image(&nueva).map_err(|e| e.to_string())?;
    let referencia = dir().join(format!("{nombre}.png"));
    if !referencia.exists() {
        if std::env::var_os("VERSEBEAM_NUEVAS_CAPTURAS").is_some() {
            std::fs::create_dir_all(dir()).map_err(|e| e.to_string())?;
            std::fs::copy(&archivo, &referencia).map_err(|e| e.to_string())?;
            return Ok(());
        }
        return Err(format!("Falta la referencia {}.", referencia.display()));
    }
    let (a, b) = (leer_png(&archivo), leer_png(&referencia));
    if (a.0, a.1) != (b.0, b.1) {
        return Err(format!("{nombre}: mide {}×{} y la referencia {}×{}.", a.0, a.1, b.0, b.1));
    }
    let distintos =
        a.2.chunks(4).zip(b.2.chunks(4)).filter(|(x, y)| x.iter().zip(*y).any(|(p, q)| p.abs_diff(*q) > 24)).count();
    let parte = distintos as f64 / f64::from(a.0 * a.1);
    if parte > TOLERANCIA {
        return Err(format!("{nombre}: cambió el {:.2} % de los píxeles (ver {}).", parte * 100.0, archivo.display()));
    }
    Ok(())
}

fn ensayo(tema: Tema, proyector: (u32, u32)) -> Ensayo {
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(1366, 768), proyector], false);
    e.app.estado.tema = tema;
    e
}

fn mandar(e: &mut Ensayo, cita: &str) {
    e.enviar(Mensaje::Escribir(cita.into()));
    e.enviar(Mensaje::Enter);
    e.esperar(1000);
}

#[test]
fn capturas_de_referencia() {
    // SAFETY: es la única prueba de este binario; todavía no hay otros hilos.
    unsafe { std::env::set_var("ICED_TEST_BACKEND", "tiny-skia") };
    let mut errores = Vec::new();
    let mut revisar = |r: Result<(), String>| {
        if let Err(e) = r {
            errores.push(e);
        }
    };

    for (w, h) in [(1920, 1080), (1366, 768), (1024, 768)] {
        for tema in [Tema::Oscuro, Tema::Claro] {
            let mut e = ensayo(tema, (w, h));
            e.enviar(Mensaje::Presentar);
            mandar(&mut e, "jn316");
            let nombre = format!("proyeccion-{w}x{h}-{}", if tema == Tema::Oscuro { "oscuro" } else { "claro" });
            revisar(sacar(vista::proyeccion(&e.app.estado), w, h, &nombre));
        }
    }

    // Un versículo largo que se parte en dos pantallas: la transición a la segunda
    // parte cuando se va el texto anterior y cuando aparece el nuevo.
    for ms in [120, 300] {
        let mut e = ensayo(Tema::Oscuro, (1920, 1080));
        e.enviar(Mensaje::Presentar);
        mandar(&mut e, "est 8 9");
        e.enviar(Mensaje::Siguiente);
        e.esperar(ms);
        revisar(sacar(vista::proyeccion(&e.app.estado), 1920, 1080, &format!("transicion-{ms}ms")));
    }

    // El panel: presentando, con Juan 3:16 en vivo y Juan 3:17 listo.
    let mut e = ensayo(Tema::Oscuro, (1920, 1080));
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    e.enviar(Mensaje::Escribir("jn 3 17".into()));
    revisar(sacar(vista::panel(&e.app), 2732, 1536, "panel-en-vivo"));

    // Una cita pegada con dos lecturas: el panel pregunta.
    let mut e = ensayo(Tema::Oscuro, (1920, 1080));
    e.enviar(Mensaje::Escribir("sal23".into()));
    revisar(sacar(vista::panel(&e.app), 2732, 1536, "panel-opciones"));

    // Pantallas duplicadas: aviso con «Extender pantallas».
    let mut app = App::new(Estado::new(Arc::new(Biblia::rv1909())));
    let p = |id, x| Pantalla { id, x, y: 0, ancho: 1920, alto: 1080, escala: 1.0 };
    app.estado.actualizar(Mensaje::Pantallas(Pantallas {
        lista: vec![p(1, 0), p(2, 0)],
        duplicadas: true,
        panel: Some(1),
    }));
    app.estado.actualizar(Mensaje::Presentar);
    revisar(sacar(vista::panel(&app), 2732, 1536, "panel-duplicadas"));

    assert!(errores.is_empty(), "Capturas con problemas:\n{}", errores.join("\n"));
}
