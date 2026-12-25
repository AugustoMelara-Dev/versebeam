//! Abrir y cerrar algo encima del panel no le saca el foco al buscador ni mueve
//! la página. Se arma la interfaz como en la app, cuadro a cuadro, sin ventana.

use iced::advanced::renderer::Headless;
use iced::advanced::widget::operation::{Focusable, Outcome, Scrollable, focusable};
use iced::advanced::{clipboard, mouse, widget::Operation};
use iced::futures::{FutureExt, StreamExt};
use iced::keyboard::{self, Key, Location, Modifiers, key::Code, key::Named, key::Physical};
use iced::{Event, Pixels, Point, Rectangle, Renderer, Size, Vector, widget::Id, window};
use iced_test::runtime::{
    Action, task,
    user_interface::{Cache, UserInterface},
};
use std::sync::Arc;
use versebeam::{
    app::{Msj, evento},
    canciones::Escrito,
    captura::Ensayo,
    vista,
};
use versebeam_core::{Biblia, estado::Mensaje};

/// Dónde está el foco y cuánto bajó la página.
#[derive(Default)]
struct Mirar {
    foco: Option<Id>,
    bajada: Option<f32>,
}

impl Operation for Mirar {
    fn traverse(&mut self, o: &mut dyn FnMut(&mut dyn Operation)) {
        o(self);
    }
    fn focusable(&mut self, id: Option<&Id>, _: Rectangle, s: &mut dyn Focusable) {
        if s.is_focused() {
            self.foco = id.cloned();
        }
    }
    fn scrollable(&mut self, id: Option<&Id>, _: Rectangle, _: Rectangle, t: Vector, _: &mut dyn Scrollable) {
        if id.is_some() {
            self.bajada = self.bajada.or(Some(t.y));
        }
    }
}

struct Panel {
    e: Ensayo,
    r: Renderer,
    cache: Option<Cache>,
    id: window::Id,
}

impl Panel {
    fn new() -> Self {
        let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
        e.pantallas(&[(1366, 768), (1920, 1080)], false);
        let r = Renderer::new(vista::SANS, Pixels(16.0), Some("tiny-skia"));
        let r = iced::futures::executor::block_on(r).expect("sin placa");
        Self { e, r, cache: Some(Cache::default()), id: window::Id::unique() }
    }

    /// Un cuadro: lo que pide `op` y lo que hace `evento`.
    fn cuadro(&mut self, op: Option<Box<dyn Operation>>, evento: Option<Event>) -> (Mirar, Vec<Msj>) {
        let cache = self.cache.take().unwrap_or_default();
        let mut ui = UserInterface::build(vista::panel(&self.e.app), Size::new(1366.0, 768.0), cache, &mut self.r);
        let mut op = op;
        while let Some(mut o) = op.take() {
            ui.operate(&self.r, o.as_mut());
            if let Outcome::Chain(s) = o.finish() {
                op = Some(s);
            }
        }
        let mut ms = Vec::new();
        let evento = evento.as_slice();
        let _ = ui.update(evento, mouse::Cursor::Unavailable, &mut self.r, &mut clipboard::Null, &mut ms);
        let mut m = Mirar::default();
        ui.operate(&self.r, &mut m);
        self.cache = Some(ui.into_cache());
        (m, ms)
    }

    /// Aplica lo que la app le pide a la interfaz, como la app de verdad.
    fn mandar(&mut self, m: Msj) {
        let Some(mut pedidos) = task::into_stream(self.e.app.update(m)) else { return };
        let mut esperas = 0;
        // iced hace esperar un turno a cada respuesta: un «todavía no» no es el final.
        while esperas < 10 {
            let x = match pedidos.next().now_or_never() {
                Some(Some(x)) => x,
                Some(None) => break,
                None => {
                    esperas += 1;
                    continue;
                }
            };
            match x {
                Action::Widget(op) => drop(self.cuadro(Some(op), None)),
                Action::Output(m) => self.mandar(m),
                _ => {}
            }
        }
        self.cuadro(None, None);
    }

    /// Un clic de verdad en un punto del panel.
    fn clic(&mut self, x: f32, y: f32) {
        let izquierdo = mouse::Button::Left;
        for e in [mouse::Event::ButtonPressed(izquierdo), mouse::Event::ButtonReleased(izquierdo)] {
            let cache = self.cache.take().unwrap_or_default();
            let mut ui = UserInterface::build(vista::panel(&self.e.app), Size::new(1366.0, 768.0), cache, &mut self.r);
            let (e, mut ms) = (Event::Mouse(e), Vec::new());
            let donde = mouse::Cursor::Available(Point::new(x, y));
            let (_, estados) = ui.update(std::slice::from_ref(&e), donde, &mut self.r, &mut clipboard::Null, &mut ms);
            self.cache = Some(ui.into_cache());
            ms.extend(evento(e, estados[0], self.id));
            for m in ms {
                self.mandar(m);
            }
        }
    }

    fn foco(&mut self) -> Option<Id> {
        self.cuadro(None, None).0.foco
    }

    /// Una tecla de verdad: primero la recibe la interfaz y después la app.
    /// Devuelve si la app pidió algo (el foco).
    fn tecla(&mut self, k: Key, mods: Modifiers, texto: Option<&str>) -> bool {
        let evento = Event::Keyboard(keyboard::Event::KeyPressed {
            key: k.clone(),
            modified_key: k.clone(),
            physical_key: Physical::Code(Code::KeyA),
            location: Location::Standard,
            modifiers: mods,
            text: texto.map(Into::into),
            repeat: false,
        });
        let (_, ms) = self.cuadro(None, Some(evento));
        for m in ms {
            let _ = self.e.app.update(m);
        }
        let pide = self.e.app.update(Msj::Tecla(k, mods, self.id)).units() > 0;
        self.cuadro(None, None);
        pide
    }
}

fn enfocar() -> Box<dyn Operation> {
    Box::new(focusable::focus::<()>(Id::new("buscar")))
}

#[test]
fn despues_de_f1_o_ctrl_t_lo_que_se_escribe_entra() {
    let f1 = || (Key::Named(Named::F1), Modifiers::empty());
    let ctrl_t = || (Key::Character("t".into()), Modifiers::COMMAND);
    for (abrir, cerrar) in [(f1(), Named::Escape), (f1(), Named::F1), (ctrl_t(), Named::Escape)] {
        let mut p = Panel::new();
        p.e.enviar(Mensaje::Presentar);
        p.e.enviar(Mensaje::Escribir("juan 3 16".into()));
        p.e.enviar(Mensaje::Enter);
        p.cuadro(Some(enfocar()), None);
        let (k, mods) = abrir;
        assert!(p.tecla(k, mods, None), "al abrir no pide el foco");
        assert!(p.cuadro(None, None).0.foco.is_some(), "al abrir se perdió el foco");
        // Esc le saca el foco al campo: la app lo tiene que devolver.
        assert!(p.tecla(Key::Named(cerrar), Modifiers::empty(), None), "al cerrar no pide el foco");
        p.cuadro(Some(enfocar()), None);
        for x in "salmos 23 1".chars() {
            let x = x.to_string();
            p.tecla(Key::Character(x.as_str().into()), Modifiers::empty(), Some(&x));
        }
        p.tecla(Key::Named(Named::Enter), Modifiers::empty(), None);
        let vivo = p.e.app.estado.vivo().map(|v| v.pasaje.titulo());
        assert_eq!(vivo.as_deref(), Some("Salmos 23:1"));
    }
}

/// Un clic en un lugar vacío o en un botón le saca el foco al campo: lo que se
/// escribía se perdía y Enter mandaba lo que estaba listo de antes.
#[test]
fn despues_de_un_clic_lo_que_se_escribe_entra() {
    // Al lado del título, abajo del monitor, en la barra, el micrófono y el buscador.
    for (x, y) in [(500.0, 90.0), (1100.0, 740.0), (480.0, 10.0), (430.0, 730.0), (200.0, 30.0)] {
        let mut p = Panel::new();
        p.e.enviar(Mensaje::Presentar);
        p.e.enviar(Mensaje::Escribir("juan 3 16".into()));
        p.e.enviar(Mensaje::Enter);
        p.cuadro(Some(enfocar()), None);
        p.clic(x, y);
        assert_eq!(p.foco(), Some(Id::new("buscar")), "después del clic en {x}, {y}");
        for c in "salmos 23 1".chars() {
            let c = c.to_string();
            p.tecla(Key::Character(c.as_str().into()), Modifiers::empty(), Some(&c));
        }
        p.tecla(Key::Named(Named::Enter), Modifiers::empty(), None);
        let vivo = p.e.app.estado.vivo().map(|v| v.pasaje.titulo());
        assert_eq!(vivo.as_deref(), Some("Salmos 23:1"), "clic en {x}, {y}");
    }
    // Con un formulario abierto vuelve a su campo, no al buscador de atrás; y
    // un clic en otro campo lo deja donde se tocó.
    for (abrir, campo) in [(Msj::Estado(Mensaje::EditarIglesia), "nombre"), (Msj::EditarCancion(None), "titulo")] {
        let mut p = Panel::new();
        p.mandar(abrir);
        assert_eq!(p.foco(), Some(Id::new(campo)));
        p.clic(683.0, 745.0);
        assert_eq!(p.foco(), Some(Id::new(campo)), "clic afuera de {campo}");
        if campo == "titulo" {
            p.clic(683.0, 350.0);
            assert_eq!(p.foco(), Some(Id::new("letra")));
            // Escribiendo la letra, un clic afuera o en la casilla del pie no
            // manda lo que sigue al título: ahí Enter guardaría.
            for (x, y) in [(683.0, 745.0), (342.0, 636.0)] {
                p.clic(x, y);
                assert_eq!(p.foco(), Some(Id::new("letra")), "clic en {x}, {y}");
            }
        } else {
            // Con Tab también se pasa de campo.
            p.mandar(Msj::Tecla(Key::Named(Named::Tab), Modifiers::empty(), p.id));
            assert_eq!(p.foco(), Some(Id::new("ciudad")));
            p.clic(683.0, 745.0);
            assert_eq!(p.foco(), Some(Id::new("ciudad")));
        }
    }
}

#[test]
fn un_formulario_que_vuelve_recibe_lo_que_se_escribe() {
    let esc = |p: &mut Panel| p.tecla(Key::Named(Named::Escape), Modifiers::empty(), None);
    // Ajustes con algo escrito, cerrado con Esc y vuelto a abrir.
    let mut p = Panel::new();
    let _ = p.e.app.update(Msj::Estado(Mensaje::EditarIglesia));
    p.cuadro(Some(Box::new(focusable::focus::<()>(Id::new(versebeam::app::NOMBRE)))), None);
    p.tecla(Key::Character("x".into()), Modifiers::empty(), Some("x"));
    assert_eq!(p.e.app.borrador.nombre, "x");
    esc(&mut p);
    let con_borrador = p.e.app.update(Msj::Estado(Mensaje::EditarIglesia)).units();
    let mut p = Panel::new();
    let sin_borrador = p.e.app.update(Msj::Estado(Mensaje::EditarIglesia)).units();
    assert!(con_borrador > 0 && con_borrador == sin_borrador, "{con_borrador} {sin_borrador}");
    // La pregunta de cerrar encima de un formulario, cancelada.
    for abrir in [Msj::Estado(Mensaje::EditarIglesia), Msj::EditarCancion(None)] {
        let mut p = Panel::new();
        p.e.app.panel = Some(p.id);
        p.e.enviar(Mensaje::Presentar);
        p.e.enviar(Mensaje::Escribir("juan 3 16".into()));
        p.e.enviar(Mensaje::Enter);
        let _ = p.e.app.update(abrir);
        let _ = p.e.app.update(Msj::BorradorNombre("a".into()));
        let _ = p.e.app.update(Msj::EscribirCancion(Escrito::Titulo("a".into())));
        for _ in 0..2 {
            let _ = p.e.app.update(Msj::CerrarVentana(p.id));
        }
        assert!(p.e.app.estado.confirmar.is_some());
        let tareas = p.e.app.update(Msj::Estado(Mensaje::Cancelar)).units();
        let e = &p.e.app.estado;
        assert!(e.confirmar.is_none() && (e.editar_cancion || e.editar_iglesia) && tareas > 0, "{tareas}");
    }
    // Una canción a medias que la X trae adelante.
    let mut p = Panel::new();
    p.e.app.panel = Some(p.id);
    let _ = p.e.app.update(Msj::EditarCancion(None));
    let _ = p.e.app.update(Msj::EscribirCancion(Escrito::Titulo("Una".into())));
    esc(&mut p);
    assert!(!p.e.app.estado.editar_cancion);
    let tareas = p.e.app.update(Msj::CerrarVentana(p.id)).units();
    assert!(p.e.app.estado.editar_cancion && tareas > 0, "{tareas}");
}

#[test]
fn abrir_algo_encima_no_mueve_la_pagina() {
    let mut p = Panel::new();
    p.e.enviar(Mensaje::Escribir("salmos 119 90".into()));
    let bajar = vista::arriba_de_la_lista(&p.e.app.estado).map(|d| Box::new(vista::AlVersiculo::new(d)) as _);
    p.cuadro(bajar, None);
    let antes = p.cuadro(None, None).0.bajada;
    assert!(antes.is_some_and(|y| y > 1000.0), "{antes:?}");
    let ajustes = [Msj::Estado(Mensaje::EditarIglesia), Msj::Estado(Mensaje::Cancelar)];
    let cancion = [Msj::EditarCancion(None), Msj::SoltarCancion];
    for [abrir, cerrar] in [[Msj::Teclas, Msj::Teclas], [Msj::MenuFondo, Msj::MenuFondo], ajustes, cancion] {
        let _ = p.e.app.update(abrir.clone());
        assert_eq!(p.cuadro(None, None).0.bajada, antes, "al abrir con {abrir:?}");
        // Con un formulario abierto, el buscador de atrás no escribe.
        if p.e.app.estado.editar_iglesia || p.e.app.estado.editar_cancion {
            let _ = p.e.app.update(Msj::Estado(Mensaje::Escribir("x".into())));
        }
        let _ = p.e.app.update(cerrar);
        assert_eq!(p.cuadro(None, None).0.bajada, antes, "al cerrar {abrir:?}");
    }
}
