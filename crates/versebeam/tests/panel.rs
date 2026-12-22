//! Lo que el panel dice y ofrece: que lo que se puede hacer se vea, y que lo
//! que se ve entre.

use iced::keyboard::{Key, Modifiers, key::Named};
use iced::{Rectangle, Settings, Size, window};
use iced_test::Simulator;
use std::sync::{Arc, Mutex, Once};
use versebeam::sistema::oido::Voz;
use versebeam::{app::Msj, app::NOMBRE, captura::Ensayo, vista};
use versebeam_core::{
    Biblia,
    estado::{Cuadro, Iglesia, Mensaje},
    maqueta::fuentes,
    textos::t,
};

fn turno() -> std::sync::MutexGuard<'static, ()> {
    static TURNO: Mutex<()> = Mutex::new(());
    static UNA_VEZ: Once = Once::new();
    let g = TURNO.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    // SAFETY: con el turno tomado ningún otro hilo de este binario lee variables.
    UNA_VEZ.call_once(|| unsafe { std::env::set_var("ICED_TEST_BACKEND", "tiny-skia") });
    g
}

/// Presentando Juan 3:16.
fn en_vivo(panel: (u32, u32)) -> Ensayo {
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[panel, (1920, 1080)], false);
    e.app.estado.iglesia = Some(Iglesia { nombre: "Iglesia Central".into(), ciudad: "Lima".into() });
    e.enviar(Mensaje::Presentar);
    e.enviar(Mensaje::Escribir("jn 3:16".into()));
    e.enviar(Mensaje::Enter);
    e.esperar(1000);
    e
}

fn donde(e: &Ensayo, texto: &str) -> Option<Rectangle> {
    let ajustes = Settings {
        fonts: fuentes::TODAS.iter().map(|f| (*f).into()).collect(),
        default_font: vista::SANS,
        ..Settings::default()
    };
    let tam = Size::new(e.panel.0 as f32, e.panel.1 as f32);
    Simulator::with_size(ajustes, tam, vista::panel(&e.app)).find(texto).ok().map(|b| b.bounds())
}

fn tecla(e: &mut Ensayo, k: Named, m: Modifiers) -> usize {
    e.app.update(Msj::Tecla(Key::Named(k), m, window::Id::unique())).units()
}

fn otra(e: &mut Ensayo) {
    let mut b = Biblia::rv1909();
    b.nombre = "Segunda versión de prueba".into();
    e.enviar(Mensaje::SegundaLeida(Ok(Arc::new(b))));
}

/// F1 muestra todas las teclas; Esc las cierra y no toca la proyección.
#[test]
fn f1_muestra_las_teclas() {
    let _t = turno();
    let mut e = en_vivo((1366, 768));
    assert!(donde(&e, "Ctrl L").is_none());
    let _ = tecla(&mut e, Named::F1, Modifiers::empty());
    for k in ["F5", "F6", "F8", "Esc", "Ctrl L", "Ctrl Z", "Ctrl M", "Ctrl D", "Ctrl T"] {
        let b = donde(&e, k).unwrap_or_else(|| panic!("falta {k}"));
        assert!(b.y + b.height <= 768.0, "{k} queda fuera: {b:?}");
    }
    let _ = tecla(&mut e, Named::Escape, Modifiers::empty());
    assert!(donde(&e, "Ctrl L").is_none());
    assert!(matches!(e.app.estado.visible(), Some(Cuadro::Diapositiva(_))), "Esc apagó la proyección");
}

/// Con algo listo se puede sumar a la lista, y se ve cómo sigue.
#[test]
fn la_lista_sigue_a_la_vista_con_algo_listo() {
    let _t = turno();
    for panel in [(960, 600), (1366, 768), (1920, 1080)] {
        let mut e = en_vivo(panel);
        e.enviar(Mensaje::PegarLista("Salmos 23\nJudas 24\nHebreos 4:9".into()));
        e.enviar(Mensaje::DeLaLista(1));
        for texto in ["Mandar", "Lista", "Judas 24", "Hebreos 4:9"] {
            let b = donde(&e, texto).unwrap_or_else(|| panic!("{panel:?}: falta «{texto}»"));
            assert!(b.height >= 15.0 && b.y + b.height <= panel.1 as f32, "{panel:?}: «{texto}» cortado: {b:?}");
        }
    }
}

/// En un panel angosto los botones del pie entran en un renglón, y la
/// pregunta por la voz se lee entera.
#[test]
fn el_pie_entra_en_un_panel_angosto() {
    let _t = turno();
    for ancho in [960, 1093, 1366] {
        let mut e = en_vivo((ancho, 700));
        otra(&mut e);
        let pagina = ancho as f32 - vista::ancho_monitor(e.app.tam_panel);
        for texto in ["Pegar citas", "Escuchar"] {
            if let Some(b) = donde(&e, texto) {
                assert!(b.height < 30.0 && b.x + b.width <= pagina - 10.0, "{ancho}: «{texto}» no entra: {b:?}");
            }
        }
        e.app.voz = Voz::Pregunta;
        let b = donde(&e, t("voz.pregunta")).expect("la pregunta");
        // 66 letras de 14 px miden unos 400 px.
        assert!(b.width * (b.height / 18.0).round() >= 400.0, "{ancho}: la pregunta se corta: {b:?}");
        e.app.voz = Voz::Bajando(40);
        assert!(donde(&e, "Cancelar").is_some(), "la bajada no se puede cortar");
    }
}

/// La pregunta se acepta con la tecla que dice el botón, no con Enter solo.
#[test]
fn la_pregunta_se_acepta_con_ctrl_enter() {
    let _t = turno();
    let mut e = en_vivo((1366, 768));
    e.enviar(Mensaje::Escribir("sal 23".into()));
    e.enviar(Mensaje::Presentar);
    assert!(e.app.estado.confirmar.is_some() && donde(&e, "Ctrl Enter").is_some());
    let _ = tecla(&mut e, Named::Enter, Modifiers::empty());
    assert!(e.app.estado.presentando(), "un Enter apurado terminó el culto");
    let _ = tecla(&mut e, Named::Enter, Modifiers::COMMAND);
    assert!(!e.app.estado.presentando());
}

#[test]
fn tab_pasa_de_campo_en_ajustes() {
    let _t = turno();
    let mut e = en_vivo((1366, 768));
    e.enviar(Mensaje::EditarIglesia);
    assert!(tecla(&mut e, Named::Tab, Modifiers::empty()) > 0, "Tab no hace nada");
    assert!(tecla(&mut e, Named::Tab, Modifiers::SHIFT) > 0);
}

/// En una ventana baja, Ajustes abre arriba: se ve el campo donde se escribe.
#[test]
fn ajustes_abre_arriba() {
    let _t = turno();
    let mut e = en_vivo((960, 600));
    e.enviar(Mensaje::EditarIglesia);
    let mut sim = Simulator::with_size(Settings::default(), Size::new(960.0, 600.0), vista::panel(&e.app));
    let b = sim.find(iced::widget::Id::new(NOMBRE)).expect("nombre").bounds();
    drop(sim);
    let (px, w, _) = e.panel();
    let i = ((b.y as u32 + 6) * w + b.x as u32 + 6) as usize * 4;
    assert_eq!(px[i..i + 3], [0x0B, 0x0B, 0x0D], "el nombre no está a la vista en {b:?}");
}

/// Con la portada al aire, Anterior y Siguiente no hacen nada: en su lugar
/// está la vuelta al versículo.
#[test]
fn la_portada_ofrece_volver_al_versiculo() {
    let _t = turno();
    let mut e = en_vivo((1366, 768));
    e.enviar(Mensaje::Portada);
    e.esperar(1000);
    assert!(donde(&e, "Volver a Juan 3:16").is_some() && donde(&e, "Siguiente").is_none());
    e.enviar(Mensaje::Portada);
    assert!(donde(&e, "Volver a Juan 3:16").is_none() && donde(&e, "Siguiente").is_some());
}

#[test]
fn la_marca_se_quita_con_un_boton() {
    let _t = turno();
    let mut e = en_vivo((1366, 768));
    assert!(donde(&e, "Quitar marca").is_none());
    e.enviar(Mensaje::Resaltar(Some((1, 3))));
    assert!(donde(&e, "Quitar marca").is_some());
}

/// Lo que está al aire se nota: una barra roja del alto del versículo.
#[test]
fn el_versiculo_en_vivo_lleva_una_barra_roja() {
    let _t = turno();
    let mut e = en_vivo((1366, 768));
    let (px, w, h) = e.panel();
    let rojo = |x: u32, y: u32| px[((y * w + x) * 4) as usize..][..3] == [0xE8, 0x48, 0x3F];
    let alto = (0..80).map(|x| (100..h - 60).filter(|y| rojo(x, *y)).count()).max().unwrap_or(0);
    assert!(alto >= 40, "la marca de «en vivo» mide {alto} px");
}

#[test]
fn sin_proyector_dice_que_hacer() {
    let _t = turno();
    let mut e = en_vivo((1366, 768));
    e.pantallas(&[(1366, 768)], false);
    e.esperar(1000);
    assert!(donde(&e, "Revisá el cable. Cuando vuelva, tocá Mostrar.").is_some());
}

/// El color de los problemas es para los problemas.
#[test]
fn lo_que_salio_bien_no_va_del_color_de_los_errores() {
    let _t = turno();
    let mut e = en_vivo((1366, 768));
    let ambar = |e: &mut Ensayo| e.panel().0.chunks(4).filter(|p| p[..3] == [0xE5, 0xA9, 0x3D]).count();
    e.enviar(Mensaje::Escribir("jn 3:17".into()));
    e.enviar(Mensaje::Anotar);
    assert!(e.app.estado.aviso.as_deref().is_some_and(|a| a.contains("está en la lista")));
    assert_eq!(ambar(&mut e), 0);
    otra(&mut e);
    assert_eq!(ambar(&mut e), 0);
    e.enviar(Mensaje::PegarLista("nada".into()));
    assert!(ambar(&mut e) > 20, "un problema se tiene que ver");
}

#[test]
fn los_textos_dicen_la_verdad() {
    assert!(t("buscar.ayuda").contains("palabras"));
    assert!(t("guia.practica.ayuda").contains("F5"));
    // Son 23 grabados para 66 libros.
    assert!(!t("guia.fondo.lamina").contains("distinto"));
}
