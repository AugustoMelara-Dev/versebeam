//! Capturas de referencia con iced_test y tiny-skia.
//!
//! Cada vista se dibuja y se compara con su imagen en `tests/capturas`. Si la
//! referencia no está o cambió, la prueba FALLA. Con `cargo xtask capturas
//! --nuevas` (`VERSEBEAM_NUEVAS_CAPTURAS=1`) se crean o reemplazan, después de
//! mirarlas.

use iced::{Element, Settings, Size};
use iced_test::Simulator;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, Once};
use versebeam::app::Msj;
use versebeam::guia::Toque;
use versebeam::sistema::oido::Voz;
use versebeam::{captura::Ensayo, vista};
use versebeam_core::{
    Biblia,
    cancion::Cancion,
    estado::{Cuadro, Fondo, Iglesia, Mensaje, Propio},
    maqueta::{Apariencia, fuentes},
};

/// Píxeles que pueden diferir (bordes suavizados entre procesadores).
const TOLERANCIA: f64 = 0.002;

/// Lo mismo en un cuadrado de `ZONA` píxeles: un botón que falta es poco en
/// toda la captura, pero mucho ahí.
const TOLERANCIA_ZONA: f64 = 0.06;
const ZONA: u32 = 48;

/// La parte que cambió en la zona que más cambió, y dónde está.
fn peor_zona(a: &[u8], b: &[u8], ancho: u32) -> (f64, u32, u32) {
    let mut zonas = std::collections::HashMap::<(u32, u32), u32>::new();
    for (i, (x, y)) in (0u32..).zip(a.chunks(4).zip(b.chunks(4))) {
        if x.iter().zip(y).any(|(p, q)| p.abs_diff(*q) > 24) {
            *zonas.entry((i % ancho / ZONA, i / ancho / ZONA)).or_default() += 1;
        }
    }
    let peor = zonas.into_iter().max_by_key(|(_, n)| *n).unwrap_or_default();
    (f64::from(peor.1) / f64::from(ZONA * ZONA), peor.0.0 * ZONA, peor.0.1 * ZONA)
}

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

fn ajustes() -> Settings {
    Settings {
        fonts: fuentes::TODAS.iter().map(|f| (*f).into()).collect(),
        default_font: vista::SANS,
        ..Settings::default()
    }
}

/// Dibuja la vista con iced_test a escala 2 (el tamaño lógico es la mitad de los píxeles).
fn sacar(vista: Element<'_, Msj>, w: u32, h: u32, nombre: &str) -> Result<(), String> {
    let mut sim = Simulator::with_size(ajustes(), Size::new(w as f32 / 2.0, h as f32 / 2.0), vista);
    let foto = sim.snapshot(&vista::tema_iced()).map_err(|e| e.to_string())?;
    let nueva = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/capturas").join(nombre);
    let archivo = nueva.with_file_name(format!("{nombre}-tiny-skia.png"));
    let _ = std::fs::remove_file(&archivo);
    foto.matches_image(&nueva).map_err(|e| e.to_string())?;
    comparar(&archivo, nombre)
}

/// El panel se dibuja como en la app (con la página ya movida hasta lo que
/// sigue), a escala 2, y se compara igual que el resto.
fn sacar_panel(e: &mut Ensayo, nombre: &str) -> Result<(), String> {
    let (px, w, h) = e.panel_a(2.0);
    let archivo =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/capturas").join(format!("{nombre}-tiny-skia.png"));
    versebeam::captura::guardar_png(&archivo, &px, w, h)?;
    comparar(&archivo, nombre)
}

fn comparar(archivo: &Path, nombre: &str) -> Result<(), String> {
    let aceptar = std::env::var_os("VERSEBEAM_NUEVAS_CAPTURAS").is_some();
    comparar_con(archivo, &dir().join(format!("{nombre}.png")), nombre, aceptar)
}

/// Compara `archivo` con `referencia`. Con `aceptar`, la referencia que falta
/// se crea y la que cambió se reemplaza (después de mirarla).
fn comparar_con(archivo: &Path, referencia: &Path, nombre: &str, aceptar: bool) -> Result<(), String> {
    if !referencia.exists() {
        if aceptar {
            if let Some(d) = referencia.parent() {
                std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
            }
            std::fs::copy(archivo, referencia).map_err(|e| e.to_string())?;
            return Ok(());
        }
        return Err(format!("Falta la referencia {}.", referencia.display()));
    }
    let (a, b) = (leer_png(archivo), leer_png(referencia));
    if (a.0, a.1) != (b.0, b.1) {
        if aceptar {
            std::fs::copy(archivo, referencia).map_err(|e| e.to_string())?;
            return Ok(());
        }
        return Err(format!("{nombre}: mide {}×{} y la referencia {}×{}.", a.0, a.1, b.0, b.1));
    }
    let distintos =
        a.2.chunks(4).zip(b.2.chunks(4)).filter(|(x, y)| x.iter().zip(*y).any(|(p, q)| p.abs_diff(*q) > 24)).count();
    let parte = distintos as f64 / f64::from(a.0 * a.1);
    let zona = peor_zona(&a.2, &b.2, a.0);
    if parte > TOLERANCIA || zona.0 > TOLERANCIA_ZONA {
        if aceptar {
            std::fs::copy(archivo, referencia).map_err(|e| e.to_string())?;
            println!("{nombre}: referencia reemplazada ({:.2} % de los píxeles).", parte * 100.0);
            return Ok(());
        }
        let (peor, x, y) = zona;
        return Err(format!(
            "{nombre}: cambió el {:.2} % de los píxeles, y el {:.0} % cerca de ({x}, {y}) (ver {}).",
            parte * 100.0,
            peor * 100.0,
            archivo.display()
        ));
    }
    Ok(())
}

fn ensayo(fondo: Fondo, proyector: (u32, u32)) -> Ensayo {
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(1366, 768), proyector], false);
    e.app.estado.fondo = fondo;
    e.app.estado.iglesia = Some(Iglesia { nombre: "Iglesia de la Esperanza".into(), ciudad: "San Pedro Sula".into() });
    e
}

fn mandar(e: &mut Ensayo, cita: &str) {
    e.enviar(Mensaje::Escribir(cita.into()));
    e.enviar(Mensaje::Enter);
    e.esperar(1000);
}

/// Las pruebas comparten el proceso: se turnan, y la variable del dibujante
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

fn nombre_fondo(f: Fondo) -> &'static str {
    match f {
        Fondo::Lamina => "lamina",
        Fondo::Oscuro => "oscuro",
        Fondo::Claro => "claro",
        Fondo::Propio(_) => "propio",
    }
}

fn textos(e: &Ensayo, buscados: &[&str]) -> Vec<bool> {
    let mut sim = Simulator::with_size(ajustes(), Size::new(1366.0, 768.0), vista::panel(&e.app));
    buscados.iter().map(|t| sim.find(*t).is_ok()).collect()
}

/// Los versículos de referencia con un fondo, en las tres resoluciones.
fn proyeccion_con(fondo: Fondo) {
    let _t = turno();
    let mut r = Vec::new();
    for (w, h) in [(1920, 1080), (1366, 768), (1024, 768)] {
        {
            for cita in ["jn316", "jn1135", "mt1427", "sal231", "lc2432", "ap147"] {
                if cita != "jn316" && (w, h) != (1920, 1080) && !(fondo == Fondo::Lamina && cita == "mt1427") {
                    continue;
                }
                let mut e = ensayo(fondo, (w, h));
                e.enviar(Mensaje::Presentar);
                mandar(&mut e, cita);
                let nombre = format!("proyeccion-{}-{w}x{h}-{cita}", nombre_fondo(fondo));
                r.push(sacar(vista::proyeccion(&e.app), w, h, &nombre));
            }
        }
    }
    revisar_todo(r);
}

#[test]
fn capturas_proyeccion_lamina() {
    proyeccion_con(Fondo::Lamina);
}

#[test]
fn capturas_proyeccion_oscuro() {
    proyeccion_con(Fondo::Oscuro);
}

#[test]
fn capturas_proyeccion_claro() {
    proyeccion_con(Fondo::Claro);
}

/// La portada (F6), en los tres fondos.
#[test]
fn capturas_portada() {
    let _t = turno();
    let mut r = Vec::new();
    for (w, h) in [(1920, 1080), (1024, 768)] {
        for fondo in Fondo::TODOS {
            let mut e = ensayo(fondo, (w, h));
            e.enviar(Mensaje::Presentar);
            e.enviar(Mensaje::Portada);
            e.esperar(1000);
            let nombre = format!("portada-{}-{w}x{h}", nombre_fondo(fondo));
            r.push(sacar(vista::proyeccion(&e.app), w, h, &nombre));
        }
    }
    revisar_todo(r);
}

/// Un logo oscuro en SVG (una iglesia), en la portada y en la esquina.
#[test]
fn capturas_logo_oscuro() {
    let _t = turno();
    let mut r = Vec::new();
    // Va sobre una placa blanca, en la portada y en la esquina.
    let dir = std::env::temp_dir().join(format!("versebeam-logo-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let ruta = dir.join("logo.svg");
    std::fs::write(
        &ruta,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><path d="M50 6 L58 20 L58 34 L86 52 L86 96 L14 96 L14 52 L42 34 L42 20 Z" fill="#3a2a1e"/><path d="M50 52 Q40 52 40 64 L40 96 L60 96 L60 64 Q60 52 50 52 Z" fill="#c9b89a"/></svg>"##,
    )
    .expect("escribir logo");
    for (nombre, portada) in [("portada-con-logo-1920x1080", true), ("proyeccion-logo-esquina-1920x1080", false)] {
        let mut e = ensayo(Fondo::Lamina, (1920, 1080));
        e.app.logo = versebeam::app::Logo::leer(ruta.clone());
        assert!(e.app.logo.is_some(), "no se leyó el logo SVG");
        e.app.estado.logo_en_esquina = true;
        e.enviar(Mensaje::Presentar);
        if portada {
            e.enviar(Mensaje::Portada);
            e.esperar(1000);
        } else {
            mandar(&mut e, "jn316");
        }
        r.push(sacar(vista::proyeccion(&e.app), 1920, 1080, nombre));
    }
    let _ = std::fs::remove_dir_all(&dir);
    // El logo oscuro de la esquina también va sobre su placa blanca, aunque
    // caiga sobre la lámina: justo a la derecha del logo, blanco.
    let archivo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/capturas/proyeccion-logo-esquina-1920x1080-tiny-skia.png");
    let (w, h, px) = leer_png(&archivo);
    let canales = px.len() / (w * h) as usize;
    let (x, y) = ((w as f32 * (1.0 - 0.03) + h as f32 * 0.065 * 0.07) as usize, (h as f32 * (0.045 + 0.0325)) as usize);
    let i = (y * w as usize + x) * canales;
    assert!(px[i..i + 3].iter().all(|&c| c > 230), "sin placa blanca junto al logo de la esquina: {:?}", &px[i..i + 3]);
    revisar_todo(r);
}

/// Negro puro, y la transición entre las dos partes de un versículo largo.
#[test]
fn capturas_negro_y_transicion() {
    let _t = turno();
    let mut r = Vec::new();
    let mut e = ensayo(Fondo::Lamina, (1920, 1080));
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    e.enviar(Mensaje::Negro);
    e.esperar(1000);
    r.push(sacar(vista::proyeccion(&e.app), 1920, 1080, "proyeccion-negro"));
    // Un versículo largo en dos pantallas: la transición a la segunda parte cuando
    // se va el texto anterior y cuando aparece el nuevo (250 ms en total).
    for ms in [75, 190] {
        let mut e = ensayo(Fondo::Lamina, (1920, 1080));
        e.enviar(Mensaje::Presentar);
        mandar(&mut e, "est 8 9");
        e.enviar(Mensaje::Siguiente);
        e.esperar(ms);
        r.push(sacar(vista::proyeccion(&e.app), 1920, 1080, &format!("transicion-{ms}ms")));
    }
    revisar_todo(r);
}

#[test]
fn capturas_panel() {
    let _t = turno();
    let mut r = Vec::new();
    for (w, h) in [(1366, 768), (1920, 1080)] {
        let foto = |e: &mut Ensayo, estado: &str| sacar_panel(e, &format!("panel-{w}x{h}-{estado}"));
        let mut e = ensayo(Fondo::Lamina, (1920, 1080));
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
    // La primera vez: un paso corto para la iglesia, que se puede saltar.
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(1366, 768), (1920, 1080)], false);
    e.app.abrir_guia();
    for (i, nombre) in ["bienvenida", "guia-fondo", "guia-pantallas", "guia-practica"].into_iter().enumerate() {
        if i > 0 {
            let _ = e.app.update(Msj::Guia(Toque::Siguiente));
        }
        if i == 3 {
            for m in [Mensaje::Escribir("jn316".into()), Mensaje::Enter] {
                let _ = e.app.update(Msj::Guia(Toque::Practica(m)));
            }
            for ms in [3_600_000, 7_200_000] {
                let _ = e.app.update(Msj::Guia(Toque::Practica(Mensaje::Tic(ms))));
            }
        }
        r.push(sacar_panel(&mut e, &format!("panel-1366x768-{nombre}")));
    }
    // En la ventana más chica, con un color propio elegido.
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(800, 600)], false);
    e.app.abrir_guia();
    let _ = e.app.update(Msj::Guia(Toque::Siguiente));
    let _ = e.app.update(Msj::ElegirColor([0x12, 0x37, 0x2A]));
    r.push(sacar_panel(&mut e, "panel-minimo-guia-fondo"));
    let _ = e.app.update(Msj::Guia(Toque::Saltar));
    e.enviar(Mensaje::EditarIglesia);
    r.push(sacar_panel(&mut e, "panel-minimo-ajustes"));
    // Pantallas duplicadas: aviso con «Extender».
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(1366, 768), (1366, 768)], true);
    r.push(sacar_panel(&mut e, "panel-1366x768-duplicadas"));
    e.enviar(Mensaje::Presentar);
    r.push(sacar_panel(&mut e, "panel-1366x768-duplicadas-pregunta"));
    revisar_todo(r);
}

/// La lámina no se mueve ni parpadea en la transición dentro del capítulo:
/// solo cambia el texto.
#[test]
fn capturas_lamina_quieta_en_la_transicion() {
    let _t = turno();
    let mut e = ensayo(Fondo::Lamina, (1920, 1080));
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "est 8 9");
    let (quieta, w, _) = e.proyeccion();
    e.enviar(Mensaje::Siguiente);
    for ms in [25, 50, 50, 50, 50] {
        e.esperar(ms);
        let (px, _, _) = e.proyeccion();
        for (x, y) in [(1900, 1060), (1770, 930), (1720, 40), (1660, 540)] {
            let i = ((y * w + x) * 4) as usize;
            assert_eq!(&px[i..i + 3], &quieta[i..i + 3], "la lámina cambió en ({x}, {y})");
        }
    }
}

/// La página del capítulo se mueve hasta lo que sigue, así el operador ve su
/// versículo marcado sin buscarlo.
#[test]
fn capturas_lista_muestra_lo_listo() {
    let _t = turno();
    let mut e = ensayo(Fondo::Lamina, (1920, 1080));
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    e.enviar(Mensaje::Escribir("jn317".into()));
    let (px, w, h) = e.panel();
    // Una tira de más de 300 px del color de lo elegido en la página.
    let [r, g, b, _] = vista::p::ELEGIDO.into_rgba8();
    let marcada = (100..h - 20).any(|y| {
        (20..780)
            .filter(|&x| {
                let i = ((y * w + x) * 4) as usize;
                px[i].abs_diff(r) < 4 && px[i + 1].abs_diff(g) < 4 && px[i + 2].abs_diff(b) < 4
            })
            .count()
            > 300
    });
    assert!(marcada, "Juan 3:17 no se ve marcado en la página");
}

/// En negro el botón dice lo que hace (vuelve a mostrar), no «Negro», y la
/// cabeza del monitor deja de decir «En vivo» y dice a qué se vuelve.
#[test]
fn capturas_boton_negro_dice_mostrar_en_negro() {
    let _t = turno();
    let mut e = ensayo(Fondo::Lamina, (1920, 1080));
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    e.enviar(Mensaje::Escribir(String::new()));
    let buscar = ["Mostrar", "En vivo", "Juan 3:16"];
    assert_eq!(textos(&e, &buscar), vec![false, true, true]);
    e.enviar(Mensaje::Negro);
    assert_eq!(textos(&e, &buscar), vec![true, false, true]);
}

/// En negro (y no con la portada) la página sigue en el versículo al que se
/// vuelve, con su número en rojo.
#[test]
fn capturas_en_negro_la_lista_muestra_a_que_se_vuelve() {
    let _t = turno();
    let mut e = ensayo(Fondo::Lamina, (1920, 1080));
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    e.enviar(Mensaje::Escribir(String::new()));
    e.enviar(Mensaje::Negro);
    let (px, w, h) = e.panel();
    let rojo = (100..h - 20).any(|y| {
        (10..60).any(|x| {
            let i = ((y * w + x) * 4) as usize;
            px[i] > 200 && px[i + 1] < 110 && px[i + 2] < 100
        })
    });
    assert!(rojo, "no se ve el número rojo de Juan 3:16 en la página");
}

/// Con la portada al aire la página no marca en rojo un versículo que la
/// iglesia no ve, y el monitor dice cómo salir.
#[test]
fn capturas_con_la_portada_el_panel_dice_que_esta_al_aire() {
    let _t = turno();
    let mut e = ensayo(Fondo::Lamina, (1920, 1080));
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    e.enviar(Mensaje::Escribir(String::new()));
    e.enviar(Mensaje::Portada);
    let (px, w, h) = e.panel();
    let rojo = (100..h - 20).any(|y| {
        (10..60).any(|x| {
            let i = ((y * w + x) * 4) as usize;
            px[i] > 200 && px[i + 1] < 110 && px[i + 2] < 100
        })
    });
    assert!(!rojo, "la página marca en vivo un versículo que no se ve");
    // La cabeza dice que está al aire y ya no nombra el versículo.
    assert_eq!(textos(&e, &["En vivo", "Juan 3:16"]), vec![true, false]);
}

/// Si se desconecta el proyector mientras se presenta, la iglesia no ve nada;
/// el panel no puede seguir diciendo «En vivo».
#[test]
fn capturas_proyector_desconectado_lo_dice() {
    let _t = turno();
    let mut e = ensayo(Fondo::Lamina, (1920, 1080));
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    let buscar = ["En vivo", "Sin proyector", "Tapa este panel: Esc vuelve"];
    assert_eq!(textos(&e, &buscar), vec![true, false, false]);
    e.pantallas(&[(1366, 768)], false);
    e.esperar(1000);
    assert_eq!(textos(&e, &buscar), vec![false, true, false], "desconectado: no dice «En vivo» ni que tapa el panel");
    revisar_todo(vec![sacar_panel(&mut e, "panel-1366x768-desconectado")]);
    // Al volver el proyector, vuelve en negro, como siempre: la cabeza dice
    // «Negro» con la cita a la que vuelve, y «Mostrar» la trae.
    e.pantallas(&[(1366, 768), (1920, 1080)], false);
    e.esperar(1000);
    assert_eq!(
        textos(&e, &["Negro", "Juan 3:16", "Mostrar", "Sin proyector", "Tapa este panel: Esc vuelve"]),
        vec![true, true, true, false, false]
    );
}

/// Si las pantallas pasan a duplicadas en medio de la presentación, el panel
/// lo dice y ofrece extenderlas, igual que al empezar.
#[test]
fn capturas_duplicadas_en_medio_ofrece_extender() {
    let _t = turno();
    let mut e = ensayo(Fondo::Lamina, (1920, 1080));
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    e.pantallas(&[(1366, 768), (1920, 1080)], true);
    e.esperar(1000);
    assert_eq!(textos(&e, &["Pantallas duplicadas", "Extender"]), vec![true, true]);
}

/// En negro, la cabeza dice a qué vuelve «Mostrar»: la portada, si es lo que
/// estaba, y no el último versículo.
#[test]
fn capturas_negro_sobre_la_portada_dice_portada() {
    let _t = turno();
    let mut e = ensayo(Fondo::Lamina, (1920, 1080));
    e.app.estado.iglesia = Some(Iglesia { nombre: "Iglesia Central".into(), ciudad: "Tegucigalpa".into() });
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    e.enviar(Mensaje::Portada);
    e.enviar(Mensaje::Negro);
    e.esperar(1000);
    assert_eq!(textos(&e, &["Negro", "Juan 3:16"]), vec![true, false], "la cabeza nombra el versículo y no la portada");
}

/// La página muestra cada versículo entero, sin «…»: hasta el más largo de la
/// Biblia (Ester 8:9) aparece completo.
#[test]
fn pagina_muestra_el_versiculo_entero() {
    let _t = turno();
    let mut e = ensayo(Fondo::Lamina, (1920, 1080));
    e.enviar(Mensaje::Escribir("est 8 9".into()));
    let largo = e.app.estado.biblia.versiculo(16, 8, 9).expect("Ester 8:9").to_owned();
    assert!(largo.chars().count() > 400);
    assert_eq!(textos(&e, &[&largo]), vec![true], "Ester 8:9 no está entero en la página");
}

/// Lo que sigue (o lo que está en vivo) queda entero a la vista en la página,
/// en todos los tamaños de panel y en cualquier lugar del capítulo.
#[test]
fn capturas_lo_que_sigue_queda_entero_a_la_vista() {
    let _t = turno();
    let mut cortadas = Vec::new();
    for panel in [(1366, 768), (1920, 1080), (1280, 720), (1024, 768), (1600, 900), (1366, 700)] {
        for (cita, n) in [("jn316", 16), ("gn 1 1", 1), ("sal 119 176", 176), ("sal 119 80", 80), ("est 8 9", 9)] {
            let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
            e.pantallas(&[panel, (1920, 1080)], false);
            e.enviar(Mensaje::Escribir(cita.into()));
            let (vista, filas) = e.medir_lista();
            assert!(vista.height > 100.0, "{panel:?} {cita}: no se encontró la página");
            let Some((_, f)) = filas.iter().find(|(m, _)| *m == n) else {
                cortadas.push(format!("{panel:?} {cita}: no está el versículo {n}"));
                continue;
            };
            let (arriba, abajo) = (f.y, f.y + f.height);
            if arriba < vista.y - 0.5 || abajo > vista.y + vista.height + 0.5 {
                cortadas.push(format!(
                    "{panel:?} {cita}: versículo {arriba:.1}–{abajo:.1}, página {:.1}–{:.1}",
                    vista.y,
                    vista.y + vista.height
                ));
            }
        }
    }
    assert!(cortadas.is_empty(), "{} cortados: {:?}", cortadas.len(), &cortadas[..cortadas.len().min(6)]);
}

/// El aviso de una versión nueva está en el panel solo sin presentar, y nunca
/// en el proyector.
#[test]
fn capturas_aviso_de_version_nueva_solo_sin_presentar() {
    let _t = turno();
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(1366, 768), (1920, 1080)], false);
    e.enviar(Mensaje::Novedad(Some("0.3.0".into())));
    let buscar = ["Versebeam 0.3.0 está lista.", "Actualizar"];
    assert_eq!(textos(&e, &buscar), vec![true, true]);
    revisar_todo(vec![sacar_panel(&mut e, "panel-1366x768-novedad")]);
    e.enviar(Mensaje::Presentar);
    assert_eq!(textos(&e, &buscar), vec![false, false], "el aviso no aparece mientras se presenta");
    e.enviar(Mensaje::Presentar);
    assert_eq!(textos(&e, &buscar), vec![true, true]);
}

/// Un aviso de cuatro renglones (nombre acortado y ciudad que no entra) se lee
/// entero: la barra de arriba crece y ninguna letra del aviso queda debajo de
/// la línea que la cierra.
#[test]
fn capturas_aviso_largo_queda_dentro_de_la_barra() {
    let _t = turno();
    let mut e = ensayo(Fondo::Lamina, (1920, 1080));
    e.enviar(Mensaje::GuardarIglesia(Iglesia {
        nombre: "Iglesia Evangélica Bautista de la Gracia Soberana del Señor Jesucristo Rey de Reyes".into(),
        ciudad: "Barrio Guamilito, Avenida Circunvalación, San Pedro Sula, Cortés, Honduras, Centroamérica".into(),
    }));
    let aviso = e.app.estado.aviso.clone().unwrap_or_default();
    assert!(aviso.contains("80 letras") && aviso.contains('…'), "{aviso}");
    let (px, w, h) = e.panel_a(1.0);
    let color = |x: u32, y: u32| {
        let i = ((y * w + x) * 4) as usize;
        (px[i], px[i + 1], px[i + 2])
    };
    let cerca = |(r, g, b): (u8, u8, u8), (r2, g2, b2): (u8, u8, u8), d: u8| {
        r.abs_diff(r2) <= d && g.abs_diff(g2) <= d && b.abs_diff(b2) <= d
    };
    // La línea que cierra la barra: la primera fila casi toda de color LINEA.
    let linea = (0..h)
        .find(|&y| (0..w).filter(|&x| cerca(color(x, y), (0x2F, 0x2F, 0x35), 3)).count() as u32 > w * 9 / 10)
        .expect("la barra termina en una línea");
    let abajo: Vec<(u32, u32)> = (linea + 1..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| cerca(color(x, y), (0xE5, 0xA9, 0x3D), 40))
        .take(5)
        .collect();
    assert!(abajo.is_empty(), "letras del aviso debajo de la barra (línea en y={linea}): {abajo:?}");
}

/// El formulario de la portada no corta en silencio lo que se escribe o se
/// pega: un nombre con las tildes sueltas de 71 letras se guarda entero, y
/// uno de más de 80 letras se acorta entre palabras al guardar, con aviso.
#[test]
fn capturas_el_formulario_no_corta_el_nombre_en_silencio() {
    let _t = turno();
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(1366, 768), (1920, 1080)], false);
    let nfd = "Iglesia de Jesu\u{301}s Mari\u{301}a Jose\u{301} Ramo\u{301}n A\u{301}ngel I\u{301}n\u{303}igo O\u{301}scar U\u{301}rsula E\u{301}l Ine\u{301}s Rau\u{301}l";
    let _ = e.app.update(Msj::BorradorNombre(nfd.into()));
    let _ = e.app.update(Msj::BorradorCiudad("Lima".into()));
    let _ = e.app.update(Msj::GuardarPortada);
    assert_eq!(e.app.estado.iglesia.as_ref().map(|i| i.nombre.as_str()), Some(nfd));
    let largo =
        "Iglesia Evangélica Bautista de la Gracia Soberana del Señor Jesucristo Rey de Reyes y Señor de Señores";
    // Con un color escrito a mano, el aviso también queda.
    let _ = e.app.update(Msj::BorradorNombre(largo.into()));
    let _ = e.app.update(Msj::EscribirColor("#1a2b3c".into()));
    let _ = e.app.update(Msj::GuardarPortada);
    assert!(e.app.estado.aviso.as_deref().is_some_and(|a| a.contains("80 letras")), "{:?}", e.app.estado.aviso);
    let _ = e.app.update(Msj::BorradorNombre(largo.into()));
    let _ = e.app.update(Msj::GuardarPortada);
    let nombre = e.app.estado.iglesia.as_ref().map(|i| i.nombre.clone()).unwrap_or_default();
    assert!(
        largo.starts_with(&nombre) && largo[nombre.len()..].starts_with(' '),
        "cortó en medio de una palabra: «{nombre}»"
    );
    assert!(e.app.estado.aviso.as_deref().is_some_and(|a| a.contains("80 letras")), "{:?}", e.app.estado.aviso);
}

const LOGO: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 20"><rect width="40" height="20" fill="#e0e0e0"/></svg>"##;

fn carpeta(nombre: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("versebeam-{nombre}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("carpeta");
    d
}

/// Ronda 17: guardar Ajustes con algo al aire no cambia lo que ve la
/// iglesia (README: el proyector solo cambia con las teclas). El logo y el
/// logo en la esquina nuevos salen con lo próximo que se mande.
#[test]
fn capturas_guardar_ajustes_no_cambia_lo_que_esta_al_aire() {
    let _t = turno();
    let dir = carpeta("logo");
    let svg = dir.join("logo.svg");
    std::fs::write(&svg, LOGO).expect("logo");
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(1366, 768), (1920, 1080)], false);
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    let antes = e.proyeccion().0;
    e.enviar(Mensaje::EditarIglesia);
    let _ = e.app.update(Msj::BorradorNombre("Iglesia Central".into()));
    let _ = e.app.update(Msj::logo_elegido(svg));
    let _ = e.app.update(Msj::BorradorEsquina(true));
    let _ = e.app.update(Msj::GuardarPortada);
    assert!(!e.app.estado.editar_iglesia, "{:?}", e.app.estado.aviso);
    e.esperar(1000);
    assert!(e.proyeccion().0 == antes, "el versículo al aire cambió al guardar los ajustes");
    // Con lo próximo que se manda sale el logo en la esquina.
    mandar(&mut e, "jn317");
    assert!(e.app.logo_vivo.is_some() && e.app.esquina_vivo);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Ronda 21: el logo nuevo sale cada vez que se manda algo, aunque sea lo
/// mismo (F6 otra vez), y no sale con la letra aunque cambie la parte.
#[test]
fn capturas_el_logo_nuevo_sale_cada_vez_que_se_manda_y_solo_entonces() {
    let _t = turno();
    let dir = carpeta("logo-mandar");
    let (rojo, azul) = (dir.join("rojo.svg"), dir.join("azul.svg"));
    std::fs::write(&rojo, LOGO.replace("#e0e0e0", "#e02020")).expect("logo");
    std::fs::write(&azul, LOGO.replace("#e0e0e0", "#2040e0")).expect("logo");
    let azules = |px: &[u8]| px.chunks(4).filter(|p| p[2] > 150 && p[0] < 100).count();
    let rojos = |px: &[u8]| px.chunks(4).filter(|p| p[0] > 150 && p[2] < 100).count();
    let guardar = |e: &mut Ensayo, logo: &std::path::Path| {
        let _ = e.app.update(Msj::Estado(Mensaje::EditarIglesia));
        let _ = e.app.update(Msj::logo_elegido(logo.to_path_buf()));
        let _ = e.app.update(Msj::BorradorEsquina(true));
        let _ = e.app.update(Msj::GuardarPortada);
        assert!(!e.app.estado.editar_iglesia, "{:?}", e.app.estado.aviso);
        e.esperar(1000);
    };
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(1366, 768), (1920, 1080)], false);
    e.enviar(Mensaje::ElegirFondo(Fondo::Oscuro));
    e.app.estado.iglesia = Some(Iglesia { nombre: "Iglesia Central".into(), ciudad: "Lima".into() });
    e.app.logo = versebeam::app::Logo::leer(rojo.clone());
    e.enviar(Mensaje::Presentar);
    e.enviar(Mensaje::Portada);
    e.esperar(1000);
    guardar(&mut e, &azul);
    assert_eq!(azules(&e.proyeccion().0), 0, "guardar cambió la portada al aire");
    e.enviar(Mensaje::Portada);
    e.esperar(1000);
    assert!(azules(&e.proyeccion().0) > 0, "F6 otra vez no sacó el logo nuevo");
    // Un versículo largo en su tercera parte, con el logo azul en la esquina.
    for _ in 0..3 {
        e.enviar(Mensaje::Letra(1));
    }
    mandar(&mut e, "est 8:9");
    e.enviar(Mensaje::Siguiente);
    e.enviar(Mensaje::Siguiente);
    e.esperar(1000);
    assert!(azules(&e.proyeccion().0) > 0, "la esquina no lleva el logo azul");
    guardar(&mut e, &rojo);
    for _ in 0..3 {
        e.enviar(Mensaje::Letra(-1));
    }
    e.esperar(1000);
    let px = e.proyeccion().0;
    assert!(rojos(&px) == 0 && azules(&px) > 0, "la letra sacó el logo nuevo sin mandar nada");
    mandar(&mut e, "est 8:9");
    e.esperar(1000);
    assert!(rojos(&e.proyeccion().0) > 0, "mandar otra vez no sacó el logo nuevo");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Ronda 20: Esc en Ajustes cierra el formulario, pero lo escrito no se
/// pierde sin avisar: queda en Ajustes y se dice. Sin cambios, cierra y nada más.
#[test]
fn capturas_esc_en_ajustes_no_pierde_lo_escrito() {
    let _t = turno();
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(1366, 768), (1920, 1080)], false);
    let _ = e.app.update(Msj::Estado(Mensaje::EditarIglesia));
    let _ = e.app.update(Msj::Estado(Mensaje::Escape));
    assert!(!e.app.estado.editar_iglesia);
    assert_eq!(e.app.estado.aviso, None, "sin cambios no hay nada que avisar");
    let _ = e.app.update(Msj::Estado(Mensaje::EditarIglesia));
    let _ = e.app.update(Msj::BorradorNombre("Iglesia Central".into()));
    let _ = e.app.update(Msj::Estado(Mensaje::Escape));
    assert!(!e.app.estado.editar_iglesia);
    let aviso = e.app.estado.aviso.clone().unwrap_or_default();
    assert!(aviso.contains("Ajustes"), "se cerró sin decir dónde quedó lo escrito: {aviso:?}");
    let _ = e.app.update(Msj::Estado(Mensaje::EditarIglesia));
    assert_eq!(e.app.borrador.nombre, "Iglesia Central", "Esc perdió lo escrito");
    // Cancelar sí descarta, a propósito.
    let _ = e.app.update(Msj::Estado(Mensaje::Cancelar));
    let _ = e.app.update(Msj::Estado(Mensaje::EditarIglesia));
    assert_eq!(e.app.borrador.nombre, "");
}

/// Ronda 18: después de guardar otro logo con la portada al aire, el fundido
/// a negro se lleva la portada con el logo que tenía, no con el nuevo.
#[test]
fn capturas_el_fundido_se_lleva_la_portada_con_su_logo() {
    let _t = turno();
    let dir = carpeta("logos");
    let (rojo, azul) = (dir.join("rojo.svg"), dir.join("azul.svg"));
    std::fs::write(&rojo, LOGO.replace("#e0e0e0", "#e02020")).expect("logo");
    std::fs::write(&azul, LOGO.replace("#e0e0e0", "#2040e0")).expect("logo");
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(1366, 768), (1920, 1080)], false);
    e.enviar(Mensaje::ElegirFondo(Fondo::Oscuro));
    e.app.estado.iglesia = Some(Iglesia { nombre: "Iglesia Central".into(), ciudad: "Lima".into() });
    e.app.logo = versebeam::app::Logo::leer(rojo);
    e.enviar(Mensaje::Presentar);
    e.enviar(Mensaje::Portada);
    e.esperar(1000);
    let azules = |px: &[u8]| px.chunks(4).filter(|p| p[2] > 150 && p[0] < 100).count();
    let rojos = |px: &[u8]| px.chunks(4).filter(|p| p[0] > 150 && p[2] < 100).count();
    let px = e.proyeccion().0;
    assert!(rojos(&px) > 0 && azules(&px) == 0, "la portada no lleva el logo rojo");
    let _ = e.app.update(Msj::Estado(Mensaje::EditarIglesia));
    let _ = e.app.update(Msj::logo_elegido(azul));
    let _ = e.app.update(Msj::GuardarPortada);
    assert!(!e.app.estado.editar_iglesia, "{:?}", e.app.estado.aviso);
    e.esperar(1000);
    assert_eq!(azules(&e.proyeccion().0), 0, "guardar cambió el logo al aire");
    e.enviar(Mensaje::Negro);
    e.esperar(20);
    assert_eq!(azules(&e.proyeccion().0), 0, "el fundido muestra el logo nuevo en la portada que se va");
    // «Mostrar» devuelve la misma portada con su logo (ronda 19): el nuevo
    // sale con lo próximo que se mande.
    e.enviar(Mensaje::Negro);
    e.esperar(1000);
    let px = e.proyeccion().0;
    assert!(rojos(&px) > 0 && azules(&px) == 0, "«Mostrar» cambió el logo de la portada");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Ronda 19: el logo nuevo de Ajustes no sale con «Mostrar» después del negro
/// ni cuando Esc vuelve a tapar el panel: lo que vuelve es lo mismo que estaba.
/// En negro, la miniatura tenue es lo que «Mostrar» va a proyectar.
#[test]
fn capturas_el_logo_nuevo_no_sale_con_mostrar_ni_con_esc() {
    let _t = turno();
    let dir = carpeta("logo-mostrar");
    let svg = dir.join("logo.svg");
    std::fs::write(&svg, LOGO).expect("logo");
    let guardar = |e: &mut Ensayo| {
        let _ = e.app.update(Msj::Estado(Mensaje::EditarIglesia));
        let _ = e.app.update(Msj::BorradorNombre("Iglesia Central".into()));
        let _ = e.app.update(Msj::logo_elegido(svg.clone()));
        let _ = e.app.update(Msj::BorradorEsquina(true));
        let _ = e.app.update(Msj::GuardarPortada);
        assert!(!e.app.estado.editar_iglesia, "{:?}", e.app.estado.aviso);
    };
    // Dos pantallas: negro, guardar, «Mostrar».
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(1366, 768), (1920, 1080)], false);
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    e.esperar(1000);
    let antes = e.proyeccion().0;
    e.enviar(Mensaje::Negro);
    e.esperar(1000);
    guardar(&mut e);
    e.esperar(1000);
    assert!(e.app.logo_vivo.is_none() && !e.app.esquina_vivo, "la miniatura tenue no es lo que «Mostrar» proyecta");
    e.enviar(Mensaje::Negro);
    e.esperar(1000);
    assert!(e.proyeccion().0 == antes, "«Mostrar» trajo el logo nuevo");
    mandar(&mut e, "jn317");
    assert!(e.app.logo_vivo.is_some() && e.app.esquina_vivo, "lo próximo que se manda no lleva el logo nuevo");
    // Una sola pantalla: Esc, guardar, Esc.
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(1366, 768)], false);
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    e.esperar(1000);
    let antes = e.proyeccion().0;
    e.enviar(Mensaje::Escape);
    assert!(!e.app.estado.superpuesta_visible());
    guardar(&mut e);
    e.enviar(Mensaje::Escape);
    e.esperar(1000);
    assert!(e.app.estado.superpuesta_visible());
    assert!(e.proyeccion().0 == antes, "Esc volvió a tapar el panel con el logo nuevo");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Ronda 17: si la portada no se puede guardar (un logo que no es imagen o
/// el disco), el formulario sigue abierto con lo escrito, el aviso se lee
/// adentro y la portada de antes sigue siendo la guardada.
#[test]
fn capturas_la_portada_que_no_se_guarda_deja_el_formulario_abierto() {
    let _t = turno();
    let dir = carpeta("logo-malo");
    let malo = dir.join("logo.png");
    std::fs::write(&malo, "no soy una imagen").expect("logo");
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    let antes = e.app.estado.iglesia.clone();
    e.enviar(Mensaje::EditarIglesia);
    let _ = e.app.update(Msj::BorradorNombre("Iglesia Nueva".into()));
    let _ = e.app.update(Msj::logo_elegido(malo));
    let _ = e.app.update(Msj::GuardarPortada);
    assert!(e.app.estado.editar_iglesia, "el formulario se cerró");
    assert_eq!(e.app.borrador.nombre, "Iglesia Nueva");
    assert_eq!(e.app.estado.iglesia, antes, "quedó como guardada sin guardarse");
    let aviso = e.app.estado.aviso.clone().expect("sin aviso");
    let mut sim = Simulator::with_size(ajustes(), Size::new(1366.0, 768.0), vista::panel(&e.app));
    let b = sim.find(aviso.as_str()).expect("el aviso no está").bounds();
    assert!(b.y > 80.0, "el aviso quedó en la barra: {b:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Ronda 17: si Windows duplica las pantallas con el formulario abierto, el
/// formulario se cierra (quedaría escondido) pero lo escrito no se pierde, y
/// el aviso lo dice.
#[test]
fn capturas_duplicar_con_el_formulario_abierto_no_pierde_lo_escrito() {
    let _t = turno();
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(1366, 768), (1920, 1080)], false);
    e.enviar(Mensaje::Presentar);
    let _ = e.app.update(Msj::Estado(Mensaje::Portada));
    assert!(e.app.estado.editar_iglesia);
    let _ = e.app.update(Msj::BorradorNombre("Iglesia escrita a mano".into()));
    let _ = e.app.update(Msj::BorradorCiudad("Cusco".into()));
    let mut dup = e.app.estado.pantallas.clone();
    dup.duplicadas = true;
    let _ = e.app.update(Msj::Estado(Mensaje::Pantallas(dup)));
    assert!(!e.app.estado.editar_iglesia);
    let aviso = e.app.estado.aviso.clone().unwrap_or_default();
    assert!(aviso.contains("no se perdió"), "{aviso}");
    let _ = e.app.update(Msj::Estado(Mensaje::EditarIglesia));
    assert_eq!((e.app.borrador.nombre.as_str(), e.app.borrador.ciudad.as_str()), ("Iglesia escrita a mano", "Cusco"));
}

/// Ronda 16: en negro, la miniatura tenue del panel está armada para el
/// proyector de ahora, no para el anterior (se salía de su cuadro).
#[test]
fn capturas_en_negro_la_miniatura_es_del_proyector_de_ahora() {
    let _t = turno();
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(1366, 768), (1920, 1080)], false);
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    e.enviar(Mensaje::Negro);
    e.pantallas(&[(1366, 768), (800, 600)], false);
    e.esperar(100);
    match &e.app.ultimo {
        Some(versebeam_core::estado::Cuadro::Diapositiva(d)) => assert_eq!((d.ancho, d.alto), (800, 600)),
        otro => panic!("{otro:?}"),
    }
}

/// Ronda 15: si Guardar falla, el formulario sigue abierto y el aviso se lee
/// dentro de él, no en la barra, detrás del velo.
#[test]
fn capturas_el_aviso_de_la_portada_se_lee_en_el_formulario() {
    let _t = turno();
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(1366, 768), (1920, 1080)], false);
    e.enviar(Mensaje::EditarIglesia);
    let _ = e.app.update(Msj::BorradorNombre("\u{301}".into()));
    let _ = e.app.update(Msj::BorradorCiudad("Lima".into()));
    let _ = e.app.update(Msj::GuardarPortada);
    assert!(e.app.estado.editar_iglesia, "el formulario se cerró");
    let aviso = e.app.estado.aviso.clone().expect("sin aviso");
    let mut sim = Simulator::with_size(ajustes(), Size::new(1366.0, 768.0), vista::panel(&e.app));
    let b = sim.find(aviso.as_str()).expect("el aviso no está").bounds();
    assert!(b.y > 80.0, "el aviso quedó en la barra, detrás del velo: {b:?}");
}

/// Ronda 23: en el panel más chico (960×600), un logo con un nombre de
/// archivo larguísimo y un aviso de dos renglones no se comen Guardar ni
/// Cancelar: los dos quedan enteros, debajo del aviso y dentro del panel.
#[test]
fn capturas_ajustes_con_nombre_de_logo_largo_deja_ver_los_botones() {
    let _t = turno();
    let dir = carpeta("logo-largo");
    let nombre = format!("{} final.svg", "Logo oficial de la Iglesia Evangelica Central de la ciudad".repeat(3));
    let svg = dir.join(&nombre);
    std::fs::write(&svg, LOGO).expect("logo");
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(960, 600), (1920, 1080)], false);
    e.enviar(Mensaje::EditarIglesia);
    let _ = e.app.update(Msj::logo_elegido(svg));
    let _ = e.app.update(Msj::BorradorNombre("Ca\u{301}\u{301}\u{301}\u{301}\u{301}ntral".into()));
    let _ = e.app.update(Msj::GuardarPortada);
    assert!(e.app.estado.editar_iglesia, "el formulario se cerró");
    let aviso = e.app.estado.aviso.clone().expect("sin aviso");
    let mut sim = Simulator::with_size(ajustes(), Size::new(960.0, 600.0), vista::panel(&e.app));
    let zona = sim.find(iced::widget::Id::new(versebeam::app::AJUSTES)).expect("ajustes").bounds();
    for boton in ["Guardar", "Cancelar"] {
        let b = sim.find(boton).expect(boton).bounds();
        let entero = b.height >= 15.0 && b.y >= zona.y + zona.height && b.y + b.height <= 600.0;
        assert!(entero, "{boton} quedó aplastado, cortado o debajo de otra cosa: {b:?}, {zona:?}");
    }
    // El aviso se ve (el simulador no corre lo desplazado: se mira el dibujo).
    drop(sim);
    let amarillos = |px: &[u8]| px.chunks(4).filter(|p| p[0] > 200 && (140..200).contains(&p[1]) && p[2] < 110).count();
    assert!(amarillos(&e.panel().0) > 200, "el aviso no está a la vista: {aviso:?}");
    // Ronda 25: un aviso que no entra. Lo de arriba se desplaza y los botones
    // quedan fijos abajo, enteros y a la vista; la barra no pisa los campos.
    for veces in [2, 20] {
        e.app.estado.aviso = Some(aviso_largo(veces));
        let mut sim = Simulator::with_size(ajustes(), Size::new(960.0, 600.0), vista::panel(&e.app));
        for boton in ["Guardar", "Cancelar"] {
            let b = sim.find(boton).expect(boton).bounds();
            assert!(b.height >= 15.0 && b.y + b.height <= 600.0, "{veces}: {boton} cortado o fuera de la vista: {b:?}");
        }
        let zona = sim.find(iced::widget::Id::new(versebeam::app::AJUSTES)).expect("ajustes").bounds();

        let campo = sim.find(iced::widget::Id::new(versebeam::app::NOMBRE)).expect("nombre").bounds();
        assert!(
            campo.x + campo.width <= zona.x + zona.width - 10.0,
            "{veces}: la barra de desplazamiento pisa el campo: {campo:?} en {zona:?}"
        );
        drop(sim);
        assert!(amarillos(&e.panel().0) > 200, "{veces}: el aviso no está a la vista");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Ronda 24: el nombre del archivo del logo va en su propio renglón, arriba
/// de los botones, y nunca se parte: ni con letras anchas.
#[test]
fn capturas_el_nombre_del_logo_va_en_un_renglon_sin_tapar_los_botones() {
    let _t = turno();
    let dir = carpeta("logo-ancho");
    for (n, tam) in
        [(format!("{}.png", "M".repeat(30)), (960.0, 600.0)), (format!("{}.png", "W".repeat(32)), (1366.0, 768.0))]
    {
        let ruta = dir.join(&n);
        std::fs::write(&ruta, "no importa").expect("logo");
        let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
        e.pantallas(&[(1366, 768), (1920, 1080)], false);
        e.enviar(Mensaje::EditarIglesia);
        let _ = e.app.update(Msj::logo_elegido(ruta));
        let mut sim = Simulator::with_size(ajustes(), Size::new(tam.0, tam.1), vista::panel(&e.app));
        let elegir = sim.find("Elegir").expect("Elegir").bounds();
        let nombre = sim.find(n.as_str()).unwrap_or_else(|_| panic!("no se ve el nombre {n}")).bounds();
        assert!(nombre.height < 30.0, "{n}: el nombre se partió en renglones: {nombre:?}");
        assert!(nombre.y + nombre.height <= elegir.y, "{n}: el nombre está al lado de «Elegir»: {nombre:?} {elegir:?}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Ronda 25: el verificador vio las tildes de las mayúsculas casi borradas en
/// el renglón del nombre del logo. No era un recorte: dibujado al 200 % se
/// ven enteras (a 15 px miden uno o dos píxeles). Esto lo deja fijado.
/// (No falló antes de ningún arreglo: es un resguardo.)
#[test]
fn capturas_el_nombre_del_logo_conserva_las_tildes() {
    let _t = turno();
    let dir = carpeta("logo-tildes");
    let mut pixeles = Vec::new();
    for n in ["ÑÁÉÍÓÚÜÑÁÉÍÓÚÜ_logo.png", "NAEIOUUNAEIOUU_logo.png"] {
        let ruta = dir.join(n);
        std::fs::write(&ruta, "no importa").expect("logo");
        let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
        e.pantallas(&[(1366, 768), (1920, 1080)], false);
        e.enviar(Mensaje::EditarIglesia);
        let _ = e.app.update(Msj::logo_elegido(ruta));
        pixeles.push(e.panel_a(2.0).0);
    }
    let distintos = pixeles[0].chunks(4).zip(pixeles[1].chunks(4)).filter(|(a, b)| a != b).count();
    // Con las tildes enteras dan unos 850.
    assert!(distintos > 600, "las tildes no se ven enteras: {distintos} píxeles distintos");
    let _ = std::fs::remove_dir_all(&dir);
}

fn aviso_largo(veces: usize) -> String {
    "No se pudo guardar la portada por un error del disco. ".repeat(veces)
}

/// Con una sola pantalla y el formulario de la portada abierto, Esc cierra el
/// formulario: el panel no dice «Esc vuelve».
#[test]
fn capturas_con_el_formulario_abierto_no_promete_esc_vuelve() {
    let _t = turno();
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(1366, 768)], false);
    e.enviar(Mensaje::Presentar);
    assert_eq!(textos(&e, &["Tapa este panel: Esc vuelve"]), vec![true]);
    e.enviar(Mensaje::Portada);
    assert!(e.app.estado.editar_iglesia);
    assert_eq!(textos(&e, &["Tapa este panel: Esc vuelve"]), vec![false]);
}

/// Una Biblia que no tiene el capítulo abierto: el panel no dice «Cargando»
/// para siempre, dice que falta, y deja el botón para abrir otra Biblia.
#[test]
fn capturas_biblia_sin_el_capitulo_abierto_lo_dice() {
    let _t = turno();
    let mut e = ensayo(Fondo::Oscuro, (1920, 1080));
    mandar(&mut e, "gn 1:1");
    let parcial = Biblia::leer_texto("#nombre: Solo Juan\nJuan 3:16\tTexto.\n").expect("biblia");
    e.enviar(Mensaje::BibliaLeida(Ok(Arc::new(parcial))));
    assert_eq!(textos(&e, &["Cargando la Biblia…", "Solo Juan"]), vec![false, true]);
}

/// Guardar otra portada con una al aire no cambia lo que se ve: ni el fundido
/// a negro del proyector ni la vista previa del panel mezclan el nombre nuevo
/// con la ciudad vieja.
#[test]
fn capturas_guardar_portada_con_otra_al_aire_no_la_mezcla() {
    let _t = turno();
    let correr = |guardar: bool| {
        let mut e = ensayo(Fondo::Oscuro, (1920, 1080));
        e.enviar(Mensaje::Presentar);
        e.enviar(Mensaje::Portada);
        e.esperar(1000);
        if guardar {
            e.enviar(Mensaje::GuardarIglesia(Iglesia {
                nombre: "Iglesia Beta Muy Distinta".into(),
                ciudad: "Quito, Ecuador".into(),
            }));
            e.app.estado.aviso = None;
        }
        e.enviar(Mensaje::Negro);
        e.esperar(120);
        let fundido = e.proyeccion().0;
        e.esperar(1000);
        (fundido, e.panel_a(1.0).0)
    };
    let (sin, con) = (correr(false), correr(true));
    let distintos = |a: &[u8], b: &[u8]| {
        a.chunks(4).zip(b.chunks(4)).filter(|(x, y)| x.iter().zip(*y).any(|(p, q)| p.abs_diff(*q) > 24)).count()
    };
    assert_eq!(distintos(&sin.0, &con.0), 0, "el fundido a negro muestra otra portada");
    assert_eq!(distintos(&sin.1, &con.1), 0, "la vista previa del panel muestra otra portada");
}

/// En un panel angosto (1024) el buscador cede lugar: el aviso más largo de
/// la portada no queda en una columna de una palabra por renglón.
#[test]
fn capturas_aviso_en_panel_angosto_no_es_una_columna() {
    let _t = turno();
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(1024, 768), (1920, 1080)], false);
    e.enviar(Mensaje::GuardarIglesia(Iglesia {
        nombre: "Iglesia Evangélica Bautista de la Gracia Soberana del Señor Jesucristo Rey de Reyes".into(),
        ciudad: "Barrio Guamilito, Avenida Circunvalación, San Pedro Sula, Cortés, Honduras, Centroamérica".into(),
    }));
    let (px, w, h) = e.panel_a(1.0);
    let linea = (0..h)
        .find(|&y| {
            (0..w)
                .filter(|&x| {
                    let i = ((y * w + x) * 4) as usize;
                    px[i].abs_diff(0x2F) <= 3 && px[i + 1].abs_diff(0x2F) <= 3 && px[i + 2].abs_diff(0x35) <= 3
                })
                .count() as u32
                > w * 9 / 10
        })
        .expect("la barra termina en una línea");
    // 7 renglones de 18 px más el margen de arriba y abajo.
    assert!(linea <= 7 * 18 + 22, "la barra mide {linea} px: el aviso quedó en una columna angosta");
}

/// Una palabra larga sin espacios en el aviso se parte por letras: no pisa
/// los botones de la derecha.
#[test]
fn capturas_aviso_sin_espacios_no_pisa_los_botones() {
    let _t = turno();
    let mut e = ensayo(Fondo::Lamina, (1920, 1080));
    e.enviar(Mensaje::GuardarIglesia(Iglesia {
        nombre: "Iglesia Central".into(),
        ciudad: "SanMiguelDeTucumánProvinciaDeTucumánRepúblicaArgentinaSudamérica".into(),
    }));
    let aviso = e.app.estado.aviso.clone().unwrap_or_default();
    assert!(aviso.contains('…'), "{aviso}");
    let boton = {
        let mut sim = Simulator::with_size(ajustes(), Size::new(1366.0, 768.0), vista::panel(&e.app));
        sim.find("Portada").expect("botón Portada").bounds().x - 30.0
    };
    let (px, w, h) = e.panel_a(1.0);
    let pisan: Vec<(u32, u32)> = (0..h.min(200))
        .flat_map(|y| (boton as u32..w).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let i = ((y * w + x) * 4) as usize;
            px[i].abs_diff(0xE5) <= 40 && px[i + 1].abs_diff(0xA9) <= 40 && px[i + 2].abs_diff(0x3D) <= 40
        })
        .take(5)
        .collect();
    assert!(pisan.is_empty(), "letras del aviso sobre los botones (desde x={boton}): {pisan:?}");
}

/// Ronda 13: el nombre largo de una Biblia (60 letras sin espacios) no tapa
/// el título del capítulo ni se mete en la columna del proyector.
#[test]
fn capturas_nombre_largo_de_la_biblia_no_tapa_el_titulo() {
    let _t = turno();
    let nombre = "VersionReinaValeraRevisadaYCorregidaEdicionEspecialDeEstudio";
    assert_eq!(nombre.chars().count(), 60);
    let b = Biblia::leer_texto(&format!("#nombre: {nombre}\nJuan 3:16\tPorque de tal manera amó Dios al mundo.\n"))
        .unwrap();
    let mut e = Ensayo::new(Arc::new(b)).expect("ensayo");
    e.pantallas(&[(1024, 768), (1920, 1080)], false);
    mandar(&mut e, "jn 3:16");
    let mut sim = Simulator::with_size(ajustes(), Size::new(1024.0, 768.0), vista::panel(&e.app));
    let titulo = sim.find("Juan 3").expect("el título del capítulo").bounds();
    assert!(titulo.width >= 60.0, "el título quedó aplastado: {titulo:?}");
    let busca = sim.find(e.app.estado.biblia.nombre.as_str()).map(|n| n.bounds());
    if let Ok(n) = busca {
        assert!(n.x + n.width <= 1024.0 * 0.62, "el nombre se mete en la columna del proyector: {n:?}");
    }
}

/// Ronda 14: la ventana del panel no se achica de 960×600 (`MINIMO_PANEL`):
/// en una pantalla más chica el panel se dibuja con ese tamaño, como la
/// ventana, y en ese tamaño el título del capítulo más largo se ve entero
/// con el botón de la Biblia y las flechas.
#[test]
fn capturas_el_panel_mas_chico_es_el_de_la_ventana_y_el_titulo_entra() {
    let _t = turno();
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    for (pantalla, esperado) in [((800, 600), (960, 600)), ((768, 1366), (960, 1366)), ((1366, 768), (1366, 768))] {
        e.pantallas(&[pantalla, (1920, 1080)], false);
        let (_, w, h) = e.panel();
        assert_eq!((w, h), esperado, "panel en una pantalla de {pantalla:?}");
    }
    e.pantallas(&[(960, 600), (1920, 1080)], false);
    for (cita, titulo) in [("1ts 5:17", "1 Tesalonicenses 5"), ("jn 3:16", "Juan 3"), ("sal 119:105", "Salmos 119")] {
        mandar(&mut e, cita);
        let mut sim = Simulator::with_size(ajustes(), Size::new(960.0, 600.0), vista::panel(&e.app));
        let b = sim.find(titulo).unwrap_or_else(|_| panic!("no se ve «{titulo}»")).bounds();
        assert!(b.height < 60.0 && b.width >= 60.0, "«{titulo}» aplastado o partido: {b:?}");
    }
}

/// Un ícono que falta en una captura grande se nota, aunque sea menos del
/// 0,2 % de los píxeles. El borde suavizado de otra computadora, no.
#[test]
fn capturas_un_boton_que_falta_es_falla() {
    let d = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/capturas-zonas");
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let (nueva, referencia) = (d.join("nueva.png"), d.join("ref.png"));
    let pintar = |ruta: &Path, es: &dyn Fn(u32, u32) -> bool| {
        let px: Vec<u8> = (0..1536 * 2732u32)
            .flat_map(|i| if es(i % 2732, i / 2732) { [200, 200, 200, 255] } else { [24, 24, 27, 255] })
            .collect();
        versebeam::captura::guardar_png(ruta, &px, 2732, 1536).unwrap();
    };
    pintar(&nueva, &|_, _| false);
    // Un ícono de 36 × 36 de trazo fino.
    pintar(&referencia, &|x, y| (1000..1036).contains(&x) && (800..836).contains(&y) && (x + y) % 6 < 2);
    assert!(comparar_con(&nueva, &referencia, "ícono", false).is_err(), "pasó una captura sin el ícono");
    // Un renglón de bordes: un píxel de cada veinte.
    pintar(&referencia, &|x, y| y % 40 < 20 && (x * 7 + y * 13) % 20 == 0 && x < 100);
    assert_eq!(comparar_con(&nueva, &referencia, "bordes", false), Ok(()));
    let _ = std::fs::remove_dir_all(&d);
}

/// `cargo xtask capturas --nuevas` acepta lo que cambió (CONTRIBUTING): la
/// referencia distinta se reemplaza por la captura nueva, y sin `--nuevas`
/// la diferencia es una falla.
#[test]
fn capturas_con_nuevas_se_acepta_lo_que_cambio() {
    let d = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/capturas-aceptar");
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let (nueva, referencia) = (d.join("nueva.png"), d.join("ref.png"));
    versebeam::captura::guardar_png(&nueva, &[255; 4 * 8 * 8], 8, 8).unwrap();
    versebeam::captura::guardar_png(&referencia, &[0, 0, 0, 255].repeat(64), 8, 8).unwrap();
    assert!(comparar_con(&nueva, &referencia, "prueba", false).is_err(), "sin --nuevas, distinta es falla");
    assert_eq!(comparar_con(&nueva, &referencia, "prueba", true), Ok(()));
    assert_eq!(std::fs::read(&nueva).unwrap(), std::fs::read(&referencia).unwrap(), "la referencia no se reemplazó");
    assert_eq!(comparar_con(&nueva, &referencia, "prueba", false), Ok(()));
    let _ = std::fs::remove_dir_all(&d);
}

/// Cerrar la ventana con Ajustes abierto pregunta, y la pregunta se ve: antes
/// quedaba debajo del formulario y parecía que el botón no andaba.
#[test]
fn capturas_la_pregunta_de_cerrar_se_ve_con_ajustes_abierto() {
    let _t = turno();
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(1366, 768), (1920, 1080)], false);
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    e.enviar(Mensaje::EditarIglesia);
    let formulario = e.panel().0;
    e.enviar(Mensaje::Cerrar);
    assert!(e.panel().0 != formulario, "la pregunta quedó escondida");
    // Cancelarla devuelve el formulario como estaba.
    e.enviar(Mensaje::Cancelar);
    assert!(e.panel().0 == formulario, "cancelar la pregunta cerró el formulario");
}

/// La marca también está en la app: la guía de la primera vez muestra el
/// ícono de cuadritos y, en Ajustes, lo marcado va en el celeste de la marca.
#[test]
fn capturas_la_marca_celeste_en_la_guia_y_en_ajustes() {
    let _t = turno();
    let celestes = |px: &[u8]| px.chunks(4).filter(|p| p[0] < 100 && p[1] > 150 && p[2] > 180).count();
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(1366, 768), (1920, 1080)], false);
    e.app.abrir_guia();
    let n = celestes(&e.panel().0);
    assert!(n > 6, "la guía no muestra el ícono ({n} píxeles celestes)");
    let _ = e.app.update(Msj::Guia(Toque::Saltar));
    e.enviar(Mensaje::EditarIglesia);
    assert!(e.app.borrador_novedades, "«avisar versiones nuevas» viene marcado");
    let n = celestes(&e.panel().0);
    assert!(n > 150, "la casilla marcada no va en celeste ({n} píxeles celestes)");
}

/// Buscar por palabras, la lista del sermón, dos versiones y el resaltador.
/// La segunda versión es la misma RV1909 con otro nombre: no hay otra Biblia
/// libre en español para las pruebas.
#[test]
fn capturas_preparar() {
    let _t = turno();
    let mut r = Vec::new();
    let mut e = ensayo(Fondo::Lamina, (1920, 1080));
    e.enviar(Mensaje::PegarLista(
        "Génesis 2:2-3\nÉxodo 20:8-11\nIsaías 66:23\nLucas 4:16\nHebreos 4:9\nApocalipsis 14:12".into(),
    ));
    r.push(sacar_panel(&mut e, "preparar-lista-sin-presentar"));
    e.enviar(Mensaje::Presentar);
    e.enviar(Mensaje::DeLaLista(1));
    e.enviar(Mensaje::Enter);
    e.enviar(Mensaje::DeLaLista(1));
    e.enviar(Mensaje::Enter);
    e.enviar(Mensaje::Escribir("dia del reposo".into()));
    e.enviar(Mensaje::MarcarFrase);
    e.esperar(1000);
    r.push(sacar_panel(&mut e, "preparar-lista"));
    r.push(sacar(vista::proyeccion(&e.app), 1920, 1080, "marca-lamina"));
    e.enviar(Mensaje::Escribir("no se turbe vuestro corazon".into()));
    e.enviar(Mensaje::Marcar(1));
    r.push(sacar_panel(&mut e, "preparar-palabras"));
    let mut otra = Biblia::rv1909();
    otra.nombre = "Segunda versión".into();
    e.enviar(Mensaje::SegundaLeida(Ok(Arc::new(otra))));
    mandar(&mut e, "jn 14:3");
    r.push(sacar(vista::proyeccion(&e.app), 1920, 1080, "doble-lamina"));
    r.push(sacar_panel(&mut e, "preparar-doble"));
    e.enviar(Mensaje::ElegirFondo(Fondo::Claro));
    e.enviar(Mensaje::Resaltar(Some((0, 3))));
    e.esperar(1000);
    r.push(sacar(vista::proyeccion(&e.app), 1920, 1080, "doble-claro"));
    revisar_todo(r);
}

/// El amarillo se ve con cualquier fondo: iced pinta las imágenes encima de
/// las formas, y el degradado llegó a taparlo.
#[test]
fn capturas_la_marca_se_ve_con_cualquier_fondo() {
    let _t = turno();
    for fondo in [Fondo::Lamina, Fondo::Oscuro, Fondo::Claro, Fondo::Propio(Propio::Color([120, 30, 40]))] {
        let mut e = ensayo(fondo, (1920, 1080));
        e.enviar(Mensaje::Presentar);
        mandar(&mut e, "jn 3:16");
        let amarillos = |e: &mut Ensayo| {
            let (px, w, _) = e.proyeccion();
            let debe = if fondo == Fondo::Claro { [0xFF, 0xC1, 0x07] } else { [0xF5, 0xD7, 0x7A] };
            let es = |p: &[u8]| p[..3] == debe;
            let en: Vec<(u32, u32)> =
                (0u32..).zip(px.chunks(4)).filter(|(_, p)| es(p)).map(|(i, _)| (i % w, i / w)).collect();
            let x = (en.iter().map(|p| p.0).min(), en.iter().map(|p| p.0).max());
            let y = (en.iter().map(|p| p.1).min(), en.iter().map(|p| p.1).max());
            x.0.zip(x.1).zip(y.0.zip(y.1))
        };
        assert_eq!(amarillos(&mut e), None, "{fondo:?}");
        e.enviar(Mensaje::Resaltar(Some((1, 3))));
        e.esperar(1000);
        let ((x0, x1), (y0, y1)) = amarillos(&mut e).unwrap_or_else(|| panic!("{fondo:?}: la marca no se ve"));
        let Some(Cuadro::Diapositiva(d)) = e.app.estado.visible() else { panic!("{fondo:?}") };
        let [m] = &d.marcas[..] else { panic!("{fondo:?}: {:?}", d.marcas) };
        let (aire, x) = (d.tam * 0.12, &m.marcado);
        let alto = d.tam * 1.24;
        let arriba = x.y + (d.alto_linea - alto) / 2.0 + d.tam * 0.06;
        let bien = [(x0, x.x - aire), (x1, x.x + x.ancho + aire), (y0, arriba), (y1, arriba + alto)];
        for (hay, debe) in bien {
            assert!((hay as f32 - debe).abs() <= 3.0, "{fondo:?}: la marca está corrida: {hay} y va en {debe}");
        }
    }
}

/// El pie del panel con la voz: la pregunta, la descarga y lo que se oye.
#[test]
fn capturas_voz() {
    let _t = turno();
    let mut r = Vec::new();
    let mut e = ensayo(Fondo::Lamina, (1920, 1080));
    e.app.voz = Voz::Pregunta;
    r.push(sacar_panel(&mut e, "voz-pregunta"));
    e.app.voz = Voz::Bajando(42);
    r.push(sacar_panel(&mut e, "voz-bajando"));
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "ex 20:8");
    let mut otra = Biblia::rv1909();
    otra.nombre = "Segunda versión larga de prueba".into();
    e.enviar(Mensaje::SegundaLeida(Ok(Arc::new(otra))));
    e.app.voz = Voz::Escuchando("abramos la biblia en juan catorce tres".into());
    e.enviar(Mensaje::Oido("abramos la biblia en juan catorce tres".into()));
    r.push(sacar_panel(&mut e, "voz-escuchando"));
    revisar_todo(r);
}

/// En la ventana más chica, con un aviso de varios renglones, «Mandar» se ve
/// entero y con aire abajo.
#[test]
fn capturas_mandar_entero_en_la_ventana_mas_chica() {
    let _t = turno();
    let mut e = ensayo(Fondo::Lamina, (1920, 1080));
    e.pantallas(&[(960, 600), (1920, 1080)], false);
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "jn 3:16");
    e.enviar(Mensaje::Escribir("1 tes 5:16".into()));
    for aviso in [None, Some("Un aviso largo, de los que ocupan tres renglones al lado del buscador del panel.")] {
        e.app.estado.aviso = aviso.map(str::to_owned);
        let (px, w, h) = e.panel();
        // El botón claro, debajo del monitor: justo a la izquierda de su letra.
        let mut sim = Simulator::with_size(ajustes(), Size::new(960.0, 600.0), vista::panel(&e.app));
        let x = (sim.find("Mandar").expect("Mandar").bounds().x - 4.0) as u32 * w / 960;
        drop(sim);
        let claro = |y: u32| px[((y * w + x) * 4) as usize..][..3].iter().all(|c| *c > 0xD0);
        let filas: Vec<u32> = (h / 2..h).filter(|y| claro(*y)).collect();
        let escala = h as f32 / 600.0;
        assert!(filas.len() as f32 >= 36.0 * escala, "{aviso:?}: se ven {} px de «Mandar»", filas.len());
        let abajo = filas.last().map_or(0, |y| h - y);
        assert!(abajo as f32 >= 10.0 * escala, "{aviso:?}: queda a {abajo} px del borde");
    }
    revisar_todo(vec![sacar_panel(&mut e, "panel-minimo-en-vivo")]);
}

/// Los fondos por su nombre, y «Deshacer» después de vaciar la lista.
#[test]
fn capturas_fondos_y_deshacer() {
    let _t = turno();
    let mut e = ensayo(Fondo::Lamina, (1920, 1080));
    e.enviar(Mensaje::FondoPropio(Some(Propio::Color([0x12, 0x37, 0x2A]))));
    e.enviar(Mensaje::ElegirFondo(Fondo::Lamina));
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "jn 3:16");
    let _ = e.app.update(Msj::MenuFondo);
    let mut r = vec![sacar_panel(&mut e, "panel-fondos")];
    let _ = e.app.update(Msj::MenuFondo);
    let _ = e.app.update(Msj::Pegado(Some("Juan 14:1-3\nSalmos 23".into())));
    r.push(sacar_panel(&mut e, "preparar-lista-en-vivo"));
    let _ = e.app.update(Msj::Estado(Mensaje::VaciarLista));
    assert!(textos(&e, &["Lista vaciada.", "Deshacer"]).iter().all(|x| *x));
    r.push(sacar_panel(&mut e, "preparar-deshacer"));
    revisar_todo(r);
}

/// La hoja de las teclas, la pregunta con su tecla, y el panel más chico con
/// la lista, algo listo y dos versiones.
#[test]
fn capturas_teclas_pregunta_y_lista_con_algo_listo() {
    let _t = turno();
    let mut e = ensayo(Fondo::Lamina, (1920, 1080));
    e.enviar(Mensaje::Presentar);
    mandar(&mut e, "jn 3:16");
    let _ = e.app.update(Msj::Teclas);
    let mut r = vec![sacar_panel(&mut e, "panel-teclas")];
    let _ = e.app.update(Msj::Teclas);
    e.enviar(Mensaje::Presentar);
    r.push(sacar_panel(&mut e, "panel-pregunta"));
    e.enviar(Mensaje::Cancelar);
    e.enviar(Mensaje::PegarLista("Juan 14:1-3\nSalmos 23\nHebreos 4:9\nApocalipsis 14:12".into()));
    e.enviar(Mensaje::DeLaLista(1));
    r.push(sacar_panel(&mut e, "preparar-lista-y-listo"));
    let mut otra = Biblia::rv1909();
    otra.nombre = "Segunda versión larga de prueba".into();
    e.enviar(Mensaje::SegundaLeida(Ok(Arc::new(otra))));
    e.app.voz = Voz::Escuchando("abramos la biblia en juan catorce tres".into());
    e.pantallas(&[(960, 600), (1920, 1080)], false);
    r.push(sacar_panel(&mut e, "panel-minimo-lista"));
    revisar_todo(r);
}

/// Himnos de dominio público (letra de Juan Bautista Cabrera, 1837-1916, y
/// Federico Fliedner, 1845-1901) y un anuncio.
fn cantos() -> Vec<Arc<Cancion>> {
    let firmes = "Firmes y adelante, huestes de la fe,\nsin temor alguno, que Jesús nos ve.\n\
                  Jefe soberano, Cristo al frente va,\ny la regia enseña tremolando está.\n\n\
                  Coro\nFirmes y adelante, huestes de la fe,\nsin temor alguno, que Jesús nos ve.\n\n\
                  Al sagrado nombre de nuestro Adalid\ntiembla el enemigo y huye de la lid.\n\n\
                  Coro";
    let santo = "¡Santo! ¡Santo! ¡Santo! Señor omnipotente,\nsiempre el labio mío loores te dará.\n\
                 ¡Santo! ¡Santo! ¡Santo! te adoro reverente,\nDios en tres personas, bendita Trinidad.";
    let noche = "Noche de paz, noche de amor,\ntodo duerme en derredor.";
    let castillo =
        "Castillo fuerte es nuestro Dios,\ndefensa y buen escudo;\ncon su poder nos librará\nen este trance agudo.";
    [
        ("Firmes y adelante", "Sabine Baring-Gould; trad. J. B. Cabrera", firmes, true),
        ("Santo, santo, santo", "Reginald Heber; trad. J. B. Cabrera", santo, true),
        ("Noche de paz", "Joseph Mohr; trad. F. Fliedner", noche, true),
        ("Castillo fuerte", "Martín Lutero; trad. J. B. Cabrera", castillo, true),
        ("Almuerzo del domingo", "", "Almuerzo de la iglesia\nel domingo a las 13", false),
    ]
    .map(|(t, a, l, p)| Arc::new(Cancion::new(t, a, l, p).expect("canción")))
    .to_vec()
}

/// Las canciones: la lista, una abierta con una estrofa al aire y otra lista,
/// el formulario, y cómo las ve la iglesia con cada letra.
#[test]
fn capturas_canciones() {
    let _t = turno();
    let mut r = Vec::new();
    let mut e = ensayo(Fondo::Lamina, (1920, 1080));
    e.enviar(Mensaje::VerCanciones);
    r.push(sacar_panel(&mut e, "canciones-vacia"));
    e.enviar(Mensaje::Canciones(cantos()));
    r.push(sacar_panel(&mut e, "canciones-todas"));
    e.enviar(Mensaje::PegarLista("Noche de paz\nJuan 3:16\nSublime gracia".into()));
    e.enviar(Mensaje::Presentar);
    e.enviar(Mensaje::Escribir("firmes".into()));
    e.enviar(Mensaje::Enter);
    e.enviar(Mensaje::Enter);
    e.esperar(1000);
    r.push(sacar(vista::proyeccion(&e.app), 1920, 1080, "canto-lamina"));
    e.enviar(Mensaje::PrepararCancion { titulo: "Firmes y adelante".into(), estrofa: 1 });
    r.push(sacar_panel(&mut e, "canciones-en-vivo"));
    e.enviar(Mensaje::Escribir("santo".into()));
    r.push(sacar_panel(&mut e, "canciones-buscar"));
    let _ = e.app.update(Msj::BorrarCancion(false));
    e.enviar(Mensaje::Escribir(String::new()));
    r.push(sacar_panel(&mut e, "canciones-borrar"));
    let _ = e.app.update(Msj::EditarCancion(Some("Firmes y adelante".into())));
    r.push(sacar_panel(&mut e, "canciones-formulario"));
    e.pantallas(&[(960, 600), (1920, 1080)], false);
    e.app.estado.aviso = Some("La canción tiene «☺»: las fuentes de Versebeam no tienen ese signo. Sacalo.".into());
    r.push(sacar_panel(&mut e, "canciones-minimo-formulario"));
    // Una larga, con un rótulo que no repite nada: los botones siguen a la vista.
    let _ = e.app.update(Msj::EditarCancion(None));
    let larga = (1..15).map(|n| format!("Estrofa {n}\nEsta es la letra número {n}\n\nCoro\n\n")).collect::<String>();
    let larga = format!("Coro\nCanta con gozo\n\n[Solo]\n\n{larga}");
    let pegar = iced::widget::text_editor::Action::Edit(iced::widget::text_editor::Edit::Paste(Arc::new(larga)));
    let _ = e.app.update(Msj::EscribirCancion(versebeam::canciones::Escrito::Letra(pegar)));
    e.app.estado.aviso = Some("Ponele un título a la canción.".into());
    r.push(sacar_panel(&mut e, "canciones-larga-formulario"));
    let _ = e.app.update(Msj::SoltarCancion);
    e.enviar(Mensaje::PrepararCancion { titulo: "Almuerzo del domingo".into(), estrofa: 0 });
    r.push(sacar_panel(&mut e, "canciones-minimo"));
    // Otro ensayo: los mensajes de arriba pasaron por el reloj de verdad, y acá
    // el fundido tiene que haber terminado.
    let mut e = ensayo(Fondo::Claro, (1920, 1080));
    e.enviar(Mensaje::Canciones(cantos()));
    e.app.estado.apariencia = Apariencia { sans: true, centro: true };
    e.enviar(Mensaje::Presentar);
    e.enviar(Mensaje::PrepararCancion { titulo: "Almuerzo del domingo".into(), estrofa: 0 });
    e.enviar(Mensaje::Enter);
    e.esperar(1000);
    r.push(sacar(vista::proyeccion(&e.app), 1920, 1080, "canto-anuncio-moderna-centro"));
    mandar(&mut e, "jn 3:16");
    e.enviar(Mensaje::ElegirFondo(Fondo::Lamina));
    e.enviar(Mensaje::Resaltar(Some((2, 5))));
    e.esperar(1000);
    r.push(sacar(vista::proyeccion(&e.app), 1920, 1080, "moderna-centro-lamina"));
    revisar_todo(r);
}
