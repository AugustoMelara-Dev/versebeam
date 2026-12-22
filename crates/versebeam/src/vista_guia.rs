//! Cómo se ve la guía: a la izquierda lo que se hace, a la derecha lo que
//! vería la iglesia.

use crate::app::{App, CIUDAD, Msj, NOMBRE, PRACTICA};
use crate::guia::{Guia, Paso, TAREAS, Toque};
use crate::vista::{
    Lienzo, SANS_SEMI, SERIF_SEMI, Tipo, boton, campo, color_aviso, elegir_propio, estilo, fondo, icono, p, pantalla,
    previa,
};
use iced::widget::{Space, button, column, container, image, row, scrollable, space, text};
use iced::{Background, Border, Center, Element, Fill, Padding};
use versebeam_core::estado::{Fondo, Mensaje};
use versebeam_core::textos::{t, tf};

pub fn guia<'a>(app: &'a App, g: &'a Guia) -> Element<'a, Msj> {
    let tam = app.tam_panel;
    let ancho = (tam.width - 64.0 - 48.0).min(1180.0);
    let izquierda = (ancho * 0.42).max(380.0);
    // La muestra también tiene que entrar a lo alto.
    let derecha = (ancho - izquierda - 40.0).min((tam.height - 260.0) * 16.0 / 9.0);

    let (titulo, ayuda) = match g.paso {
        Paso::Iglesia => ("guia.iglesia", "guia.iglesia.ayuda"),
        Paso::Fondo => ("guia.fondo", "guia.fondo.ayuda"),
        Paso::Pantallas => ("guia.pantallas", "guia.pantallas.ayuda"),
        Paso::Practica => ("guia.practica", "guia.practica.ayuda"),
    };
    let contenido = match g.paso {
        Paso::Iglesia => iglesia(app),
        Paso::Fondo => fondos(app, g),
        Paso::Pantallas => pantallas(app),
        Paso::Practica => practica(g),
    };
    let mut lado = column![
        column![text(t(titulo)).size(30).font(SERIF_SEMI), text(t(ayuda)).size(16).line_height(1.45).color(p::TENUE)]
            .spacing(8),
        contenido
    ]
    .spacing(24)
    .width(izquierda);
    if let Some(a) = &app.estado.aviso {
        lado = lado.push(text(a.clone()).size(15).line_height(1.4).color(color_aviso(a)));
    }
    let cuerpo = row![
        scrollable(lado.padding(Padding { right: 14.0, ..Padding::ZERO })).height(Fill).width(izquierda),
        muestra(app, g, derecha)
    ]
    .spacing(40)
    .height(Fill);

    let arriba = row![
        image(app.icono.clone()).width(32).height(32),
        text("Versebeam").size(18).font(SANS_SEMI),
        space().width(Fill),
        boton(None, Some(t("guia.saltar")), None, Tipo::Tenue, Some(Toque::Saltar.into())),
    ]
    .spacing(12)
    .align_y(Center);

    let puntos = Paso::TODOS.map(|x| {
        let color = if x as usize <= g.paso as usize { p::CELESTE } else { p::LINEA };
        container(Space::new().width(if x == g.paso { 28 } else { 10 }).height(6))
            .style(move |_| container::Style {
                background: Some(Background::Color(color)),
                border: Border { radius: 3.0.into(), ..Border::default() },
                ..container::Style::default()
            })
            .into()
    });
    let mut abajo = row![
        row(puntos).spacing(6),
        text(tf("guia.paso", &[&g.paso.numero(), &Paso::TODOS.len()])).size(15).color(p::TENUE),
        space().width(Fill),
    ]
    .spacing(14)
    .align_y(Center);
    if g.paso != Paso::Iglesia {
        abajo = abajo.push(boton(None, Some(t("guia.atras")), None, Tipo::Borde, Some(Toque::Atras.into())));
    }
    let seguir = if g.paso == Paso::Practica { t("guia.empezar") } else { t("guia.siguiente") };
    abajo = abajo.push(boton(None, Some(seguir), None, Tipo::Primario, Some(Toque::Siguiente.into())));

    let todo = column![arriba, cuerpo, abajo].spacing(36).width(ancho);
    container(todo).center_x(Fill).height(Fill).padding([28, 32]).style(fondo(p::PAGINA)).into()
}

/// A la derecha: el proyector como quedaría con lo elegido.
fn muestra<'a>(app: &'a App, g: &'a Guia, ancho: f32) -> Element<'a, Msj> {
    let e = &g.practica.estado;
    let dibujo = match g.paso {
        Paso::Iglesia => app.portada_guia.as_ref().map(|(c, _)| previa(app, c, g.fondo, ancho)),
        Paso::Fondo | Paso::Pantallas => app.muestra.as_ref().map(|c| previa(app, c, g.fondo, ancho)),
        Paso::Practica => {
            let (cuadro, anterior) = e.proyeccion();
            let l = Lienzo {
                cuadro,
                anterior,
                fondo: e.fondo,
                logo: None,
                laminas: &app.laminas,
                fotos: &app.fotos,
                portadas: &[],
                ventana: false,
                esquina: false,
                logo_anterior: None,
                esquina_anterior: false,
                atenuado: false,
                tocable: false,
            };
            Some(pantalla(e, Some(l), ancho, 1.0))
        }
    };
    let rotulo = if g.paso == Paso::Practica { t("guia.de_mentira") } else { t("guia.asi_se_ve") };
    column![text(rotulo).size(15).color(p::TENUE), dibujo.unwrap_or_else(|| Space::new().into())]
        .spacing(10)
        .width(ancho)
        .into()
}

fn iglesia(app: &App) -> Element<'_, Msj> {
    let etiqueta = |c: &str| text(t(c)).size(15).color(p::TENUE);
    let seguir = || Msj::from(Toque::Siguiente);
    let elegir = if app.logo_borrador.is_some() { t("guia.cambiar_logo") } else { t("guia.elegir_logo") };
    let mut logo = row![boton(Some("upload"), Some(elegir), None, Tipo::Borde, Some(Msj::ElegirLogo))].spacing(8);
    if app.logo_borrador.is_some() {
        logo = logo.push(boton(Some("x"), Some(t("ajustes.quitar")), None, Tipo::Tenue, Some(Msj::QuitarLogo)));
    }
    column![
        column![
            etiqueta("ajustes.nombre"),
            campo(NOMBRE, t("ajustes.nombre_ejemplo"), &app.borrador.nombre, Msj::BorradorNombre).on_submit(seguir())
        ]
        .spacing(6),
        column![
            etiqueta("ajustes.ciudad"),
            campo(CIUDAD, t("ajustes.ciudad_ejemplo"), &app.borrador.ciudad, Msj::BorradorCiudad).on_submit(seguir())
        ]
        .spacing(6),
        column![etiqueta("guia.logo"), logo].spacing(8),
    ]
    .spacing(18)
    .into()
}

fn fondos<'a>(app: &'a App, g: &'a Guia) -> Element<'a, Msj> {
    let opcion = |f: Fondo, nombre: &'static str, ayuda: &'static str| {
        let elegido = g.fondo == f;
        button(
            row![
                column![text(t(nombre)).size(16).font(SANS_SEMI), text(t(ayuda)).size(14).color(p::TENUE)]
                    .spacing(2)
                    .width(Fill),
                text(if elegido { "✓" } else { "" }).size(18).font(SANS_SEMI).color(p::CELESTE)
            ]
            .align_y(Center),
        )
        .padding([10, 14])
        .width(Fill)
        .on_press(Toque::Fondo(f).into())
        .style(move |tema, s| {
            let mut b = estilo(Tipo::Borde, true)(tema, s);
            if elegido {
                b.border.color = p::CELESTE;
            }
            b
        })
    };
    column![
        column![
            opcion(Fondo::Lamina, "fondo.lamina", "guia.fondo.lamina"),
            opcion(Fondo::Oscuro, "fondo.oscuro", "guia.fondo.oscuro"),
            opcion(Fondo::Claro, "fondo.claro", "guia.fondo.claro"),
        ]
        .spacing(8),
        column![text(t("guia.fondo.propio")).size(15).color(p::TENUE), elegir_propio(app)].spacing(10),
    ]
    .spacing(20)
    .into()
}

fn pantallas(app: &App) -> Element<'_, Msj> {
    let e = &app.estado;
    let pa = &e.pantallas;
    let otras: Vec<_> = pa.lista.iter().filter(|s| Some(s.id) != pa.panel).collect();
    let (color, titulo, ayuda) = if pa.duplicadas {
        (p::AVISO, t("pantallas.duplicadas").to_owned(), t("guia.pantallas.duplicadas"))
    } else if let Some(d) = otras.iter().find(|s| Some(s.id) == e.elegida).or(otras.first()) {
        (p::CELESTE, tf("guia.pantallas.lista", &[&d.ancho, &d.alto]), t("guia.pantallas.lista.ayuda"))
    } else {
        (p::TENUE, t("guia.pantallas.una").to_owned(), t("guia.pantallas.una.ayuda"))
    };
    let mut c = column![
        row![icono("projector", 22.0, color), text(titulo).size(18).font(SANS_SEMI)].spacing(12).align_y(Center),
        text(ayuda).size(15).line_height(1.45).color(p::TENUE)
    ]
    .spacing(12);
    if pa.duplicadas {
        let extender = Some(Msj::Estado(Mensaje::Extender));
        c = c.push(boton(None, Some(t("confirmar.extender")), None, Tipo::Primario, extender));
    }
    if otras.len() > 1 {
        let destino = e.elegida.or(otras.first().map(|s| s.id));
        let botones = otras.iter().enumerate().map(|(i, s)| {
            let tipo = if destino == Some(s.id) { Tipo::Primario } else { Tipo::Borde };
            let nombre = tf("pantalla.n", &[&(i + 2)]);
            boton(Some("projector"), Some(&nombre), None, tipo, Some(Msj::Estado(Mensaje::ElegirPantalla(s.id))))
        });
        c = c.push(row(botones).spacing(8));
    }
    c.into()
}

fn practica(g: &Guia) -> Element<'_, Msj> {
    let pr = &g.practica;
    let tareas = TAREAS.iter().enumerate().map(|(i, clave)| {
        let (marca, color) = match i.cmp(&pr.hechas) {
            std::cmp::Ordering::Less => ("✓".to_owned(), p::CELESTE),
            std::cmp::Ordering::Equal => ((i + 1).to_string(), p::TINTA),
            std::cmp::Ordering::Greater => ((i + 1).to_string(), p::TENUE),
        };
        let fuente = if i == pr.hechas { SANS_SEMI } else { crate::vista::SANS };
        row![
            container(text(marca).size(16).font(SANS_SEMI).color(color)).width(22),
            text(t(clave)).size(16).font(fuente).color(if i == pr.hechas { p::TINTA } else { p::TENUE })
        ]
        .spacing(10)
        .into()
    });
    let mut c = column![
        campo(PRACTICA, "jn316", &pr.estado.consulta, |s| Toque::Practica(Mensaje::Escribir(s)).into()),
        column(tareas).spacing(12)
    ]
    .spacing(20);
    if pr.termino() {
        c = c.push(text(t("guia.practica.listo")).size(16).font(SANS_SEMI).color(p::CELESTE));
    } else if let Some(a) = &pr.estado.aviso {
        c = c.push(text(a.clone()).size(15).color(p::AVISO));
    }
    c.into()
}
