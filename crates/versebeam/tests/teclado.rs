//! Qué mensaje manda cada tecla.

use iced::keyboard::{Key, Modifiers, key::Named};
use iced::window;
use std::sync::Arc;
use versebeam::app::App;
use versebeam_core::{
    Biblia,
    estado::{Estado, Mensaje},
};

fn app() -> App {
    App::new(Estado::new(Arc::new(Biblia::rv1909())))
}

#[test]
fn teclado_las_teclas_del_culto() {
    let a = app();
    let w = window::Id::unique();
    let n = |k| a.tecla(&Key::Named(k), Modifiers::empty(), w);
    assert_eq!(n(Named::F5), Some(Mensaje::Presentar));
    assert_eq!(n(Named::F6), Some(Mensaje::Portada));
    assert_eq!(n(Named::Enter), Some(Mensaje::Enter));
    assert_eq!(n(Named::ArrowDown), Some(Mensaje::Siguiente));
    assert_eq!(n(Named::PageDown), Some(Mensaje::Siguiente));
    assert_eq!(n(Named::ArrowUp), Some(Mensaje::Anterior));
    assert_eq!(n(Named::PageUp), Some(Mensaje::Anterior));
    assert_eq!(n(Named::Escape), Some(Mensaje::Escape));
    let c = |s: &str, m| a.tecla(&Key::Character(s.into()), m, w);
    // La tecla de los atajos es la del sistema: Ctrl en Windows y Cmd en macOS.
    assert_eq!(c("+", Modifiers::COMMAND), Some(Mensaje::Letra(1)));
    assert_eq!(c("=", Modifiers::COMMAND), Some(Mensaje::Letra(1)));
    assert_eq!(c("-", Modifiers::COMMAND), Some(Mensaje::Letra(-1)));
    assert_eq!(c("t", Modifiers::COMMAND), Some(Mensaje::Fondo));
    // Fuera del panel (proyección al frente) el control remoto pone negro.
    assert_eq!(c("b", Modifiers::empty()), Some(Mensaje::Negro));
    assert_eq!(c("B", Modifiers::empty()), Some(Mensaje::Negro));
    assert_eq!(c(".", Modifiers::empty()), Some(Mensaje::Negro));
    // Una letra cualquiera no manda nada: la escribe el buscador.
    assert_eq!(c("j", Modifiers::empty()), None);
    assert_eq!(c("t", Modifiers::empty()), None);
}

#[test]
fn teclado_preparar_y_marcar() {
    let a = app();
    let w = window::Id::unique();
    let n = |k, m| a.tecla(&Key::Named(k), m, w);
    assert_eq!(n(Named::Tab, Modifiers::empty()), Some(Mensaje::Marcar(1)));
    assert_eq!(n(Named::Tab, Modifiers::SHIFT), Some(Mensaje::Marcar(-1)));
    assert_eq!(n(Named::ArrowDown, Modifiers::COMMAND), Some(Mensaje::DeLaLista(1)));
    assert_eq!(n(Named::ArrowUp, Modifiers::COMMAND), Some(Mensaje::DeLaLista(-1)));
    let teclas = [
        ("l", Mensaje::Anotar),
        ("z", Mensaje::Volver),
        ("m", Mensaje::MarcarFrase),
        ("d", Mensaje::Doble),
        ("b", Mensaje::Intercambiar),
    ];
    for (k, m) in teclas {
        assert_eq!(a.tecla(&Key::Character(k.into()), Modifiers::COMMAND, w), Some(m), "Ctrl {k}");
    }
}
