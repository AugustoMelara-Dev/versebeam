//! Los botones del panel y la ayuda que sale al pasar el mouse.

use super::*;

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

pub(super) fn colores_boton(t: Tipo) -> (Option<Color>, Color) {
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
                color: if t == Tipo::Borde { p::CAMPO_BORDE } else { Color::TRANSPARENT },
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

pub(super) fn boton_ancho<'a>(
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
        Some(k) => con_ayuda(b.into(), tf("tecla", &[&k]), tooltip::Position::Bottom),
        None => b.into(),
    }
}

/// Un botón de solo ícono: su nombre y su tecla salen al pasar el mouse.
pub(super) fn boton_solo<'a>(
    icono_nombre: &str,
    nombre: &str,
    tecla: Option<&str>,
    tipo: Tipo,
    al_tocar: Option<Msj>,
) -> Element<'a, Msj> {
    let dice = tecla.map_or_else(|| nombre.to_owned(), |k| format!("{nombre} ({k})"));
    con_ayuda(boton(Some(icono_nombre), None, None, tipo, al_tocar), dice, tooltip::Position::Bottom)
}

pub(super) fn con_ayuda<'a>(e: Element<'a, Msj>, dice: String, donde: tooltip::Position) -> Element<'a, Msj> {
    let hoja = container(text(dice).size(13).color(p::TINTA)).padding([4, 8]).style(|_| container::Style {
        background: Some(Background::Color(p::CAMPO)),
        border: Border { color: p::CAMPO_BORDE, width: 1.0, radius: 5.0.into() },
        ..container::Style::default()
    });
    tooltip(e, hoja, donde).gap(6).into()
}

pub(super) fn linea<'a>(horizontal: bool) -> Element<'a, Msj> {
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
