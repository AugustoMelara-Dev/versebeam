//! Cómo se ven el panel y la proyección. Las medidas y colores están en DESIGN.md.

use crate::app::{App, BUSCAR, CIUDAD, LISTA, Logo, Msj, NOMBRE};
use crate::laminas::Laminas;
use iced::advanced::text::{Alignment as Alinear, LineHeight, Shaping};
use iced::alignment::{Horizontal, Vertical};
use iced::font::Weight;
use iced::widget::{
    Space, button, canvas, center, checkbox, column, container, image, mouse_area, opaque, row, scrollable, space,
    stack, svg, text, text_input, tooltip,
};
use iced::{
    Background, Border, Center, Color, Element, Fill, Font, Length, Padding, Pixels, Point, Rectangle, Renderer, Size,
    Theme, mouse,
};
use versebeam_core::textos::{t, tf};
use versebeam_core::{
    cita::Lectura,
    estado::{Confirmacion, Cuadro, Estado, Fondo, Mensaje, lamina_de},
    maqueta::{Estilo, Linea, Portada},
};

pub const SANS: Font = Font::with_name("Source Sans 3");
const SANS_SEMI: Font = Font { weight: Weight::Semibold, ..SANS };
const SERIF: Font = Font::with_name("Source Serif 4 Subhead");
const SERIF_SEMI: Font = Font { weight: Weight::Semibold, ..SERIF };

/// Colores del panel.
pub mod p {
    use iced::Color;
    const fn c(v: u32) -> Color {
        Color::from_rgb8((v >> 16) as u8, (v >> 8) as u8, v as u8)
    }
    pub const FONDO: Color = c(0x18181B);
    pub const PAGINA: Color = c(0x1F1F23);
    pub const LINEA: Color = c(0x2F2F35);
    pub const TINTA: Color = c(0xE4E4E7);
    pub const TENUE: Color = c(0xA1A1AA);
    pub const VIVO: Color = c(0xE8483F);
    pub const ELEGIDO: Color = c(0x34343A);
    pub const ENCIMA: Color = c(0x27272A);
    pub const CAMPO: Color = c(0x0B0B0D);
    pub const CAMPO_BORDE: Color = c(0x52525B);
    /// El celeste de la marca (los cuadritos de luz del ícono): foco y lo marcado.
    pub const CELESTE: Color = c(0x1EC8F0);
    pub const SOBRE_CLARO: Color = c(0x15181A);
    pub const ROJO: Color = c(0xB8322A);
    pub const AVISO: Color = c(0xE5A93D);
    /// Fondo de la proyección.
    pub const NOCHE: Color = c(0x05090D);
    pub const LETRA_NOCHE: Color = c(0xF3F1EC);
    pub const LETRA_DIA: Color = c(0x12171C);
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

/// Fondo y letra de la proyección.
pub fn colores(f: Fondo) -> (Color, Color) {
    match f {
        Fondo::Lamina | Fondo::Oscuro => (p::NOCHE, p::LETRA_NOCHE),
        Fondo::Claro => (Color::WHITE, p::LETRA_DIA),
    }
}

/// Los íconos (Lucide, licencia ISC): trazos, coloreados como el texto.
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
        "x"
    )
}

fn icono<'a>(nombre: &str, tam: f32, color: Color) -> Element<'a, Msj> {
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
        portadas: &app.portadas,
        ventana: true,
        esquina: app.esquina_vivo,
        logo_anterior: app.logo_antes.as_ref(),
        esquina_anterior: app.esquina_antes,
        atenuado: false,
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
}

/// Cada vez que la ventana de proyección dibuja: cuándo, y si el texto nuevo ya
/// está entero. La demostración lo usa para medir Enter hasta el cuadro.
pub static DIBUJOS: std::sync::Mutex<Vec<(std::time::Instant, bool, f32)>> = std::sync::Mutex::new(Vec::new());

impl canvas::Program<Msj> for Lienzo<'_> {
    type State = ();

    /// Mientras dura la transición, cada cuadro pide el siguiente: iced 0.14 solo
    /// redibuja si alguien lo pide.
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
        if self.atenuado {
            f.fill_rectangle(Point::ORIGIN, b.size(), Color::BLACK);
            capa(&mut f, self.cuadro, self, 0.25, 1.0, true, self.logo);
            return [Some(f.into_geometry()), esquina(r, b, self.cuadro, self, 0.25, self.logo, self.esquina)]
                .into_iter()
                .flatten()
                .collect();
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
        [Some(f.into_geometry()), logo].into_iter().flatten().collect()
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
        // En una pantalla más angosta que 5:4 no hay lugar para la lámina.
        let lamina =
            if versebeam_core::maqueta::lamina_cabe(w, h) { l.laminas.de(c, l.fondo, !l.ventana) } else { None };
        if let Some((img, aspecto)) = lamina {
            // A la altura de la pantalla, pegada a la derecha: el fundido ya viene en la imagen.
            let ancho = aspecto * h;
            let caja = Rectangle::new(Point::new(w - ancho, 0.0), Size::new(ancho, h));
            f.draw_image(caja, canvas::Image::new(img.clone()).opacity(alfa));
        }
    }
    let a = alfa * alfa_texto;
    match c {
        Cuadro::Negro => {}
        Cuadro::Diapositiva(d) => {
            let s = w / d.ancho as f32;
            for x in &d.lineas {
                f.fill_text(texto(x, d.tam, d.alto_linea, SERIF, s, con(tinta, a)));
            }
            f.fill_text(texto(&d.cita, d.cita_tam, d.cita_alto_linea, SANS_SEMI, s, con(tinta, a)));
            for b in &d.biblia {
                f.fill_text(texto(b, d.biblia_tam, d.cita_alto_linea, SANS, s, con(tinta, a)));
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
    let (Cuadro::Diapositiva(_), true, Some(logo)) = (c, esquina, logo) else { return None };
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
    if let Some(placa) = versebeam_core::iglesia::placa(logo.luminancia, fondo != Fondo::Claro) {
        let m = caja.height * crate::app::MARGEN_PLACA;
        let imagen = match placa {
            versebeam_core::iglesia::Placa::Blanca => &logo.placas[0],
            versebeam_core::iglesia::Placa::Oscura => &logo.placas[1],
        };
        let marco =
            Rectangle::new(Point::new(caja.x - m, caja.y - m), Size::new(caja.width + 2.0 * m, caja.height + 2.0 * m));
        f.draw_image(marco, canvas::Image::new(imagen.clone()).opacity(a));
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
    let e = &app.estado;
    // Sin presentar y sin nada que seguir, la derecha no tiene qué mostrar: no está.
    let derecha =
        e.presentando() || e.pantallas.duplicadas || e.listo.is_some() || matches!(e.lectura, Lectura::Opciones(_));
    let cuerpo = if derecha {
        row![pagina(app), linea(false), monitor(app)].height(Fill)
    } else {
        row![pagina(app)].height(Fill)
    };
    let base = container(column![barra(app), linea(true), cuerpo]).style(fondo(p::FONDO));
    let modal: Option<Element<Msj>> = if e.editar_iglesia { Some(ajustes(app)) } else { e.confirmar.map(confirmacion) };
    match modal {
        None => base.into(),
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
    let nombre_fondo = match e.fondo {
        Fondo::Lamina => t("fondo.lamina"),
        Fondo::Oscuro => t("fondo.oscuro"),
        Fondo::Claro => t("fondo.claro"),
    };
    let fondo_boton = button(
        container(
            row![
                icono("image", 18.0, p::TINTA),
                text(t("fondo")).size(15),
                text(nombre_fondo).size(15).color(p::TENUE)
            ]
            .spacing(8)
            .align_y(Center),
        )
        .center_y(Fill),
    )
    .height(38)
    .padding([0, 11])
    .on_press(Msj::Estado(Mensaje::Fondo))
    .style(estilo(Tipo::Plano, true));
    let letra = row![
        container(text(t("letra")).size(15)).padding([0, 6]),
        boton(Some("minus"), None, None, Tipo::Plano, m(Mensaje::Letra(-1))),
        boton(Some("plus"), None, None, Tipo::Plano, m(Mensaje::Letra(1))),
    ]
    .align_y(Center);
    // Lo que no se pudo hacer, o, si no hay nada, una versión nueva lista.
    let medio: Element<Msj> = match e.aviso_novedad().filter(|_| problema.is_empty()) {
        Some(v) => row![
            text(tf("version.lista", &[&v])).size(14).color(p::TENUE),
            boton(None, Some(t("version.actualizar")), None, Tipo::Plano, m(Mensaje::Actualizar)),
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
            .on_press(Msj::Clic(n))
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
    hoja(column![cabeza(titulo), lista].into())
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
                portadas: &app.portadas,
                ventana: false,
                esquina: app.esquina_vivo,
                logo_anterior: app.logo_antes.as_ref(),
                esquina_anterior: app.esquina_antes,
                atenuado,
            }),
            interior,
        ));
    }

    if ve_algo {
        let hay_vivo = e.vivo().is_some();
        let negro = if e.negro() {
            boton_ancho(Some("eye"), Some(t("negro.mostrar")), Some("Esc"), Tipo::Primario, m(Mensaje::Negro), Fill)
        } else {
            boton_ancho(Some("eye-off"), Some(t("negro")), Some("Esc"), Tipo::Borde, m(Mensaje::Negro), Fill)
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
    let chico = if interior > 600.0 { 430.0 } else { 316.0 };
    if let Lectura::Opciones(v) = &e.lectura {
        // Una fila por lectura: la cita y cómo empieza el versículo.
        let mut filas = column![].spacing(0);
        for (i, pa) in v.iter().enumerate() {
            let comienzo: String = e
                .biblia
                .versiculo(pa.libro, pa.capitulo, pa.desde)
                .unwrap_or_default()
                .split_whitespace()
                .take(7)
                .collect::<Vec<_>>()
                .join(" ");
            let fila = button(
                row![
                    text(pa.titulo()).size(17).font(SANS_SEMI),
                    text(format!("{comienzo}…")).size(15).color(p::TENUE).width(Fill),
                ]
                .spacing(14)
                .align_y(Center),
            )
            .height(56)
            .width(Fill)
            .padding([0, 10])
            .on_press(Msj::Estado(Mensaje::ElegirOpcion(i)))
            .style(estilo(Tipo::Plano, true));
            filas = filas.push(fila);
        }
        return Some(filas.into());
    }
    let pa = e.listo?;
    let lienzo = app.listo.as_ref().map(|c| Lienzo {
        cuadro: c,
        anterior: None,
        fondo: e.fondo,
        logo: app.logo.as_ref(),
        laminas: &app.laminas,
        portadas: &[],
        ventana: false,
        esquina: e.logo_en_esquina,
        logo_anterior: app.logo.as_ref(),
        esquina_anterior: e.logo_en_esquina,
        atenuado: false,
    });
    let titulo = text(pa.titulo()).size(24).font(SERIF_SEMI).line_height(1.2);
    if !e.presentando() {
        // Sin presentar, lo que sigue se ve grande; «Presentar» está arriba.
        return Some(
            column![
                column![text(t("sigue")).size(15).color(p::TENUE), titulo].spacing(2),
                pantalla(e, lienzo, interior)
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
    Some(row![pantalla(e, lienzo, chico), info].spacing(16).into())
}

/// Un monitor: la proyección dibujada chica, con la forma de la pantalla.
fn pantalla<'a>(e: &Estado, lienzo: Option<Lienzo<'a>>, ancho: f32) -> Element<'a, Msj> {
    let (w, h) = e.resolucion();
    let alto_marco = ancho * 9.0 / 16.0;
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

/// Ajustes: los datos de la iglesia y la Biblia.
fn ajustes(app: &App) -> Element<'_, Msj> {
    let campo = |id: &'static str, ayuda: &'static str, valor: &str, f: fn(String) -> Msj| {
        text_input(ayuda, valor).id(id).on_input(f).on_submit(Msj::GuardarPortada).size(17).padding([9, 12]).style(
            |_, s| text_input::Style {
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
            },
        )
    };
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
    let titulo = if app.bienvenida { t("ajustes.bienvenida") } else { t("ajustes") };
    // La primera vez, el ícono de la app al lado del título.
    let encabezado: Element<'_, Msj> = if app.bienvenida {
        row![image(app.icono.clone()).width(48).height(48), text(titulo).size(26).font(SERIF_SEMI)]
            .spacing(16)
            .align_y(Vertical::Center)
            .into()
    } else {
        text(titulo).size(26).font(SERIF_SEMI).into()
    };
    let mut cuerpo = column![
        encabezado,
        column![
            etiqueta(t("ajustes.nombre")),
            campo(NOMBRE, t("ajustes.nombre_ejemplo"), &app.borrador.nombre, Msj::BorradorNombre)
        ]
        .spacing(6),
        column![
            etiqueta(t("ajustes.ciudad")),
            campo(CIUDAD, t("ajustes.ciudad_ejemplo"), &app.borrador.ciudad, Msj::BorradorCiudad)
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
    if !app.bienvenida {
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
            .push(casilla(app.borrador_esquina, t("ajustes.logo_esquina"), Msj::BorradorEsquina))
            .push(casilla(app.borrador_novedades, t("ajustes.novedades"), Msj::BorradorNovedades))
            .push(
                row![
                    boton(Some("download"), Some(t("ajustes.exportar")), None, Tipo::Tenue, Some(Msj::Exportar)),
                    boton(Some("upload"), Some(t("ajustes.importar")), None, Tipo::Tenue, Some(Msj::Importar)),
                ]
                .spacing(8),
            );
    }
    let cancelar = if app.bienvenida { t("ajustes.ahora_no") } else { t("cancelar") };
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
        boton(None, Some(cancelar), None, Tipo::Borde, Some(Msj::Estado(Mensaje::Cancelar)))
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
enum Tipo {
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

fn estilo(t: Tipo, activo: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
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
fn boton<'a>(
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

fn fondo(c: Color) -> impl Fn(&Theme) -> container::Style {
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
