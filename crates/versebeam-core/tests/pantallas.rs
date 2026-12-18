//! Estados de borde de las pantallas. Una sola pantalla, duplicadas, el
//! panel en la segunda, y el HDMI que se desconecta y se vuelve a conectar.

use std::sync::Arc;
use versebeam_core::{
    Biblia,
    estado::{Confirmacion, Cuadro, Estado, Mensaje, Pantalla, Pantallas},
};

fn p(id: u32, x: i32) -> Pantalla {
    Pantalla { id, x, y: 0, ancho: 1920, alto: 1080, escala: 1.0 }
}

fn con(lista: Vec<Pantalla>, duplicadas: bool, panel: u32) -> Estado {
    let mut e = Estado::new(Arc::new(Biblia::rv1909()));
    e.actualizar(Mensaje::Pantallas(Pantallas { lista, duplicadas, panel: Some(panel) }));
    e
}

fn mandar(e: &mut Estado, cita: &str) {
    e.actualizar(Mensaje::Escribir(cita.into()));
    e.actualizar(Mensaje::Enter);
}

fn es_texto(e: &Estado) -> bool {
    matches!(e.visible(), Some(Cuadro::Diapositiva(_)))
}

#[test]
fn pantallas_una_sola_la_proyeccion_tapa_y_esc_vuelve() {
    let mut e = con(vec![p(1, 0)], false, 1);
    e.actualizar(Mensaje::Presentar);
    assert!(e.superpuesta() && e.superpuesta_visible());
    assert_eq!(e.destino().map(|d| d.id), Some(1));
    mandar(&mut e, "jn316");
    assert!(es_texto(&e));
    e.actualizar(Mensaje::Escape);
    assert!(!e.superpuesta_visible(), "Esc deja ver el panel");
    mandar(&mut e, "jn317");
    assert!(e.superpuesta_visible() && es_texto(&e), "Enter vuelve a tapar con lo nuevo");
}

/// El panel dice «Tapa este panel: Esc vuelve»: con el panel a la vista,
/// otra vez Esc vuelve a tapar con lo mismo, y ↓ ↑ pasan al versículo que
/// sigue y lo muestran.
#[test]
fn pantallas_una_sola_esc_otra_vez_vuelve_y_las_flechas_muestran() {
    let mut e = con(vec![p(1, 0)], false, 1);
    e.actualizar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    let antes = format!("{:?}", e.visible());
    e.actualizar(Mensaje::Escape);
    assert!(!e.superpuesta_visible());
    e.actualizar(Mensaje::Escape);
    assert!(e.superpuesta_visible(), "otra vez Esc vuelve");
    assert_eq!(format!("{:?}", e.visible()), antes, "vuelve con lo mismo, no en negro");
    e.actualizar(Mensaje::Escape);
    e.actualizar(Mensaje::Siguiente);
    assert!(e.superpuesta_visible(), "↓ muestra lo que sigue");
    let Some(Cuadro::Diapositiva(d)) = e.visible() else { panic!("sin versículo") };
    assert!(d.cita.texto.contains("3:17"), "{}", d.cita.texto);
    e.actualizar(Mensaje::Escape);
    e.actualizar(Mensaje::Anterior);
    assert!(e.superpuesta_visible(), "↑ también");
}

/// Con las pantallas duplicadas y «Proyectar igual», la iglesia ve lo mismo
/// que el operador: Esc pone negro, como en la tabla del README, y la
/// proyección nunca se corre para dejar ver el panel.
#[test]
fn pantallas_duplicadas_proyectando_igual_esc_pone_negro() {
    let mut e = con(vec![p(1, 0), p(2, 0)], true, 1);
    e.actualizar(Mensaje::Presentar);
    e.actualizar(Mensaje::Confirmar);
    mandar(&mut e, "jn316");
    assert!(e.superpuesta_visible() && es_texto(&e));
    e.actualizar(Mensaje::Escape);
    assert!(e.superpuesta_visible(), "Esc le mostró el panel a la iglesia");
    assert!(matches!(e.visible(), Some(Cuadro::Negro)), "Esc tiene que poner negro");
    e.actualizar(Mensaje::Escape);
    assert!(e.superpuesta_visible() && es_texto(&e), "otra vez Esc vuelve");
    // F6 sin portada guardada tampoco corre la proyección.
    e.actualizar(Mensaje::Portada);
    assert!(e.superpuesta_visible(), "F6 le mostró el panel a la iglesia");
}

/// Con las pantallas duplicadas y «Proyectar igual», F6 sin portada no abre
/// el formulario: quedaría detrás de la proyección, y lo que el operador
/// escribiera a ciegas se guardaría como nombre de la iglesia.
#[test]
fn pantallas_duplicadas_f6_sin_datos_no_abre_un_formulario_escondido() {
    let mut e = con(vec![p(1, 0), p(2, 0)], true, 1);
    e.actualizar(Mensaje::Presentar);
    e.actualizar(Mensaje::Confirmar);
    mandar(&mut e, "jn316");
    e.actualizar(Mensaje::Portada);
    assert!(!e.editar_iglesia, "abrió un formulario que nadie ve");
    assert!(e.aviso.is_some());
    assert!(e.superpuesta_visible() && es_texto(&e));
    // El aviso queda en el panel y se lee al terminar (ronda 14).
    e.actualizar(Mensaje::Presentar);
    e.actualizar(Mensaje::Presentar);
    assert!(!e.presentando());
    assert!(e.aviso.as_deref().is_some_and(|a| a.contains("extendé")), "{:?}", e.aviso);
}

/// Ronda 14: con una sola pantalla, F5 con algo al aire pregunta en el
/// panel: la proyección se corre para que la pregunta se vea, y Esc la
/// cancela y vuelve a tapar. El botón Cancelar no cambia lo que se ve
/// (ADR 0002): deja el panel a la vista, y Esc tapa.
#[test]
fn pantallas_una_sola_la_pregunta_de_f5_se_ve() {
    let mut e = con(vec![p(1, 0)], false, 1);
    e.actualizar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    assert!(e.superpuesta_visible());
    e.actualizar(Mensaje::Presentar);
    assert_eq!(e.confirmar, Some(Confirmacion::Terminar));
    assert!(!e.superpuesta_visible(), "la pregunta quedó debajo de la proyección");
    e.actualizar(Mensaje::Escape);
    assert_eq!(e.confirmar, None);
    assert!(e.superpuesta_visible() && es_texto(&e), "cancelar vuelve a tapar con lo que estaba");
    e.actualizar(Mensaje::Presentar);
    e.actualizar(Mensaje::Cancelar);
    assert_eq!(e.confirmar, None);
    assert!(!e.superpuesta_visible(), "el botón no cambia lo que se ve");
    e.actualizar(Mensaje::Escape);
    assert!(e.superpuesta_visible() && es_texto(&e));
    e.actualizar(Mensaje::Presentar);
    e.actualizar(Mensaje::Confirmar);
    assert!(!e.presentando());
}

/// Ronda 14: con las pantallas duplicadas y «Proyectar igual», una pregunta
/// en el panel nunca se vería (y correr la proyección se la mostraría a la
/// iglesia). F5 con algo al aire pone negro primero; otra vez termina.
#[test]
fn pantallas_duplicadas_f5_pone_negro_y_otra_vez_termina() {
    let mut e = con(vec![p(1, 0), p(2, 0)], true, 1);
    e.actualizar(Mensaje::Presentar);
    e.actualizar(Mensaje::Confirmar);
    mandar(&mut e, "jn316");
    e.actualizar(Mensaje::Presentar);
    assert_eq!(e.confirmar, None, "una pregunta que nadie ve");
    assert!(e.presentando() && e.negro() && e.superpuesta_visible());
    e.actualizar(Mensaje::Presentar);
    assert!(!e.presentando());
}

#[test]
fn pantallas_duplicadas_preguntan_antes_de_proyectar() {
    let mut e = con(vec![p(1, 0), p(2, 0)], true, 1);
    e.actualizar(Mensaje::Presentar);
    assert_eq!(e.confirmar, Some(Confirmacion::Duplicadas));
    assert!(!e.presentando() && e.visible().is_none());
    e.actualizar(Mensaje::Enter);
    assert!(e.visible().is_none(), "Enter no confirma el aviso");
    e.actualizar(Mensaje::Confirmar);
    assert!(e.presentando() && e.superpuesta());
}

/// Ronda 15: Windows extiende las pantallas mientras está abierta la
/// pregunta de las duplicadas. La pregunta ya no es cierta: se cierra, y
/// «Proyectar igual» no puede mandar la proyección a la laptop. F5 de nuevo
/// presenta en el proyector.
#[test]
fn pantallas_duplicadas_que_se_extienden_con_la_pregunta_abierta_proyectan_en_el_proyector() {
    let mut e = con(vec![p(1, 0), p(2, 0)], true, 1);
    e.actualizar(Mensaje::Presentar);
    assert_eq!(e.confirmar, Some(Confirmacion::Duplicadas));
    e.actualizar(Mensaje::Pantallas(Pantallas { lista: vec![p(1, 0), p(2, 1920)], duplicadas: false, panel: Some(1) }));
    assert_eq!(e.confirmar, None, "la pregunta dice que están duplicadas y ya no lo están");
    e.actualizar(Mensaje::Confirmar);
    assert!(!e.superpuesta(), "la proyección quedó encima del panel, en la laptop");
    e.actualizar(Mensaje::Presentar);
    assert!(e.presentando() && !e.superpuesta());
    assert_eq!(e.destino().map(|d| d.id), Some(2));
    mandar(&mut e, "jn316");
    assert!(es_texto(&e));
}

/// Ronda 16: si Windows duplica las pantallas en medio del culto, la
/// iglesia no ve el panel: la proyección lo tapa (en negro, como todo cambio
/// de pantalla), y no queda una pregunta o el formulario abiertos detrás.
#[test]
fn pantallas_que_se_duplican_en_medio_del_culto_tapan_el_panel() {
    let duplicadas = Pantallas { lista: vec![p(1, 0), p(2, 0)], duplicadas: true, panel: Some(1) };
    for abierto in [Mensaje::Presentar, Mensaje::EditarIglesia] {
        let mut e = con(vec![p(1, 0), p(2, 1920)], false, 1);
        e.actualizar(Mensaje::Presentar);
        mandar(&mut e, "jn316");
        e.actualizar(abierto.clone());
        assert!(e.confirmar.is_some() || e.editar_iglesia, "{abierto:?}");
        e.actualizar(Mensaje::Pantallas(duplicadas.clone()));
        assert!(e.superpuesta_visible(), "{abierto:?}: la iglesia ve el panel");
        assert!(e.negro(), "{abierto:?}");
        assert_eq!(e.confirmar, None, "{abierto:?}: una pregunta que solo vería la iglesia");
        assert!(!e.editar_iglesia, "{abierto:?}: un formulario escondido que recibe lo que se escribe");
        // Esc muestra lo que estaba (con duplicadas, Esc es negro).
        e.actualizar(Mensaje::Escape);
        assert!(es_texto(&e) && e.superpuesta_visible(), "{abierto:?}");
        // Extender otra vez vuelve al proyector, en negro.
        e.actualizar(Mensaje::Pantallas(Pantallas {
            lista: vec![p(1, 0), p(2, 1920)],
            duplicadas: false,
            panel: Some(1),
        }));
        assert!(!e.superpuesta() && e.negro(), "{abierto:?}");
        assert_eq!(e.destino().map(|d| d.id), Some(2));
    }
}

/// Ronda 18: con una sola pantalla y el panel a la vista (Esc, la pregunta
/// de F5 o el formulario de F6), si Windows duplica al conectar el proyector
/// la iglesia vería el panel: la proyección lo tapa en negro y se cierran la
/// pregunta y el formulario.
#[test]
fn pantallas_una_sola_que_se_duplica_con_el_panel_a_la_vista_lo_tapa() {
    let duplicadas = Pantallas { lista: vec![p(1, 0), p(2, 0)], duplicadas: true, panel: Some(1) };
    for abierto in [Mensaje::Escape, Mensaje::Presentar, Mensaje::Portada] {
        let mut e = con(vec![p(1, 0)], false, 1);
        e.actualizar(Mensaje::Presentar);
        mandar(&mut e, "jn316");
        e.actualizar(abierto.clone());
        assert!(!e.superpuesta_visible(), "{abierto:?}");
        e.actualizar(Mensaje::Pantallas(duplicadas.clone()));
        assert!(e.superpuesta_visible(), "{abierto:?}: la iglesia ve el panel");
        assert!(e.negro(), "{abierto:?}");
        assert_eq!(e.confirmar, None, "{abierto:?}");
        assert!(!e.editar_iglesia, "{abierto:?}");
        e.actualizar(Mensaje::Escape);
        assert!(es_texto(&e) && e.superpuesta_visible(), "{abierto:?}");
    }
}

/// Ronda 21: mandar es Enter con una cita (aunque sea la misma), ↓ ↑ y F6
/// (aunque sea la misma portada). Volver del negro, Esc, la letra y otro
/// proyector no mandan nada: el logo nuevo sale solo con lo mandado.
#[test]
fn pantallas_mandar_cuenta_cada_envio_y_nada_mas() {
    let mut e = con(vec![p(1, 0), p(2, 1920)], false, 1);
    e.iglesia = Some(versebeam_core::estado::Iglesia { nombre: "Iglesia Central".into(), ciudad: String::new() });
    e.actualizar(Mensaje::Presentar);
    let mut n = e.mandados();
    let mut paso = |e: &mut Estado, m: Mensaje, manda: bool| {
        e.actualizar(m.clone());
        let ahora = e.mandados();
        assert_eq!(ahora > n, manda, "{m:?}");
        n = ahora;
    };
    for _ in 0..3 {
        paso(&mut e, Mensaje::Letra(1), false);
    }
    e.actualizar(Mensaje::Escribir("est 8:9".into()));
    paso(&mut e, Mensaje::Enter, true);
    paso(&mut e, Mensaje::Siguiente, true);
    paso(&mut e, Mensaje::Siguiente, true);
    paso(&mut e, Mensaje::Letra(-1), false);
    paso(&mut e, Mensaje::Negro, false);
    paso(&mut e, Mensaje::Negro, false);
    paso(
        &mut e,
        Mensaje::Pantallas(Pantallas { lista: vec![p(1, 0), p(3, 1920)], duplicadas: false, panel: Some(1) }),
        false,
    );
    paso(&mut e, Mensaje::Negro, false);
    e.actualizar(Mensaje::Escribir("est 8:9".into()));
    paso(&mut e, Mensaje::Enter, true);
    paso(&mut e, Mensaje::Portada, true);
    paso(&mut e, Mensaje::Portada, true);
    paso(&mut e, Mensaje::Fondo, false);
}

/// Ronda 16: en negro el panel muestra tenue lo que «Mostrar» proyectaría,
/// armado para el proyector de ahora: el del proyector anterior se salía de
/// su cuadro y pisaba los botones.
#[test]
fn pantallas_en_negro_lo_de_debajo_es_del_proyector_de_ahora() {
    let mut e = con(vec![p(1, 0), p(2, 1920)], false, 1);
    e.actualizar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    e.actualizar(Mensaje::Negro);
    let chico = Pantalla { ancho: 800, alto: 600, ..p(2, 1920) };
    e.actualizar(Mensaje::Pantallas(Pantallas { lista: vec![p(1, 0), chico], duplicadas: false, panel: Some(1) }));
    match e.debajo() {
        Some(Cuadro::Diapositiva(d)) => {
            assert_eq!((d.ancho, d.alto), (800, 600));
            assert!(d.cita.texto.contains("Juan 3:16"), "{}", d.cita.texto);
        }
        otro => panic!("{otro:?}"),
    }
    // Sin proyector se manda otra cita; al volver (en negro) lo tenue es lo
    // que «Mostrar» va a proyectar, no lo último que vio la iglesia.
    e.actualizar(Mensaje::Pantallas(Pantallas { lista: vec![p(1, 0)], duplicadas: false, panel: Some(1) }));
    mandar(&mut e, "sal 23:1");
    e.actualizar(Mensaje::Pantallas(Pantallas { lista: vec![p(1, 0), p(2, 1920)], duplicadas: false, panel: Some(1) }));
    assert!(e.negro());
    assert!(matches!(e.debajo(), Some(Cuadro::Diapositiva(d)) if d.cita.texto.contains("Salmos 23:1")));
    e.actualizar(Mensaje::Negro);
    assert!(matches!(e.visible(), Some(Cuadro::Diapositiva(d)) if d.cita.texto.contains("Salmos 23:1")));
}

#[test]
fn pantallas_el_panel_en_la_segunda_proyecta_en_la_primera() {
    let mut e = con(vec![p(1, 0), p(2, 1920)], false, 2);
    e.actualizar(Mensaje::Presentar);
    assert_eq!(e.destino().map(|d| d.id), Some(1));
    assert!(!e.superpuesta());
}

#[test]
fn pantallas_se_desconecta_el_hdmi_y_vuelve_en_negro() {
    let mut e = con(vec![p(1, 0), p(2, 1920)], false, 1);
    e.actualizar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    assert!(es_texto(&e));
    // Se desconecta: la proyección se cierra y no tapa el panel; el operador sigue.
    e.actualizar(Mensaje::Pantallas(Pantallas { lista: vec![p(1, 0)], duplicadas: false, panel: Some(1) }));
    assert_eq!(e.visible(), None);
    assert!(e.presentando(), "la presentación sigue, esperando el proyector");
    // Vuelve: sigue en negro hasta que el operador lo pida.
    e.actualizar(Mensaje::Pantallas(Pantallas { lista: vec![p(1, 0), p(2, 1920)], duplicadas: false, panel: Some(1) }));
    assert_eq!(e.destino().map(|d| d.id), Some(2));
    assert_eq!(e.visible(), Some(&Cuadro::Negro));
    e.actualizar(Mensaje::Negro);
    assert!(es_texto(&e), "Negro vuelve a mostrar el versículo");
}

#[test]
fn pantallas_sin_ninguna_no_se_rompe() {
    let mut e = con(vec![], false, 1);
    e.actualizar(Mensaje::Presentar);
    mandar(&mut e, "jn316");
    e.actualizar(Mensaje::Siguiente);
    // Sin pantallas no hay dónde proyectar; el estado sigue sano.
    assert!(e.destino().is_none() || e.visible().is_some());
}

/// Si el proyector se va y otro monitor ocupa su
/// número, el versículo no puede saltar a ese monitor; vuelve en negro.
#[test]
fn pantallas_otro_monitor_en_el_lugar_del_proyector_va_en_negro() {
    let pm = |id, x, ancho, alto| Pantalla { id, x, y: 0, ancho, alto, escala: 1.0 };
    for despues in [
        vec![pm(1, 0, 1366, 768), pm(2, 1366, 1024, 768)],
        vec![pm(1, 0, 1366, 768), pm(2, 1366, 1280, 720)],
        vec![pm(1, 0, 1920, 1080), pm(2, 1920, 1366, 768)],
    ] {
        let mut e = Estado::new(Arc::new(Biblia::rv1909()));
        let antes = vec![pm(1, 0, 1366, 768), pm(2, 1366, 1920, 1080), pm(3, 3286, 1024, 768)];
        e.actualizar(Mensaje::Pantallas(Pantallas { lista: antes, duplicadas: false, panel: Some(1) }));
        e.actualizar(Mensaje::Presentar);
        mandar(&mut e, "jn316");
        assert!(es_texto(&e));
        e.actualizar(Mensaje::Pantallas(Pantallas { lista: despues.clone(), duplicadas: false, panel: Some(1) }));
        assert!(!es_texto(&e), "con {despues:?} el versículo saltó a otro monitor: {:?}", e.visible());
    }
}

/// La pantalla nueva arranca en negro desde el primer
/// cuadro; el fundido del versículo anterior no viaja a otro monitor.
#[test]
fn pantallas_la_pantalla_nueva_no_hereda_el_fundido() {
    let pm = |id, x, ancho, alto| Pantalla { id, x, y: 0, ancho, alto, escala: 1.0 };
    let dos = |b: Pantalla| Pantallas { lista: vec![pm(1, 0, 1366, 768), b], duplicadas: false, panel: Some(1) };
    let presentando = || {
        let mut e = Estado::new(Arc::new(Biblia::rv1909()));
        e.actualizar(Mensaje::Pantallas(dos(pm(2, 1366, 1920, 1080))));
        e.actualizar(Mensaje::Presentar);
        mandar(&mut e, "jn316");
        e.actualizar(Mensaje::Tic(10_000));
        e
    };
    // Otro monitor en lugar del proyector.
    let mut e = presentando();
    e.actualizar(Mensaje::Pantallas(dos(pm(2, 1366, 1280, 720))));
    assert!(e.proyeccion().1.is_none(), "otro monitor: arrancó con un fundido");
    // El cable se va y vuelve enseguida.
    let mut e = presentando();
    e.actualizar(Mensaje::Pantallas(Pantallas { lista: vec![pm(1, 0, 1366, 768)], duplicadas: false, panel: Some(1) }));
    e.actualizar(Mensaje::Tic(10_050));
    e.actualizar(Mensaje::Pantallas(dos(pm(2, 1366, 1920, 1080))));
    assert!(e.proyeccion().1.is_none(), "reconexión rápida: arrancó con un fundido");
    // Terminar y volver a presentar enseguida.
    let mut e = presentando();
    e.actualizar(Mensaje::Presentar);
    e.actualizar(Mensaje::Confirmar);
    e.actualizar(Mensaje::Presentar);
    assert!(e.proyeccion().1.is_none(), "presentación nueva: arrancó con el versículo anterior");
}

/// Un libro de una Biblia importada que solo trae el
/// capítulo 1 sigue citándose con capítulo («Génesis 1:2», no «Génesis 2»).
#[test]
fn pantallas_cita_correcta_en_una_biblia_parcial() {
    let b = Biblia::leer("Génesis 1:1\tUno.\nGénesis 1:2\tDos.\nJudas 1:5\tCinco.\n".as_bytes()).expect("texto");
    let mut e = Estado::new(Arc::new(b));
    e.actualizar(Mensaje::Pantallas(Pantallas {
        lista: vec![
            Pantalla { id: 1, x: 0, y: 0, ancho: 1366, alto: 768, escala: 1.0 },
            Pantalla { id: 2, x: 1366, y: 0, ancho: 1920, alto: 1080, escala: 1.0 },
        ],
        duplicadas: false,
        panel: Some(1),
    }));
    e.actualizar(Mensaje::Presentar);
    for (q, cita) in [("gn 1 2", "Génesis 1:2"), ("judas 5", "Judas 5")] {
        mandar(&mut e, q);
        match e.visible() {
            Some(Cuadro::Diapositiva(d)) => assert_eq!(d.cita.texto, cita, "{q}"),
            otro => panic!("{q}: {otro:?}"),
        }
    }
}
