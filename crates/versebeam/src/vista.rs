//! Cómo se ven el panel y la proyección. Los colores están en `p`; el porqué, en DESIGN.md.

use crate::app::{App, BUSCAR, BorradorFondo, CIUDAD, LISTA, Logo, Msj, NOMBRE};
use crate::guia::Toque;
use crate::imagen::Foto;
use crate::laminas::Laminas;
use crate::sistema::oido::Voz;
use iced::advanced::text::{Alignment as Alinear, LineHeight, Shaping};
use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::{
    Space, button, canvas, center, checkbox, column, container, mouse_area, opaque, row, scrollable, space, stack, svg,
    text, text_input, tooltip,
};
use iced::{
    Background, Border, Center, Color, Element, Fill, Font, Length, Padding, Pixels, Point, Rectangle, Renderer, Size,
    Theme, mouse,
};
use versebeam_core::textos::{t, tf};
use versebeam_core::{
    cita::Lectura,
    color::{self, Rgb},
    estado::{Confirmacion, Cuadro, Estado, Fondo, Mensaje, Propio, lamina_de},
    maqueta::{Estilo, Linea, Portada},
};

pub const SANS: Font = Font::with_name("Source Sans 3");
pub(crate) const SANS_SEMI: Font = Font { weight: Weight::Semibold, ..SANS };
const SERIF: Font = Font::with_name("Source Serif 4 Subhead");
pub(crate) const SERIF_SEMI: Font = Font { weight: Weight::Semibold, ..SERIF };

/// Colores del panel.
pub mod p {
    use iced::Color;
    const fn c(v: u32) -> Color {
        Color::from_rgb8((v >> 16) as u8, (v >> 8) as u8, v as u8)
    }
    /// La barra y el monitor.
    pub const FONDO: Color = c(0x18181B);
    /// El capítulo.
    pub const PAGINA: Color = c(0x1F1F23);
    /// Separadores de 1 px.
    pub const LINEA: Color = c(0x2F2F35);
    /// Texto.
    pub const TINTA: Color = c(0xE4E4E7);
    /// Atajos, nombre de la Biblia, ayudas.
    pub const TENUE: Color = c(0xA1A1AA);
    /// «En vivo» y el número del versículo al aire.
    pub const VIVO: Color = c(0xE8483F);
    /// Lo que sigue, en la página: gris neutro, sin azul.
    pub const ELEGIDO: Color = c(0x34343A);
    /// Un botón bajo el puntero.
    pub const ENCIMA: Color = c(0x27272A);
    /// La caja de búsqueda y los campos.
    pub const CAMPO: Color = c(0x0B0B0D);
    pub const CAMPO_BORDE: Color = c(0x52525B);
    /// El celeste de la marca (los cuadritos de luz del ícono): foco y lo marcado.
    pub const CELESTE: Color = c(0x1EC8F0);
    pub const SOBRE_CLARO: Color = c(0x15181A);
    /// «Terminar».
    pub const ROJO: Color = c(0xB8322A);
    /// Problemas: sin proyector, pantallas duplicadas, una cita que no existe.
    pub const AVISO: Color = c(0xE5A93D);
    /// Fondo de la proyección.
    pub const NOCHE: Color = c(0x05090D);
    pub const LETRA_NOCHE: Color = c(0xF3F1EC);
    pub const LETRA_DIA: Color = c(0x12171C);
    /// El resaltador: detrás de las palabras marcadas, que van en `SOBRE_CLARO`.
    pub const MARCA: Color = c(0xF5D77A);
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

pub(crate) fn rgb(c: Rgb) -> Color {
    Color::from_rgb8(c[0], c[1], c[2])
}

/// Fondo y letra de la proyección.
pub fn colores(f: Fondo) -> (Color, Color) {
    match f {
        Fondo::Lamina | Fondo::Oscuro => (p::NOCHE, p::LETRA_NOCHE),
        Fondo::Claro => (Color::WHITE, p::LETRA_DIA),
        Fondo::Propio(Propio::Color(c)) => {
            let (fondo, letra) = color::legible(c);
            (rgb(fondo), rgb(letra))
        }
        // La foto ya viene oscurecida; esto se ve si todavía no se leyó.
        Fondo::Propio(Propio::Foto(_)) => (p::NOCHE, p::LETRA_NOCHE),
    }
}

/// Entre qué colores va lo que hay detrás del logo.
fn extremos(f: Fondo) -> [Rgb; 2] {
    match f {
        Fondo::Lamina => [color::NOCHE; 2],
        // De lo más oscuro a lo más claro que puede tener una foto.
        f => crate::laminas::degradado(f).unwrap_or([[0; 3], [0x4C; 3]]),
    }
}

/// Los íconos (Lucide, ISC). Un nombre que no está devuelve nada.
fn icono_svg(nombre: &str) -> &'static [u8] {
    macro_rules! tabla {
        ($($n:literal),*) => {
            match nombre {
                $($n => include_bytes!(concat!("../assets/iconos/", $n, ".svg")).as_slice(),)*
                _ => &[],
            }
        };
    }
    tabla!(
        "search",
        "chevron-left",
        "chevron-right",
        "image",
        "settings",
        "church",
        "eye-off",
        "eye",
        "minus",
        "plus",
        "upload",
        "download",
        "projector",
        "x",
        "list",
        "columns",
        "swap",
        "mic"
    )
}

pub(crate) fn icono<'a>(nombre: &str, tam: f32, color: Color) -> Element<'a, Msj> {
    let bytes = icono_svg(nombre);
    svg(svg::Handle::from_memory(bytes))
        .width(tam)
        .height(tam)
        .style(move |_, _| svg::Style { color: Some(color) })
        .into()
}

// ───────────────────────────── Proyección ─────────────────────────────

/// La ventana de proyección: el cuadro a pantalla completa, sin cursor.
pub fn proyeccion(app: &App) -> Element<'_, Msj> {
    let e = &app.estado;
    let (cuadro, anterior) = e.proyeccion();
    let lienzo = Lienzo {
        cuadro,
        anterior,
        fondo: e.fondo,
        logo: app.logo_vivo.as_ref(),
        laminas: &app.laminas,
        fotos: &app.fotos,
        portadas: &app.portadas,
        ventana: true,
        esquina: app.esquina_vivo,
        logo_anterior: app.logo_antes.as_ref(),
        esquina_anterior: app.esquina_antes,
        atenuado: false,
        tocable: false,
    };
    mouse_area(canvas::Canvas::new(lienzo).width(Fill).height(Fill)).interaction(mouse::Interaction::Hidden).into()
}

/// Dibuja un cuadro. Durante la transición cambia solo el texto: primero se va
/// el anterior y después aparece el nuevo. Si la lámina es la misma (mismo
/// capítulo), no se vuelve a pintar: no parpadea.
pub struct Lienzo<'a> {
    pub cuadro: &'a Cuadro,
    pub anterior: Option<(&'a Cuadro, f32)>,
    pub fondo: Fondo,
    pub logo: Option<&'a Logo>,
    pub laminas: &'a Laminas,
    /// Las fotos de fondo leídas.
    pub fotos: &'a [Foto],
    /// Los nombres de iglesia medidos para la portada (el logo va encima):
    /// cada portada se dibuja con el de su nombre.
    pub portadas: &'a [(crate::app::ClavePortada, Portada)],
    /// Es la ventana de proyección (no una miniatura del panel).
    pub ventana: bool,
    /// El logo chico en la esquina de cada versículo.
    pub esquina: bool,
    /// El logo y la esquina del cuadro anterior (el que se va en el fundido).
    pub logo_anterior: Option<&'a Logo>,
    pub esquina_anterior: bool,
    /// En negro, el monitor muestra tenue lo que vuelve con «Mostrar».
    pub atenuado: bool,
    /// El monitor de lo que está al aire: un clic marca palabras.
    pub tocable: bool,
}

impl canvas::Program<Msj> for Lienzo<'_> {
    type State = ();

    /// Mientras dura la transición, cada cuadro pide el siguiente: iced 0.14 solo
    /// redibuja si alguien lo pide.
    fn update(&self, _: &mut (), e: &canvas::Event, b: Rectangle, c: mouse::Cursor) -> Option<canvas::Action<Msj>> {
        use mouse::{Button::Left, Event::ButtonPressed, Event::ButtonReleased};
        let aprieta = match e {
            canvas::Event::Mouse(ButtonPressed(Left)) => Some(true),
            canvas::Event::Mouse(ButtonReleased(Left)) => Some(false),
            _ => None,
        };
        if let (Some(aprieta), true, Some(en)) = (aprieta, self.tocable, c.position_in(b)) {
            return Some(canvas::Action::publish(Msj::Tocar(en.x / b.width, en.y / b.height, aprieta)));
        }
        self.anterior.is_some().then(canvas::Action::request_redraw)
    }

    fn mouse_interaction(&self, _: &(), b: Rectangle, c: mouse::Cursor) -> mouse::Interaction {
        if self.tocable && c.is_over(b) { mouse::Interaction::Text } else { mouse::Interaction::default() }
    }

    fn draw(&self, _: &(), r: &Renderer, _: &Theme, b: Rectangle, _: mouse::Cursor) -> Vec<canvas::Geometry> {
        let mut f = canvas::Frame::new(r, b.size());
        if self.atenuado {
            f.fill_rectangle(Point::ORIGIN, b.size(), Color::BLACK);
            capa(&mut f, self.cuadro, self, 0.25, 1.0, true, self.logo);
            let esq = esquina(r, b, self.cuadro, self, 0.25, self.logo, self.esquina);
            return [Some(f.into_geometry()), marcas(r, b, self.cuadro, 0.25), esq].into_iter().flatten().collect();
        }
        let logo = match self.anterior {
            Some((c, a)) => {
                let o = opacidades(a);
                // El cuadro que se va lleva el logo que tenía.
                capa(&mut f, c, self, 1.0, o.texto_anterior, true, self.logo_anterior);
                let otro_fondo = !mismo_fondo(c, self.cuadro, self.fondo);
                let alfa = if otro_fondo { o.fondo_nuevo } else { 1.0 };
                capa(&mut f, self.cuadro, self, alfa, o.texto_nuevo, otro_fondo, self.logo);
                let nuevo = |a| esquina(r, b, self.cuadro, self, a, self.logo, self.esquina);
                // El logo no parpadea entre dos versículos con el mismo logo: se queda.
                let mismo = self.esquina == self.esquina_anterior
                    && self.logo.map(|l| l.imagen.id()) == self.logo_anterior.map(|l| l.imagen.id());
                match (c, self.cuadro) {
                    (Cuadro::Diapositiva(_), Cuadro::Diapositiva(_)) if mismo => nuevo(1.0),
                    _ => esquina(r, b, c, self, o.texto_anterior, self.logo_anterior, self.esquina_anterior)
                        .or_else(|| nuevo(alfa)),
                }
            }
            None => {
                capa(&mut f, self.cuadro, self, 1.0, 1.0, true, self.logo);
                esquina(r, b, self.cuadro, self, 1.0, self.logo, self.esquina)
            }
        };
        let alfa = self.anterior.map(|(_, a)| opacidades(a));
        let antes = self.anterior.and_then(|(c, _)| marcas(r, b, c, alfa.as_ref()?.texto_anterior));
        let ahora = marcas(r, b, self.cuadro, alfa.map_or(1.0, |o| o.texto_nuevo));
        [Some(f.into_geometry()), antes, ahora, logo].into_iter().flatten().collect()
    }
}

/// Dos cuadros con el mismo fondo: los dos negros, o la misma clase de cuadro
/// con la misma lámina (o ninguna).
pub fn mismo_fondo(a: &Cuadro, b: &Cuadro, fondo: Fondo) -> bool {
    std::mem::discriminant(a) == std::mem::discriminant(b)
        && lamina_de(a, fondo).map(|l| l.id) == lamina_de(b, fondo).map(|l| l.id)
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

fn con(c: Color, a: f32) -> Color {
    Color { a: c.a * a, ..c }
}

fn capa(
    f: &mut canvas::Frame,
    c: &Cuadro,
    l: &Lienzo,
    alfa: f32,
    alfa_texto: f32,
    fondo_tambien: bool,
    logo: Option<&Logo>,
) {
    let (fondo, tinta) = colores(l.fondo);
    let tam = f.size();
    let (w, h) = (tam.width, tam.height);
    if let Cuadro::Negro = c {
        return f.fill_rectangle(Point::ORIGIN, tam, con(Color::BLACK, alfa));
    }
    if fondo_tambien {
        f.fill_rectangle(Point::ORIGIN, tam, con(fondo, alfa));
        let foto = l.fotos.iter().find(|f| l.fondo == Fondo::Propio(Propio::Foto(f.huella)));
        if let Some(img) = foto.and_then(|f| f.imagen(!l.ventana)) {
            f.draw_image(Rectangle::new(Point::ORIGIN, tam), canvas::Image::new(img.clone()).opacity(alfa));
        }
        // En una pantalla más angosta que 5:4 no hay lugar para la lámina.
        let lamina =
            if versebeam_core::maqueta::lamina_cabe(w, h) { l.laminas.de(c, l.fondo, !l.ventana) } else { None };
        if let Some((img, aspecto)) = lamina {
            // A la altura de la pantalla, pegada a la derecha: el fundido ya viene en la imagen.
            let ancho = aspecto * h;
            let caja = Rectangle::new(Point::new(w - ancho, 0.0), Size::new(ancho, h));
            f.draw_image(caja, canvas::Image::new(img.clone()).opacity(alfa));
        } else if let Some(liso) = l.laminas.liso(l.fondo, !l.ventana) {
            f.draw_image(Rectangle::new(Point::ORIGIN, tam), canvas::Image::new(liso.clone()).opacity(alfa));
        }
    }
    let a = alfa * alfa_texto;
    match c {
        Cuadro::Negro => {}
        Cuadro::Diapositiva(d) => {
            let s = w / d.ancho as f32;
            for d in [Some(d), d.otra.as_deref()].into_iter().flatten() {
                for (i, x) in d.lineas.iter().enumerate() {
                    // En un renglón con marcas, lo marcado va en su propia capa.
                    let pedazos = match d.marcas.iter().find(|m| m.renglon == i) {
                        Some(m) => [Some(&m.antes), Some(&m.despues)],
                        None => [Some(x), None],
                    };
                    for x in pedazos.into_iter().flatten().filter(|x| !x.texto.is_empty()) {
                        f.fill_text(texto(x, d.tam, d.alto_linea, SERIF, s, con(tinta, a)));
                    }
                }
                f.fill_text(texto(&d.cita, d.cita_tam, d.cita_alto_linea, SANS_SEMI, s, con(tinta, a)));
                for b in &d.biblia {
                    f.fill_text(texto(b, d.biblia_tam, d.cita_alto_linea, SANS, s, con(tinta, a)));
                }
            }
        }
        Cuadro::Portada(i) => {
            let (izq, der, _, _) = Estilo::default().caja(w, h, l.fondo.lamina());
            let ancho = der - izq;
            let tam_ciudad = versebeam_core::maqueta::tam_ciudad(w, h);
            let base = h * 0.9;
            f.fill_text(canvas::Text {
                content: i.ciudad.clone(),
                position: Point::new(izq, base),
                size: Pixels(tam_ciudad),
                line_height: LineHeight::Relative(1.25),
                font: SANS,
                color: con(tinta, a * 0.8),
                align_y: Vertical::Bottom,
                shaping: Shaping::Advanced,
                ..canvas::Text::default()
            });
            // El nombre ya viene medido para el proyector; acá se escala.
            let Some((_, p)) = l.portadas.iter().find(|(c, _)| c.0 == i.nombre) else { return };
            let s = w / p.ancho as f32;
            for x in &p.nombre {
                f.fill_text(texto(x, p.tam_nombre, p.alto_nombre, SERIF_SEMI, s, con(tinta, a)));
            }
            if let Some(logo) = logo {
                let alto = h * versebeam_core::maqueta::LOGO_PORTADA;
                let ancho_logo = (alto * logo.ancho as f32 / logo.alto.max(1) as f32).min(ancho * 0.6);
                let alto = ancho_logo * logo.alto as f32 / logo.ancho.max(1) as f32;
                let pie = p.pie_logo * s;
                let caja = Rectangle::new(Point::new(izq, pie - alto), Size::new(ancho_logo, alto));
                dibujar_logo(f, logo, caja, l.fondo, a);
            }
        }
    }
}

/// El amarillo del resaltador, como imagen: iced pinta las imágenes encima de
/// las formas, y un degradado o una foto taparía un rectángulo.
/// Del tamaño de un renglón: si se estira mucho, tiny-skia la corre de lugar.
static AMARILLO: std::sync::LazyLock<iced::widget::image::Handle> = std::sync::LazyLock::new(|| {
    iced::widget::image::Handle::from_rgba(1024, 128, p::MARCA.into_rgba8().repeat(1024 * 128))
});

/// Las palabras marcadas, sobre el resaltador. Van en su propia capa: sus
/// letras son de otro color y no se dibujan con el resto del renglón.
fn marcas(r: &Renderer, b: Rectangle, c: &Cuadro, alfa: f32) -> Option<canvas::Geometry> {
    let Cuadro::Diapositiva(d) = c else { return None };
    if d.marcas.is_empty() {
        return None;
    }
    let mut f = canvas::Frame::new(r, b.size());
    let s = b.width / d.ancho as f32;
    for m in &d.marcas {
        let x = &m.marcado;
        let aire = d.tam * 0.12;
        let alto = d.tam * 1.2;
        let caja = Rectangle::new(
            Point::new((x.x - aire) * s, (x.y + (d.alto_linea - alto) / 2.0) * s),
            Size::new((x.ancho + 2.0 * aire) * s, alto * s),
        );
        f.draw_image(caja, canvas::Image::new(AMARILLO.clone()).opacity(alfa));
        f.fill_text(texto(x, d.tam, d.alto_linea, SERIF, s, con(p::SOBRE_CLARO, alfa)));
    }
    Some(f.into_geometry())
}

/// El logo chico arriba a la derecha, donde el texto nunca llega. Va en su
/// propia capa: en un mismo cuadro las imágenes se pintan después de los
/// trazos y la lámina taparía la placa.
fn esquina(
    r: &Renderer,
    b: Rectangle,
    c: &Cuadro,
    l: &Lienzo,
    alfa: f32,
    logo: Option<&Logo>,
    esquina: bool,
) -> Option<canvas::Geometry> {
    let (Cuadro::Diapositiva(d), true, Some(logo)) = (c, esquina, logo) else { return None };
    // Con dos versiones el texto llega hasta esa esquina.
    if d.otra.is_some() {
        return None;
    }
    let mut f = canvas::Frame::new(r, b.size());
    let (w, h) = (b.width, b.height);
    let alto = h * 0.065;
    let ancho = (alto * logo.ancho as f32 / logo.alto.max(1) as f32).min(w * 0.12);
    let alto = ancho * logo.alto as f32 / logo.ancho.max(1) as f32;
    let caja = Rectangle::new(Point::new(w - w * 0.03 - ancho, h * 0.045), Size::new(ancho, alto));
    dibujar_logo(&mut f, logo, caja, l.fondo, alfa);
    Some(f.into_geometry())
}

/// El logo tal cual, sin recolorear ni recortar. Si no se vería sobre el
/// fondo (oscuro sobre oscuro o claro sobre claro), lleva una placa detrás.
fn dibujar_logo(f: &mut canvas::Frame, logo: &Logo, caja: Rectangle, fondo: Fondo, a: f32) {
    if let Some(placa) = logo.placa(extremos(fondo)) {
        let m = caja.height * crate::imagen::MARGEN_PLACA;
        let marco =
            Rectangle::new(Point::new(caja.x - m, caja.y - m), Size::new(caja.width + 2.0 * m, caja.height + 2.0 * m));
        f.draw_image(marco, canvas::Image::new(placa.clone()).opacity(a));
    }
    f.draw_image(caja, canvas::Image::new(logo.imagen.clone()).opacity(a));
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

// ─────────────────────────────── Panel ───────────────────────────────

/// El panel del operador.
pub fn panel(app: &App) -> Element<'_, Msj> {
    if let Some(g) = &app.guia {
        return crate::vista_guia::guia(app, g);
    }
    let e = &app.estado;
    // Sin presentar y sin nada que seguir, la derecha no tiene qué mostrar: no está.
    let derecha = e.presentando()
        || e.pantallas.duplicadas
        || e.listo.is_some()
        || !e.lista.is_empty()
        || !e.mostrados.is_empty()
        || matches!(e.lectura, Lectura::Opciones(_) | Lectura::Frases(_));
    let cuerpo = if derecha {
        row![pagina(app), linea(false), monitor(app)].height(Fill)
    } else {
        row![pagina(app)].height(Fill)
    };
    let base = container(column![barra(app), linea(true), cuerpo]).style(fondo(p::FONDO));
    let modal: Option<Element<Msj>> = match e.confirmar {
        Some(c) => Some(confirmacion(c)),
        None => e.editar_iglesia.then(|| ajustes(app)),
    };
    match modal {
        None => match app.menu_fondo {
            Some(i) => stack![base, fondos(app, i)].into(),
            None => base.into(),
        },
        Some(m) => {
            // En Ajustes, parte del margen derecho es de la barra de desplazamiento.
            let derecha = if e.editar_iglesia { 28.0 - MARGEN_BARRA } else { 28.0 };
            let hoja = container(m).padding(iced::Padding { top: 28.0, right: derecha, bottom: 28.0, left: 28.0 });
            let hoja = hoja.max_width(580).style(|_| container::Style {
                background: Some(Background::Color(p::PAGINA)),
                border: Border { color: p::LINEA, width: 1.0, radius: 10.0.into() },
                ..container::Style::default()
            });
            stack![base, opaque(center(hoja).style(fondo(Color { a: 0.7, ..Color::BLACK })))].into()
        }
    }
}

/// Arriba: el buscador y lo que se toca de vez en cuando.
fn barra(app: &App) -> Element<'_, Msj> {
    let e = &app.estado;
    let m = |m: Mensaje| Some(Msj::Estado(m));
    let campo = text_input(t("buscar.ayuda"), &e.consulta)
        .id(BUSCAR)
        .on_input(|s| Msj::Estado(Mensaje::Escribir(s)))
        .size(17)
        .padding(0)
        .font(SANS)
        .style(|_, _| text_input::Style {
            background: Background::Color(Color::TRANSPARENT),
            border: Border::default(),
            icon: p::TENUE,
            placeholder: Color { a: 0.75, ..p::TENUE },
            value: p::TINTA,
            selection: Color { a: 0.35, ..p::CELESTE },
        });
    let lectura = match &e.lectura {
        Lectura::Pasaje(pa) => pa.titulo(),
        Lectura::Vacia if e.biblia.total_versiculos() == 0 => t("biblia.cargando").to_owned(),
        _ => String::new(),
    };
    let caja = container(
        row![icono("search", 18.0, p::TENUE), campo.width(Fill), text(lectura).size(14).color(p::TENUE)]
            .spacing(10)
            .align_y(Center),
    )
    .padding([0, 12])
    // 420 cuando hay lugar; en un panel angosto el buscador cede espacio al
    // aviso (4 a 3), para que no quede en una columna de una palabra.
    .width(Length::FillPortion(4))
    .max_width(420)
    .height(38)
    .center_y(38)
    .style(|_| container::Style {
        background: Some(Background::Color(p::CAMPO)),
        border: Border { color: p::CAMPO_BORDE, width: 1.0, radius: 7.0.into() },
        ..container::Style::default()
    });
    // Lo que no se pudo hacer, al lado del buscador. Con el formulario de la
    // portada abierto el aviso va dentro de él: acá quedaría detrás del velo.
    let problema = match (&e.aviso, &e.lectura) {
        (Some(_), _) if e.editar_iglesia => String::new(),
        (Some(a), _) => a.clone(),
        (_, Lectura::Problema(t)) => t.clone(),
        _ => String::new(),
    };
    let presentar = if e.presentando() {
        boton(None, Some(t("presentar.terminar")), None, Tipo::Rojo, m(Mensaje::Presentar))
    } else {
        boton(None, Some(t("presentar")), Some("F5"), Tipo::Primario, m(Mensaje::Presentar))
    };
    let portada = mouse_area(boton(Some("church"), Some(t("portada")), None, Tipo::Plano, m(Mensaje::Portada)))
        .on_right_press(Msj::Estado(Mensaje::EditarIglesia));
    let fondo_boton = button(
        container(
            row![
                icono("image", 18.0, p::TINTA),
                text(t("fondo")).size(15),
                text(nombre_fondo(e.fondo)).size(15).color(p::TENUE)
            ]
            .spacing(8)
            .align_y(Center),
        )
        .center_y(Fill),
    )
    .height(38)
    .padding([0, 11])
    .on_press(Msj::MenuFondo)
    .style(estilo(Tipo::Plano, true));
    let letra = row![
        container(text(t("letra")).size(15)).padding([0, 6]),
        boton(Some("minus"), None, None, Tipo::Plano, m(Mensaje::Letra(-1))),
        boton(Some("plus"), None, None, Tipo::Plano, m(Mensaje::Letra(1))),
    ]
    .align_y(Center);
    // Lo que no se pudo hacer; si no hay nada, lo que se puede deshacer o una
    // versión nueva lista.
    let oferta = match (e.se_puede_deshacer(), e.aviso_novedad()) {
        _ if !problema.is_empty() => None,
        (Some(vacia), _) => {
            let dice = if vacia { t("lista.vaciada") } else { t("lista.quitada") };
            Some((dice.to_owned(), t("deshacer"), Mensaje::DeshacerLista))
        }
        (None, Some(v)) => Some((tf("version.lista", &[&v]), t("version.actualizar"), Mensaje::Actualizar)),
        (None, None) => None,
    };
    let medio: Element<Msj> = match oferta {
        Some((dice, hacer, mensaje)) => row![
            text(dice).size(14).color(p::TENUE),
            boton(None, Some(hacer), None, Tipo::Plano, m(mensaje)),
            space().width(Fill)
        ]
        .width(Length::FillPortion(3))
        .spacing(2)
        .align_y(Center)
        .into(),
        // Renglones de 18 px justos: la barra mide píxeles enteros y la línea
        // que la cierra sale nítida.
        // Una palabra que no entra en el renglón se parte por letras.
        None => text(problema)
            .size(14)
            .line_height(LineHeight::Absolute(Pixels(18.0)))
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
            .color(p::AVISO)
            .width(Length::FillPortion(3))
            .into(),
    };
    let fila = row![
        caja,
        medio,
        portada,
        fondo_boton,
        letra,
        boton(Some("settings"), None, None, Tipo::Plano, m(Mensaje::EditarIglesia)),
        presentar,
    ]
    .spacing(6)
    .align_y(Center);
    // 60 de alto (38 de los botones más 11 arriba y abajo); un aviso de más
    // renglones la hace crecer, para que se lea entero.
    container(fila).padding([11, 16]).into()
}

fn nombre_fondo(f: Fondo) -> &'static str {
    match f {
        Fondo::Lamina => t("fondo.lamina"),
        Fondo::Oscuro => t("fondo.oscuro"),
        Fondo::Claro => t("fondo.claro"),
        Fondo::Propio(_) => t("fondo.propio"),
    }
}

/// Los fondos por su nombre, debajo de su botón: sale solo el que se elige.
/// Antes el botón pasaba por todos, y con ellos por el blanco.
fn fondos(app: &App, marcado: usize) -> Element<'_, Msj> {
    let filas = app.fondos().into_iter().enumerate().map(|(i, f)| {
        button(container(text(nombre_fondo(f)).size(15)).center_y(Fill))
            .height(38)
            .width(Fill)
            .padding([0, 12])
            .on_press(Msj::Estado(Mensaje::ElegirFondo(f)))
            .style(fila_estilo(i == marcado))
            .into()
    });
    let hoja = container(column(filas)).width(190).padding(6).style(|_| container::Style {
        background: Some(Background::Color(p::CAMPO)),
        border: Border { color: p::CAMPO_BORDE, width: 1.0, radius: 8.0.into() },
        ..container::Style::default()
    });
    // Un clic en cualquier otro lado los cierra.
    let lugar = container(opaque(hoja)).align_right(Fill).padding(Padding { top: 54.0, right: 262.0, ..Padding::ZERO });
    opaque(mouse_area(lugar.height(Fill)).on_press(Msj::MenuFondo))
}

/// La izquierda: el capítulo como una página de Biblia.
fn pagina(app: &App) -> Element<'_, Msj> {
    let e = &app.estado;
    let m = |m: Mensaje| Some(Msj::Estado(m));
    // El botón muestra el comienzo de un nombre largo: entero empujaba el
    // título y las flechas fuera de la página. Entero se lee en la
    // proyección y en el aviso al abrir la Biblia.
    let nombre = &e.biblia.nombre;
    let rotulo = if nombre.chars().count() > 20 {
        format!("{}…", nombre.chars().take(19).collect::<String>().trim_end())
    } else {
        nombre.clone()
    };
    // Con la página angosta (la ventana cerca de su mínimo), el botón de la
    // Biblia baja a su propio renglón: en la misma fila, un título largo
    // («1 Tesalonicenses 5») se partía en tres.
    let angosta = app.tam_panel.width - ancho_monitor(app.tam_panel) < 560.0;
    let cabeza = move |titulo: String| -> Element<'_, Msj> {
        let biblia = || boton(None, Some(&rotulo), None, Tipo::Tenue, m(Mensaje::CambiarBiblia));
        let mut fila = row![text(titulo).size(if angosta { 26 } else { 30 }).font(SERIF_SEMI).width(Fill)]
            .spacing(4)
            .align_y(Center);
        if !angosta {
            fila = fila.push(biblia());
        }
        let fila = fila
            .push(boton(Some("chevron-left"), None, None, Tipo::Tenue, m(Mensaje::Capitulo(-1))))
            .push(boton(Some("chevron-right"), None, None, Tipo::Tenue, m(Mensaje::Capitulo(1))));
        let relleno = Padding { top: 18.0, right: 24.0, bottom: 10.0, left: 44.0 };
        if angosta {
            // El texto del botón queda alineado con el título (el botón tiene
            // 11 px de margen propio).
            column![
                fila.padding(Padding { bottom: 0.0, ..relleno }),
                container(biblia()).padding(Padding { top: 0.0, right: 24.0, bottom: 6.0, left: 33.0 }),
            ]
            .into()
        } else {
            fila.padding(relleno).into()
        }
    };
    let Some((titulo, vs)) = e.capitulo_visible() else {
        // Una Biblia parcial sin el capítulo abierto: se dice, y queda el
        // botón para abrir otra.
        if let Some(titulo) = e.capitulo_que_falta() {
            let aviso = text(tf("biblia.sin_capitulo", &[&titulo])).size(15).color(p::TENUE);
            return hoja(column![cabeza(titulo), container(aviso).padding([12, 44])].into());
        }
        return hoja(center(text(t("biblia.cargando")).size(15).color(p::TENUE)).into());
    };
    let (libro, cap) = e.capitulo.unwrap_or_default();
    let listo = e.listo.filter(|p| p.libro == libro && p.capitulo == cap);
    // Con la portada al aire el versículo no se ve: no se marca en rojo. En
    // negro sí, porque es al que se vuelve.
    let vivo = e
        .vivo()
        .filter(|v| v.pasaje.libro == libro && v.pasaje.capitulo == cap && e.portada().is_none())
        .map(|v| v.versiculo);
    let filas = vs.iter().enumerate().filter(|(_, t)| !t.is_empty()).map(|(i, t)| {
        let n = i as u16 + 1;
        let elegido = listo.is_some_and(|p| (p.desde..=p.hasta).contains(&n));
        let numero = container(
            text(n)
                .size(13)
                .font(SANS_SEMI)
                .line_height(LineHeight::Absolute(Pixels(25.0)))
                .color(if vivo == Some(n) { p::VIVO } else { p::TENUE }),
        )
        .width(32)
        .padding(Padding { right: 11.0, ..Padding::ZERO })
        .align_x(Horizontal::Right);
        let cuerpo = text(t.to_string()).size(17).font(SERIF).line_height(1.5).width(Fill);
        let b = button(row![numero, cuerpo])
            .padding(Padding { top: 6.0, right: 10.0, bottom: 6.0, left: 0.0 })
            .width(Fill)
            .on_press(Msj::Clic((libro, cap), n))
            .style(move |_, s| button::Style {
                background: match (elegido, s) {
                    (true, _) => Some(Background::Color(p::ELEGIDO)),
                    (_, button::Status::Hovered | button::Status::Pressed) => Some(Background::Color(p::ENCIMA)),
                    _ => None,
                },
                text_color: p::TINTA,
                border: Border { radius: 6.0.into(), ..Border::default() },
                ..button::Style::default()
            });
        container(b).id(fila_id(n)).into()
    });
    let barra = scrollable::Scrollbar::new().width(6).scroller_width(6).margin(4);
    let lista = scrollable(column(filas).padding(Padding { top: 0.0, right: 34.0, bottom: 24.0, left: 20.0 }))
        .id(LISTA)
        .direction(scrollable::Direction::Vertical(barra))
        .height(Fill)
        .style(|t, s| {
            let mut e = scrollable::default(t, s);
            e.vertical_rail.background = None;
            e.vertical_rail.scroller.background = Background::Color(p::LINEA);
            e
        });
    hoja(column![cabeza(titulo), lista, pie(app)].into())
}

/// Un nombre en a lo sumo `max` letras.
fn corto(nombre: &str, max: usize) -> String {
    if nombre.chars().count() <= max {
        return nombre.to_owned();
    }
    format!("{}…", nombre.chars().take(max - 1).collect::<String>().trim_end())
}

/// Al pie de la página: lo que se prepara antes del culto.
fn pie(app: &App) -> Element<'_, Msj> {
    let e = &app.estado;
    let m = |m: Mensaje| Some(Msj::Estado(m));
    let mut fila = row![boton(Some("list"), Some(t("lista.pegar")), None, Tipo::Tenue, Some(Msj::Pegar))]
        .spacing(4)
        .align_y(Center);
    fila = match &e.segunda {
        None => {
            fila.push(boton(Some("columns"), Some(t("segunda.abrir")), None, Tipo::Tenue, m(Mensaje::AbrirSegunda)))
        }
        Some(b) => {
            let tipo = if e.doble { Tipo::Borde } else { Tipo::Tenue };
            fila.push(boton(Some("columns"), Some(&corto(&b.nombre, 22)), Some("Ctrl D"), tipo, m(Mensaje::Doble)))
                .push(boton(Some("swap"), None, Some("Ctrl B"), Tipo::Tenue, m(Mensaje::Intercambiar)))
                .push(boton(Some("x"), None, None, Tipo::Tenue, m(Mensaje::QuitarSegunda)))
        }
    };
    let tenue = |s: String| {
        container(text(s).size(15).color(p::TENUE).wrapping(iced::widget::text::Wrapping::None)).width(Fill).clip(true)
    };
    let fila = match &app.voz {
        Voz::Apagada => fila.push(boton(Some("mic"), Some(t("voz.escuchar")), None, Tipo::Tenue, Some(Msj::Microfono))),
        // Antes de bajar nada, pregunta.
        Voz::Pregunta => row![
            tenue(t("voz.pregunta").to_owned()),
            boton(None, Some(t("voz.bajar")), None, Tipo::Primario, Some(Msj::BajarVoz(true))),
            boton(None, Some(t("cancelar")), None, Tipo::Tenue, Some(Msj::BajarVoz(false))),
        ]
        .spacing(4),
        Voz::Bajando(p) => fila.push(tenue(tf("voz.bajando", &[p]))).spacing(12),
        // Lo que se va oyendo, a la vista: el operador sabe si la app
        // entiende. Se ve el final, que es lo que se acaba de decir.
        Voz::Escuchando(oido) => {
            let n = oido.chars().count().saturating_sub(30);
            let dice: String = oido.chars().skip(n).collect();
            let dice = if dice.is_empty() { t("voz.escuchando").to_owned() } else { dice };
            fila.push(boton(Some("mic"), None, None, Tipo::Primario, Some(Msj::Microfono)))
                .push(Space::new().width(8))
                .push(tenue(dice))
        }
    };
    let fila = fila.align_y(Center);
    column![linea(true), container(fila).padding(Padding { top: 8.0, right: 24.0, bottom: 8.0, left: 33.0 })].into()
}

fn hoja(contenido: Element<'_, Msj>) -> Element<'_, Msj> {
    // Renglones de lectura cómoda aunque la página tenga todo el ancho.
    container(container(contenido).max_width(860).height(Fill))
        .center_x(Fill)
        .height(Fill)
        .style(fondo(p::PAGINA))
        .into()
}

/// Ancho de la columna de la derecha (como la referencia: 548 en 1366, 760 en 1920).
pub fn ancho_monitor(panel: Size) -> f32 {
    if panel.width > 1500.0 { 760.0 } else { 548.0 }
}

/// Cuánto se achican los dos monitores para que en una ventana baja «Mandar»
/// quede entero, aun con un aviso de tres renglones en la barra.
fn escala_monitor(panel: Size) -> f32 {
    let interior = ancho_monitor(panel) - 36.0;
    // Barra con aviso, márgenes, cabeza, botones y separaciones.
    let fijo = 77.0 + 32.0 + 24.0 + 38.0 + 61.0;
    ((panel.height - fijo) / ((interior + ancho_sigue(interior)) * 9.0 / 16.0)).clamp(0.4, 1.0)
}

fn ancho_sigue(interior: f32) -> f32 {
    if interior > 600.0 { 430.0 } else { 316.0 }
}

/// La derecha: lo que ve la iglesia y lo que sigue.
fn monitor(app: &App) -> Element<'_, Msj> {
    let e = &app.estado;
    let m = |m: Mensaje| Some(Msj::Estado(m));
    let ancho = ancho_monitor(app.tam_panel);
    let interior = ancho - 36.0;
    let (cuadro, anterior) = e.proyeccion();
    let desconectado = e.proyector_desconectado();
    let pa = &e.pantallas;

    // La cabeza: qué está pasando, en una línea.
    let mut cabeza = row![].spacing(8).align_y(Center).height(24);
    let detalle = |t: String| text(t).size(15).color(p::TENUE);
    if !e.presentando() || pa.duplicadas {
        if pa.duplicadas {
            cabeza = cabeza.push(text(t("pantallas.duplicadas")).size(15).font(SANS_SEMI).color(p::AVISO));
            cabeza = cabeza.push(space().width(Fill));
            cabeza = cabeza.push(boton(None, Some(t("pantallas.extender")), None, Tipo::Borde, m(Mensaje::Extender)));
        } else {
            cabeza = cabeza.push(text(t("monitor.sin_presentar")).size(15).font(SANS_SEMI).color(p::TENUE));
        }
    } else if desconectado {
        cabeza = cabeza.push(text(t("monitor.sin_proyector")).size(15).font(SANS_SEMI).color(p::AVISO));
        cabeza = cabeza.push(detalle(cita_en_vivo(e).unwrap_or_default()));
    } else {
        // En negro el punto es gris: la iglesia no ve nada, pero se sigue presentando.
        let punto = if e.negro() { p::TENUE } else { p::VIVO };
        cabeza = cabeza.push(container(Space::new().width(9).height(9)).style(move |_| container::Style {
            background: Some(Background::Color(punto)),
            border: Border { radius: 5.0.into(), ..Border::default() },
            ..Default::default()
        }));
        let (rotulo, que) = match cuadro {
            Cuadro::Diapositiva(d) => (t("monitor.en_vivo"), d.cita.texto.clone()),
            Cuadro::Portada(_) => (t("monitor.en_vivo"), t("portada").to_owned()),
            // A qué vuelve «Mostrar»: la portada, si es lo que estaba.
            Cuadro::Negro if e.portada().is_some() => (t("negro"), t("portada").to_owned()),
            Cuadro::Negro => (t("negro"), cita_en_vivo(e).unwrap_or_default()),
        };
        cabeza = cabeza.push(text(rotulo).size(15).font(SANS_SEMI));
        cabeza = cabeza.push(detalle(que));
        // Con el formulario de la portada abierto, Esc lo cierra: no se promete
        // que vuelve la proyección.
        if e.superpuesta() && !e.editar_iglesia {
            cabeza = cabeza.push(space().width(Fill));
            cabeza = cabeza.push(detalle(t("monitor.tapa_el_panel").to_owned()));
        }
    }
    // Varias pantallas para proyectar: se elige cuál.
    let otras: Vec<_> = pa.lista.iter().filter(|s| Some(s.id) != pa.panel).collect();
    if otras.len() > 1 {
        cabeza = cabeza.push(space().width(Fill));
        let destino = e.destino().map(|d| d.id).or(e.elegida);
        for (i, s) in otras.iter().enumerate() {
            let tipo = if destino == Some(s.id) { Tipo::Borde } else { Tipo::Tenue };
            cabeza = cabeza.push(boton(
                Some("projector"),
                Some(&tf("pantalla.n", &[&(i + 2)])),
                None,
                tipo,
                m(Mensaje::ElegirPantalla(s.id)),
            ));
        }
    }

    // Sin nada al aire no hay monitor: solo la línea de arriba.
    let ve_algo = e.presentando() && !desconectado;
    let mut col = column![cabeza].spacing(12);
    // Sin proyector se sigue viendo lo que estaba al aire: vuelve al reconectar.
    let atenuado = e.negro() && app.ultimo.is_some();
    let (cuadro, anterior) = match (&app.ultimo, atenuado) {
        (Some(u), true) => (u, None),
        _ => (cuadro, anterior),
    };
    if e.presentando() {
        col = col.push(pantalla(
            e,
            Some(Lienzo {
                cuadro,
                anterior,
                fondo: e.fondo,
                logo: app.logo_vivo.as_ref(),
                laminas: &app.laminas,
                fotos: &app.fotos,
                portadas: &app.portadas,
                ventana: false,
                esquina: app.esquina_vivo,
                logo_anterior: app.logo_antes.as_ref(),
                esquina_anterior: app.esquina_antes,
                atenuado,
                tocable: ve_algo && !atenuado,
            }),
            interior,
            escala_monitor(app.tam_panel),
        ));
    }

    if ve_algo {
        let hay_vivo = e.vivo().is_some();
        let negro = if e.negro() {
            boton_ancho(Some("eye"), Some(t("negro.mostrar")), Some("F8"), Tipo::Primario, m(Mensaje::Negro), Fill)
        } else {
            boton_ancho(Some("eye-off"), Some(t("negro")), Some("F8"), Tipo::Borde, m(Mensaje::Negro), Fill)
        };
        let ir = |d: Mensaje| hay_vivo.then_some(Msj::Estado(d));
        col = col.push(
            row![
                boton_ancho(Some("chevron-left"), Some(t("anterior")), None, Tipo::Borde, ir(Mensaje::Anterior), Fill),
                boton_ancho(
                    Some("chevron-right"),
                    Some(t("siguiente")),
                    None,
                    Tipo::Borde,
                    ir(Mensaje::Siguiente),
                    Fill
                ),
                negro,
            ]
            .spacing(8),
        );
    }
    if let Some(s) = sigue(app, interior) {
        col = if ve_algo {
            col.push(column![linea(true), s].spacing(18).padding(Padding { top: 6.0, ..Padding::ZERO }))
        } else {
            col.push(s)
        };
    }
    container(col).padding([16, 18]).width(ancho).height(Fill).into()
}

/// «Sigue»: lo que sale con Enter. Si no hay nada, esta zona no está.
fn sigue(app: &App, interior: f32) -> Option<Element<'_, Msj>> {
    let e = &app.estado;
    let chico = ancho_sigue(interior) * escala_monitor(app.tam_panel);
    if let Lectura::Opciones(v) | Lectura::Frases(v) = &e.lectura {
        let frases = matches!(e.lectura, Lectura::Frases(_));
        // Una fila por lectura: la cita y cómo empieza el versículo.
        let mut filas = column![].spacing(0);
        if frases {
            filas = filas.push(container(text(t("buscar.elegir")).size(14).color(p::TENUE)).padding(Padding {
                left: 10.0,
                bottom: 6.0,
                ..Padding::ZERO
            }));
        }
        for (i, pa) in v.iter().enumerate() {
            let comienzo: String = e
                .biblia
                .versiculo(pa.libro, pa.capitulo, pa.desde)
                .unwrap_or_default()
                .split_whitespace()
                .take(if frases { 16 } else { 7 })
                .collect::<Vec<_>>()
                .join(" ");
            let fila = button(
                container(
                    row![
                        text(pa.titulo()).size(17).font(SANS_SEMI),
                        container(
                            text(format!("{comienzo}…"))
                                .size(15)
                                .color(p::TENUE)
                                .wrapping(iced::widget::text::Wrapping::None)
                        )
                        .width(Fill)
                        .clip(true),
                    ]
                    .spacing(14)
                    .align_y(Center),
                )
                .center_y(Fill),
            )
            .height(if frases { 44 } else { 56 })
            .width(Fill)
            .padding([0, 10])
            .on_press(Msj::Estado(Mensaje::ElegirOpcion(i)))
            .style(fila_estilo(frases && i == e.marcado));
            filas = filas.push(fila);
        }
        return Some(desplazable(filas.into()));
    }
    let Some(pa) = e.listo else { return lista(app) };
    let lienzo = app.listo.as_ref().map(|c| Lienzo {
        cuadro: c,
        anterior: None,
        fondo: e.fondo,
        logo: app.logo.as_ref(),
        laminas: &app.laminas,
        fotos: &app.fotos,
        portadas: &[],
        ventana: false,
        esquina: e.logo_en_esquina,
        logo_anterior: app.logo.as_ref(),
        esquina_anterior: e.logo_en_esquina,
        atenuado: false,
        tocable: false,
    });
    let titulo = text(pa.titulo()).size(24).font(SERIF_SEMI).line_height(1.2);
    if !e.presentando() {
        // Sin presentar, lo que sigue se ve grande; «Presentar» está arriba.
        return Some(
            column![
                column![text(t("sigue")).size(15).color(p::TENUE), titulo].spacing(2),
                pantalla(e, lienzo, interior, 1.0)
            ]
            .spacing(12)
            .into(),
        );
    }
    let accion = boton_ancho(
        None,
        Some(t("sigue.mandar")),
        Some("Enter"),
        Tipo::Primario,
        Some(Msj::Estado(Mensaje::Enter)),
        Fill,
    );
    let alto = chico * 9.0 / 16.0;
    let info = column![column![text(t("sigue")).size(15).color(p::TENUE), titulo].spacing(2), accion]
        .spacing(14)
        .height(alto)
        .width(Fill);
    Some(row![pantalla(e, lienzo, chico, 1.0), info].spacing(16).into())
}

/// Una fila elegida va sobre gris; las demás, solo bajo el puntero.
fn fila_estilo(elegida: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |t, s| {
        let e = estilo(Tipo::Plano, true)(t, s);
        if elegida { button::Style { background: Some(Background::Color(p::ELEGIDO)), ..e } } else { e }
    }
}

fn desplazable(contenido: Element<'_, Msj>) -> Element<'_, Msj> {
    let barra = scrollable::Scrollbar::new().width(6).scroller_width(6).margin(0);
    scrollable(container(contenido).padding(Padding { right: 12.0, ..Padding::ZERO }))
        .direction(scrollable::Direction::Vertical(barra))
        .style(|t, s| {
            let mut e = scrollable::default(t, s);
            e.vertical_rail.background = None;
            e.vertical_rail.scroller.background = Background::Color(p::LINEA);
            e
        })
        .into()
}

/// Sin nada listo: los versículos del sermón y los que ya se mostraron. Un
/// clic deja el versículo listo; sale con Enter.
fn lista(app: &App) -> Option<Element<'_, Msj>> {
    let e = &app.estado;
    // El que está al aire no es «ya mostrado» (tampoco debajo de la portada).
    let ahora = e.vivo().map(|v| v.pasaje);
    let mostrados: Vec<_> = e.mostrados.iter().rev().filter(|p| Some(**p) != ahora).collect();
    if e.lista.is_empty() && mostrados.is_empty() {
        return None;
    }
    let titulo = |t: &'static str| text(t).size(15).color(p::TENUE).width(Fill);
    let fila = |pa: versebeam_core::cita::Pasaje, elegida: bool, tinta: Color| {
        button(container(text(pa.titulo()).size(16).color(tinta)).center_y(Fill))
            .height(34)
            .width(Fill)
            .padding([0, 10])
            .on_press(Msj::Estado(Mensaje::Preparar(pa)))
            .style(fila_estilo(elegida))
    };
    let mut col = column![].spacing(0);
    if !e.lista.is_empty() {
        col = col.push(
            // «Vaciar» al lado del título, lejos de las × de cada cita.
            row![
                titulo(t("lista")).width(Length::Shrink),
                boton(None, Some(t("lista.vaciar")), None, Tipo::Tenue, Some(Msj::Estado(Mensaje::VaciarLista)))
            ]
            .spacing(8)
            .align_y(Center),
        );
        for (i, pa) in e.lista.iter().enumerate() {
            // Lo ya mostrado queda tenue: se ve por dónde va el sermón.
            let tinta = if e.mostrados.contains(pa) { p::TENUE } else { p::TINTA };
            let quitar = boton(Some("x"), None, None, Tipo::Tenue, Some(Msj::Estado(Mensaje::QuitarDeLista(i))));
            col = col.push(row![fila(*pa, e.en_lista == Some(i), tinta), quitar].align_y(Center));
        }
    }
    // Sin lista, lo mostrado ocupa su lugar; lo último, arriba.
    if e.lista.is_empty() {
        col = col.push(container(titulo(t("lista.mostrados"))).height(38).center_y(38));
        for pa in mostrados {
            col = col.push(fila(*pa, false, p::TINTA));
        }
    }
    Some(desplazable(col.into()))
}

/// Un monitor: la proyección dibujada chica, con la forma de la pantalla.
/// `escala` achica el alto; el ancho del marco queda.
pub(crate) fn pantalla<'a>(e: &Estado, lienzo: Option<Lienzo<'a>>, ancho: f32, escala: f32) -> Element<'a, Msj> {
    let (w, h) = e.resolucion();
    let alto_marco = ancho * escala * 9.0 / 16.0;
    // Una pantalla 4:3 se ve 4:3, dentro del mismo marco.
    let alto = (ancho * h as f32 / w as f32).min(alto_marco);
    let ancho_dibujo = alto * w as f32 / h as f32;
    let dibujo: Element<Msj> = match lienzo {
        Some(l) => canvas::Canvas::new(l).width(ancho_dibujo).height(alto).into(),
        None => Space::new().width(ancho_dibujo).height(alto).into(),
    };
    container(container(dibujo).style(fondo(p::NOCHE)))
        .width(ancho)
        .height(alto_marco)
        .center_x(ancho)
        .center_y(alto_marco)
        .style(|_| container::Style {
            background: Some(Background::Color(p::NOCHE)),
            border: Border { radius: 3.0.into(), ..Border::default() },
            ..Default::default()
        })
        .into()
}

fn confirmacion<'a>(c: Confirmacion) -> Element<'a, Msj> {
    let (pregunta, botones): (&str, Vec<(&str, Mensaje)>) = match c {
        Confirmacion::Terminar => (
            t("confirmar.terminar"),
            vec![(t("presentar.terminar"), Mensaje::Confirmar), (t("confirmar.seguir"), Mensaje::Cancelar)],
        ),
        Confirmacion::Cerrar => {
            (t("confirmar.cerrar"), vec![(t("cerrar"), Mensaje::Confirmar), (t("cancelar"), Mensaje::Cancelar)])
        }
        Confirmacion::Duplicadas => (
            t("confirmar.duplicadas"),
            vec![
                (t("confirmar.extender"), Mensaje::Extender),
                (t("confirmar.proyectar_igual"), Mensaje::Confirmar),
                (t("cancelar"), Mensaje::Cancelar),
            ],
        ),
    };
    let botones = botones.into_iter().enumerate().map(|(i, (t, m))| {
        let tipo = if i == 0 { Tipo::Primario } else { Tipo::Borde };
        boton(None, Some(t), None, tipo, Some(Msj::Estado(m)))
    });
    column![text(pregunta).size(18).line_height(1.45), row(botones).spacing(8)].spacing(22).into()
}

/// Un campo de Ajustes o de la guía.
pub(crate) fn campo<'a>(
    id: &'static str,
    ayuda: &'static str,
    valor: &str,
    f: impl Fn(String) -> Msj + 'a,
) -> text_input::TextInput<'a, Msj> {
    text_input(ayuda, valor).id(id).on_input(f).size(17).padding([9, 12]).style(|_, s| text_input::Style {
        background: Background::Color(p::CAMPO),
        border: Border {
            color: if matches!(s, text_input::Status::Focused { .. }) { p::CELESTE } else { p::CAMPO_BORDE },
            width: 1.0,
            radius: 7.0.into(),
        },
        icon: p::TENUE,
        placeholder: Color { a: 0.45, ..p::TENUE },
        value: p::TINTA,
        selection: Color { a: 0.35, ..p::CELESTE },
    })
}

/// Un color para elegir: un cuadrado con el borde celeste si es el elegido.
fn muestra_color<'a>(c: Rgb, elegido: bool) -> Element<'a, Msj> {
    button(Space::new())
        .width(34)
        .height(34)
        .on_press(Msj::ElegirColor(c))
        .style(move |_, s| button::Style {
            background: Some(Background::Color(rgb(c))),
            border: Border {
                color: match (elegido, s) {
                    (true, _) => p::CELESTE,
                    (_, button::Status::Hovered) => p::TENUE,
                    _ => p::CAMPO_BORDE,
                },
                width: if elegido { 2.0 } else { 1.0 },
                radius: 7.0.into(),
            },
            ..button::Style::default()
        })
        .into()
}

/// Los colores, el campo para escribir otro y el botón de la imagen.
pub(crate) fn elegir_propio(app: &App) -> Element<'_, Msj> {
    let elegido = match &app.borrador_fondo {
        Some(BorradorFondo::Color(c)) => Some(*c),
        _ => None,
    };
    let colores = color::MUESTRAS.into_iter().map(|c| muestra_color(c, elegido == Some(c)));
    let foto = matches!(app.borrador_fondo, Some(BorradorFondo::Foto(_)));
    let mut botones = row![
        boton(Some("image"), Some(t("fondo.imagen")), None, Tipo::Borde, Some(Msj::ElegirFoto)),
        campo("color", "#1a2b3c", &app.borrador_color, Msj::EscribirColor).width(110)
    ]
    .spacing(8)
    .align_y(Center);
    if app.borrador_fondo.is_some() {
        botones = botones.push(boton(Some("x"), Some(t("ajustes.quitar")), None, Tipo::Tenue, Some(Msj::QuitarFondo)));
    }
    let mut todo = column![row(colores).spacing(8), botones].spacing(10);
    // Un color del medio se corrige para que la letra se lea: se dice.
    let nota = match elegido {
        Some(c) if color::legible(c).0 != c => Some(t("fondo.corregido")),
        _ if foto => Some(t("fondo.foto_oscurecida")),
        _ => None,
    };
    if let Some(n) = nota {
        todo = todo.push(text(n).size(14).color(p::TENUE));
    }
    todo.into()
}

/// Cómo se ve un cuadro con el fondo que se está eligiendo.
pub(crate) fn previa<'a>(app: &'a App, c: &'a Cuadro, f: Fondo, ancho: f32) -> Element<'a, Msj> {
    let fotos = match &app.borrador_fondo {
        Some(BorradorFondo::Foto(f)) => std::slice::from_ref(f),
        _ => &app.fotos,
    };
    let portadas = app.portada_guia.as_ref().map_or(&[][..], |(_, p)| std::slice::from_ref(p));
    let lienzo = Lienzo {
        cuadro: c,
        anterior: None,
        fondo: f,
        logo: app.logo_previo.as_ref(),
        laminas: &app.laminas,
        fotos,
        portadas,
        ventana: false,
        esquina: app.borrador_esquina,
        logo_anterior: None,
        esquina_anterior: false,
        atenuado: false,
        tocable: false,
    };
    pantalla(&app.estado, Some(lienzo), ancho, 1.0)
}

fn fondo_propio(app: &App) -> Element<'_, Msj> {
    let mut c = column![text(t("ajustes.fondo_propio")).size(15).color(p::TENUE)].spacing(8);
    let muestra = app.borrador_fondo.as_ref().zip(app.muestra.as_ref());
    if let Some((b, m)) = muestra {
        c = c.push(previa(app, m, Fondo::Propio(b.propio()), 260.0));
    }
    c.push(elegir_propio(app)).into()
}

/// Ajustes: los datos de la iglesia y la Biblia.
fn ajustes(app: &App) -> Element<'_, Msj> {
    let etiqueta = |t: &'static str| text(t).size(15).color(p::TENUE);
    // Un nombre de archivo larguísimo ocuparía renglones y empujaría los
    // botones: se muestra en uno, acortado por el medio (se ve la extensión).
    let logo = match &app.logo_borrador {
        Some(r) => r.file_name().map_or(String::new(), |n| acortar_al_medio(&n.to_string_lossy(), 36)),
        None => t("ajustes.sin_logo").to_owned(),
    };
    let mut botones_logo =
        row![boton(Some("upload"), Some(t("ajustes.elegir")), None, Tipo::Borde, Some(Msj::ElegirLogo))].spacing(8);
    if app.logo_borrador.is_some() {
        botones_logo =
            botones_logo.push(boton(Some("x"), Some(t("ajustes.quitar")), None, Tipo::Tenue, Some(Msj::QuitarLogo)));
    }
    let mut cuerpo = column![
        text(t("ajustes")).size(26).font(SERIF_SEMI),
        column![
            etiqueta(t("ajustes.nombre")),
            campo(NOMBRE, t("ajustes.nombre_ejemplo"), &app.borrador.nombre, Msj::BorradorNombre)
                .on_submit(Msj::GuardarPortada)
        ]
        .spacing(6),
        column![
            etiqueta(t("ajustes.ciudad")),
            campo(CIUDAD, t("ajustes.ciudad_ejemplo"), &app.borrador.ciudad, Msj::BorradorCiudad)
                .on_submit(Msj::GuardarPortada)
        ]
        .spacing(6),
        // El nombre en su renglón, sin partirse: 36 letras entran aunque
        // sean todas anchas; si no, se recorta y no pisa nada.
        column![
            etiqueta(t("ajustes.logo")),
            container(text(logo).size(15).wrapping(iced::widget::text::Wrapping::None)).width(Fill).clip(true),
            botones_logo
        ]
        .spacing(8),
    ]
    .spacing(18);
    let casilla = |valor: bool, t: &'static str, f: fn(bool) -> Msj| {
        checkbox(valor).label(t).on_toggle(f).size(18).text_size(16).spacing(10).style(|_, s| {
            let marcada = matches!(
                s,
                checkbox::Status::Active { is_checked: true } | checkbox::Status::Hovered { is_checked: true }
            );
            checkbox::Style {
                background: Background::Color(if marcada { p::CELESTE } else { p::CAMPO }),
                icon_color: p::CAMPO,
                border: Border {
                    color: if marcada { p::CELESTE } else { p::CAMPO_BORDE },
                    width: 1.0,
                    radius: 4.0.into(),
                },
                text_color: Some(p::TINTA),
            }
        })
    };
    cuerpo = cuerpo
        .push(fondo_propio(app))
        .push(casilla(app.borrador_esquina, t("ajustes.logo_esquina"), Msj::BorradorEsquina))
        .push(casilla(app.borrador_novedades, t("ajustes.novedades"), Msj::BorradorNovedades))
        .push(
            row![
                boton(Some("download"), Some(t("ajustes.exportar")), None, Tipo::Tenue, Some(Msj::Exportar)),
                boton(Some("upload"), Some(t("ajustes.importar")), None, Tipo::Tenue, Some(Msj::Importar)),
                boton(Some("eye"), Some(t("ajustes.guia")), None, Tipo::Tenue, Some(Toque::Abrir.into())),
            ]
            .spacing(8),
        );
    // Lo que no dejó guardar (o por qué se abrió), arriba de los botones.
    if let Some(a) = &app.estado.aviso {
        cuerpo = cuerpo.push(
            text(a.clone())
                .size(15)
                .line_height(1.4)
                .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
                .color(p::AVISO),
        );
    }
    let botones = row![
        boton(None, Some(t("guardar")), None, Tipo::Primario, Some(Msj::GuardarPortada)),
        boton(None, Some(t("cancelar")), None, Tipo::Borde, Some(Msj::Estado(Mensaje::Cancelar)))
    ]
    .spacing(8);
    // Si no entra en el panel (avisos largos en 960×600), lo de arriba se
    // desplaza y Guardar y Cancelar quedan fijos abajo, a la vista. Se ancla
    // abajo: el aviso (lo último) queda a la vista; los campos, desplazando.
    // La barra va en el margen derecho propio (ver `panel`): no pisa nada.
    let alto = (app.tam_panel.height - 170.0).max(120.0);
    let margen_barra = iced::Padding { right: MARGEN_BARRA, ..iced::Padding::ZERO };
    let desplazable = iced::widget::scrollable(cuerpo.padding(margen_barra))
        .id(crate::app::AJUSTES)
        .height(iced::Length::Shrink)
        .anchor_bottom();
    column![container(desplazable).max_height(alto), botones].spacing(18).into()
}

/// Lo que la hoja de Ajustes le deja a la barra de desplazamiento a la derecha.
const MARGEN_BARRA: f32 = 14.0;

/// `texto` en a lo sumo `max` letras: el principio, «…» y el final.
fn acortar_al_medio(texto: &str, max: usize) -> String {
    let n = texto.chars().count();
    if n <= max {
        return texto.to_owned();
    }
    let fin = max / 3;
    let principio: String = texto.chars().take(max - fin - 1).collect();
    let final_: String = texto.chars().skip(n - fin).collect();
    format!("{principio}…{final_}")
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Tipo {
    /// Sin borde: las acciones de la barra.
    Plano,
    /// Sin borde y en gris: acciones secundarias.
    Tenue,
    Borde,
    /// La acción principal: fondo claro.
    Primario,
    /// Terminar la presentación.
    Rojo,
}

fn colores_boton(t: Tipo) -> (Option<Color>, Color) {
    match t {
        Tipo::Plano | Tipo::Borde => (None, p::TINTA),
        Tipo::Tenue => (None, p::TENUE),
        Tipo::Primario => (Some(p::TINTA), p::SOBRE_CLARO),
        Tipo::Rojo => (Some(p::ROJO), Color::WHITE),
    }
}

pub(crate) fn estilo(t: Tipo, activo: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, s| {
        let (fondo, tinta) = colores_boton(t);
        let encima = activo && matches!(s, button::Status::Hovered | button::Status::Pressed);
        let fondo = match (fondo, encima) {
            (Some(c), true) => Some(Color { a: 0.88, ..c }),
            (None, true) => Some(p::ENCIMA),
            (f, false) => f,
        };
        let alfa = if activo { 1.0 } else { 0.4 };
        button::Style {
            background: fondo.map(|c| Background::Color(con(c, alfa))),
            text_color: con(tinta, alfa),
            border: Border {
                color: if t == Tipo::Borde { p::LINEA } else { Color::TRANSPARENT },
                width: 1.0,
                radius: 7.0.into(),
            },
            ..button::Style::default()
        }
    }
}

/// Botón de 38 px: ícono, texto y tecla, todo opcional. Sin mensaje, queda apagado.
pub(crate) fn boton<'a>(
    icono_nombre: Option<&str>,
    t: Option<&str>,
    tecla: Option<&str>,
    tipo: Tipo,
    al_tocar: Option<Msj>,
) -> Element<'a, Msj> {
    let ancho = if t.is_none() { Length::Fixed(38.0) } else { Length::Shrink };
    boton_ancho(icono_nombre, t, tecla, tipo, al_tocar, ancho)
}

fn boton_ancho<'a>(
    icono_nombre: Option<&str>,
    t: Option<&str>,
    tecla: Option<&str>,
    tipo: Tipo,
    al_tocar: Option<Msj>,
    ancho: impl Into<Length>,
) -> Element<'a, Msj> {
    let activo = al_tocar.is_some();
    let (_, tinta) = colores_boton(tipo);
    let tinta = con(tinta, if activo { 1.0 } else { 0.4 });
    let fuerte = matches!(tipo, Tipo::Primario | Tipo::Rojo);
    let mut r = row![].spacing(8).align_y(Center);
    let solo_icono = t.is_none();
    // La flecha hacia adelante va después del texto, como se lee.
    let despues = icono_nombre == Some("chevron-right") && t.is_some();
    if let Some(n) = icono_nombre.filter(|_| !despues) {
        r = r.push(icono(n, 18.0, tinta));
    }
    if let Some(t) = t {
        r = r.push(text(t.to_owned()).size(15).font(if fuerte { SANS_SEMI } else { SANS }));
    }
    if despues {
        r = r.push(icono("chevron-right", 18.0, tinta));
    }
    let b = button(container(r).center_x(Fill).center_y(Fill))
        .height(38)
        .width(ancho)
        .padding([0, if solo_icono { 0 } else { 11 }])
        .on_press_maybe(al_tocar)
        .style(estilo(tipo, activo));
    // La tecla aparece al pasar el mouse, no pegada al botón.
    match tecla {
        Some(k) => tooltip(
            b,
            container(text(tf("tecla", &[&k])).size(13).color(p::TINTA)).padding([4, 8]).style(|_| container::Style {
                background: Some(Background::Color(p::CAMPO)),
                border: Border { color: p::CAMPO_BORDE, width: 1.0, radius: 5.0.into() },
                ..container::Style::default()
            }),
            tooltip::Position::Bottom,
        )
        .gap(6)
        .into(),
        None => b.into(),
    }
}

fn linea<'a>(horizontal: bool) -> Element<'a, Msj> {
    let (w, h) = if horizontal { (Fill, Length::Fixed(1.0)) } else { (Length::Fixed(1.0), Fill) };
    container(Space::new()).width(w).height(h).style(fondo(p::LINEA)).into()
}

pub(crate) fn fondo(c: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(c)),
        text_color: Some(p::TINTA),
        ..Default::default()
    }
}

pub fn fila_id(n: u16) -> iced::widget::Id {
    iced::widget::Id::from(format!("versiculo-{n}"))
}

/// Versículo desde el que se ve la página: dos antes de lo que sigue, así
/// queda a la vista con algo de contexto. Sin nada que siga, lo que está en vivo.
pub fn arriba_de_la_lista(e: &Estado) -> Option<u16> {
    let en_capitulo = |l, c| e.capitulo == Some((l, c));
    let objetivo = match (e.listo, e.vivo()) {
        (Some(p), _) if en_capitulo(p.libro, p.capitulo) => p.desde,
        (None, Some(v)) if en_capitulo(v.pasaje.libro, v.pasaje.capitulo) => v.versiculo,
        _ => return None,
    };
    Some(objetivo.saturating_sub(2).max(1))
}

/// «Juan 3:16»: el versículo en vivo, para decir a qué se vuelve.
fn cita_en_vivo(e: &Estado) -> Option<String> {
    let v = e.vivo()?;
    let p = versebeam_core::cita::Pasaje { desde: v.versiculo, hasta: v.versiculo, entero: false, ..v.pasaje };
    Some(p.titulo())
}

/// Mueve la página hasta el comienzo exacto de un versículo.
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
        if id == Some(&iced::widget::Id::new(LISTA)) {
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
                iced::widget::Id::new(LISTA),
                iced::widget::scrollable::AbsoluteOffset { x: None, y: Some((y - c).max(0.0)) },
            ))),
            _ => Outcome::None,
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use versebeam_core::estado::Estado;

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

    /// Pasar de versículo dentro del capítulo no vuelve a pintar la lámina;
    /// cambiar de capítulo con otra lámina, sí.
    #[test]
    fn vista_la_lamina_no_parpadea_en_el_mismo_capitulo() {
        let mut e = Estado::new(std::sync::Arc::new(versebeam_core::Biblia::rv1909()));
        let mut d = e.medidor().maquetar("a", "Juan 3:16", "RV", 1920, 1080, 0, true).remove(0);
        d.lugar = Some((42, 3));
        let mut d2 = d.clone();
        d2.cita.texto = "Juan 3:17".into();
        assert!(mismo_fondo(&Cuadro::Diapositiva(d.clone()), &Cuadro::Diapositiva(d2.clone()), Fondo::Lamina));
        d2.lugar = Some((39, 14));
        assert!(!mismo_fondo(&Cuadro::Diapositiva(d), &Cuadro::Diapositiva(d2), Fondo::Lamina));
    }

    /// Cada ícono que nombra la vista está en la tabla (si no, se dibuja vacío).
    #[test]
    fn vista_cada_icono_usado_existe() {
        let fuente = include_str!("vista.rs");
        let mut usados = Vec::new();
        for (pre, post) in [("boton(Some(\"", "\""), ("boton_ancho(Some(\"", "\""), ("icono(\"", "\"")] {
            for trozo in fuente.split(pre).skip(1) {
                if let Some(n) =
                    trozo.split(post).next().filter(|n| n.chars().all(|c| c.is_ascii_lowercase() || c == '-'))
                {
                    usados.push(n.to_owned());
                }
            }
        }
        usados.sort();
        usados.dedup();
        assert!(usados.len() > 5, "{usados:?}");
        let faltan: Vec<_> = usados.iter().filter(|n| icono_svg(n).is_empty()).collect();
        assert!(faltan.is_empty(), "íconos sin SVG: {faltan:?}");
    }
}
