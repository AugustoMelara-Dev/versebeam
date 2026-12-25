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
    cancion::{Cancion, Item},
    cita::Lectura,
    color::{self, Rgb},
    estado::{Confirmacion, Cuadro, Estado, Fondo, Hallazgo, Hoja, Mensaje, Propio, lamina_de},
    maqueta::{Apariencia, Estilo, Linea, Portada},
};

mod botones;
mod canciones;
mod formularios;
mod lienzo;
mod operaciones;

pub(crate) use botones::{Tipo, boton, estilo, fondo};
use botones::{boton_ancho, boton_solo, colores_boton, con_ayuda, linea};
use formularios::{MARGEN_BARRA, ajustes, casilla, confirmacion, teclas};
pub(crate) use formularios::{campo, color_aviso, elegir_propio, previa};
use lienzo::con;
pub use lienzo::{Lienzo, Opacidades, franja, mismo_fondo, opacidades, proyeccion};
pub use operaciones::{AlVersiculo, PasarCampo, SiNadie};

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
    /// El ejemplo de un campo vacío: 4,5 a 1 contra `CAMPO`.
    pub const AYUDA: Color = c(0x82828B);
    /// «En vivo» y el número del versículo al aire.
    pub const VIVO: Color = c(0xE8483F);
    /// Lo que sigue, en la página: gris neutro, sin azul.
    pub const ELEGIDO: Color = c(0x34343A);
    /// Un botón bajo el puntero.
    pub const ENCIMA: Color = c(0x27272A);
    /// La caja de búsqueda y los campos.
    pub const CAMPO: Color = c(0x0B0B0D);
    /// Bordes de campos y botones: 3 a 1 contra la página y la barra.
    pub const CAMPO_BORDE: Color = c(0x71717A);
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
    /// Sobre blanco aquel casi no se nota.
    pub const MARCA_DIA: Color = c(0xFFC107);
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
        "keyboard",
        "x",
        "list",
        "columns",
        "swap",
        "mic",
        "music",
        "book-open",
        "pencil",
        "trash"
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
        || e.canto_listo.is_some()
        || !e.lista.is_empty()
        || !e.mostrados.is_empty()
        || !e.hallazgos().is_empty();
    let cuerpo = if derecha {
        row![pagina(app), linea(false), monitor(app)].height(Fill)
    } else {
        row![pagina(app)].height(Fill)
    };
    let base = container(column![barra(app), linea(true), cuerpo]).style(fondo(p::FONDO));
    let modal: Option<Element<Msj>> = match e.confirmar {
        Some(c) => Some(confirmacion(c)),
        None if e.editar_iglesia => Some(ajustes(app)),
        None => match app.borrador_cancion() {
            Some(b) => Some(canciones::formulario(app, b)),
            None => app.teclas.then(teclas),
        },
    };
    // La letra de una canción se lee mejor con lugar.
    let ancho = if e.confirmar.is_none() && e.editar_cancion { 760 } else { 580 };
    // Siempre la misma raíz: si cambiara al abrir algo encima, el buscador
    // perdería el foco y la página volvería al comienzo.
    match modal {
        None => match app.menu_fondo {
            Some(i) => stack![base, fondos(app, i)].into(),
            None => stack![base].into(),
        },
        Some(m) => {
            // En Ajustes, parte del margen derecho es de la barra de desplazamiento.
            let derecha = if e.editar_iglesia { 28.0 - MARGEN_BARRA } else { 28.0 };
            let hoja = container(m).padding(iced::Padding { top: 28.0, right: derecha, bottom: 28.0, left: 28.0 });
            let hoja = hoja.max_width(ancho).style(|_| container::Style {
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
            placeholder: p::AYUDA,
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
        (Some(_), _) if e.editar_iglesia || e.editar_cancion => String::new(),
        (Some(a), _) => a.clone(),
        // No es una cita, pero sí una canción: no hay ningún problema.
        (_, Lectura::Problema(t)) if e.hallazgos().is_empty() => t.clone(),
        _ => String::new(),
    };
    let color_problema = color_aviso(&problema);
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
        boton_solo("minus", t("letra.menos"), Some("Ctrl −"), Tipo::Plano, m(Mensaje::Letra(-1))),
        boton_solo("plus", t("letra.mas"), Some("Ctrl +"), Tipo::Plano, m(Mensaje::Letra(1))),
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
            .color(color_problema)
            .width(Length::FillPortion(3))
            .into(),
    };
    let fila = row![
        caja,
        medio,
        portada,
        fondo_boton,
        letra,
        boton_solo("settings", t("ajustes"), None, Tipo::Plano, m(Mensaje::EditarIglesia)),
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

/// La izquierda: el capítulo como una página de Biblia, o las canciones.
fn pagina(app: &App) -> Element<'_, Msj> {
    let e = &app.estado;
    match (e.hoja(), e.abierta()) {
        (Hoja::Biblia, _) => {}
        (Hoja::Cancion, Some(c)) => return canciones::una(app, c),
        _ => return canciones::todas(app),
    }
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
            .push(boton_solo("chevron-left", t("capitulo.anterior"), None, Tipo::Tenue, m(Mensaje::Capitulo(-1))))
            .push(boton_solo("chevron-right", t("capitulo.siguiente"), None, Tipo::Tenue, m(Mensaje::Capitulo(1))));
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
        .width(29)
        .padding(Padding { right: 11.0, ..Padding::ZERO })
        .align_x(Horizontal::Right);
        let cuerpo = text(t.to_string()).size(17).font(SERIF).line_height(1.5).width(Fill);
        // Lo que está al aire se nota más que lo que sigue.
        let barra = container(Space::new()).width(3).height(Fill).style(fondo(if vivo == Some(n) {
            p::VIVO
        } else {
            Color::TRANSPARENT
        }));
        let b = button(row![barra, numero, cuerpo])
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

/// Las primeras palabras de `texto` que entran en `max` letras, con «…» si
/// faltan.
fn primeras(texto: &str, max: usize) -> String {
    if texto.chars().count() <= max {
        return texto.to_owned();
    }
    let mut sale = String::new();
    for (i, w) in texto.split_whitespace().enumerate() {
        if i > 0 && sale.chars().count() + w.chars().count() + 2 > max {
            return sale + "…";
        }
        if i > 0 {
            sale.push(' ');
        }
        sale += w;
    }
    sale
}

/// Las últimas palabras de `texto` que entran en `max` letras.
fn ultimas(texto: &str, max: usize) -> &str {
    let texto = texto.trim();
    let sobra = texto.chars().count().saturating_sub(max);
    if sobra == 0 {
        return texto;
    }
    // Si el corte cae en una palabra, esa palabra no va; la última va siempre.
    let corte = texto.char_indices().nth(sobra - 1).map_or(0, |(i, _)| i);
    texto[corte..].split_once(' ').or_else(|| texto.rsplit_once(' ')).map_or(texto, |(_, fin)| fin)
}

/// Al pie de la página: lo que se prepara antes del culto.
fn pie(app: &App) -> Element<'_, Msj> {
    let e = &app.estado;
    let m = |m: Mensaje| Some(Msj::Estado(m));
    // Con la página angosta quedan los íconos; el nombre, al pasar el mouse.
    let angosta = app.tam_panel.width - ancho_monitor(app.tam_panel) < 640.0;
    let b = |icono: &str, nombre: &str, tecla: Option<&str>, tipo: Tipo, al_tocar: Option<Msj>| {
        let boton = if angosta {
            boton(Some(icono), None, None, tipo, al_tocar)
        } else {
            boton(Some(icono), Some(nombre), None, tipo, al_tocar)
        };
        let dice = match tecla {
            Some(k) if angosta => format!("{nombre} ({k})"),
            Some(k) => tf("tecla", &[&k]),
            None if angosta => nombre.to_owned(),
            None => return boton,
        };
        con_ayuda(boton, dice, tooltip::Position::Top)
    };
    let (icono, nombre) = match e.hoja() {
        Hoja::Biblia => ("music", t("canciones")),
        _ => ("book-open", t("canciones.biblia")),
    };
    let mut fila = row![b(icono, nombre, Some("F7"), Tipo::Tenue, m(Mensaje::VerCanciones))].spacing(4).align_y(Center);
    fila = fila.push(b("list", t("lista.pegar"), None, Tipo::Tenue, Some(Msj::Pegar)));
    fila = match &e.segunda {
        None => fila.push(b("columns", t("segunda.abrir"), None, Tipo::Tenue, m(Mensaje::AbrirSegunda))),
        Some(v) => {
            let tipo = if e.doble { Tipo::Borde } else { Tipo::Tenue };
            fila.push(b("columns", &corto(&v.nombre, 22), Some("Ctrl D"), tipo, m(Mensaje::Doble)))
                .push(boton_solo("swap", t("segunda.cambiar"), Some("Ctrl B"), Tipo::Tenue, m(Mensaje::Intercambiar)))
                .push(boton_solo("x", t("segunda.quitar"), None, Tipo::Tenue, m(Mensaje::QuitarSegunda)))
        }
    };
    let tenue = |s: String| {
        container(text(s).size(15).color(p::TENUE).wrapping(iced::widget::text::Wrapping::None)).width(Fill).clip(true)
    };
    let fila = match &app.voz {
        Voz::Apagada => fila.push(b("mic", t("voz.escuchar"), None, Tipo::Tenue, Some(Msj::Microfono))),
        // Antes de bajar nada, pregunta.
        Voz::Pregunta => row![
            text(t("voz.pregunta"))
                .size(14)
                .line_height(LineHeight::Absolute(Pixels(18.0)))
                .color(p::TENUE)
                .width(Fill),
            boton(None, Some(t("voz.bajar")), None, Tipo::Primario, Some(Msj::BajarVoz(true))),
            boton(None, Some(t("cancelar")), None, Tipo::Tenue, Some(Msj::BajarVoz(false))),
        ]
        .spacing(4),
        Voz::Bajando(p) => row![
            tenue(tf("voz.bajando", &[p])),
            boton(None, Some(t("cancelar")), None, Tipo::Tenue, Some(Msj::BajarVoz(false))),
        ],
        // Lo que se va oyendo, a la vista: el operador sabe si la app
        // entiende. Se ve el final, que es lo que se acaba de decir.
        Voz::Escuchando(oido) => {
            let pagina = app.tam_panel.width - ancho_monitor(app.tam_panel);
            let botones = if angosta { 315.0 } else { 560.0 };
            let dice = ultimas(oido, ((pagina - botones) / 7.2).clamp(10.0, 30.0) as usize);
            let dice = if dice.is_empty() { t("voz.escuchando") } else { dice };
            fila.push(boton_solo("mic", t("voz.apagar"), None, Tipo::Primario, Some(Msj::Microfono)))
                .push(Space::new().width(8))
                .push(tenue(dice.to_owned()))
        }
    };
    // La ayuda, siempre en el mismo rincón.
    let hueco = matches!(app.voz, Voz::Apagada).then(|| space().width(Fill));
    let ayuda = boton_solo("keyboard", t("teclas"), Some("F1"), Tipo::Tenue, Some(Msj::Teclas));
    let fila = fila.push(hueco).push(ayuda).align_y(Center);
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
fn escala_monitor(app: &App) -> f32 {
    let panel = app.tam_panel;
    let interior = ancho_monitor(panel) - 36.0;
    // Barra con aviso, márgenes, cabeza, botones y separaciones.
    let lista = if app.estado.lista.is_empty() { 0.0 } else { 50.0 };
    let fijo = 77.0 + 32.0 + 24.0 + 38.0 + 61.0 + lista;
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
        cabeza = cabeza.push(detalle(t("monitor.sin_proyector.ayuda").to_owned()));
    } else {
        // En negro el punto es gris: la iglesia no ve nada, pero se sigue presentando.
        let punto = if e.negro() { p::TENUE } else { p::VIVO };
        cabeza = cabeza.push(container(Space::new().width(9).height(9)).style(move |_| container::Style {
            background: Some(Background::Color(punto)),
            border: Border { radius: 5.0.into(), ..Border::default() },
            ..Default::default()
        }));
        let (rotulo, que) = match cuadro {
            Cuadro::Diapositiva(d) if e.canto().is_none() => (t("monitor.en_vivo"), d.cita.texto.clone()),
            Cuadro::Diapositiva(_) => (t("monitor.en_vivo"), canto_en_vivo(e).unwrap_or_default()),
            Cuadro::Portada(_) => (t("monitor.en_vivo"), t("portada").to_owned()),
            // A qué vuelve «Mostrar»: la portada, si es lo que estaba.
            Cuadro::Negro if e.portada().is_some() => (t("negro"), t("portada").to_owned()),
            Cuadro::Negro => (t("negro"), canto_en_vivo(e).or_else(|| cita_en_vivo(e)).unwrap_or_default()),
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
    let con_marca = matches!(cuadro, Cuadro::Diapositiva(d) if !d.marcas.is_empty());
    if con_marca {
        cabeza = cabeza.push(space().width(Fill));
        cabeza = cabeza.push(boton(None, Some(t("resaltar.quitar")), None, Tipo::Tenue, m(Mensaje::Resaltar(None))));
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
        let tocable = ve_algo && e.vivo().is_some() && !atenuado && matches!(cuadro, Cuadro::Diapositiva(_));
        let vista = pantalla(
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
                tocable,
            }),
            interior,
            escala_monitor(app),
        );
        // Un clic distraído marcaba una palabra sin que se entendiera qué pasó.
        col = col.push(if tocable {
            con_ayuda(vista, t("resaltar.ayuda").to_owned(), tooltip::Position::Bottom)
        } else {
            vista
        });
    }

    if ve_algo {
        let hay_vivo = e.vivo().is_some() || e.canto().is_some();
        let negro = if e.negro() {
            boton_ancho(Some("eye"), Some(t("negro.mostrar")), Some("F8"), Tipo::Primario, m(Mensaje::Negro), Fill)
        } else {
            boton_ancho(Some("eye-off"), Some(t("negro")), Some("F8"), Tipo::Borde, m(Mensaje::Negro), Fill)
        };
        let con_portada = matches!(cuadro, Cuadro::Portada(_)) && !e.negro();
        let ir = |d: Mensaje| (hay_vivo && !con_portada).then_some(Msj::Estado(d));
        // Con la portada al aire no hay anterior ni siguiente: se vuelve al
        // versículo. (Si la portada se cambió en Ajustes, F6 muestra la nueva.)
        let volver = cita_en_vivo(e).filter(|_| con_portada && e.portada() == e.iglesia.as_ref());
        let botones = match volver {
            Some(cita) => {
                let vuelve = tf("portada.volver", &[&cita]);
                row![boton_ancho(None, Some(&vuelve), Some("F6"), Tipo::Borde, m(Mensaje::Portada), Fill), negro]
            }
            None => row![
                boton_ancho(
                    Some("chevron-left"),
                    Some(t("anterior")),
                    Some("↑"),
                    Tipo::Borde,
                    ir(Mensaje::Anterior),
                    Fill
                ),
                boton_ancho(
                    Some("chevron-right"),
                    Some(t("siguiente")),
                    Some("↓"),
                    Tipo::Borde,
                    ir(Mensaje::Siguiente),
                    Fill
                ),
                negro,
            ],
        };
        col = col.push(botones.spacing(8));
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
    let chico = ancho_sigue(interior) * escala_monitor(app);
    let hallazgos = e.hallazgos();
    if !hallazgos.is_empty() {
        let frases = !matches!(e.lectura, Lectura::Opciones(_));
        // Una fila por lectura: la cita y cómo empieza el versículo.
        let mut filas = column![].spacing(0);
        if frases {
            filas = filas.push(container(text(t("buscar.elegir")).size(14).color(p::TENUE)).padding(Padding {
                left: 10.0,
                bottom: 6.0,
                ..Padding::ZERO
            }));
        }
        let de_pasaje = |pa: &versebeam_core::cita::Pasaje| -> Element<Msj> {
            // Las palabras enteras que entran al lado de la cita.
            let titulo = pa.titulo();
            let queda = interior - 60.0 - titulo.chars().count() as f32 * 9.0;
            let versiculo = e.biblia.versiculo(pa.libro, pa.capitulo, pa.desde).unwrap_or_default();
            let comienzo = primeras(versiculo, (queda / 7.2) as usize);
            row![
                text(titulo).size(17).font(SANS_SEMI),
                container(text(comienzo).size(15).color(p::TENUE).wrapping(iced::widget::text::Wrapping::None))
                    .width(Fill)
                    .clip(true),
            ]
            .spacing(14)
            .align_y(Center)
            .into()
        };
        for (i, h) in hallazgos.iter().enumerate() {
            let adentro = match h {
                Hallazgo::Pasaje(pa) => de_pasaje(pa),
                Hallazgo::Canto(c, estrofa) => canciones::hallada(c, *estrofa, interior),
            };
            let fila = button(container(adentro).center_y(Fill))
                .height(if frases { 44 } else { 56 })
                .width(Fill)
                .padding([0, 10])
                .on_press(Msj::Estado(Mensaje::ElegirOpcion(i)))
                .style(fila_estilo(frases && i == e.marcado));
            filas = filas.push(fila);
        }
        return Some(desplazable(filas.into()));
    }
    // El rótulo, y el título con su tamaño: «Sigue», o «Sigue: Coro».
    let alto = chico * 9.0 / 16.0;
    let (rotulo, titulo, tam) = match (&e.canto_listo, e.listo) {
        (Some((c, i)), _) => {
            let rotulo = match canciones::nombre_estrofa(c, *i) {
                Some(n) => format!("{}: {}", t("sigue"), corto(&n, 20)),
                None => t("sigue").to_owned(),
            };
            // Un título largo no empuja «Mandar» fuera del panel.
            let (ancho, tam) = (interior - chico - 16.0, 20.0);
            let renglones = ((alto - 76.0) / (tam * 1.2)).floor().max(1.0);
            let entran = if e.presentando() { (ancho / (tam * 0.52)).floor() * renglones - 4.0 } else { 44.0 };
            (rotulo, corto(c.titulo(), entran.max(8.0) as usize), tam)
        }
        (None, Some(pa)) => (t("sigue").to_owned(), pa.titulo(), 24.0),
        (None, None) => return lista(app),
    };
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
    let rotulo = text(rotulo).size(15).color(p::TENUE);
    let titulo = text(titulo).size(tam).font(SERIF_SEMI).line_height(1.2);
    let anotar =
        || boton(Some("plus"), Some(t("lista.sumar")), Some("Ctrl L"), Tipo::Borde, Some(Msj::Estado(Mensaje::Anotar)));
    if !e.presentando() {
        // Sin presentar, lo que sigue se ve grande; «Presentar» está arriba.
        let arriba = row![column![rotulo, titulo].spacing(2).width(Fill), anotar()];
        return Some(
            column![arriba.align_y(Vertical::Bottom), pantalla(e, lienzo, interior, 1.0)]
                .push(como_sigue_la_lista(app))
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
    let acciones = row![accion, anotar()].spacing(8);
    let info = column![column![rotulo, titulo].spacing(2), acciones].spacing(14).height(alto).width(Fill);
    let abajo = row![pantalla(e, lienzo, chico, 1.0), info].spacing(16);
    Some(column![abajo].push(como_sigue_la_lista(app)).spacing(12).into())
}

/// Con algo listo la lista no entra: queda por dónde va y las dos que siguen.
fn como_sigue_la_lista(app: &App) -> Option<Element<'_, Msj>> {
    let e = &app.estado;
    if e.lista.is_empty() {
        return None;
    }
    let va = match e.en_lista {
        Some(i) => tf("lista.va", &[&(i + 1), &e.lista.len()]),
        None => t("lista").to_owned(),
    };
    let desde = e.en_lista.map_or(0, |i| i + 1);
    let mut fila = row![text(va).size(15).color(p::TENUE), Space::new().width(6)].spacing(2).align_y(Center);
    for (i, item) in e.lista.iter().enumerate().skip(desde).take(2) {
        let tecla = (i == desde).then_some("Ctrl ↓");
        fila = fila.push(boton(
            None,
            Some(&corto(&item.titulo(), 24)),
            tecla,
            Tipo::Plano,
            Some(Msj::Estado(Mensaje::TocarLista(i))),
        ));
    }
    Some(container(fila).height(38).width(Fill).clip(true).into())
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

/// Sin nada listo: lo que va en el culto y lo que ya se mostró. Un
/// clic lo deja listo; sale con Enter.
fn lista(app: &App) -> Option<Element<'_, Msj>> {
    let e = &app.estado;
    // El que está al aire no es «ya mostrado» (tampoco debajo de la portada).
    let mostrados: Vec<_> = e.mostrados.iter().rev().filter(|p| !e.es_lo_de_vivo(p)).collect();
    if e.lista.is_empty() && mostrados.is_empty() {
        return None;
    }
    let titulo = |t: &'static str| text(t).size(15).color(p::TENUE).width(Fill);
    let fila = |item: &Item, clic: Mensaje, elegida: bool, tinta: Color| {
        let nota = matches!(item, Item::Canto(_)).then(|| icono("music", 15.0, p::TENUE));
        let dice = text(corto(&item.titulo(), 48)).size(16).color(tinta);
        button(container(row![].push(nota).push(dice).spacing(8).align_y(Center)).center_y(Fill))
            .height(34)
            .width(Fill)
            .padding([0, 10])
            .on_press(Msj::Estado(clic))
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
            let quitar =
                boton_solo("x", t("lista.quitar"), None, Tipo::Tenue, Some(Msj::Estado(Mensaje::QuitarDeLista(i))));
            col =
                col.push(row![fila(pa, Mensaje::TocarLista(i), e.en_lista == Some(i), tinta), quitar].align_y(Center));
        }
    }
    // Sin lista, lo mostrado ocupa su lugar; lo último, arriba.
    if e.lista.is_empty() {
        col = col.push(container(titulo(t("lista.mostrados"))).height(38).center_y(38));
        for pa in mostrados {
            col = col.push(fila(pa, canciones::preparar(pa), false, p::TINTA));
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

pub fn fila_id(n: u16) -> iced::widget::Id {
    iced::widget::Id::from(format!("versiculo-{n}"))
}

/// Versículo desde el que se ve la página: dos antes de lo que sigue, así
/// queda a la vista con algo de contexto. Sin nada que siga, lo que está en vivo.
///
/// En una canción, lo mismo con sus estrofas; en la lista de canciones, la que
/// se acaba de ver. Si no, desde arriba.
pub fn arriba_de_la_lista(e: &Estado) -> Option<u16> {
    if let (Hoja::Cancion, Some(abierta)) = (e.hoja(), e.abierta()) {
        let suya = |c: &Cancion| c.clave() == abierta.clave();
        let lista = e.canto_listo.as_ref().filter(|(c, _)| suya(c)).map(|(_, i)| *i);
        // Una antes: se ve de dónde se viene.
        return Some(lista.or_else(|| e.estrofa_en_vivo(abierta)).map_or(1, |i| i.max(1) as u16));
    }
    if e.hoja() != Hoja::Biblia {
        let i = e.abierta().and_then(|a| e.canciones.iter().position(|c| c.clave() == a.clave()));
        return Some(i.filter(|&i| i < canciones::MAX_FILAS).map_or(1, |i| i.saturating_sub(2).max(1) as u16));
    }
    let en_capitulo = |l, c| e.capitulo == Some((l, c));
    let objetivo = match (e.listo, e.vivo()) {
        (Some(p), _) if en_capitulo(p.libro, p.capitulo) => p.desde,
        (None, Some(v)) if en_capitulo(v.pasaje.libro, v.pasaje.capitulo) => v.versiculo,
        _ => return None,
    };
    Some(objetivo.saturating_sub(2).max(1))
}

/// «Sublime gracia: Coro»: la canción en vivo y por dónde va.
fn canto_en_vivo(e: &Estado) -> Option<String> {
    let c = e.canto()?;
    let titulo = corto(c.cancion.titulo(), 32);
    Some(match canciones::nombre_estrofa(&c.cancion, c.estrofa) {
        Some(n) => format!("{titulo}: {}", corto(&n, 16)),
        None => titulo,
    })
}

/// «Juan 3:16»: el versículo en vivo, para decir a qué se vuelve. Si es una
/// canción, su título.
fn cita_en_vivo(e: &Estado) -> Option<String> {
    if let Some(c) = e.canto() {
        return Some(corto(c.cancion.titulo(), 24));
    }
    let v = e.vivo()?;
    let p = versebeam_core::cita::Pasaje { desde: v.versiculo, hasta: v.versiculo, entero: false, ..v.pasaje };
    Some(p.titulo())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const FUENTE: &str = concat!(
        include_str!("vista.rs"),
        include_str!("vista/botones.rs"),
        include_str!("vista/canciones.rs"),
        include_str!("vista/formularios.rs"),
        include_str!("vista_guia.rs")
    );

    /// Letra 4,5 a 1 y bordes 3 a 1 (WCAG 1.4.3 y 1.4.11).
    #[test]
    fn vista_los_colores_del_panel_se_distinguen() {
        let contraste = |a: Color, b: Color| {
            let (a, b) = (a.relative_luminance(), b.relative_luminance());
            (a.max(b) + 0.05) / (a.min(b) + 0.05)
        };
        for fondo in [p::FONDO, p::PAGINA, p::CAMPO] {
            for letra in [p::TINTA, p::TENUE, p::AVISO] {
                assert!(contraste(letra, fondo) >= 4.5, "{letra:?} sobre {fondo:?}");
            }
            assert!(contraste(p::CAMPO_BORDE, fondo) >= 3.0, "borde sobre {fondo:?}");
        }
        assert!(contraste(p::AYUDA, p::CAMPO) >= 4.5);
        assert!(contraste(p::TENUE, p::ELEGIDO) >= 4.5);
        for marca in [p::MARCA, p::MARCA_DIA] {
            assert!(contraste(p::SOBRE_CLARO, marca) >= 7.0);
        }
    }

    /// Un botón de solo ícono pasa por `boton_solo`, que pide su nombre.
    #[test]
    fn vista_ningun_icono_sin_nombre() {
        let fuente = FUENTE;
        let mudos: Vec<_> = fuente
            .split("boton(Some(\"")
            .skip(1)
            .filter(|s| s.split_once("\"), ").is_some_and(|(_, resto)| resto.starts_with("None")))
            .map(|s| s.chars().take(30).collect::<String>())
            .collect();
        assert!(mudos.is_empty(), "{mudos:?}");
    }

    /// Tab va de campo en campo, da la vuelta y no pasa por el buscador.
    #[test]
    fn vista_tab_recorre_los_campos() {
        use iced::advanced::widget::{Operation, operation::Focusable, operation::Outcome};
        struct Campo(&'static str, bool);
        impl Focusable for Campo {
            fn is_focused(&self) -> bool {
                self.1
            }
            fn focus(&mut self) {
                self.1 = true;
            }
            fn unfocus(&mut self) {
                self.1 = false;
            }
        }
        let mut campos = [Campo(BUSCAR, true), Campo(NOMBRE, false), Campo(CIUDAD, false), Campo("color", false)];
        let mut pasar = |adelante| {
            let mut op: Box<dyn Operation> = Box::new(PasarCampo::new(adelante));
            loop {
                for c in &mut campos {
                    let id = iced::widget::Id::new(c.0);
                    op.focusable(Some(&id), Rectangle::default(), c);
                }
                match op.finish() {
                    Outcome::Chain(o) => op = o,
                    _ => break,
                }
            }
            campos.iter().filter(|c| c.1).map(|c| c.0).collect::<Vec<_>>()
        };
        for debe in [NOMBRE, CIUDAD, "color", NOMBRE] {
            assert_eq!(pasar(true), [debe]);
        }
        for debe in ["color", CIUDAD] {
            assert_eq!(pasar(false), [debe]);
        }
    }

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
        let fuente = FUENTE;
        let mut usados = Vec::new();
        for (pre, post) in
            [("boton(Some(\"", "\""), ("boton_ancho(Some(\"", "\""), ("icono(\"", "\""), ("boton_solo(\"", "\"")]
        {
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

    #[test]
    fn se_ven_palabras_enteras() {
        let oido = "abramos la biblia en juan catorce tres";
        assert_eq!(ultimas(oido, 14), "catorce tres");
        assert_eq!(ultimas(oido, 12), "catorce tres");
        assert_eq!(ultimas(oido, 11), "tres");
        assert_eq!(ultimas(oido, 2), "tres");
        assert_eq!(ultimas(oido, 99), oido);
        assert_eq!(ultimas("", 5), "");
        assert_eq!(primeras("No se turbe vuestro corazón", 14), "No se turbe…");
        assert_eq!(primeras("No se turbe", 11), "No se turbe");
        assert_eq!(primeras("Jehová", 2), "Jehová");
    }
}
