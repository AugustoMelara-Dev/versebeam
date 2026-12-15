//! Cómo se ven el panel y la proyección.

use crate::app::{App, BUSCAR, Msj};
use iced::advanced::text::{Alignment as Alinear, LineHeight, Shaping};
use iced::alignment::Vertical;
use iced::font::{Family, Weight};
use iced::widget::{
    Space, button, canvas, center, column, container, mouse_area, opaque, row, scrollable, space, stack, text,
    text_input,
};
use iced::{Background, Border, Center, Color, Element, Fill, Font, Pixels, Point, Rectangle, Renderer, Theme, mouse};
use versebeam_core::{
    cita::Lectura,
    estado::{Confirmacion, Cuadro, Estado, Mensaje, Tema},
    maqueta::Linea,
};

pub const INTER: Font = Font::with_name("Inter");
const INTER_SEMI: Font = Font { weight: Weight::Semibold, ..INTER };
const ALTO_MINIATURA: f32 = 236.0;

/// Colores del panel (oscuro, propuesta A: no encandila en la sala).
mod p {
    use iced::Color;
    pub const FONDO: Color = Color::from_rgb8(0x0b, 0x0b, 0x0b);
    pub const TINTA: Color = Color::from_rgb8(0xec, 0xec, 0xec);
    pub const TENUE: Color = Color::from_rgb8(0x8a, 0x8a, 0x8a);
    pub const LINEA: Color = Color::from_rgb8(0x23, 0x23, 0x23);
    pub const SUAVE: Color = Color::from_rgb8(0x16, 0x16, 0x16);
    pub const TECLA: Color = Color::from_rgb8(0x1d, 0x1d, 0x1d);
    pub const VIVO: Color = Color::from_rgb8(0xe5, 0x34, 0x2b);
    pub const AVISO: Color = Color::from_rgb8(0xf0, 0xb4, 0x29);
}

pub fn tema_iced() -> Theme {
    Theme::custom(
        "Versebeam",
        iced::theme::Palette {
            background: p::FONDO,
            text: p::TINTA,
            primary: p::TINTA,
            success: p::TINTA,
            warning: p::AVISO,
            danger: p::VIVO,
        },
    )
}

/// Fondo, texto y cita de la proyección.
pub fn colores(tema: Tema) -> (Color, Color, Color) {
    match tema {
        Tema::Oscuro => (Color::BLACK, Color::from_rgb8(0xf4, 0xf4, 0xf4), Color::from_rgba8(0xf4, 0xf4, 0xf4, 0.56)),
        Tema::Claro => (Color::WHITE, Color::from_rgb8(0x0c, 0x0c, 0x0c), Color::from_rgba8(0x0c, 0x0c, 0x0c, 0.55)),
    }
}

/// La ventana de proyección: el cuadro a pantalla completa, sin cursor.
pub fn proyeccion(e: &Estado) -> Element<'_, Msj> {
    let (cuadro, anterior) = e.proyeccion();
    mouse_area(canvas(Lienzo { cuadro, anterior, tema: e.tema }).width(Fill).height(Fill))
        .interaction(mouse::Interaction::Hidden)
        .into()
}

/// Dibuja un cuadro; durante la transición, el anterior abajo y el nuevo apareciendo encima.
struct Lienzo<'a> {
    cuadro: &'a Cuadro,
    anterior: Option<(&'a Cuadro, f32)>,
    tema: Tema,
}

impl canvas::Program<Msj> for Lienzo<'_> {
    type State = ();

    fn draw(&self, _: &(), r: &Renderer, _: &Theme, b: Rectangle, _: mouse::Cursor) -> Vec<canvas::Geometry> {
        let mut f = canvas::Frame::new(r, b.size());
        match self.anterior {
            Some((c, a)) => {
                let o = opacidades(a);
                capa(&mut f, c, self.tema, 1.0, o.texto_anterior);
                capa(&mut f, self.cuadro, self.tema, o.fondo_nuevo, o.texto_nuevo);
            }
            None => capa(&mut f, self.cuadro, self.tema, 1.0, 1.0),
        }
        vec![f.into_geometry()]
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

fn capa(f: &mut canvas::Frame, c: &Cuadro, tema: Tema, alfa: f32, alfa_texto: f32) {
    let (fondo, tinta, tenue) = colores(tema);
    let con = |c: Color| Color { a: c.a * alfa, ..c };
    let con_texto = |c: Color| Color { a: c.a * alfa * alfa_texto, ..c };
    let tam = f.size();
    match c {
        Cuadro::Negro => f.fill_rectangle(Point::ORIGIN, tam, con(Color::BLACK)),
        Cuadro::Diapositiva(d) => {
            f.fill_rectangle(Point::ORIGIN, tam, con(fondo));
            let s = tam.width / d.ancho as f32;
            for l in &d.lineas {
                f.fill_text(texto(l, d.tam, d.alto_linea, d.peso, s, con_texto(tinta)));
            }
            f.fill_text(texto(&d.cita, d.cita_tam, d.cita_alto_linea, 500, s, con_texto(tenue)));
        }
    }
}

fn texto(l: &Linea, tam: f32, alto: f32, peso: u16, s: f32, color: Color) -> canvas::Text {
    let weight = match peso {
        ..=450 => Weight::Normal,
        451..=550 => Weight::Medium,
        _ => Weight::Semibold,
    };
    canvas::Text {
        content: l.texto.clone(),
        position: Point::new(l.x * s, l.y * s),
        max_width: f32::INFINITY,
        color,
        size: Pixels(tam * s),
        line_height: LineHeight::Absolute(Pixels(alto * s)),
        font: Font { family: Family::Name("Inter Display"), weight, ..Font::DEFAULT },
        align_x: Alinear::Left,
        align_y: Vertical::Top,
        shaping: Shaping::Advanced,
    }
}

/// El panel del operador.
pub fn panel(app: &App) -> Element<'_, Msj> {
    let e = &app.estado;
    let base =
        column![arriba(e), linea_h(), row![capitulo(e), linea_v(), derecha(app)].height(Fill), linea_h(), barra(e)];
    let Some(c) = e.confirmar else { return container(base).style(fondo(p::FONDO)).into() };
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
    let botones =
        row(botones.into_iter().enumerate().map(|(i, (t, m))| boton(t, None, i == 0, Msj::Estado(m)))).spacing(8);
    let cuadro = container(column![text(pregunta).size(18).line_height(1.4), botones].spacing(20).max_width(560))
        .padding(28)
        .style(|_| container::Style {
            background: Some(Background::Color(p::SUAVE)),
            border: Border { color: p::LINEA, width: 1.0, radius: 10.0.into() },
            ..container::Style::default()
        });
    let velo = center(cuadro).style(fondo(Color { a: 0.7, ..Color::BLACK }));
    stack![container(base).style(fondo(p::FONDO)), opaque(velo)].into()
}

fn arriba(e: &Estado) -> Element<'_, Msj> {
    let campo = text_input("Escribí una cita: jn316, sal 23, 1co 13:4-7", &e.consulta)
        .id(BUSCAR)
        .on_input(|s| Msj::Estado(Mensaje::Escribir(s)))
        .size(30)
        .padding(0)
        .font(INTER)
        .style(|_, _| text_input::Style {
            background: Background::Color(Color::TRANSPARENT),
            border: Border::default(),
            icon: p::TENUE,
            placeholder: Color { a: 0.45, ..p::TENUE },
            value: p::TINTA,
            selection: Color { a: 0.35, ..p::TINTA },
        });
    let (lee, color) = match (&e.aviso, &e.lectura) {
        (Some(a), _) => (a.clone(), p::AVISO),
        (_, Lectura::Problema(m)) => (m.clone(), p::AVISO),
        (_, Lectura::Opciones(v)) => (format!("{} lecturas posibles: elegí una", v.len()), p::AVISO),
        (_, Lectura::Pasaje(pa)) if e.presentando => (format!("{} · Enter para mandar", pa.titulo()), p::TENUE),
        (_, Lectura::Pasaje(pa)) => (format!("{} · F5 para presentar", pa.titulo()), p::TENUE),
        (_, Lectura::Vacia) if e.presentando => (String::new(), p::TENUE),
        (_, Lectura::Vacia) => ("F5 para presentar".to_owned(), p::TENUE),
    };
    container(row![campo, text(lee).size(16).color(color)].spacing(16).align_y(Center)).padding([22, 28]).into()
}

fn capitulo(e: &Estado) -> Element<'_, Msj> {
    let Some((titulo, vs)) = e.capitulo_visible() else {
        let ayuda = "Escribí el libro y los números como te salgan:\n\njn316 · juan 3 16 · Juan 3:16\nsal 23 · 1co 13:4-7 · judas 5\n\nEnter manda lo que está en Listo.\n↓ y ↑ pasan de versículo.\nEsc pone negro.";
        return container(text(ayuda).size(15).line_height(1.6).color(p::TENUE)).width(520).padding([18, 28]).into();
    };
    let (libro, cap) = e.capitulo.unwrap_or_default();
    let en = |p: Option<versebeam_core::cita::Pasaje>, v: u16| {
        p.is_some_and(|p| p.libro == libro && p.capitulo == cap && (p.desde..=p.hasta).contains(&v))
    };
    let vivo = e.vivo.as_ref().map(|v| v.pasaje).filter(|p| p.libro == libro && p.capitulo == cap);
    let vivo = vivo.and(e.vivo.as_ref().map(|v| v.versiculo));
    let filas = vs.iter().enumerate().filter(|(_, t)| !t.is_empty()).map(|(i, t)| {
        let n = i as u16 + 1;
        let (listo, en_vivo) = (en(e.listo, n), vivo == Some(n));
        let numero = text(n).size(15).width(34).color(match (listo, en_vivo) {
            (true, _) => p::FONDO,
            (_, true) => p::VIVO,
            _ => p::TENUE,
        });
        let fila = row![numero, text(recortar(t, 104)).size(15).line_height(1.45)].spacing(8);
        button(fila)
            .padding([7, 10])
            .width(Fill)
            .on_press(Msj::Clic(n))
            .style(move |_, s| {
                let fondo = match (listo, en_vivo, s) {
                    (true, _, _) => Some(p::TINTA),
                    (_, true, _) => Some(p::SUAVE),
                    (_, _, button::Status::Hovered) => Some(p::SUAVE),
                    _ => None,
                };
                button::Style {
                    background: fondo.map(Background::Color),
                    text_color: if listo { p::FONDO } else { p::TINTA },
                    border: Border { radius: 6.0.into(), ..Border::default() },
                    ..button::Style::default()
                }
            })
            .into()
    });
    let barra = scrollable::Scrollbar::new().width(4).scroller_width(4).margin(2);
    let lista = scrollable(column(filas).padding(iced::Padding { right: 14.0, ..iced::Padding::ZERO }))
        .id(crate::app::LISTA)
        .direction(scrollable::Direction::Vertical(barra))
        .height(Fill)
        .style(|t, s| {
            let mut e = scrollable::default(t, s);
            e.vertical_rail.background = None;
            e.vertical_rail.scroller.background = Background::Color(p::LINEA);
            e
        });
    column![text(titulo).size(15).font(INTER_SEMI).color(p::TENUE), lista]
        .spacing(12)
        .width(520)
        .padding(iced::Padding { top: 18.0, right: 14.0, bottom: 0.0, left: 28.0 })
        .into()
}

fn derecha(app: &App) -> Element<'_, Msj> {
    let e = &app.estado;
    let mut col = column![].spacing(18).padding([18, 28]).width(Fill);
    if let Lectura::Opciones(v) = &e.lectura {
        let botones =
            v.iter().enumerate().map(|(i, pa)| boton(&pa.titulo(), None, false, Msj::Estado(Mensaje::ElegirOpcion(i))));
        col = col.push(column![titulo_mini("¿Cuál de estas?", None), row(botones).spacing(8).wrap()].spacing(8));
    }
    let (w, h) = e.resolucion();
    let ancho = ALTO_MINIATURA * w as f32 / h as f32;
    let listo_tit = e.listo.map_or("Listo".to_owned(), |pa| format!("Listo · {}", pa.titulo()));
    let listo = match &app.listo {
        Some(cuadro) => miniatura(Lienzo { cuadro, anterior: None, tema: e.tema }, ancho),
        None => vacio("Escribí una cita arriba", ancho),
    };
    col = col.push(column![titulo_mini(&listo_tit, None), listo].spacing(8));
    let (cuadro, anterior) = e.proyeccion();
    let (vivo_tit, punto) = match (&e.vivo, e.presentando, e.negro) {
        (_, false, _) => ("Sin presentar · F5 empieza".to_owned(), false),
        (_, true, true) => ("EN VIVO · Negro".to_owned(), true),
        (Some(v), true, false) => (format!("EN VIVO · {}", v.pasaje.cita(v.versiculo)), true),
        (None, true, false) => ("EN VIVO · Negro".to_owned(), true),
    };
    let vivo = if e.presentando {
        miniatura(Lienzo { cuadro, anterior, tema: e.tema }, ancho)
    } else {
        vacio("La pantalla de la iglesia está apagada", ancho)
    };
    col.push(column![titulo_mini(&vivo_tit, Some(punto)), vivo].spacing(8)).into()
}

fn miniatura<'a>(l: Lienzo<'a>, ancho: f32) -> Element<'a, Msj> {
    container(canvas(l).width(ancho).height(ALTO_MINIATURA))
        .style(|_| container::Style {
            border: Border { color: p::LINEA, width: 1.0, radius: 4.0.into() },
            ..Default::default()
        })
        .into()
}

fn vacio(t: &str, ancho: f32) -> Element<'_, Msj> {
    container(text(t).size(14).color(p::TENUE))
        .center_x(ancho)
        .center_y(ALTO_MINIATURA)
        .style(|_| container::Style {
            border: Border { color: p::LINEA, width: 1.0, radius: 4.0.into() },
            ..Default::default()
        })
        .into()
}

fn titulo_mini<'a>(t: &str, punto: Option<bool>) -> Element<'a, Msj> {
    let (cabeza, resto) = t.split_once(" · ").map_or((t, None), |(a, b)| (a, Some(b)));
    let (cabeza, resto) = (cabeza.to_owned(), resto.map(str::to_owned));
    let color = if punto == Some(true) { p::VIVO } else { p::TENUE };
    let mut r = row![].spacing(8).align_y(Center);
    if punto == Some(true) {
        r = r.push(container(Space::new().width(9).height(9)).style(|_| container::Style {
            background: Some(Background::Color(p::VIVO)),
            border: Border { radius: 5.0.into(), ..Border::default() },
            ..Default::default()
        }));
    }
    r = r.push(text(cabeza).size(13).font(INTER_SEMI).color(color));
    if let Some(resto) = resto {
        r = r.push(text(format!("· {resto}")).size(13).color(p::TENUE));
    }
    r.into()
}

fn barra(e: &Estado) -> Element<'_, Msj> {
    let m = |m: Mensaje| Msj::Estado(m);
    let presentar = if e.presentando { "Terminar" } else { "Presentar" };
    let tema = if e.tema == Tema::Oscuro { "Claro" } else { "Oscuro" };
    let mut r = row![
        boton(presentar, Some("F5"), true, m(Mensaje::Presentar)),
        boton("Negro", Some("B"), e.negro && e.presentando, m(Mensaje::Negro)),
        boton("A−", Some("Ctrl −"), false, m(Mensaje::Letra(-1))),
        boton("A+", Some("Ctrl +"), false, m(Mensaje::Letra(1))),
        boton(tema, Some("Ctrl T"), false, m(Mensaje::Tema)),
        space().width(Fill),
    ]
    .spacing(8)
    .align_y(Center);
    let pa = &e.pantallas;
    let otras: Vec<_> = pa.lista.iter().filter(|s| Some(s.id) != pa.panel).collect();
    let estado_pantallas = if pa.duplicadas {
        "Pantallas duplicadas".to_owned()
    } else if otras.is_empty() {
        "Una sola pantalla".to_owned()
    } else {
        String::new()
    };
    if otras.len() > 1 && !pa.duplicadas {
        let destino = e.destino().map(|d| d.id).or(e.elegida);
        for (i, s) in otras.iter().enumerate() {
            let t = format!("Pantalla {} · {}×{}", i + 2, s.ancho, s.alto);
            r = r.push(boton(&t, None, destino == Some(s.id), m(Mensaje::ElegirPantalla(s.id))));
        }
    }
    if pa.duplicadas && !e.presentando {
        r = r.push(boton("Extender pantallas", None, false, m(Mensaje::Extender)));
    }
    if !estado_pantallas.is_empty() {
        r = r.push(text(estado_pantallas).size(13).color(p::TENUE));
    }
    r = r.push(boton("Cambiar Biblia", None, false, m(Mensaje::CambiarBiblia)));
    r = r.push(text(e.biblia.nombre.clone()).size(13).color(p::TENUE));
    container(r).padding([14, 28]).into()
}

fn boton<'a>(t: &str, tecla: Option<&str>, lleno: bool, al_tocar: Msj) -> Element<'a, Msj> {
    let mut r = row![text(t.to_owned()).size(14)].spacing(10).align_y(Center);
    if let Some(k) = tecla {
        let tinta = if lleno { p::FONDO } else { p::TENUE };
        let fondo_tecla = if lleno { Color { a: 0.12, ..p::FONDO } } else { p::TECLA };
        r = r.push(container(text(k.to_owned()).size(12).color(tinta)).padding([3, 6]).style(move |_| {
            container::Style {
                background: Some(Background::Color(fondo_tecla)),
                border: Border { radius: 4.0.into(), ..Border::default() },
                ..Default::default()
            }
        }));
    }
    button(container(r).center_y(Fill))
        .height(40)
        .padding([0, 14])
        .on_press(al_tocar)
        .style(move |_, s| {
            let encima = matches!(s, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: match (lleno, encima) {
                    (true, _) => Some(Background::Color(p::TINTA)),
                    (false, true) => Some(Background::Color(p::SUAVE)),
                    _ => None,
                },
                text_color: if lleno { p::FONDO } else { p::TINTA },
                border: Border { color: if lleno { p::TINTA } else { p::LINEA }, width: 1.0, radius: 7.0.into() },
                ..button::Style::default()
            }
        })
        .into()
}

fn linea_h<'a>() -> Element<'a, Msj> {
    container(Space::new()).width(Fill).height(1).style(fondo(p::LINEA)).into()
}

fn linea_v<'a>() -> Element<'a, Msj> {
    container(Space::new()).width(1).height(Fill).style(fondo(p::LINEA)).into()
}

fn fondo(c: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(c)),
        text_color: Some(p::TINTA),
        ..Default::default()
    }
}

/// Corta un versículo largo para la lista (dos líneas aproximadas).
fn recortar(t: &str, max: usize) -> String {
    if t.chars().count() <= max {
        return t.to_owned();
    }
    let corte: String = t.chars().take(max).collect();
    let corte = corte.rsplit_once(' ').map_or(corte.as_str(), |(a, _)| a);
    format!("{}…", corte.trim_end_matches([',', ';', ':']))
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
