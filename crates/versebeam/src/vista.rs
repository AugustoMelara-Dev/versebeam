//! Cómo se ven el panel y la proyección (diseno/referencia-2.html).

use crate::app::{App, BUSCAR, CIUDAD, LISTA, Logo, Msj, NOMBRE};
use iced::advanced::text::{Alignment as Alinear, LineHeight, Shaping};
use iced::alignment::Vertical;
use iced::font::{Family, Weight};
use iced::widget::canvas::{self, Path};
use iced::widget::{
    Space, button, center, column, container, image, mouse_area, opaque, row, scrollable, space, stack, text,
    text_input,
};
use iced::{
    Background, Border, Center, Color, Element, Fill, Font, Length, Pixels, Point, Rectangle, Renderer, Size, Theme,
    mouse,
};
use versebeam_core::{
    cita::Lectura,
    estado::{Confirmacion, Cuadro, Estado, Mensaje, Tema},
    icono::{CALMA, LUZ, RADIOS},
    maqueta::Linea,
};

pub const INTER: Font = Font::with_name("Inter");
const INTER_MEDIA: Font = Font { weight: Weight::Medium, ..INTER };
const INTER_SEMI: Font = Font { weight: Weight::Semibold, ..INTER };
const SERIF: Font = Font { family: Family::Name("Noto Serif"), weight: Weight::Medium, ..Font::DEFAULT };
const SERIF_SEMI: Font = Font { weight: Weight::Semibold, ..SERIF };
/// Tamaño de cada miniatura: 448×252 en 1366×768 (como la referencia) y crece con el panel.
pub fn mini(panel: Size) -> Size {
    let alto = ((panel.height - 134.0) / 2.0 - 65.0).max(160.0);
    let ancho = (alto * 16.0 / 9.0).min((panel.width - 482.0) * 0.55).max(280.0);
    Size::new(ancho, ancho * 9.0 / 16.0)
}

/// Colores del panel.
mod p {
    use iced::Color;
    pub const FONDO: Color = Color::from_rgb8(0x07, 0x13, 0x1B);
    pub const SUPERFICIE: Color = Color::from_rgb8(0x0D, 0x1D, 0x27);
    pub const LINEA: Color = Color::from_rgb8(0x1B, 0x30, 0x3D);
    pub const TINTA: Color = Color::from_rgb8(0xEE, 0xF4, 0xF7);
    pub const TENUE: Color = Color::from_rgb8(0x8F, 0xA8, 0xB6);
    pub const LECTURA: Color = Color::from_rgb8(0xC9, 0xD7, 0xDF);
    pub const TECLA_LLENA: Color = Color::from_rgb8(0x3F, 0x55, 0x63);
    pub const VIVO: Color = Color::from_rgb8(0xFF, 0x5A, 0x4F);
    pub const AVISO: Color = Color::from_rgb8(0xF0, 0xB4, 0x29);
}

pub fn tema_iced() -> Theme {
    let paleta = iced::theme::Palette {
        background: p::FONDO,
        text: p::TINTA,
        primary: p::TINTA,
        success: p::TINTA,
        warning: p::AVISO,
        danger: p::VIVO,
    };
    Theme::custom("Versebeam", paleta)
}

fn rgb(c: u32) -> Color {
    Color::from_rgb8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

/// Fondo, texto y tenue de la proyección.
pub fn colores(tema: Tema) -> (Color, Color, Color) {
    match tema {
        Tema::Oscuro => (rgb(0x03121B), rgb(0xF7FAFC), rgb(0x9DB8C7)),
        Tema::Claro => (Color::WHITE, rgb(0x06202E), rgb(0x3D5665)),
    }
}

/// La ventana de proyección: el cuadro a pantalla completa, sin cursor.
pub fn proyeccion<'a>(e: &'a Estado, logo: Option<&'a Logo>) -> Element<'a, Msj> {
    let (cuadro, anterior) = e.proyeccion();
    let lienzo = Lienzo { cuadro, anterior, tema: e.tema, logo, ventana: true };
    mouse_area(canvas::Canvas::new(lienzo).width(Fill).height(Fill)).interaction(mouse::Interaction::Hidden).into()
}

/// Dibuja un cuadro. Durante la transición cambia solo el texto: primero se va
/// el anterior y después aparece el nuevo; la séptima columna no se mueve.
struct Lienzo<'a> {
    cuadro: &'a Cuadro,
    anterior: Option<(&'a Cuadro, f32)>,
    tema: Tema,
    logo: Option<&'a Logo>,
    /// Es la ventana de proyección (no una miniatura del panel).
    ventana: bool,
}

/// Cada vez que la ventana de proyección dibuja: cuándo, y si el texto nuevo ya
/// está entero. La demostración lo usa para medir Enter hasta el cuadro.
pub static DIBUJOS: std::sync::Mutex<Vec<(std::time::Instant, bool, f32)>> = std::sync::Mutex::new(Vec::new());

impl canvas::Program<Msj> for Lienzo<'_> {
    type State = ();

    /// Mientras dura la transición, cada cuadro pide el siguiente: iced 0.14 solo
    /// redibuja si alguien lo pide, y sin esto la ventana se quedaba en el primero.
    fn update(&self, _: &mut (), _: &canvas::Event, _: Rectangle, _: mouse::Cursor) -> Option<canvas::Action<Msj>> {
        self.anterior.is_some().then(canvas::Action::request_redraw)
    }

    fn draw(&self, _: &(), r: &Renderer, _: &Theme, b: Rectangle, _: mouse::Cursor) -> Vec<canvas::Geometry> {
        let mut f = canvas::Frame::new(r, b.size());
        if self.ventana
            && let Ok(mut d) = DIBUJOS.lock()
            && d.len() < 10_000
        {
            let entero = self.anterior.is_none_or(|(_, a)| opacidades(a).texto_nuevo >= 0.999);
            d.push((std::time::Instant::now(), entero, self.anterior.map_or(0.0, |(_, a)| a)));
        }
        match self.anterior {
            Some((c, a)) => {
                let o = opacidades(a);
                capa(&mut f, c, self, 1.0, o.texto_anterior, true);
                // Entre dos cuadros del mismo tipo el fondo y la columna son iguales:
                // no se vuelven a pintar, así no parpadean. Solo cambia el texto.
                let otro_fondo = std::mem::discriminant(c) != std::mem::discriminant(self.cuadro);
                let alfa = if otro_fondo { o.fondo_nuevo } else { 1.0 };
                capa(&mut f, self.cuadro, self, alfa, o.texto_nuevo, otro_fondo);
            }
            None => capa(&mut f, self.cuadro, self, 1.0, 1.0, true),
        }
        vec![f.into_geometry()]
    }
}

fn pintar_fondo(f: &mut canvas::Frame, fondo: Color, columnas: [u32; 7], alfa: f32) {
    let con = |c: Color| Color { a: c.a * alfa, ..c };
    let tam = f.size();
    let (w, h) = (tam.width, tam.height);
    f.fill_rectangle(Point::ORIGIN, tam, con(fondo));
    // La séptima columna: siete arcos desde la esquina de abajo a la derecha.
    let x0 = w * 6.0 / 7.0;
    f.fill_rectangle(Point::new(x0, 0.0), Size::new(w - x0, h), con(rgb(columnas[0])));
    for (radio, color) in RADIOS.iter().zip(columnas).skip(1) {
        f.fill(&arco(x0, w, h, h * radio), con(rgb(color)));
    }
}

/// Opacidades durante la transición, según cuánto queda del cuadro anterior (1 → 0).
#[derive(Debug, PartialEq)]
pub struct Opacidades {
    pub texto_anterior: f32,
    pub fondo_nuevo: f32,
    pub texto_nuevo: f32,
}

pub fn opacidades(anterior: f32) -> Opacidades {
    // Primera mitad: se va el texto anterior. Segunda mitad: aparece el nuevo.
    let a = anterior.clamp(0.0, 1.0);
    Opacidades {
        texto_anterior: ((a - 0.5) * 2.0).max(0.0),
        fondo_nuevo: 1.0 - a,
        texto_nuevo: ((0.5 - a) * 2.0).max(0.0),
    }
}

fn capa(f: &mut canvas::Frame, c: &Cuadro, l: &Lienzo, alfa: f32, alfa_texto: f32, fondo_tambien: bool) {
    let (fondo, tinta, tenue) = colores(l.tema);
    let con = |c: Color, a: f32| Color { a: c.a * a, ..c };
    let tam = f.size();
    let (w, h) = (tam.width, tam.height);
    let columnas = match c {
        Cuadro::Negro => return f.fill_rectangle(Point::ORIGIN, tam, con(Color::BLACK, alfa)),
        Cuadro::Diapositiva(_) => CALMA,
        Cuadro::Portada(_) => LUZ,
    };
    if fondo_tambien {
        pintar_fondo(f, fondo, columnas, alfa);
    }
    let a = alfa * alfa_texto;
    match c {
        Cuadro::Negro => {}
        Cuadro::Diapositiva(d) => {
            let s = w / d.ancho as f32;
            for x in &d.lineas {
                f.fill_text(texto(x, d.tam, d.alto_linea, SERIF, s, con(tinta, a)));
            }
            f.fill_text(texto(&d.cita, d.cita_tam, d.cita_alto_linea, INTER_SEMI, s, con(tinta, a)));
            f.fill_text(texto(&d.biblia, d.biblia_tam, d.cita_alto_linea, INTER, s, con(tenue, a)));
        }
        Cuadro::Portada(i) => {
            let (mx, ancho) = (w * 0.058, w * 5.2 / 7.0);
            let ciudad_tam = h * 0.04;
            let base = h * 0.9;
            let nombre = canvas::Text {
                content: i.nombre.clone(),
                position: Point::new(mx, base - ciudad_tam * 1.25 - h * 0.025),
                max_width: ancho,
                color: con(tinta, a),
                size: Pixels(h * 0.1),
                line_height: LineHeight::Relative(1.15),
                font: SERIF,
                align_x: Alinear::Left,
                align_y: Vertical::Bottom,
                shaping: Shaping::Advanced,
            };
            f.fill_text(nombre);
            f.fill_text(canvas::Text {
                content: i.ciudad.clone(),
                position: Point::new(mx, base),
                size: Pixels(ciudad_tam),
                line_height: LineHeight::Relative(1.25),
                font: INTER,
                color: con(tenue, a),
                align_y: Vertical::Bottom,
                ..canvas::Text::default()
            });
            if let Some(logo) = l.logo {
                let alto = h * 0.2;
                let ancho_logo = (alto * logo.ancho as f32 / logo.alto.max(1) as f32).min(ancho);
                let caja = Rectangle::new(Point::new(mx, h * 0.1), Size::new(ancho_logo, alto));
                f.draw_image(caja, canvas::Image::new(logo.imagen.clone()).opacity(a));
            }
        }
    }
}

/// Un círculo con centro en la esquina de abajo a la derecha, recortado a la
/// columna: los puntos que caen a la izquierda de `x0` se apoyan en ese borde.
fn arco(x0: f32, w: f32, h: f32, r: f32) -> Path {
    Path::new(|b| {
        const N: usize = 180;
        for k in 0..=N {
            let a = std::f32::consts::FRAC_PI_2 + std::f32::consts::FRAC_PI_2 * k as f32 / N as f32;
            let p = Point::new((w + r * a.cos()).max(x0), h - r * a.sin());
            if k == 0 { b.move_to(p) } else { b.line_to(p) }
        }
        b.line_to(Point::new(w, h));
        b.close();
    })
}

fn texto(l: &Linea, tam: f32, alto: f32, font: Font, s: f32, color: Color) -> canvas::Text {
    canvas::Text {
        content: l.texto.clone(),
        position: Point::new(l.x * s, l.y * s),
        max_width: f32::INFINITY,
        color,
        size: Pixels(tam * s),
        line_height: LineHeight::Absolute(Pixels(alto * s)),
        font,
        align_x: Alinear::Left,
        align_y: Vertical::Top,
        shaping: Shaping::Advanced,
    }
}

/// El panel del operador.
pub fn panel(app: &App) -> Element<'_, Msj> {
    let e = &app.estado;
    let cuerpo = row![capitulo(app), linea(false), derecha(app)].height(Fill);
    let base = container(column![cabecera(app), linea(true), cuerpo, linea(true), barra(e)]).style(fondo(p::FONDO));
    let modal: Option<Element<Msj>> =
        if e.editar_iglesia { Some(formulario(app)) } else { e.confirmar.map(confirmacion) };
    match modal {
        None => base.into(),
        Some(m) => {
            let tarjeta = container(m).padding(28).max_width(600).style(|_| container::Style {
                background: Some(Background::Color(p::SUPERFICIE)),
                border: Border { color: p::LINEA, width: 1.0, radius: 10.0.into() },
                ..container::Style::default()
            });
            stack![base, opaque(center(tarjeta).style(fondo(Color { a: 0.72, ..Color::BLACK })))].into()
        }
    }
}

fn confirmacion<'a>(c: Confirmacion) -> Element<'a, Msj> {
    let (pregunta, botones): (&str, Vec<(&str, Mensaje)>) = match c {
        Confirmacion::Terminar => (
            "¿Terminar la presentación? La pantalla de la iglesia se apaga.",
            vec![("Terminar", Mensaje::Confirmar), ("Seguir presentando", Mensaje::Cancelar)],
        ),
        Confirmacion::Cerrar => (
            "¿Cerrar Versebeam? Se está proyectando un versículo.",
            vec![("Cerrar", Mensaje::Confirmar), ("Cancelar", Mensaje::Cancelar)],
        ),
        Confirmacion::Duplicadas => (
            "Las pantallas están duplicadas: la iglesia vería este panel. Extendelas para proyectar solo el versículo.",
            vec![
                ("Extender pantallas", Mensaje::Extender),
                ("Proyectar igual", Mensaje::Confirmar),
                ("Cancelar", Mensaje::Cancelar),
            ],
        ),
    };
    let botones = botones.into_iter().enumerate().map(|(i, (t, m))| boton(t, None, i == 0, Some(Msj::Estado(m))));
    column![text(pregunta).size(18).line_height(1.45), row(botones).spacing(8)].spacing(22).into()
}

fn formulario(app: &App) -> Element<'_, Msj> {
    let campo = |id: &'static str, ayuda: &'static str, valor: &str, f: fn(String) -> Msj| {
        text_input(ayuda, valor).id(id).on_input(f).on_submit(Msj::GuardarPortada).size(18).padding([10, 12]).style(
            |_, s| text_input::Style {
                background: Background::Color(p::FONDO),
                border: Border {
                    color: if matches!(s, text_input::Status::Focused { .. }) { p::TENUE } else { p::LINEA },
                    width: 1.0,
                    radius: 8.0.into(),
                },
                icon: p::TENUE,
                placeholder: Color { a: 0.6, ..p::TENUE },
                value: p::TINTA,
                selection: Color { a: 0.35, ..p::TINTA },
            },
        )
    };
    let logo = match &app.logo_borrador {
        Some(r) => format!("Logo: {}", r.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned())),
        None => "Sin logo (opcional, PNG)".to_owned(),
    };
    let mut botones_logo = row![boton("Elegir logo", None, false, Some(Msj::ElegirLogo))].spacing(8);
    if app.logo_borrador.is_some() {
        botones_logo = botones_logo.push(boton("Quitar logo", None, false, Some(Msj::QuitarLogo)));
    }
    column![
        text("Portada").size(26).font(SERIF_SEMI),
        text("Sale en el proyector con F6, antes del culto y entre partes. Se guarda en esta computadora.")
            .size(14)
            .color(p::TENUE),
        column![
            text("Nombre de la iglesia").size(13).font(INTER_MEDIA).color(p::TENUE),
            campo(NOMBRE, "Por ejemplo: Iglesia Central", &app.borrador.nombre, Msj::BorradorNombre),
        ]
        .spacing(6),
        column![
            text("Ciudad").size(13).font(INTER_MEDIA).color(p::TENUE),
            campo(CIUDAD, "Por ejemplo: Tegucigalpa", &app.borrador.ciudad, Msj::BorradorCiudad),
        ]
        .spacing(6),
        row![text(logo).size(14).color(p::TENUE).width(Fill), botones_logo].spacing(12).align_y(Center),
        row![
            boton("Guardar", Some("Enter"), true, Some(Msj::GuardarPortada)),
            boton("Cancelar", Some("Esc"), false, Some(Msj::Estado(Mensaje::Cancelar)))
        ]
        .spacing(8),
    ]
    .spacing(16)
    .into()
}

fn cabecera(app: &App) -> Element<'_, Msj> {
    let e = &app.estado;
    let campo = text_input("Escribí una cita: jn316, sal 23, 1co 13:4-7", &e.consulta)
        .id(BUSCAR)
        .on_input(|s| Msj::Estado(Mensaje::Escribir(s)))
        .size(30)
        .padding(0)
        .font(INTER_MEDIA)
        .style(|_, _| text_input::Style {
            background: Background::Color(Color::TRANSPARENT),
            border: Border::default(),
            icon: p::TENUE,
            placeholder: Color { a: 0.5, ..p::TENUE },
            value: p::TINTA,
            selection: Color { a: 0.35, ..p::TINTA },
        });
    let (lee, color) = match (&e.aviso, &e.lectura) {
        (Some(a), _) => (a.clone(), p::AVISO),
        (_, Lectura::Problema(m)) => (m.clone(), p::AVISO),
        (_, Lectura::Opciones(v)) => (format!("{} lecturas posibles", v.len()), p::AVISO),
        (_, Lectura::Pasaje(pa)) => (pa.titulo(), p::TENUE),
        (_, Lectura::Vacia) if e.biblia.total_versiculos() == 0 => ("Cargando la Biblia…".to_owned(), p::TENUE),
        (_, Lectura::Vacia) if e.presentando => (String::new(), p::TENUE),
        (_, Lectura::Vacia) => ("F5 para presentar".to_owned(), p::TENUE),
    };
    let icono = image(app.icono.clone()).width(34).height(34);
    let fila = row![icono, campo, text(lee).size(16).color(color)].spacing(18).align_y(Center);
    container(fila).padding([0, 24]).height(76).center_y(76).into()
}

fn capitulo(app: &App) -> Element<'_, Msj> {
    let e = &app.estado;
    let Some((titulo, vs)) = e.capitulo_visible() else {
        let ayuda = column![
            text("Cómo buscar").size(20).font(SERIF_SEMI),
            text("Escribí el libro y los números como te salgan.").size(15).color(p::LECTURA),
            text("jn316 · juan 3 16 · Juan 3:16\nsal 23 · 1co 13:4-7 · judas 5").size(15).line_height(1.6),
            text("Enter manda lo que está en Listo. ↓ y ↑ pasan de versículo. Esc pone negro.")
                .size(15)
                .line_height(1.5)
                .color(p::TENUE),
        ]
        .spacing(12);
        return container(ayuda).width(410).padding([18, 24]).into();
    };
    let (libro, cap) = e.capitulo.unwrap_or_default();
    let en = move |p: Option<versebeam_core::cita::Pasaje>, v: u16| {
        p.is_some_and(|p| p.libro == libro && p.capitulo == cap && (p.desde..=p.hasta).contains(&v))
    };
    let vivo = e.vivo.as_ref().filter(|v| v.pasaje.libro == libro && v.pasaje.capitulo == cap).map(|v| v.versiculo);
    let fila_de = move |i: usize, t: &str| -> Element<'_, Msj> {
        let n = i as u16 + 1;
        // Con la portada al aire el versículo no se ve: no se marca en rojo.
        let (listo, en_vivo) = (en(e.listo, n), vivo == Some(n) && e.presentando && e.portada.is_none());
        let color_n = match (listo, en_vivo) {
            (true, _) => p::FONDO,
            (_, true) => p::VIVO,
            _ => p::TENUE,
        };
        let numero = text(n).size(15).font(INTER_MEDIA).width(30).color(color_n);
        // Ya cortado a dos líneas (`App::preparar_lista`); si todavía no, se corta aproximado.
        let corto = app.filas.get(i).filter(|_| app.filas.len() == vs.len()).cloned();
        let t = corto.unwrap_or_else(|| recortar(t, LETRAS_POR_FILA * 2));
        let fila = row![numero, text(t).size(FILA_TAM).line_height(1.45)];
        let boton =
            button(fila).padding([8, 10]).width(Fill).height(FILA_ALTO).on_press(Msj::Clic(n)).style(move |_, s| {
                button::Style {
                    background: match (listo, en_vivo, s) {
                        (true, _, _) => Some(Background::Color(p::TINTA)),
                        (_, true, _) | (_, _, button::Status::Hovered) => Some(Background::Color(p::SUPERFICIE)),
                        _ => None,
                    },
                    text_color: if listo { p::FONDO } else { p::TINTA },
                    border: Border { radius: 6.0.into(), ..Border::default() },
                    ..button::Style::default()
                }
            });
        container(boton).id(fila_id(n)).into()
    };
    // La lista mide un número entero de filas, todas del mismo alto: ninguna
    // queda cortada abajo, y el desplazamiento va de fila en fila (arriba).
    let lista = iced::widget::responsive(move |tam| {
        let filas = vs.iter().enumerate().filter(|(_, t)| !t.is_empty()).map(|(i, t)| fila_de(i, t));
        let alto = (tam.height / FILA_ALTO).floor().max(1.0) * FILA_ALTO;
        let barra = scrollable::Scrollbar::new().width(4).scroller_width(4).margin(2);
        let lista = scrollable(column(filas).padding(iced::Padding { right: 12.0, ..iced::Padding::ZERO }))
            .id(LISTA)
            .direction(scrollable::Direction::Vertical(barra))
            .height(alto)
            .on_scroll(|v| Msj::ListaMovida(v.absolute_offset().y))
            .style(|t, s| {
                let mut e = scrollable::default(t, s);
                e.vertical_rail.background = None;
                e.vertical_rail.scroller.background = Background::Color(p::LINEA);
                e
            });
        lista.into()
    });
    column![container(text(titulo).size(20).font(SERIF_SEMI)).padding([0, 10]), lista]
        .spacing(10)
        .width(410)
        .padding(iced::Padding { top: 18.0, right: 4.0, bottom: 0.0, left: 14.0 })
        .into()
}

/// Letras aproximadas por fila de la lista (para recortar y para bajar hasta el versículo).
pub const LETRAS_POR_FILA: usize = 44;

/// Ancho del texto de una fila de la lista: 410 de la columna, menos los
/// márgenes (14 + 4), el lugar de la barra (12), el relleno del botón (2 × 10)
/// y el número (30).
pub const FILA_ANCHO: f32 = 330.0;
/// Letra de las filas de la lista.
pub const FILA_TAM: f32 = 15.0;

/// Alto de cada fila de la lista: dos líneas (2 × 15 × 1,45) y el relleno (2 × 8).
pub const FILA_ALTO: f32 = 60.0;

/// El texto de un versículo como entra en su fila de la lista: dos líneas como
/// máximo, medidas con el mismo motor de texto que la interfaz. Si no entra, se
/// corta en la última palabra que deja lugar al «…», sin signo pegado a él.
pub fn texto_fila(m: &mut versebeam_core::maqueta::Medidor, t: &str) -> String {
    // Un punto de margen por redondeos entre la medida y el dibujo.
    let entra = |m: &mut versebeam_core::maqueta::Medidor, x: &str| {
        m.lineas(x, FILA_TAM, versebeam_core::maqueta::fuentes::PANEL, 400, FILA_ANCHO - 1.0) <= 2
    };
    if entra(m, t) {
        return t.to_owned();
    }
    let palabras: Vec<&str> = t.split_whitespace().collect();
    if palabras.len() < 2 {
        // Una sola palabra enorme (los archivos importados las limitan): se corta por letras.
        return recortar(t, LETRAS_POR_FILA * 2);
    }
    let con = |k: usize| {
        let s = palabras[..k].join(" ");
        format!("{}…", s.trim_end_matches(['.', ',', ';', ':', '¿', '?', '¡', '!', '(', ' ']))
    };
    // Búsqueda binaria de cuántas palabras entran.
    let (mut lo, mut hi) = (1, palabras.len() - 1);
    while lo < hi {
        let medio = (lo + hi).div_ceil(2);
        if entra(m, &con(medio)) { lo = medio } else { hi = medio - 1 }
    }
    con(lo)
}

fn derecha(app: &App) -> Element<'_, Msj> {
    let e = &app.estado;
    let m = |m: Mensaje| Some(Msj::Estado(m));
    // Listo
    let (etiqueta, titulo, cuerpo, color) = match (&e.lectura, e.listo) {
        (Lectura::Problema(t), _) => ("Listo", "No se encontró".to_owned(), t.clone(), p::AVISO),
        (Lectura::Opciones(v), _) => (
            "Listo",
            "¿Cuál de estas?".to_owned(),
            format!("«{}» se puede leer de {} maneras. Elegí una, o seguí escribiendo.", e.consulta, v.len()),
            p::LECTURA,
        ),
        (_, Some(pa)) => {
            let t = e.biblia.versiculo(pa.libro, pa.capitulo, pa.desde).unwrap_or_default();
            ("Listo", pa.titulo(), t.to_owned(), p::LECTURA)
        }
        _ => (
            "Listo",
            "Escribí una cita".to_owned(),
            "Arriba, en el buscador. Por ejemplo: jn316, sal 23, 1co 13:4-7.".to_owned(),
            p::LECTURA,
        ),
    };
    let mut botones = row![].spacing(8);
    if let Lectura::Opciones(v) = &e.lectura {
        for (i, pa) in v.iter().enumerate() {
            botones = botones.push(boton(&pa.titulo(), None, false, m(Mensaje::ElegirOpcion(i))));
        }
    } else {
        let puede = e.listo.is_some() && e.presentando;
        botones = botones.push(boton("Mandar", Some("Enter"), puede, puede.then_some(Msj::Estado(Mensaje::Enter))));
        if e.listo.is_some() && !e.presentando {
            botones = botones.push(text("Primero F5").size(13).color(p::TENUE));
        }
    }
    let lienzo_listo =
        app.listo.as_ref().map(|c| Lienzo { cuadro: c, anterior: None, tema: e.tema, logo: None, ventana: false });
    let vacio = if matches!(e.lectura, Lectura::Opciones(_)) { "Elegí una lectura" } else { "Nada listo" };
    let tam = mini(app.tam_panel);
    let listo = bloque(e, tam, lienzo_listo, vacio, etiqueta, None, titulo, cuerpo, color, botones.wrap().into());

    // En vivo
    let (cuadro, anterior) = e.proyeccion();
    let desconectado = e.proyector_desconectado();
    let (etiqueta, punto, titulo, cuerpo) = match (e.presentando, e.negro, cuadro) {
        _ if desconectado => (
            "Proyector desconectado",
            false,
            "La iglesia no ve nada".to_owned(),
            cita_en_vivo(e).map_or_else(
                || "Revisá el cable y que el proyector esté prendido. Cuando vuelva, la pantalla sale en negro.".to_owned(),
                |c| {
                    format!(
                        "Revisá el cable y que el proyector esté prendido. Cuando vuelva, la pantalla sale en negro: Esc muestra {c}."
                    )
                },
            ),
        ),
        (false, _, _) => (
            "Sin presentar",
            false,
            "Pantalla apagada".to_owned(),
            "F5 empieza a presentar. Hasta entonces la iglesia no ve nada.".to_owned(),
        ),
        (true, true, _) => {
            let vuelta = cita_en_vivo(e).map_or_else(
                || "Esc o Mostrar vuelven a lo que estaba.".to_owned(),
                |c| format!("Mostrar vuelve a {c}."),
            );
            ("En vivo", true, "Pantalla en negro".to_owned(), vuelta)
        }
        // La ciudad ya se ve en la miniatura: abajo va cómo salir de la portada.
        (true, false, Cuadro::Portada(i)) => {
            ("En vivo", true, i.nombre.clone(), "Esc pone negro. Enter manda lo que está en Listo.".to_owned())
        }
        (true, false, Cuadro::Diapositiva(d)) => {
            let parte = if d.partes > 1 { format!(" ({} de {})", d.parte + 1, d.partes) } else { String::new() };
            ("En vivo", true, format!("{}{parte}", d.cita.texto), d.texto())
        }
        (true, false, Cuadro::Negro) => {
            ("En vivo", true, "Negro".to_owned(), "Escribí una cita y presioná Enter.".to_owned())
        }
    };
    let vivo_activo = e.presentando && e.vivo.is_some();
    let botones = row![
        boton("Anterior", Some("↑"), false, vivo_activo.then_some(Msj::Estado(Mensaje::Anterior))),
        boton("Siguiente", Some("↓"), false, vivo_activo.then_some(Msj::Estado(Mensaje::Siguiente))),
        // En negro el mismo botón vuelve a mostrar: dice eso y queda marcado.
        boton(
            if e.negro { "Mostrar" } else { "Negro" },
            Some("Esc"),
            e.negro,
            e.presentando.then_some(Msj::Estado(Mensaje::Negro)),
        ),
    ]
    .spacing(8);
    let lienzo_vivo = (e.presentando && !desconectado).then_some(Lienzo {
        cuadro,
        anterior,
        tema: e.tema,
        logo: app.logo.as_ref(),
        ventana: false,
    });
    let vacio = if desconectado { "Sin proyector" } else { "Apagada" };
    let vivo = bloque(e, tam, lienzo_vivo, vacio, etiqueta, Some(punto), titulo, cuerpo, p::LECTURA, botones.into());
    column![listo, linea(true), vivo].width(Fill).into()
}

#[allow(clippy::too_many_arguments)]
fn bloque<'a>(
    e: &Estado,
    caja: Size,
    lienzo: Option<Lienzo<'a>>,
    vacio: &'a str,
    etiqueta: &'a str,
    punto: Option<bool>,
    titulo: String,
    cuerpo: String,
    color: Color,
    botones: Element<'a, Msj>,
) -> Element<'a, Msj> {
    let (w, h) = e.resolucion();
    let ancho = (caja.height * w as f32 / h as f32).min(caja.width);
    let alto = ancho * h as f32 / w as f32;
    let dibujo: Element<Msj> = match lienzo {
        Some(l) => canvas::Canvas::new(l).width(ancho).height(alto).into(),
        None => container(text(vacio).size(14).color(p::TENUE)).center_x(ancho).center_y(alto).into(),
    };
    let mini = container(container(dibujo).style(|_| container::Style {
        background: Some(Background::Color(p::SUPERFICIE)),
        border: Border { color: p::LINEA, width: 1.0, radius: 4.0.into() },
        ..Default::default()
    }))
    .width(caja.width)
    .center_x(caja.width)
    .center_y(caja.height);
    let vivo = punto == Some(true);
    let mut cabeza = row![].spacing(8).align_y(Center);
    if vivo {
        cabeza = cabeza.push(container(Space::new().width(9).height(9)).style(|_| container::Style {
            background: Some(Background::Color(p::VIVO)),
            border: Border { radius: 5.0.into(), ..Border::default() },
            ..Default::default()
        }));
    }
    cabeza = cabeza.push(text(etiqueta).size(14).font(INTER_SEMI).color(if vivo { p::VIVO } else { p::TENUE }));
    let info = column![
        cabeza,
        text(titulo).size(32).font(SERIF_SEMI).line_height(1.25),
        text(recortar(&cuerpo, 220)).size(15).line_height(1.55).color(color),
        space().height(Fill),
        botones,
    ]
    .spacing(8)
    .max_width(720)
    .height(caja.height);
    container(row![mini, info].spacing(24).align_y(Center)).padding(24).height(Fill).center_y(Fill).into()
}

fn barra(e: &Estado) -> Element<'_, Msj> {
    let m = |m: Mensaje| Msj::Estado(m);
    let presentar = if e.presentando { "Terminar" } else { "Presentar" };
    let fondo = if e.tema == Tema::Oscuro { "Fondo claro" } else { "Fondo oscuro" };
    let portada =
        mouse_area(accion("Portada", Some("F6"), m(Mensaje::Portada))).on_right_press(m(Mensaje::EditarIglesia));
    // «Letra Ctrl − +»: el − y el + también se pueden tocar.
    let tecla = |t: &str, d: i8| {
        button(text(t.to_owned()).size(12).font(INTER_MEDIA).color(p::TENUE))
            .padding([6, 3])
            .on_press(m(Mensaje::Letra(d)))
            .style(|_, _| button::Style::default())
    };
    let letra = row![
        text("Letra").size(14),
        space().width(7),
        text("Ctrl").size(12).font(INTER_MEDIA).color(p::TENUE),
        tecla("−", -1),
        tecla("+", 1),
    ]
    .padding([0, 10])
    .align_y(Center);
    let mut r = row![
        accion(presentar, Some("F5"), m(Mensaje::Presentar)),
        portada,
        letra,
        accion(fondo, Some("Ctrl T"), m(Mensaje::Tema)),
        space().width(Fill),
    ]
    .spacing(4)
    .align_y(Center);
    let pa = &e.pantallas;
    let otras: Vec<_> = pa.lista.iter().filter(|s| Some(s.id) != pa.panel).collect();
    if pa.duplicadas {
        r = r.push(text("Pantallas duplicadas").size(13).color(p::AVISO));
        r = r.push(accion("Extender", None, m(Mensaje::Extender)));
    } else if otras.is_empty() && !pa.lista.is_empty() && !e.proyector_desconectado() {
        // Desconectado mientras se presenta no hay proyección que tape nada: lo
        // dice el bloque En vivo.
        r = r.push(text("Una sola pantalla: la proyección tapa el panel y Esc vuelve").size(13).color(p::TENUE));
    } else if otras.len() > 1 {
        let destino = e.destino().map(|d| d.id).or(e.elegida);
        for (i, s) in otras.iter().enumerate() {
            let t = format!("{}Pantalla {}", if destino == Some(s.id) { "● " } else { "" }, i + 2);
            r = r.push(accion(&t, None, m(Mensaje::ElegirPantalla(s.id))));
        }
    }
    let biblia =
        row![text(format!("{} · ", e.biblia.nombre)).size(14).color(p::TENUE), text("Cambiar Biblia").size(14)];
    r = r.push(button(biblia).padding([6, 10]).on_press(m(Mensaje::CambiarBiblia)).style(|_, s| button::Style {
        background:
            matches!(s, button::Status::Hovered | button::Status::Pressed).then_some(Background::Color(p::SUPERFICIE)),
        text_color: p::TINTA,
        border: Border { radius: 6.0.into(), ..Border::default() },
        ..button::Style::default()
    }));
    container(r).padding([0, 14]).height(56).center_y(56).into()
}

/// Acción de la barra de abajo: texto sin caja.
fn accion<'a>(t: &str, tecla: Option<&str>, al_tocar: Msj) -> Element<'a, Msj> {
    let mut r = row![text(t.to_owned()).size(14)].spacing(7).align_y(Center);
    if let Some(k) = tecla {
        r = r.push(text(k.to_owned()).size(12).font(INTER_MEDIA).color(p::TENUE));
    }
    button(r)
        .padding([6, 10])
        .on_press(al_tocar)
        .style(|_, s| button::Style {
            background: matches!(s, button::Status::Hovered | button::Status::Pressed)
                .then_some(Background::Color(p::SUPERFICIE)),
            text_color: p::TINTA,
            border: Border { radius: 6.0.into(), ..Border::default() },
            ..button::Style::default()
        })
        .into()
}

/// Botón con caja; `lleno` es la acción principal. Sin mensaje, queda apagado.
fn boton<'a>(t: &str, tecla: Option<&str>, lleno: bool, al_tocar: Option<Msj>) -> Element<'a, Msj> {
    let activo = al_tocar.is_some();
    let mut r = row![text(t.to_owned()).size(14).font(if lleno { INTER_SEMI } else { INTER })].spacing(10);
    if let Some(k) = tecla {
        let c = if lleno { p::TECLA_LLENA } else { p::TENUE };
        r = r.push(
            text(k.to_owned()).size(12).font(INTER_MEDIA).color(Color { a: if activo { 1.0 } else { 0.4 }, ..c }),
        );
    }
    button(container(r.align_y(Center)).center_y(Fill))
        .height(42)
        .padding([0, 14])
        .on_press_maybe(al_tocar)
        .style(move |_, s| {
            let encima = matches!(s, button::Status::Hovered | button::Status::Pressed);
            let (fondo, tinta) = match (lleno, encima) {
                (true, _) => (Some(p::TINTA), p::FONDO),
                (false, true) => (Some(p::SUPERFICIE), p::TINTA),
                _ => (None, p::TINTA),
            };
            let alfa = if activo { 1.0 } else { 0.4 };
            button::Style {
                background: fondo.map(|c| Background::Color(Color { a: alfa, ..c })),
                text_color: Color { a: alfa, ..tinta },
                border: Border { color: if lleno { p::TINTA } else { p::LINEA }, width: 1.0, radius: 8.0.into() },
                ..button::Style::default()
            }
        })
        .into()
}

fn linea<'a>(horizontal: bool) -> Element<'a, Msj> {
    let (w, h) = if horizontal { (Fill, Length::Fixed(1.0)) } else { (Length::Fixed(1.0), Fill) };
    container(Space::new()).width(w).height(h).style(fondo(p::LINEA)).into()
}

fn fondo(c: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(c)),
        text_color: Some(p::TINTA),
        ..Default::default()
    }
}

/// Corta un texto largo en la última palabra que entra, con «…».
pub fn recortar(t: &str, max: usize) -> String {
    if t.chars().count() <= max {
        return t.to_owned();
    }
    let corte: String = t.chars().take(max).collect();
    let corte = corte.rsplit_once(' ').map_or(corte.as_str(), |(a, _)| a);
    format!("{}…", corte.trim_end_matches([',', ';', ':']))
}

pub fn fila_id(n: u16) -> iced::widget::Id {
    iced::widget::Id::from(format!("versiculo-{n}"))
}

/// Versículo desde el que se ve la lista: dos antes de lo que está en Listo,
/// así queda a la vista con algo de contexto.
/// Sin nada listo (en negro, con la portada), la lista sigue en lo que está en vivo.
pub fn arriba_de_la_lista(e: &Estado) -> Option<u16> {
    let en_capitulo = |l, c| e.capitulo == Some((l, c));
    let objetivo = match (e.listo, &e.vivo) {
        (Some(p), _) if en_capitulo(p.libro, p.capitulo) => p.desde,
        (None, Some(v)) if en_capitulo(v.pasaje.libro, v.pasaje.capitulo) => v.versiculo,
        _ => return None,
    };
    Some(objetivo.saturating_sub(2).max(1))
}

/// «Juan 3:16»: el versículo en vivo, para decir a qué se vuelve.
fn cita_en_vivo(e: &Estado) -> Option<String> {
    let v = e.vivo.as_ref()?;
    let p = versebeam_core::cita::Pasaje { desde: v.versiculo, hasta: v.versiculo, entero: false, ..v.pasaje };
    Some(p.titulo())
}

/// Mueve la lista del capítulo hasta el comienzo exacto de una fila: nunca
/// queda media línea cortada arriba. Lee las posiciones reales de las filas.
pub struct AlVersiculo {
    filas: Vec<iced::widget::Id>,
    contenido: Option<f32>,
    fila: Option<(usize, f32)>,
}

impl AlVersiculo {
    pub fn new(desde: u16) -> Self {
        // Si un versículo está vacío no tiene fila: sirve el siguiente.
        let filas = (desde..desde.saturating_add(4)).map(fila_id).collect();
        Self { filas, contenido: None, fila: None }
    }
}

impl iced::advanced::widget::Operation for AlVersiculo {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn iced::advanced::widget::Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        id: Option<&iced::widget::Id>,
        _: Rectangle,
        contenido: Rectangle,
        _: iced::Vector,
        _: &mut dyn iced::advanced::widget::operation::Scrollable,
    ) {
        if id == Some(&iced::widget::Id::new(crate::app::LISTA)) {
            self.contenido = Some(contenido.y);
        }
    }

    fn container(&mut self, id: Option<&iced::widget::Id>, limites: Rectangle) {
        if let Some(i) = id.and_then(|id| self.filas.iter().position(|f| f == id))
            && self.fila.is_none_or(|(j, _)| i < j)
        {
            self.fila = Some((i, limites.y));
        }
    }

    fn finish(&self) -> iced::advanced::widget::operation::Outcome<()> {
        use iced::advanced::widget::operation::{Outcome, scrollable::scroll_to};
        match (self.contenido, self.fila) {
            (Some(c), Some((_, y))) => Outcome::Chain(Box::new(scroll_to(
                iced::widget::Id::new(crate::app::LISTA),
                iced::widget::scrollable::AbsoluteOffset { x: None, y: Some((y - c).max(0.0)) },
            ))),
            _ => Outcome::None,
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// En la transición nunca se ven dos versículos a la vez: el anterior se va
    /// antes de que aparezca el nuevo, y al final queda solo el nuevo.
    #[test]
    fn vista_transicion_sin_textos_encimados() {
        for i in 0..=100 {
            let o = opacidades(1.0 - i as f32 / 100.0);
            let visible_anterior = o.texto_anterior * (1.0 - o.fondo_nuevo);
            assert!(visible_anterior.min(o.texto_nuevo) < 0.01, "en {i} % se ven los dos: {o:?}");
        }
        assert_eq!(opacidades(0.0), Opacidades { texto_anterior: 0.0, fondo_nuevo: 1.0, texto_nuevo: 1.0 });
    }
}
