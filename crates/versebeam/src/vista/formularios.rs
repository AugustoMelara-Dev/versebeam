//! Lo que se abre encima del panel: Ajustes, las preguntas y las teclas.

use super::*;
use iced::widget::column;

pub(super) fn confirmacion<'a>(c: Confirmacion) -> Element<'a, Msj> {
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
        let (tipo, tecla) = if i == 0 {
            (Tipo::Primario, Some("Ctrl Enter"))
        } else {
            (Tipo::Borde, (m == Mensaje::Cancelar).then_some("Esc"))
        };
        let (_, tinta) = colores_boton(tipo);
        let mut r = row![text(t).size(15).font(if i == 0 { SANS_SEMI } else { SANS })].spacing(10).align_y(Center);
        if let Some(k) = tecla {
            r = r.push(text(k).size(13).color(con(tinta, 0.7)));
        }
        button(container(r).center_y(Fill))
            .height(38)
            .padding([0, 12])
            .on_press(Msj::Estado(m))
            .style(estilo(tipo, true))
            .into()
    });
    column![text(pregunta).size(18).line_height(1.45), row(botones).spacing(8)].spacing(22).into()
}

/// Todas las teclas, para el que no las sabe (F1).
pub(super) fn teclas<'a>() -> Element<'a, Msj> {
    const TECLAS: [(&str, &str); 16] = [
        ("F5", "teclas.f5"),
        ("Enter", "teclas.enter"),
        ("↓  ↑", "teclas.flechas"),
        ("F6", "teclas.f6"),
        ("F7", "teclas.f7"),
        ("F8", "teclas.f8"),
        ("Esc", "teclas.esc"),
        ("Tab", "teclas.tab"),
        ("Ctrl L", "teclas.ctrl_l"),
        ("Ctrl ↓  ↑", "teclas.ctrl_flechas"),
        ("Ctrl Z", "teclas.ctrl_z"),
        ("Ctrl M", "teclas.ctrl_m"),
        ("Ctrl D", "teclas.ctrl_d"),
        ("Ctrl B", "teclas.ctrl_b"),
        ("Ctrl T", "teclas.ctrl_t"),
        ("Ctrl +  −", "teclas.ctrl_letra"),
    ];
    let filas = TECLAS.map(|(k, que)| {
        row![text(k).size(15).font(SANS_SEMI).width(96), text(t(que)).size(15).color(p::TENUE)].height(26).into()
    });
    column![
        text(t("teclas")).size(24).font(SERIF_SEMI),
        column(filas),
        boton(None, Some(t("cerrar")), Some("Esc"), Tipo::Borde, Some(Msj::Teclas))
    ]
    .spacing(16)
    .into()
}

/// Los avisos de algo que salió bien no van del color de los problemas.
pub(crate) fn color_aviso(aviso: &str) -> Color {
    const BIEN: [&str; 16] = [
        "aviso.portada_guardada",
        "aviso.fondo_con_ctrl_t",
        "aviso.biblia_nueva",
        "aviso.biblia_nueva_uno",
        "cancion.borrada",
        "cancion.guardada",
        "cancion.guardada_en_vivo",
        "canciones.sumada",
        "canciones.sumadas",
        "config.exportada",
        "config.importada",
        "lista.sumado",
        "lista.sumados",
        "segunda.lista",
        "segunda.ahora",
        "voz.lista",
    ];
    let novedad = aviso.starts_with(concat!("Versebeam ", env!("CARGO_PKG_VERSION"), ": "));
    let bien = novedad || BIEN.iter().any(|c| versebeam_core::textos::sale_de(aviso, c));
    if bien { p::TINTA } else { p::AVISO }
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
        placeholder: p::AYUDA,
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

/// Una de dos: la elegida lleva el borde celeste.
fn opcion<'a>(dice: &'static str, letra: Font, elegida: bool, m: Msj) -> Element<'a, Msj> {
    button(container(text(dice).size(16).font(letra)).center_y(Fill))
        .height(38)
        .padding([0, 14])
        .on_press(m)
        .style(move |t, s| {
            let e = estilo(Tipo::Borde, true)(t, s);
            let borde = Border { color: p::CELESTE, width: 2.0, ..e.border };
            if elegida { button::Style { border: borde, ..e } } else { e }
        })
        .into()
}

/// Cómo se ve la proyección: la muestra, la letra, la alineación y el fondo.
fn apariencia(app: &App) -> Element<'_, Msj> {
    let a = app.borrador_apariencia;
    let tipo = |sans| Msj::BorradorApariencia(Apariencia { sans, ..a });
    let lado = |centro| Msj::BorradorApariencia(Apariencia { centro, ..a });
    let etiqueta = |t: &'static str| text(t).size(15).color(p::TENUE);
    let muestra = app.muestra.as_ref().map(|m| previa(app, m, app.fondo_de_muestra(), 320.0));
    column![]
        .push(etiqueta(t("ajustes.apariencia")))
        .push(muestra)
        .push(
            row![
                opcion(t("ajustes.letra_clasica"), SERIF, !a.sans, tipo(false)),
                opcion(t("ajustes.letra_moderna"), SANS_SEMI, a.sans, tipo(true)),
                Space::new().width(12),
                opcion(t("ajustes.a_la_izquierda"), SANS, !a.centro, lado(false)),
                opcion(t("ajustes.al_centro"), SANS, a.centro, lado(true)),
            ]
            .spacing(8),
        )
        .push(Space::new().height(4))
        .push(etiqueta(t("ajustes.fondo_propio")))
        .push(elegir_propio(app))
        .spacing(8)
        .into()
}

/// Una casilla con su texto.
pub(super) fn casilla<'a>(valor: bool, t: &'static str, f: impl Fn(bool) -> Msj + 'a) -> Element<'a, Msj> {
    checkbox(valor)
        .label(t)
        .on_toggle(f)
        .size(18)
        .text_size(16)
        .spacing(10)
        .style(|_, s| {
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
        .into()
}

/// Ajustes: los datos de la iglesia y la Biblia.
pub(super) fn ajustes(app: &App) -> Element<'_, Msj> {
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
    cuerpo = cuerpo
        .push(apariencia(app))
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
    let botones = row![
        boton(None, Some(t("guardar")), None, Tipo::Primario, Some(Msj::GuardarPortada)),
        boton(None, Some(t("cancelar")), None, Tipo::Borde, Some(Msj::Estado(Mensaje::Cancelar)))
    ]
    .spacing(8);
    // Si no entra en el panel, los campos se desplazan; el aviso, Guardar y
    // Cancelar quedan fijos abajo, a la vista. Abre arriba, donde se escribe.
    // La barra va en el margen derecho propio (ver `panel`): no pisa nada.
    let mut alto = (app.tam_panel.height - 170.0).max(120.0);
    // Lo que no dejó guardar (o por qué se abrió), arriba de los botones. Uno
    // larguísimo también se desplaza.
    let aviso = app.estado.aviso.as_ref().map(|a| {
        let renglones = (a.chars().count() / 55 + 1) as f32;
        let suyo = (renglones * 21.0).min(alto * 0.6);
        alto -= suyo + 18.0;
        let dice = text(a.clone())
            .size(15)
            .line_height(1.4)
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
            .color(color_aviso(a));
        container(desplazable(dice.into())).max_height(suyo)
    });
    let margen_barra = iced::Padding { right: MARGEN_BARRA, ..iced::Padding::ZERO };
    let campos =
        iced::widget::scrollable(cuerpo.padding(margen_barra)).id(crate::app::AJUSTES).height(iced::Length::Shrink);
    column![container(campos).max_height(alto)].push(aviso).push(botones).spacing(18).into()
}

/// Lo que la hoja de Ajustes le deja a la barra de desplazamiento a la derecha.
pub(super) const MARGEN_BARRA: f32 = 14.0;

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
