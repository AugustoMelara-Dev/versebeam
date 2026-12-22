//! Con Ajustes o una pregunta abiertos, el teclado del panel no toca lo que
//! ve la iglesia; F8 apaga siempre.

use iced::keyboard::{Key, Modifiers, key::Named};
use iced::window;
use std::sync::Arc;
use versebeam::{app::Msj, captura::Ensayo};
use versebeam_core::{
    Biblia,
    estado::{Confirmacion, Cuadro, Mensaje},
};

fn en_vivo() -> Ensayo {
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(1366, 768), (1920, 1080)], false);
    e.enviar(Mensaje::Presentar);
    e.enviar(Mensaje::Escribir("jn 3:16".into()));
    e.enviar(Mensaje::Enter);
    e.enviar(Mensaje::Escribir("sal 23:1".into()));
    e.esperar(1000);
    e
}

fn tecla(e: &mut Ensayo, k: Key, m: Modifiers) {
    let _ = e.app.update(Msj::Tecla(k, m, window::Id::unique()));
}

fn cita(e: &Ensayo) -> String {
    match e.app.estado.visible() {
        Some(Cuadro::Diapositiva(d)) => d.cita.texto.clone(),
        otro => format!("{otro:?}"),
    }
}

#[test]
fn con_ajustes_o_una_pregunta_las_teclas_no_tocan_el_proyector() {
    let c = |t: &str| (Key::Character(t.into()), Modifiers::COMMAND);
    let n = |k| (Key::Named(k), Modifiers::empty());
    let teclas = [
        n(Named::Enter),
        n(Named::ArrowDown),
        n(Named::ArrowUp),
        n(Named::PageDown),
        n(Named::F5),
        n(Named::F6),
        c("t"),
        c("+"),
        c("-"),
        c("m"),
        c("z"),
    ];
    for abrir in [Mensaje::EditarIglesia, Mensaje::Cerrar, Mensaje::Presentar] {
        for (k, m) in &teclas {
            let mut e = en_vivo();
            e.enviar(abrir.clone());
            let antes = |e: &Ensayo| {
                let s = &e.app.estado;
                (cita(e), s.fondo, s.tamano, s.confirmar, s.editar_iglesia, s.listo)
            };
            let a = antes(&e);
            assert!(a.4 || matches!(a.3, Some(Confirmacion::Cerrar | Confirmacion::Terminar)));
            tecla(&mut e, k.clone(), *m);
            assert_eq!(antes(&e), a, "{abrir:?} abierto y {k:?}");
        }
        // Esc sigue cerrando lo que está abierto.
        let mut e = en_vivo();
        e.enviar(abrir.clone());
        tecla(&mut e, Key::Named(Named::Escape), Modifiers::empty());
        tecla(&mut e, Key::Named(Named::Escape), Modifiers::empty());
        assert!(!e.app.estado.editar_iglesia && e.app.estado.confirmar.is_none(), "{abrir:?}");
    }
}

#[test]
fn f8_apaga_desde_cualquier_lado() {
    for abrir in [None, Some(Mensaje::EditarIglesia), Some(Mensaje::Cerrar)] {
        let mut e = en_vivo();
        if let Some(m) = abrir.clone() {
            e.enviar(m);
        }
        tecla(&mut e, Key::Named(Named::F8), Modifiers::empty());
        assert_eq!(e.app.estado.visible(), Some(&Cuadro::Negro), "{abrir:?}");
        assert_eq!(e.app.estado.consulta, "sal 23:1", "se perdió lo escrito");
        // Apagado y con algo encima, F8 no vuelve a mostrar a ciegas.
        tecla(&mut e, Key::Named(Named::F8), Modifiers::empty());
        assert_eq!(e.app.estado.visible() == Some(&Cuadro::Negro), abrir.is_some(), "{abrir:?}");
    }
}

/// Ctrl T no pasa por el blanco: abre los nombres, y sale recién el elegido.
#[test]
fn cambiar_el_fondo_no_pasa_por_los_otros() {
    use versebeam_core::estado::Fondo;
    let mut e = en_vivo();
    let ctrl_t = |e: &mut Ensayo| tecla(e, Key::Character("t".into()), Modifiers::COMMAND);
    let n = |e: &mut Ensayo, k| tecla(e, Key::Named(k), Modifiers::empty());
    ctrl_t(&mut e);
    ctrl_t(&mut e);
    ctrl_t(&mut e);
    assert_eq!((e.app.estado.fondo, cita(&e).as_str()), (Fondo::Lamina, "Juan 3:16"), "salió uno sin elegirlo");
    // Lámina, oscuro, claro: tres veces es una vuelta menos uno.
    n(&mut e, Named::Enter);
    assert_eq!((e.app.estado.fondo, cita(&e).as_str()), (Fondo::Claro, "Juan 3:16"), "el Enter mandó el versículo");
    n(&mut e, Named::Enter);
    assert_eq!(cita(&e), "Salmos 23:1");
    // Esc lo cierra sin cambiar nada ni apagar; escribir también lo cierra.
    ctrl_t(&mut e);
    n(&mut e, Named::ArrowDown);
    n(&mut e, Named::Escape);
    assert_eq!((e.app.estado.fondo, cita(&e).as_str()), (Fondo::Claro, "Salmos 23:1"));
    ctrl_t(&mut e);
    let _ = e.app.update(Msj::Estado(Mensaje::Escribir("jn 3:17".into())));
    n(&mut e, Named::Enter);
    assert_eq!((e.app.estado.fondo, cita(&e).as_str()), (Fondo::Claro, "Juan 3:17"));
}
