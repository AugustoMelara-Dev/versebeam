//! Capturas de referencia con iced_test y tiny-skia.
//!
//! Cada vista se dibuja y se compara con su imagen en `tests/capturas`. Si la
//! referencia no está, la prueba FALLA: una referencia nueva se crea a mano con
//! `VERSEBEAM_NUEVAS_CAPTURAS=1`, después de mirarla.

use iced::{Element, Settings, Size};
use iced_test::Simulator;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, Once};
use versebeam::app::Msj;
use versebeam::{captura::Ensayo, vista};
use versebeam_core::{
    Biblia,
    estado::{Iglesia, Mensaje, Tema},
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
    comparar(&archivo, nombre)
}

/// El panel se dibuja como en la app (con la lista ya movida hasta lo que está
/// en Listo), a escala 2, y se compara igual que el resto.
fn sacar_panel(e: &mut Ensayo, nombre: &str) -> Result<(), String> {
    let (px, w, h) = e.panel_a(2.0);
    let archivo =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/capturas").join(format!("{nombre}-tiny-skia.png"));
    versebeam::captura::guardar_png(&archivo, &px, w, h)?;
    comparar(&archivo, nombre)
}

fn comparar(archivo: &Path, nombre: &str) -> Result<(), String> {
    let referencia = dir().join(format!("{nombre}.png"));
    if !referencia.exists() {
        if std::env::var_os("VERSEBEAM_NUEVAS_CAPTURAS").is_some() {
            std::fs::create_dir_all(dir()).map_err(|e| e.to_string())?;
            std::fs::copy(archivo, &referencia).map_err(|e| e.to_string())?;
            return Ok(());
        }
        return Err(format!("Falta la referencia {}.", referencia.display()));
    }
    let (a, b) = (leer_png(archivo), leer_png(&referencia));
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
    e.app.estado.iglesia = Some(Iglesia { nombre: "Iglesia de la Esperanza".into(), ciudad: "San Pedro Sula".into() });
    e
}

fn mandar(e: &mut Ensayo, cita: &str) {
    e.enviar(Mensaje::Escribir(cita.into()));
    e.enviar(Mensaje::Enter);
    e.esperar(1000);
}

/// Las dos pruebas comparten el proceso: se turnan, y la variable del dibujante
/// se pone una sola vez antes de dibujar nada.
fn turno() -> std::sync::MutexGuard<'static, ()> {
    static TURNO: Mutex<()> = Mutex::new(());
    static UNA_VEZ: Once = Once::new();
    let g = TURNO.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    // SAFETY: con el turno tomado ningún otro hilo de este binario lee variables.
    UNA_VEZ.call_once(|| unsafe { std::env::set_var("ICED_TEST_BACKEND", "tiny-skia") });
    g
}

fn revisar_todo(capturas: Vec<Result<(), String>>) {
    let errores: Vec<String> = capturas.into_iter().filter_map(Result::err).collect();
    assert!(errores.is_empty(), "Capturas con problemas:\n{}", errores.join("\n"));
}

fn tema_nombre(t: Tema) -> &'static str {
    if t == Tema::Oscuro { "oscuro" } else { "claro" }
}

#[test]
fn capturas_proyeccion() {
    let _t = turno();
    let mut r = Vec::new();
    for (w, h) in [(1920, 1080), (1366, 768), (1024, 768)] {
        for tema in [Tema::Oscuro, Tema::Claro] {
            for cita in ["jn316", "jn1135", "ap147"] {
                if cita != "jn316" && (w, h) != (1920, 1080) {
                    continue;
                }
                let mut e = ensayo(tema, (w, h));
                e.enviar(Mensaje::Presentar);
                mandar(&mut e, cita);
                let nombre = format!("proyeccion-{}-{w}x{h}-{cita}", tema_nombre(tema));
                r.push(sacar(vista::proyeccion(&e.app.estado, None), w, h, &nombre));
            }
        }
    }
    // La portada (F6), en los dos fondos.
    for (w, h) in [(1920, 1080), (1024, 768)] {
        for tema in [Tema::Oscuro, Tema::Claro] {
            let mut e = ensayo(tema, (w, h));
            e.enviar(Mensaje::Presentar);
            e.enviar(Mensaje::Portada);
            e.esperar(1000);
            let nombre = format!("portada-{}-{w}x{h}", tema_nombre(tema));
            r.push(sacar(vista::proyeccion(&e.app.estado, None), w, h, &nombre));
        }
    }
    // Negro: negro puro, sin columna.
    let mut e = ensayo(Tema::Oscuro, (1920, 1080));
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    e.enviar(Mensaje::Negro);
    e.esperar(1000);
    r.push(sacar(vista::proyeccion(&e.app.estado, None), 1920, 1080, "proyeccion-negro"));
    // Un versículo largo en dos pantallas: la transición a la segunda parte cuando
    // se va el texto anterior y cuando aparece el nuevo (250 ms en total).
    for ms in [75, 190] {
        let mut e = ensayo(Tema::Oscuro, (1920, 1080));
        e.enviar(Mensaje::Presentar);
        mandar(&mut e, "est 8 9");
        e.enviar(Mensaje::Siguiente);
        e.esperar(ms);
        r.push(sacar(vista::proyeccion(&e.app.estado, None), 1920, 1080, &format!("transicion-{ms}ms")));
    }
    revisar_todo(r);
}

#[test]
fn capturas_panel() {
    let _t = turno();
    let mut r = Vec::new();
    for (w, h) in [(1366, 768), (1920, 1080)] {
        let foto = |e: &mut Ensayo, estado: &str| sacar_panel(e, &format!("panel-{w}x{h}-{estado}"));
        let mut e = ensayo(Tema::Oscuro, (1920, 1080));
        e.pantallas(&[(w, h), (1920, 1080)], false);
        r.push(foto(&mut e, "vacio"));
        e.enviar(Mensaje::Escribir("sal23".into()));
        r.push(foto(&mut e, "opciones"));
        e.enviar(Mensaje::Escribir("juan 22".into()));
        r.push(foto(&mut e, "error"));
        e.enviar(Mensaje::Escribir("jn316".into()));
        r.push(foto(&mut e, "sin-presentar"));
        e.enviar(Mensaje::Presentar);
        e.enviar(Mensaje::Enter);
        e.esperar(1000);
        e.enviar(Mensaje::Escribir("jn 3 17".into()));
        r.push(foto(&mut e, "en-vivo"));
        e.enviar(Mensaje::Escribir(String::new()));
        e.enviar(Mensaje::Negro);
        e.esperar(1000);
        r.push(foto(&mut e, "negro"));
        e.enviar(Mensaje::Portada);
        e.esperar(1000);
        r.push(foto(&mut e, "portada"));
        e.enviar(Mensaje::EditarIglesia);
        e.app.borrador = e.app.estado.iglesia.clone().unwrap_or_default();
        r.push(foto(&mut e, "formulario"));
    }
    // Pantallas duplicadas: aviso con «Extender pantallas».
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(1366, 768), (1366, 768)], true);
    e.enviar(Mensaje::Presentar);
    r.push(sacar_panel(&mut e, "panel-1366x768-duplicadas"));
    revisar_todo(r);
}

/// La séptima columna no se mueve en la transición: solo cambia el texto.
#[test]
fn capturas_columna_quieta_en_la_transicion() {
    let _t = turno();
    let mut e = ensayo(Tema::Oscuro, (1920, 1080));
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "est 8 9");
    let (quieta, w, _) = e.proyeccion();
    e.enviar(Mensaje::Siguiente);
    for ms in [25, 50, 50, 50, 50] {
        e.esperar(ms);
        let (px, _, _) = e.proyeccion();
        for (x, y) in [(1900, 1060), (1770, 930), (1720, 40), (1660, 540)] {
            let i = ((y * w + x) * 4) as usize;
            assert_eq!(&px[i..i + 3], &quieta[i..i + 3], "la columna cambió en ({x}, {y})");
        }
    }
}

/// Hallazgo de la ola 5: la lista del capítulo se mueve hasta lo que está en
/// Listo, así el operador ve su fila resaltada (fondo claro) sin buscarla.
#[test]
fn capturas_lista_muestra_lo_listo() {
    let _t = turno();
    let mut e = ensayo(Tema::Oscuro, (1920, 1080));
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    e.enviar(Mensaje::Escribir("jn317".into()));
    let (px, w, h) = e.panel();
    // Una fila resaltada: una tira de más de 300 px del color claro en la columna izquierda.
    let resaltada = (150..h - 60).any(|y| {
        (10..400)
            .filter(|&x| {
                let i = ((y * w + x) * 4) as usize;
                px[i] > 230 && px[i + 1] > 235 && px[i + 2] > 240
            })
            .count()
            > 300
    });
    assert!(resaltada, "la fila de Juan 3:17 no se ve en la lista");
}

/// Hallazgo de la ola 5: con la pantalla en negro el botón dice lo que hace
/// (vuelve a mostrar), no «Negro», y el título no parece una cita.
#[test]
fn capturas_boton_negro_dice_mostrar_en_negro() {
    let _t = turno();
    let mut e = ensayo(Tema::Oscuro, (1920, 1080));
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    let textos = |e: &Ensayo| {
        let ajustes = Settings { fonts: fuentes::TODAS.iter().map(|f| (*f).into()).collect(), ..Settings::default() };
        let mut sim = Simulator::with_size(ajustes, Size::new(1366.0, 768.0), vista::panel(&e.app));
        (sim.find("Mostrar").is_ok(), sim.find("Pantalla en negro").is_ok())
    };
    assert_eq!(textos(&e), (false, false));
    e.enviar(Mensaje::Negro);
    assert_eq!(textos(&e), (true, true));
}

/// Ronda 2 de la ola 5: en negro (y con la portada) la lista sigue en el
/// versículo al que se vuelve, con su número en rojo, y el texto lo nombra.
#[test]
fn capturas_en_negro_la_lista_muestra_a_que_se_vuelve() {
    let _t = turno();
    let mut e = ensayo(Tema::Oscuro, (1920, 1080));
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    e.enviar(Mensaje::Escribir(String::new()));
    e.enviar(Mensaje::Negro);
    let (px, w, h) = e.panel();
    let rojo = (150..h - 60).any(|y| {
        (10..60).any(|x| {
            let i = ((y * w + x) * 4) as usize;
            px[i] > 220 && px[i + 1] < 120 && px[i + 2] < 110
        })
    });
    assert!(rojo, "no se ve el número rojo de Juan 3:16 en la lista");
    let ajustes = Settings { fonts: fuentes::TODAS.iter().map(|f| (*f).into()).collect(), ..Settings::default() };
    let mut sim = Simulator::with_size(ajustes, Size::new(1366.0, 768.0), vista::panel(&e.app));
    assert!(sim.find("Mostrar vuelve a Juan 3:16.").is_ok());
}

/// Ronda 3 de la ola 5: con la portada al aire la lista no marca en rojo un
/// versículo que la iglesia no ve, y el panel dice cómo salir.
#[test]
fn capturas_con_la_portada_el_panel_dice_que_esta_al_aire() {
    let _t = turno();
    let mut e = ensayo(Tema::Oscuro, (1920, 1080));
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    e.enviar(Mensaje::Escribir(String::new()));
    e.enviar(Mensaje::Portada);
    let (px, w, h) = e.panel();
    let rojo = (150..h - 60).any(|y| {
        (10..60).any(|x| {
            let i = ((y * w + x) * 4) as usize;
            px[i] > 220 && px[i + 1] < 120 && px[i + 2] < 110
        })
    });
    assert!(!rojo, "la lista marca en vivo un versículo que no se ve");
    let ajustes = Settings { fonts: fuentes::TODAS.iter().map(|f| (*f).into()).collect(), ..Settings::default() };
    let mut sim = Simulator::with_size(ajustes, Size::new(1366.0, 768.0), vista::panel(&e.app));
    assert!(sim.find("Esc pone negro. Enter manda lo que está en Listo.").is_ok());
}

/// Antes de publicar: si se desconecta el proyector mientras se presenta, la
/// iglesia no ve nada; el panel no puede seguir diciendo «En vivo».
#[test]
fn capturas_proyector_desconectado_lo_dice() {
    let _t = turno();
    let mut e = ensayo(Tema::Oscuro, (1920, 1080));
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    let textos = |e: &Ensayo| {
        let ajustes = Settings { fonts: fuentes::TODAS.iter().map(|f| (*f).into()).collect(), ..Settings::default() };
        let mut sim = Simulator::with_size(ajustes, Size::new(1366.0, 768.0), vista::panel(&e.app));
        (sim.find("En vivo").is_ok(), sim.find("Proyector desconectado").is_ok())
    };
    assert_eq!(textos(&e), (true, false));
    e.pantallas(&[(1366, 768)], false);
    e.esperar(1000);
    assert_eq!(textos(&e), (false, true), "desconectado: no dice «En vivo»");
    let ajustes = Settings { fonts: fuentes::TODAS.iter().map(|f| (*f).into()).collect(), ..Settings::default() };
    let pie = Simulator::with_size(ajustes, Size::new(1366.0, 768.0), vista::panel(&e.app))
        .find("Una sola pantalla: la proyección tapa el panel y Esc vuelve")
        .is_ok();
    assert!(!pie, "el pie no dice que la proyección tapa el panel: no hay proyección");
    revisar_todo(vec![sacar_panel(&mut e, "panel-1366x768-desconectado")]);
    // Al volver el proyector, vuelve «En vivo» (en negro, como siempre).
    e.pantallas(&[(1366, 768), (1920, 1080)], false);
    e.esperar(1000);
    assert_eq!(textos(&e), (true, false));
}

/// Antes de publicar: cada versículo de la lista entra en dos líneas como
/// máximo, medidas con el mismo motor de texto que la interfaz, y el corte
/// nunca deja un signo pegado al «…» («....»).
#[test]
fn lista_cada_fila_en_dos_lineas_sin_cuatro_puntos() {
    let biblia = Biblia::rv1909();
    let mut m = versebeam_core::maqueta::Medidor::default();
    let (mut largas, mut puntos, mut total) = (Vec::new(), Vec::new(), 0);
    let capitulos = (0..66).flat_map(|l| (1..=biblia.capitulos(l)).map(move |c| (l, c)));
    for (libro, cap) in capitulos {
        let vs = biblia.capitulo(libro, cap).unwrap_or_default();
        for (i, t) in vs.iter().enumerate().filter(|(_, t)| !t.is_empty()) {
            total += 1;
            let f = vista::texto_fila(&mut m, t);
            let lineas = m.lineas(&f, vista::FILA_TAM, fuentes::PANEL, 400, vista::FILA_ANCHO);
            if lineas > 2 {
                largas.push(format!("{libro} {cap}:{} ({lineas} líneas)", i + 1));
            }
            if f.ends_with('…') && f.trim_end_matches('…').ends_with(['.', ',', ';', ':', '¿', '?', '¡', '!', '('])
            {
                puntos.push(format!(
                    "{libro} {cap}:{}: …{}",
                    i + 1,
                    f.chars().rev().take(12).collect::<String>().chars().rev().collect::<String>()
                ));
            }
        }
    }
    eprintln!(
        "lista: {total} versículos, {} en más de dos líneas, {} con un signo antes del «…»",
        largas.len(),
        puntos.len()
    );
    assert!(largas.is_empty(), "más de dos líneas: {:?}", &largas[..largas.len().min(5)]);
    assert!(puntos.is_empty(), "signo antes del «…»: {:?}", &puntos[..puntos.len().min(5)]);
}

/// Antes de publicar: ninguna fila de la lista queda cortada arriba ni abajo,
/// en ningún tamaño de panel ni lugar del capítulo.
#[test]
fn capturas_lista_sin_filas_cortadas() {
    let _t = turno();
    let mut cortadas = Vec::new();
    for panel in [(1366, 768), (1920, 1080), (1280, 720), (1024, 768), (1600, 900), (1366, 700)] {
        for cita in ["jn316", "gn 1 1", "sal 119 176", "sal 119 80", "jud 25", "ap 22 21"] {
            let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
            e.pantallas(&[panel, (1920, 1080)], false);
            e.enviar(Mensaje::Escribir(cita.into()));
            let (vista, filas) = e.medir_lista();
            assert!(vista.height > 100.0, "{panel:?} {cita}: no se encontró la lista");
            for f in filas {
                let (arriba, abajo) = (f.y, f.y + f.height);
                let adentro = arriba >= vista.y - 0.5 && abajo <= vista.y + vista.height + 0.5;
                let afuera = abajo <= vista.y + 0.5 || arriba >= vista.y + vista.height - 0.5;
                if !adentro && !afuera {
                    cortadas.push(format!(
                        "{panel:?} {cita}: fila {arriba:.1}–{abajo:.1}, lista {:.1}–{:.1}",
                        vista.y,
                        vista.y + vista.height
                    ));
                }
            }
        }
    }
    assert!(cortadas.is_empty(), "{} filas cortadas: {:?}", cortadas.len(), &cortadas[..cortadas.len().min(6)]);
}
