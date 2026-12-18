//! Capturas sin ventana y guiones de culto: dibuja el panel y la proyección
//! con tiny-skia, igual que en pantalla, y mide cuánto tarda cada paso.

use crate::app::{App, Msj};
use crate::vista;
use iced::advanced::graphics::text::font_system;
use iced::advanced::renderer::{Headless, Style};
use iced::advanced::{clipboard, mouse};
use iced::{Element, Event, Pixels, Renderer, Size, window};
use iced_runtime::user_interface::{Cache, UserInterface};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;
use versebeam_core::{
    Biblia,
    cita::Lectura,
    estado::{Cuadro, Estado, Fondo, Iglesia, Mensaje, Pantalla, Pantallas},
    maqueta::{TAMANOS, fuentes},
};

/// Dibuja vistas en memoria.
pub struct Pintor {
    renderer: Renderer,
}

impl Pintor {
    pub fn new() -> Result<Self, String> {
        let mut fs = font_system().write().map_err(|_| "No pude cargar las fuentes.")?;
        for f in fuentes::TODAS {
            fs.load_font(f.into());
        }
        drop(fs);
        let renderer = iced::futures::executor::block_on(Renderer::new(vista::SANS, Pixels(16.0), Some("tiny-skia")))
            .ok_or("No pude crear el dibujante tiny-skia.")?;
        Ok(Self { renderer })
    }

    /// Píxeles RGBA de la vista en un tamaño dado.
    pub fn pintar(&mut self, vista: Element<'_, Msj>, w: u32, h: u32) -> Vec<u8> {
        self.pintar_con(vista, w, h, 1.0, None)
    }

    /// Como `pintar`, pero antes corre una operación (la misma que la app pide al runtime).
    pub fn pintar_con(
        &mut self,
        vista: Element<'_, Msj>,
        w: u32,
        h: u32,
        escala: f32,
        operacion: Option<Box<dyn iced::advanced::widget::Operation>>,
    ) -> Vec<u8> {
        let tema = vista::tema_iced();
        let tam = Size::new(w as f32 / escala, h as f32 / escala);
        let mut ui = UserInterface::build(vista, tam, Cache::default(), &mut self.renderer);
        let mut operacion = operacion;
        while let Some(mut op) = operacion.take() {
            ui.operate(&self.renderer, op.as_mut());
            if let iced::advanced::widget::operation::Outcome::Chain(siguiente) = op.finish() {
                operacion = Some(siguiente);
            }
        }
        let redibujar = Event::Window(window::Event::RedrawRequested(Instant::now()));
        let _ =
            ui.update(&[redibujar], mouse::Cursor::Unavailable, &mut self.renderer, &mut clipboard::Null, &mut vec![]);
        ui.draw(&mut self.renderer, &tema, &Style { text_color: tema.palette().text }, mouse::Cursor::Unavailable);
        self.renderer.screenshot(Size::new(w, h), escala, tema.palette().background)
    }
}

pub fn guardar_png(ruta: &Path, rgba: &[u8], w: u32, h: u32) -> Result<(), String> {
    let error = |e: &dyn std::fmt::Display| format!("No pude guardar {}: {e}", ruta.display());
    if let Some(dir) = ruta.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| error(&e))?;
    }
    let archivo = std::fs::File::create(ruta).map_err(|e| error(&e))?;
    let mut png = png::Encoder::new(std::io::BufWriter::new(archivo), w, h);
    png.set_color(png::ColorType::Rgba);
    png.set_depth(png::BitDepth::Eight);
    let mut w = png.write_header().map_err(|e| error(&e))?;
    w.write_image_data(rgba).map_err(|e| error(&e))
}

/// Un culto simulado: el estado, el reloj y el dibujante.
pub struct Ensayo {
    pub app: App,
    pub pintor: Pintor,
    pub panel: (u32, u32),
    t: u64,
}

impl Ensayo {
    pub fn new(biblia: Arc<Biblia>) -> Result<Self, String> {
        let mut e = Self { app: App::new(Estado::new(biblia)), pintor: Pintor::new()?, panel: (1366, 768), t: 0 };
        e.pantallas(&[(1366, 768), (1920, 1080)], false);
        Ok(e)
    }

    pub fn pantallas(&mut self, tams: &[(u32, u32)], duplicadas: bool) {
        let (w, h) = tams.first().copied().unwrap_or((1366, 768));
        // Como la ventana: no se achica de su mínimo.
        self.panel = (w.max(crate::app::MINIMO_PANEL.0), h.max(crate::app::MINIMO_PANEL.1));
        self.app.tam_panel = iced::Size::new(self.panel.0 as f32, self.panel.1 as f32);
        let mut x = 0;
        let lista = tams
            .iter()
            .enumerate()
            .map(|(i, &(ancho, alto))| {
                let p = Pantalla { id: i as u32 + 1, x, y: 0, ancho, alto, escala: 1.0 };
                x += ancho as i32;
                p
            })
            .collect();
        self.enviar(Mensaje::Pantallas(Pantallas { lista, duplicadas, panel: Some(1) }));
    }

    pub fn enviar(&mut self, m: Mensaje) {
        self.app.estado.actualizar(Mensaje::Tic(self.t));
        self.app.estado.actualizar(m);
        self.app.listo = self.app.estado.vista_listo().map(versebeam_core::estado::Cuadro::Diapositiva);
        self.app.preparar();
    }

    pub fn esperar(&mut self, ms: u64) {
        self.t += ms;
        self.app.estado.actualizar(Mensaje::Tic(self.t));
        self.app.preparar();
    }

    pub fn proyeccion(&mut self) -> (Vec<u8>, u32, u32) {
        let (w, h) = self.app.estado.resolucion();
        (self.pintor.pintar(vista::proyeccion(&self.app), w, h), w, h)
    }

    pub fn panel(&mut self) -> (Vec<u8>, u32, u32) {
        self.panel_a(1.0)
    }

    /// Dónde queda la página del capítulo en el panel, después de bajar hasta lo
    /// que sigue como hace la app: el rectángulo visible y el de cada versículo
    /// (con su número), ya movidos por el desplazamiento.
    pub fn medir_lista(&mut self) -> (iced::Rectangle, Vec<(u16, iced::Rectangle)>) {
        let tam = Size::new(self.panel.0 as f32, self.panel.1 as f32);
        let mut ui = UserInterface::build(vista::panel(&self.app), tam, Cache::default(), &mut self.pintor.renderer);
        let mut op = vista::arriba_de_la_lista(&self.app.estado)
            .map(|d| Box::new(vista::AlVersiculo::new(d)) as Box<dyn iced::advanced::widget::Operation>);
        while let Some(mut o) = op.take() {
            ui.operate(&self.pintor.renderer, o.as_mut());
            if let iced::advanced::widget::operation::Outcome::Chain(s) = o.finish() {
                op = Some(s);
            }
        }
        let mut m = MedirLista::default();
        ui.operate(&self.pintor.renderer, &mut m);
        let corrida = m.corrimiento;
        let filas = m.filas.into_iter().map(|(n, f)| (n, iced::Rectangle { y: f.y - corrida, ..f })).collect();
        (m.visible, filas)
    }

    /// El panel con `escala` píxeles por punto (2 = pantalla de alta densidad).
    pub fn panel_a(&mut self, escala: f32) -> (Vec<u8>, u32, u32) {
        let (w, h) = ((self.panel.0 as f32 * escala) as u32, (self.panel.1 as f32 * escala) as u32);
        // Lo mismo que hace la app cuando cambia Listo: la lista va hasta esa fila.
        let op = vista::arriba_de_la_lista(&self.app.estado)
            .map(|d| Box::new(vista::AlVersiculo::new(d)) as Box<dyn iced::advanced::widget::Operation>);
        (self.pintor.pintar_con(vista::panel(&self.app), w, h, escala, op), w, h)
    }
}

/// `--captura "jn 3:16" --fondo lamina --tam 1920x1080 --salida x.png
/// [--vista panel] [--antes "jn 3:15" --momento 200] [--letra 1] [--negro]`
pub fn captura(args: &[String]) -> Result<String, String> {
    const CON_VALOR: [&str; 8] =
        ["--captura", "--fondo", "--tam", "--salida", "--vista", "--antes", "--momento", "--letra"];
    let o = opciones(args, &CON_VALOR, &["--negro"])?;
    let valor = |n: &str| o.get(n).cloned();
    let cita = valor("--captura").ok_or("Falta la cita después de --captura.")?;
    if o.contains_key("--momento") && !o.contains_key("--antes") {
        return Err("--momento va con --antes: es el tiempo desde la cita de --antes.".into());
    }
    let salida = PathBuf::from(valor("--salida").unwrap_or_else(|| "captura.png".to_owned()));
    if !salida.extension().is_some_and(|x| x.eq_ignore_ascii_case("png")) {
        return Err(format!("La captura se guarda en PNG: «{}» tiene que terminar en .png.", salida.display()));
    }
    let tam = valor("--tam").map_or(Ok((1920, 1080)), |t| medida(&t))?;
    let panel = match valor("--vista").as_deref() {
        None | Some("proyeccion") => false,
        Some("panel") => true,
        Some(o) => return Err(format!("Vista desconocida «{o}»: usá proyeccion o panel.")),
    };
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909()))?;
    if panel {
        e.pantallas(&[tam, (1920, 1080)], false);
    } else {
        e.pantallas(&[(1366, 768), tam], false);
    }
    e.app.estado.fondo = match valor("--fondo").as_deref() {
        None | Some("lamina") => Fondo::Lamina,
        Some("oscuro") => Fondo::Oscuro,
        Some("claro") => Fondo::Claro,
        Some(o) => return Err(format!("Fondo desconocido «{o}»: usá lamina, oscuro o claro.")),
    };
    let letra: i8 = valor("--letra").map_or(Ok(0), |l| {
        l.parse()
            .ok()
            .filter(|n| TAMANOS.contains(n))
            .ok_or_else(|| format!("Letra inválida «{l}»: usá un número de -3 a 3."))
    })?;
    // Cada Letra es un paso, como una tecla.
    for _ in 0..letra.unsigned_abs() {
        e.enviar(Mensaje::Letra(letra.signum()));
    }
    e.enviar(Mensaje::Presentar);
    let momento = match valor("--antes") {
        Some(antes) => {
            mandar(&mut e, &antes)?;
            e.esperar(1000);
            valor("--momento").map_or(Ok(1000), |m| m.parse().map_err(|_| format!("Momento inválido «{m}».")))?
        }
        None => 1000,
    };
    mandar(&mut e, &cita)?;
    if args.iter().any(|a| a == "--negro") {
        e.enviar(Mensaje::Negro);
    }
    e.esperar(momento);
    let (px, w, h) = if panel { e.panel() } else { e.proyeccion() };
    guardar_png(&salida, &px, w, h)?;
    Ok(format!("Captura guardada en {} ({w}×{h}).", salida.display()))
}

fn mandar(e: &mut Ensayo, cita: &str) -> Result<(), String> {
    e.enviar(Mensaje::Escribir(cita.to_owned()));
    if e.app.estado.listo.is_none() {
        let motivo = match &e.app.estado.lectura {
            Lectura::Problema(m) => m.clone(),
            Lectura::Opciones(o) => format!(
                "Hay más de una lectura: {}.",
                o.iter().map(versebeam_core::cita::Pasaje::titulo).collect::<Vec<_>>().join(", ")
            ),
            _ => "no es una cita que se pueda mandar.".to_owned(),
        };
        return Err(format!("«{cita}»: {motivo}"));
    }
    e.enviar(Mensaje::Enter);
    Ok(())
}

/// Lee las opciones de la línea de comandos: cada una de `con_valor` lleva
/// su valor después (que no empieza con «--»), ninguna se repite, y lo que no
/// está en la lista es un error que lo nombra. Devuelve opción → valor; las
/// `banderas` van con valor vacío.
pub fn opciones(
    args: &[String],
    con_valor: &[&str],
    banderas: &[&str],
) -> Result<std::collections::HashMap<String, String>, String> {
    let mut o = std::collections::HashMap::new();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        let v = if con_valor.contains(&a) {
            match args.get(i + 1) {
                Some(v) if !v.starts_with("--") => {
                    i += 2;
                    v.clone()
                }
                _ => return Err(format!("Falta el valor de «{a}». Mirá `versebeam --help`.")),
            }
        } else if banderas.contains(&a) {
            i += 1;
            String::new()
        } else {
            return Err(format!("No entiendo «{a}». Mirá `versebeam --help`."));
        };
        if o.insert(a.to_owned(), v).is_some() {
            return Err(format!("«{a}» está más de una vez."));
        }
    }
    Ok(o)
}

fn medida(t: &str) -> Result<(u32, u32), String> {
    let (w, h) = t.split_once(['x', 'X', '×']).ok_or_else(|| format!("Tamaño inválido «{t}»: usá 1920x1080."))?;
    match (w.trim().parse(), h.trim().parse()) {
        (Ok(w), Ok(h)) if (320..=8192).contains(&w) && (240..=8192).contains(&h) => Ok((w, h)),
        _ => Err(format!("Tamaño inválido «{t}»: usá 1920x1080.")),
    }
}

/// Corre un guion de culto: cada línea es una acción. Escribe capturas y tiempos.
pub fn guion(ruta: &Path, salida: &Path) -> Result<String, String> {
    let texto = std::fs::read_to_string(ruta).map_err(|e| format!("No pude leer {}: {e}", ruta.display()))?;
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909()))?;
    let mut informe = String::new();
    let (mut tiempos, mut listos, mut capturas, mut teclas) = (Vec::new(), Vec::new(), 0, None::<usize>);
    let mut vistos = String::new();
    for (n, linea) in texto.lines().enumerate() {
        let linea = linea.trim();
        if linea.is_empty() || linea.starts_with('#') {
            continue;
        }
        let (orden, resto) = linea.split_once(' ').map_or((linea, ""), |(a, b)| (a, b.trim()));
        let error = |m: &str| format!("Línea {}: {m}", n + 1);
        let numero = || resto.parse::<i64>().map_err(|_| error(&format!("«{resto}» no es un número.")));
        // Un número fuera de lo que la orden acepta es un error, no se recorta.
        let entre = |min: i64, max: i64| match numero()? {
            n if (min..=max).contains(&n) => Ok(n),
            _ => Err(error(&format!("«{orden} {resto}»: {orden} va de {min} a {max}."))),
        };
        // `letra` y `capitulo` dan un paso: 1 o -1, nada se recorta en silencio.
        let paso = || match numero()? {
            n @ (-1 | 1) => Ok(n as i8),
            _ => Err(error(&format!("«{orden} {resto}»: {orden} va con 1 o -1."))),
        };
        let m = match orden {
            "f5" => Some(Mensaje::Presentar),
            "f6" => Some(Mensaje::Portada),
            "portada-editar" => Some(Mensaje::EditarIglesia),
            "portada-guardar" => {
                let (nombre, ciudad) = resto.split_once('|').unwrap_or((resto, ""));
                Some(Mensaje::GuardarIglesia(Iglesia { nombre: nombre.into(), ciudad: ciudad.into() }))
            }
            "cerrar" => Some(Mensaje::Cerrar),
            "extender" => Some(Mensaje::Extender),
            "cambiar-biblia" => Some(Mensaje::CambiarBiblia),
            "elegir-pantalla" => Some(Mensaje::ElegirPantalla(entre(0, 99)? as u32)),
            "ver" => {
                let est = &e.app.estado;
                let visto = match est.visible() {
                    None => "nada (no hay ventana de proyección)".to_owned(),
                    Some(Cuadro::Negro) => "negro".to_owned(),
                    Some(Cuadro::Diapositiva(d)) => {
                        format!("{} ({} de {}): {}", d.cita.texto, d.parte + 1, d.partes, d.texto())
                    }
                    Some(Cuadro::Portada(i)) => format!("portada: {} / {}", i.nombre, i.ciudad),
                };
                let _ = writeln!(
                    vistos,
                    "línea {}: {resto} → presentando {}, proyector: {visto}",
                    n + 1,
                    est.presentando()
                );
                // Se escribe en el momento: si una línea de más abajo falla,
                // lo visto hasta ahí queda.
                std::fs::create_dir_all(salida).map_err(|x| x.to_string())?;
                std::fs::write(salida.join("ver.txt"), &vistos).map_err(|x| x.to_string())?;
                None
            }
            "enter" => Some(Mensaje::Enter),
            "siguiente" => Some(Mensaje::Siguiente),
            "anterior" => Some(Mensaje::Anterior),
            "esc" => Some(Mensaje::Escape),
            "negro" => Some(Mensaje::Negro),
            "fondo" => Some(Mensaje::Fondo),
            "capitulo" => Some(Mensaje::Capitulo(paso()?)),
            "confirmar" => Some(Mensaje::Confirmar),
            "cancelar" => Some(Mensaje::Cancelar),
            "letra" => Some(Mensaje::Letra(paso()?)),
            "opcion" => Some(Mensaje::ElegirOpcion(entre(1, 99)? as usize - 1)),
            "clic" | "shift-clic" => {
                Some(Mensaje::Clic { versiculo: entre(1, 999)? as u16, extender: orden == "shift-clic" })
            }
            "escribir" => Some(Mensaje::Escribir(resto.to_owned())),
            "biblia" => {
                let bytes = std::fs::read(ruta.with_file_name(resto))
                    .map_err(|x| error(&format!("no puedo leer «{resto}»: {x}")))?;
                Some(Mensaje::BibliaLeida(Biblia::leer(&bytes).map(Arc::new)))
            }
            "pantallas" => {
                let duplicadas = resto.split_whitespace().any(|t| t == "duplicadas");
                let tams = resto.split_whitespace().filter(|t| *t != "duplicadas").map(medida);
                let tams = tams.collect::<Result<Vec<_>, _>>().map_err(|x| error(&x))?;
                if tams.is_empty() {
                    return Err(error(
                        "«pantallas» lleva al menos un tamaño, por ejemplo: pantallas 1366x768 1920x1080",
                    ));
                }
                e.pantallas(&tams, duplicadas);
                None
            }
            "esperar" => {
                e.esperar(entre(0, 600_000)? as u64);
                None
            }
            "captura" => {
                // Un nombre de archivo, dentro de la carpeta de salida.
                if resto.is_empty() || resto.contains(['/', '\\', ':']) || resto.starts_with('.') {
                    return Err(error(&format!(
                        "«captura {resto}»: captura lleva un nombre de archivo, sin carpetas, por ejemplo: captura jn316"
                    )));
                }
                let (px, w, h) = e.proyeccion();
                guardar_png(&salida.join(format!("{resto}-proyeccion.png")), &px, w, h)?;
                let (px, w, h) = e.panel();
                guardar_png(&salida.join(format!("{resto}-panel.png")), &px, w, h)?;
                capturas += 2;
                None
            }
            otra => return Err(error(&format!("No conozco la orden «{otra}»."))),
        };
        let Some(m) = m else { continue };
        if e.app.estado.presentando() {
            let t = teclas.get_or_insert(0);
            if e.app.estado.vivo().is_none() {
                *t += if let Mensaje::Escribir(s) = &m { s.chars().count() } else { 1 };
            }
        }
        let medir = matches!(m, Mensaje::Enter | Mensaje::Siguiente | Mensaje::Anterior);
        let reloj = Instant::now();
        e.enviar(m);
        if medir {
            listos.push(reloj.elapsed().as_secs_f64() * 1000.0);
            e.esperar(1000);
            let _ = e.proyeccion();
            tiempos.push(reloj.elapsed().as_secs_f64() * 1000.0);
        }
        e.esperar(0);
    }
    if !vistos.is_empty() {
        std::fs::create_dir_all(salida).map_err(|x| x.to_string())?;
        std::fs::write(salida.join("ver.txt"), &vistos).map_err(|x| x.to_string())?;
    }
    tiempos.sort_by(f64::total_cmp);
    listos.sort_by(f64::total_cmp);
    let pc = |v: &[f64], q: f64| v.get(((v.len() as f64 - 1.0) * q).round() as usize).copied().unwrap_or(0.0);
    let p = |q| pc(&tiempos, q);
    let _ = writeln!(informe, "Guion: {}", ruta.display());
    let _ = writeln!(informe, "Capturas: {capturas} en {}", salida.display());
    if let Some(t) = teclas {
        let _ = writeln!(informe, "Teclas hasta el primer versículo en vivo: {t}");
    }
    let _ = writeln!(
        informe,
        "Enter/avanzar → diapositiva dibujada: {} {}, p50 {:.1} ms, p95 {:.1} ms, máx {:.1} ms",
        tiempos.len(),
        if tiempos.len() == 1 { "paso" } else { "pasos" },
        p(0.5),
        p(0.95),
        p(1.0)
    );
    let _ = writeln!(
        informe,
        "Enter/avanzar → diapositiva lista (estado y maqueta): p50 {:.2} ms, p95 {:.2} ms, máx {:.2} ms",
        pc(&listos, 0.5),
        pc(&listos, 0.95),
        pc(&listos, 1.0)
    );
    std::fs::create_dir_all(salida).map_err(|x| x.to_string())?;
    std::fs::write(salida.join("tiempos.txt"), &informe).map_err(|x| x.to_string())?;
    Ok(informe)
}

/// Lee un PNG como RGBA. Devuelve `None` si no es un PNG o pasa de 4096 px.
/// Lee el logo de la iglesia, PNG o SVG, como RGBA. Un SVG se dibuja a 512 px
/// de alto (o menos, si es muy ancho).
pub fn leer_logo(ruta: &Path) -> Option<(Vec<u8>, u32, u32)> {
    let svg = ruta.extension().is_some_and(|e| e.eq_ignore_ascii_case("svg"));
    let (rgba, w, h) = if svg { leer_svg(ruta)? } else { leer_png(ruta)? };
    // Más de 10 a 1: la placa del logo pediría cientos de megas (y en la
    // esquina o la portada sería una raya).
    (u64::from(w) <= 10 * u64::from(h) && u64::from(h) <= 10 * u64::from(w)).then_some((rgba, w, h))
}

fn leer_svg(ruta: &Path) -> Option<(Vec<u8>, u32, u32)> {
    let datos = std::fs::read(ruta).ok()?;
    let arbol = resvg::usvg::Tree::from_data(&datos, &resvg::usvg::Options::default()).ok()?;
    let t = arbol.size();
    let escala = (512.0 / t.height()).min(2048.0 / t.width());
    let (w, h) = ((t.width() * escala).ceil() as u32, (t.height() * escala).ceil() as u32);
    let mut lienzo = resvg::tiny_skia::Pixmap::new(w.max(1), h.max(1))?;
    resvg::render(&arbol, resvg::tiny_skia::Transform::from_scale(escala, escala), &mut lienzo.as_mut());
    // tiny-skia guarda el color multiplicado por la opacidad; iced lo quiere sin multiplicar.
    let rgba = lienzo
        .pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect();
    Some((rgba, lienzo.width(), lienzo.height()))
}

pub fn leer_png(ruta: &Path) -> Option<(Vec<u8>, u32, u32)> {
    let mut d = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(ruta).ok()?));
    d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut r = d.read_info().ok()?;
    let (w, h) = (r.info().width, r.info().height);
    if w > 4096 || h > 4096 {
        return None;
    }
    let mut buf = vec![0; r.output_buffer_size()?];
    let info = r.next_frame(&mut buf).ok()?;
    buf.truncate(info.buffer_size());
    let rgba = match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::Rgb => buf.chunks(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => buf.chunks(2).flat_map(|c| [c[0], c[0], c[0], c[1]]).collect(),
        png::ColorType::Grayscale => buf.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return None,
    };
    Some((rgba, w, h))
}

#[derive(Default)]
struct MedirLista {
    visible: iced::Rectangle,
    corrimiento: f32,
    filas: Vec<(u16, iced::Rectangle)>,
}

impl iced::advanced::widget::Operation for MedirLista {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn iced::advanced::widget::Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        id: Option<&iced::widget::Id>,
        limites: iced::Rectangle,
        _: iced::Rectangle,
        corrimiento: iced::Vector,
        _: &mut dyn iced::advanced::widget::operation::Scrollable,
    ) {
        if id == Some(&iced::widget::Id::new(crate::app::LISTA)) {
            self.visible = limites;
            self.corrimiento = corrimiento.y;
        }
    }

    fn container(&mut self, id: Option<&iced::widget::Id>, limites: iced::Rectangle) {
        // El capítulo más largo (Salmos 119) tiene 176 versículos.
        if let Some(n) = id.and_then(|i| (1..=176).find(|n| *i == vista::fila_id(*n))) {
            self.filas.push((n, limites));
        }
    }
}
