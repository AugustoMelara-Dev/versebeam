//! Las canciones en el panel: la lista, las estrofas de la que está abierta y
//! el formulario para escribir una.

use super::*;
use crate::app::{LETRA, TITULO};
use crate::canciones::{Borrador, Escrito};
use iced::widget::{column, text_editor};
use std::sync::Arc;
use versebeam_core::cancion::Estrofa;

/// Cuántas canciones se dibujan de una vez: con miles, el resto se busca.
pub(super) const MAX_FILAS: usize = 300;

/// El alto de un renglón de la letra en el formulario.
const RENGLON: f32 = 23.0;

/// Lo que deja listo un clic en algo de la lista del culto.
pub(super) fn preparar(i: &Item) -> Mensaje {
    match i {
        Item::Pasaje(p) => Mensaje::Preparar(*p),
        Item::Canto(c) => Mensaje::PrepararCancion { titulo: c.clone(), estrofa: 0 },
    }
}

/// Qué estrofa es, sin contar el coro ni las demás que tienen nombre.
fn numero(c: &Cancion, i: usize) -> usize {
    c.estrofas().iter().take(i + 1).filter(|e| e.rotulo.is_empty()).count()
}

/// «Coro», o «Estrofa 2» si no tiene nombre. Un anuncio de una sola pantalla
/// no tiene estrofas que nombrar.
pub(super) fn nombre_estrofa(c: &Cancion, i: usize) -> Option<String> {
    match c.estrofas().get(i) {
        Some(e) if !e.rotulo.is_empty() => Some(e.rotulo.clone()),
        _ if c.estrofas().len() < 2 => None,
        _ => Some(tf("cancion.estrofa", &[&numero(c, i)])),
    }
}

/// La cabeza de estas páginas: el título y, debajo, los botones.
fn cabeza<'a>(titulo: String, detalle: String, botones: Element<'a, Msj>) -> Element<'a, Msj> {
    let largo = titulo.chars().count() > 28;
    let detalle = (!detalle.is_empty()).then(|| text(detalle).size(15).color(p::TENUE));
    column![
        column![text(titulo).size(if largo { 22 } else { 30 }).font(SERIF_SEMI)]
            .push(detalle)
            .spacing(2)
            .padding(Padding { left: 11.0, ..Padding::ZERO }),
        botones
    ]
    .spacing(8)
    // El texto de los botones queda alineado con el título.
    .padding(Padding { top: 18.0, right: 24.0, bottom: 10.0, left: 33.0 })
    .into()
}

fn paginable<'a>(filas: Element<'a, Msj>) -> Element<'a, Msj> {
    let barra = scrollable::Scrollbar::new().width(6).scroller_width(6).margin(4);
    scrollable(container(filas).padding(Padding { top: 0.0, right: 34.0, bottom: 24.0, left: 20.0 }))
        .id(LISTA)
        .direction(scrollable::Direction::Vertical(barra))
        .height(Fill)
        .style(|t, s| {
            let mut e = scrollable::default(t, s);
            e.vertical_rail.background = None;
            e.vertical_rail.scroller.background = Background::Color(p::LINEA);
            e
        })
        .into()
}

/// Todas las canciones de la iglesia, por su título.
pub(super) fn todas(app: &App) -> Element<'_, Msj> {
    let e = &app.estado;
    let n = e.canciones.len();
    let cuantas = match n {
        0 => String::new(),
        1 => t("canciones.una").to_owned(),
        n => tf("canciones.cuantas", &[&n]),
    };
    let botones = row![
        boton(Some("plus"), Some(t("canciones.nueva")), None, Tipo::Borde, Some(Msj::EditarCancion(None))),
        boton(Some("upload"), Some(t("canciones.importar")), None, Tipo::Tenue, Some(Msj::ImportarCanciones)),
    ]
    .spacing(8);
    let botones = container(botones).padding(Padding { left: 11.0, ..Padding::ZERO });
    let arriba = cabeza(t("canciones").to_owned(), cuantas, botones.into());
    if n == 0 {
        let dice = column![
            text(t("canciones.vacia")).size(17),
            text(t("canciones.vacia.ayuda")).size(15).line_height(1.45).color(p::TENUE)
        ]
        .spacing(8)
        .max_width(480);
        let dice = container(dice).padding(Padding { top: 14.0, right: 34.0, bottom: 0.0, left: 44.0 });
        return hoja(column![arriba, dice.height(Fill), pie(app)].into());
    }
    let fila = |(i, c): (usize, &Arc<Cancion>)| -> Element<'_, Msj> {
        let autor = corto(c.autor(), 40);
        let clic = Mensaje::PrepararCancion { titulo: c.titulo().to_owned(), estrofa: 0 };
        let adentro = row![
            text(c.titulo().to_owned()).size(17).width(Length::FillPortion(3)),
            text(autor).size(14).color(p::TENUE).width(Length::FillPortion(2)).align_x(Horizontal::Right)
        ]
        .spacing(14)
        .align_y(Center);
        let b = button(adentro)
            .padding(Padding { top: 8.0, right: 12.0, bottom: 8.0, left: 24.0 })
            .width(Fill)
            .on_press(Msj::Estado(clic))
            .style(fila_estilo(false));
        container(b).id(fila_id(i as u16 + 1)).into()
    };
    let mut filas = column(e.canciones.iter().take(MAX_FILAS).enumerate().map(fila));
    if n > MAX_FILAS {
        let mas = text(tf("canciones.buscar_mas", &[&(n - MAX_FILAS)])).size(15).color(p::TENUE);
        filas = filas.push(container(mas).padding([12, 24]));
    }
    hoja(column![arriba, paginable(filas.into()), pie(app)].into())
}

/// Una canción: un clic deja lista esa estrofa.
pub(super) fn una<'a>(app: &'a App, c: &'a Cancion) -> Element<'a, Msj> {
    let e = &app.estado;
    let lista = e.canto_listo.as_ref().filter(|(x, _)| x.clave() == c.clave()).map(|(_, i)| *i);
    // Como en la Biblia: con la portada al aire no se marca nada en rojo.
    let viva = e.estrofa_en_vivo(c).filter(|_| e.portada().is_none());
    let botones = if app.borrar_cancion {
        row![
            container(text(t("cancion.borrar_seguro")).size(15).color(p::AVISO))
                .padding(Padding { left: 11.0, ..Padding::ZERO })
                .width(Fill),
            boton(None, Some(t("cancion.borrar")), None, Tipo::Rojo, Some(Msj::BorrarCancion(true))),
            // Donde estaba «Borrar»: un doble clic no borra nada.
            boton(None, Some(t("cancelar")), None, Tipo::Borde, Some(Msj::Estado(Mensaje::AbrirHoja(Hoja::Cancion)))),
        ]
    } else {
        let editar = Msj::EditarCancion(Some(c.titulo().to_owned()));
        row![
            boton(
                Some("chevron-left"),
                Some(t("canciones.todas")),
                None,
                Tipo::Tenue,
                Some(Msj::Estado(Mensaje::AbrirHoja(Hoja::Canciones)))
            ),
            space().width(Fill),
            boton(Some("pencil"), Some(t("cancion.editar")), None, Tipo::Tenue, Some(editar)),
            boton(Some("trash"), Some(t("cancion.borrar")), None, Tipo::Tenue, Some(Msj::BorrarCancion(false))),
        ]
    };
    let arriba = cabeza(c.titulo().to_owned(), c.autor().to_owned(), botones.spacing(4).align_y(Center).into());
    let filas = c.estrofas().iter().enumerate().map(|(i, x)| estrofa(c, i, x, lista == Some(i), viva == Some(i)));
    hoja(column![arriba, paginable(column(filas).spacing(2).into()), pie(app)].into())
}

fn estrofa<'a>(c: &'a Cancion, i: usize, x: &'a Estrofa, lista: bool, viva: bool) -> Element<'a, Msj> {
    // Un anuncio de una sola pantalla no lleva número.
    let rotulo = nombre_estrofa(c, i).map(|_| {
        let r = if x.rotulo.is_empty() { numero(c, i).to_string() } else { corto(&x.rotulo, 24) };
        text(r).size(13).font(SANS_SEMI).color(if viva { p::VIVO } else { p::TENUE })
    });
    let letra = column(x.renglones.iter().map(|r| text(r).size(17).font(SERIF).line_height(1.4).into()));
    let barra =
        container(Space::new()).width(3).height(Fill).style(fondo(if viva { p::VIVO } else { Color::TRANSPARENT }));
    let clic = Mensaje::PrepararCancion { titulo: c.titulo().to_owned(), estrofa: i };
    let b = button(row![barra, column![].push(rotulo).push(letra).spacing(2).width(Fill)].spacing(21))
        .padding(Padding { top: 8.0, right: 10.0, bottom: 10.0, left: 0.0 })
        .width(Fill)
        .on_press(Msj::Estado(clic))
        .style(fila_estilo(lista));
    container(b).id(fila_id(i as u16 + 1)).into()
}

/// Una canción encontrada, entre los versículos.
pub(super) fn hallada<'a>(c: &Cancion, i: usize, ancho: f32) -> Element<'a, Msj> {
    let titulo = corto(c.titulo(), 34);
    let queda = ancho - 86.0 - titulo.chars().count() as f32 * 9.0;
    let letra = c.estrofas().get(i).map(|e| e.renglones.join(" / ")).unwrap_or_default();
    let comienzo = if queda > 40.0 { primeras(&letra, (queda / 7.2) as usize) } else { String::new() };
    row![
        icono("music", 16.0, p::TENUE),
        text(titulo).size(17).font(SANS_SEMI).wrapping(iced::widget::text::Wrapping::None),
        container(text(comienzo).size(15).color(p::TENUE).wrapping(iced::widget::text::Wrapping::None))
            .width(Fill)
            .clip(true),
    ]
    .spacing(10)
    .align_y(Center)
    .into()
}

/// El formulario de una canción.
pub(super) fn formulario<'a>(app: &'a App, b: &'a Borrador) -> Element<'a, Msj> {
    let etiqueta = |t: &'static str| text(t).size(15).color(p::TENUE);
    let escribir = |f: fn(String) -> Escrito| move |x| Msj::EscribirCancion(f(x));
    let datos = row![
        column![
            etiqueta(t("cancion.titulo")),
            campo(TITULO, t("cancion.titulo_ejemplo"), &b.titulo, escribir(Escrito::Titulo))
                .on_submit(Msj::GuardarCancion)
        ]
        .spacing(6)
        .width(Length::FillPortion(3)),
        column![
            etiqueta(t("cancion.autor")),
            campo("autor", t("cancion.autor_ejemplo"), &b.autor, escribir(Escrito::Autor))
                .on_submit(Msj::GuardarCancion)
        ]
        .spacing(6)
        .width(Length::FillPortion(2)),
    ]
    .spacing(12);
    let aviso = app.estado.aviso.as_ref();
    let renglones = aviso.map_or(0.0, |a| (a.chars().count() / 80 + 1) as f32);
    let de_aviso = if renglones > 0.0 { renglones * 21.0 + 16.0 } else { 0.0 };
    // Lo que no sale y en qué orden sale lo demás. Una canción larga no empuja
    // los botones: se desplaza.
    let mut notas = Vec::new();
    if !b.sueltos.is_empty() {
        let nombres = b.sueltos.iter().map(|r| format!("«{r}»")).collect::<Vec<_>>().join(", ");
        notas.push(tf("cancion.sueltos", &[&nombres]));
    }
    if !b.orden.is_empty() {
        notas.push(tf("cancion.orden", &[&b.orden]));
    }
    let hay: usize = notas.iter().map(|n| n.chars().count() / 90 + 1).sum();
    let de_notas = hay.min(if app.tam_panel.height < 700.0 { 2 } else { 4 }) as f32 * 19.0;
    let notas = (hay > 0).then(|| {
        let una = |n| {
            let n = text(n).size(14).line_height(LineHeight::Absolute(19.0.into())).color(p::TENUE).width(Fill);
            n.wrapping(iced::widget::text::Wrapping::WordOrGlyph).into()
        };
        container(super::desplazable(column(notas.into_iter().map(una)).into())).max_height(de_notas)
    });
    let de_notas = if hay > 0 { de_notas + 6.0 } else { 0.0 };
    // La letra ocupa lo que haya; lo demás queda siempre a la vista.
    // Renglones enteros: el último no queda cortado.
    let entran = ((app.tam_panel.height - 418.0 - de_aviso - de_notas) / RENGLON).floor().clamp(4.0, 19.0);
    let letra = text_editor(&b.letra)
        .id(LETRA)
        .placeholder(t("cancion.letra_ejemplo"))
        .on_action(|a| Msj::EscribirCancion(Escrito::Letra(a)))
        .height(entran * RENGLON + 18.0)
        .size(17)
        .line_height(LineHeight::Absolute(RENGLON.into()))
        .padding([9, 12])
        .style(|_, s| text_editor::Style {
            background: Background::Color(p::CAMPO),
            border: Border {
                color: if matches!(s, text_editor::Status::Focused { .. }) { p::CELESTE } else { p::CAMPO_BORDE },
                width: 1.0,
                radius: 7.0.into(),
            },
            placeholder: p::AYUDA,
            value: p::TINTA,
            selection: Color { a: 0.35, ..p::CELESTE },
        });
    let pantallas = match b.pantallas {
        None | Some(0) => String::new(),
        Some(1) => t("cancion.una_pantalla").to_owned(),
        Some(n) => tf("cancion.pantallas", &[&n]),
    };
    let ayuda = text(t("cancion.letra_ayuda")).size(14).line_height(1.35).color(p::TENUE);
    let botones = row![
        boton(None, Some(t("guardar")), None, Tipo::Primario, Some(Msj::GuardarCancion)),
        boton(None, Some(t("cancelar")), None, Tipo::Borde, Some(Msj::SoltarCancion))
    ]
    .spacing(8);
    let aviso = aviso.map(|a| {
        text(a.clone())
            .size(15)
            .line_height(1.4)
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
            .color(color_aviso(a))
    });
    column![
        text(t(if b.antes.is_some() { "cancion.corregir" } else { "cancion.nueva" })).size(26).font(SERIF_SEMI),
        datos,
        column![row![etiqueta(t("cancion.letra")).width(Fill), text(pantallas).size(14).color(p::TENUE)], letra, ayuda]
            .push(notas)
            .spacing(6),
        casilla(b.pie, t("cancion.con_pie"), |v| Msj::EscribirCancion(Escrito::Pie(v))),
    ]
    .push(aviso)
    .push(botones)
    .spacing(16)
    .into()
}
