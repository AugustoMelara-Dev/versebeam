//! Las canciones en el panel: lo que se toca se ve entero en cualquier
//! ventana, escribir una no maneja la proyección, y miles no traban.

use iced::keyboard::{Key, Modifiers, key::Named};
use iced::{Settings, Size, window};
use iced_test::Simulator;
use std::sync::Arc;
use std::time::Instant;
use versebeam::{app::Msj, canciones::Escrito, captura::Ensayo, vista};
use versebeam_core::{
    Biblia,
    cancion::Cancion,
    estado::{Hoja, Mensaje},
    maqueta::fuentes,
};

fn ensayo(panel: (u32, u32)) -> Ensayo {
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[panel, (1920, 1080)], false);
    e
}

fn sim(e: &Ensayo, (w, h): (u32, u32)) -> Simulator<'_, Msj> {
    let s = Settings {
        fonts: fuentes::TODAS.iter().map(|f| (*f).into()).collect(),
        default_font: vista::SANS,
        ..Settings::default()
    };
    Simulator::with_size(s, Size::new(w as f32, h as f32), vista::panel(&e.app))
}

/// Dónde está cada texto; falla si no está o se sale de la ventana.
fn se_ven(e: &Ensayo, tam: (u32, u32), textos: &[&str], caso: &str) {
    let mut s = sim(e, tam);
    for x in textos {
        let b = s.find(*x).unwrap_or_else(|_| panic!("{caso} en {tam:?}: no se ve «{x}»")).bounds();
        let adentro = b.x >= 0.0 && b.y >= 0.0 && b.x + b.width <= tam.0 as f32 && b.y + b.height <= tam.1 as f32;
        assert!(adentro, "{caso} en {tam:?}: «{x}» se sale: {b:?}");
    }
}

fn cancion(titulo: &str, letra: &str) -> Arc<Cancion> {
    Arc::new(Cancion::new(titulo, "Autor de la canción", letra, true).expect("canción"))
}

const TAMANOS: [(u32, u32); 3] = [(960, 600), (1366, 768), (1920, 1080)];

#[test]
fn con_el_titulo_mas_largo_todo_lo_que_se_toca_se_ve() {
    let largo = "Oh qué amigo nos es Cristo y más palabras para un título interminable".repeat(2);
    let largo: String = largo.chars().take(80).collect();
    for tam in TAMANOS {
        let mut e = ensayo(tam);
        e.enviar(Mensaje::Canciones(vec![cancion(&largo, "Uno\n\nCoro\nDos\n\nTres"), cancion("Otra", "Cuatro")]));
        e.enviar(Mensaje::VerCanciones);
        se_ven(&e, tam, &["Nueva", "Importar", "Otra"], "la lista");
        e.enviar(Mensaje::Presentar);
        e.enviar(Mensaje::PrepararCancion { titulo: largo.clone(), estrofa: 0 });
        se_ven(&e, tam, &["Todas las canciones", "Editar", "Borrar", "Mandar", "Lista"], "la canción lista");
        e.enviar(Mensaje::Enter);
        e.enviar(Mensaje::PrepararCancion { titulo: largo.clone(), estrofa: 1 });
        se_ven(&e, tam, &["Mandar", "Lista", "Anterior", "Siguiente", "Negro"], "en vivo");
        let _ = e.app.update(Msj::BorrarCancion(false));
        se_ven(&e, tam, &["¿Borrar esta canción? No se puede deshacer.", "Cancelar"], "borrar");
        for (titulo, aviso) in [(None, false), (Some(largo.clone()), true)] {
            let _ = e.app.update(Msj::EditarCancion(titulo));
            e.app.estado.aviso = aviso.then(|| "Un aviso que ocupa más de un renglón. ".repeat(6));
            se_ven(&e, tam, &["Título", "Letra", "Guardar", "Cancelar"], "el formulario");
        }
    }
}

/// Un clic en «Editar», escribir y Guardar, como lo hace una persona.
#[test]
fn se_escribe_y_se_guarda_con_el_mouse_y_el_teclado() {
    let tam = (1366, 768);
    let mut e = ensayo(tam);
    e.enviar(Mensaje::VerCanciones);
    for (clic, escribe) in [("Nueva", ""), ("Sublime gracia", "Aleluya")] {
        let mut s = sim(&e, tam);
        s.click(clic).expect(clic);
        s.typewrite(escribe);
        let mensajes: Vec<Msj> = s.into_messages().collect();
        for m in mensajes {
            let _ = e.app.update(m);
        }
    }
    let titulo = e.app.borrador_cancion().expect("«Nueva» no abrió el formulario").titulo.clone();
    // El campo escribe sobre lo que tenía al dibujarse: queda la última letra.
    assert!(!titulo.is_empty(), "no se escribió el título");
    let pegar = iced::widget::text_editor::Edit::Paste(Arc::new("Gloria a Dios".to_owned()));
    let _ = e.app.update(Msj::EscribirCancion(Escrito::Letra(iced::widget::text_editor::Action::Edit(pegar))));
    let mut s = sim(&e, tam);
    s.click("Guardar").expect("Guardar");
    let mensajes: Vec<Msj> = s.into_messages().collect();
    for m in mensajes {
        let _ = e.app.update(m);
    }
    assert_eq!(e.app.estado.hoja(), Hoja::Cancion);
    assert_eq!(e.app.estado.canciones.len(), 1);
}

/// Mientras se escribe una canción, ninguna tecla cambia lo que ve la iglesia.
/// F8 sí: el negro anda siempre.
#[test]
fn escribir_una_cancion_no_maneja_la_proyeccion() {
    let mut e = ensayo((1366, 768));
    e.enviar(Mensaje::Canciones(vec![cancion("Una", "Uno\n\nDos")]));
    e.enviar(Mensaje::Presentar);
    e.enviar(Mensaje::PrepararCancion { titulo: "Una".into(), estrofa: 0 });
    e.enviar(Mensaje::Enter);
    e.enviar(Mensaje::PrepararCancion { titulo: "Una".into(), estrofa: 1 });
    let _ = e.app.update(Msj::EditarCancion(None));
    let antes = e.app.estado.visible().cloned();
    let id = window::Id::unique();
    let nombradas = [
        Named::Enter,
        Named::ArrowDown,
        Named::ArrowUp,
        Named::PageDown,
        Named::PageUp,
        Named::Space,
        Named::F5,
        Named::F6,
        Named::F7,
        Named::Tab,
    ];
    for t in nombradas {
        for m in [Modifiers::empty(), Modifiers::COMMAND, Modifiers::SHIFT] {
            let _ = e.app.update(Msj::Tecla(Key::Named(t), m, id));
            assert_eq!(e.app.estado.visible().cloned(), antes, "{t:?} con {m:?} cambió la proyección");
            assert!(e.app.estado.editar_cancion, "{t:?} con {m:?} cerró el formulario");
        }
    }
    for c in ["l", "z", "m", "d", "b", "t", "+", "-"] {
        let _ = e.app.update(Msj::Tecla(Key::Character(c.into()), Modifiers::COMMAND, id));
        assert_eq!(e.app.estado.visible().cloned(), antes, "Ctrl {c} cambió la proyección");
    }
    let _ = e.app.update(Msj::Tecla(Key::Named(Named::F8), Modifiers::empty(), id));
    assert_ne!(e.app.estado.visible().cloned(), antes, "F8 no puso negro");
}

/// Un himnario entero más lo propio: escribir en el buscador sigue siendo
/// inmediato.
#[test]
fn con_cinco_mil_canciones_no_se_traba() {
    let mut e = ensayo((1366, 768));
    let letra = "Renglón de prueba con palabras\notro renglón de la misma estrofa\n".repeat(4);
    let todas = (0..5000).map(|i| cancion(&format!("Himno {i}"), &format!("{letra}\n\nCoro\n{letra}"))).collect();
    e.enviar(Mensaje::Canciones(todas));
    e.enviar(Mensaje::VerCanciones);
    // La mejor de tres: mide el programa y no lo ocupada que esté la máquina.
    let medir = |e: &mut Ensayo, x: &str| {
        (0..3)
            .map(|_| {
                e.enviar(Mensaje::Escribir(String::new()));
                let t = Instant::now();
                e.enviar(Mensaje::Escribir(x.into()));
                let _ = vista::panel(&e.app);
                t.elapsed().as_millis()
            })
            .min()
            .unwrap_or_default()
    };
    // En debug todo es unas diez veces más lento.
    let tope = if cfg!(debug_assertions) { 1000 } else { 100 };
    for x in ["h", "hi", "himno", "himno 4", "himno 499", "misma estrofa", "renglon de prueb", "amor de dios"] {
        let ms = medir(&mut e, x);
        println!("{x}: {ms} ms");
        assert!(ms < tope, "«{x}» tardó {ms} ms");
    }
}

/// Arrepentirse de borrar no cambia lo que ve la iglesia.
#[test]
fn esc_en_la_pregunta_de_borrar_solo_la_cierra() {
    let mut e = ensayo((1366, 768));
    e.enviar(Mensaje::Canciones(vec![cancion("Una", "Uno\n\nDos")]));
    e.enviar(Mensaje::Presentar);
    e.enviar(Mensaje::PrepararCancion { titulo: "Una".into(), estrofa: 0 });
    e.enviar(Mensaje::Enter);
    e.enviar(Mensaje::PrepararCancion { titulo: "Una".into(), estrofa: 1 });
    let id = window::Id::unique();
    for negro in [false, true] {
        if negro {
            e.enviar(Mensaje::Negro);
        }
        for t in [Named::Escape, Named::Enter] {
            let antes = e.app.estado.visible().cloned();
            let _ = e.app.update(Msj::BorrarCancion(false));
            assert!(e.app.borrar_cancion);
            let _ = e.app.update(Msj::Tecla(Key::Named(t), Modifiers::empty(), id));
            assert!(!e.app.borrar_cancion, "{t:?} no cerró la pregunta");
            assert_eq!(e.app.estado.visible().cloned(), antes, "{t:?} cambió la proyección");
        }
    }
}

/// F1 con un formulario encima no se vería: no hace nada.
#[test]
fn con_un_formulario_abierto_f1_no_abre_nada() {
    let mut e = ensayo((1366, 768));
    let id = window::Id::unique();
    let _ = e.app.update(Msj::EditarCancion(None));
    let _ = e.app.update(Msj::Tecla(Key::Named(Named::F1), Modifiers::empty(), id));
    assert!(!e.app.teclas);
    let _ = e.app.update(Msj::Tecla(Key::Named(Named::Escape), Modifiers::empty(), id));
    assert!(!e.app.estado.editar_cancion, "Esc no cerró el formulario");
}

/// Cada hoja empieza por su comienzo, o por lo que se estaba viendo.
#[test]
fn cada_hoja_se_abre_en_su_lugar() {
    let mut e = ensayo((1366, 768));
    let muchas = (100..300).map(|i| cancion(&format!("Himno {i}"), "Uno\n\nDos")).collect();
    e.enviar(Mensaje::Canciones(muchas));
    e.enviar(Mensaje::VerCanciones);
    assert_eq!(vista::arriba_de_la_lista(&e.app.estado), Some(1));
    e.enviar(Mensaje::PrepararCancion { titulo: "Himno 250".into(), estrofa: 0 });
    assert_eq!(vista::arriba_de_la_lista(&e.app.estado), Some(1));
    e.enviar(Mensaje::AbrirHoja(Hoja::Canciones));
    let (visible, filas) = e.medir_lista();
    let fila = filas.iter().find(|(n, _)| *n == 151).expect("la fila").1;
    assert!(fila.y >= visible.y && fila.y + fila.height <= visible.y + visible.height, "{fila:?} en {visible:?}");
}

/// Después de importar o de tocar «Borrar» se puede seguir escribiendo.
#[test]
fn el_buscador_recupera_el_foco() {
    let mut e = ensayo((1366, 768));
    e.enviar(Mensaje::Canciones(vec![cancion("Una", "Uno")]));
    e.enviar(Mensaje::PrepararCancion { titulo: "Una".into(), estrofa: 0 });
    assert!(e.app.update(Msj::BorrarCancion(false)).units() > 0);
    assert!(e.app.update(Msj::CancionesTraidas(Default::default())).units() > 0);
    // Con un formulario abierto, el foco sigue en el formulario.
    let _ = e.app.update(Msj::EditarCancion(None));
    assert_eq!(e.app.update(Msj::CancionesTraidas(Default::default())).units(), 0);
}
