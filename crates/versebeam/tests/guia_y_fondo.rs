//! La guía de la primera vez y el fondo propio, como los usa el operador.

use iced::keyboard::{Key, Modifiers, key::Named};
use std::{path::PathBuf, sync::Arc};
use versebeam::{app::Msj, captura::Ensayo, guia::Paso, guia::Toque};
use versebeam_core::{
    Biblia, color,
    estado::{Fondo, Mensaje, Propio},
};

fn ensayo() -> Ensayo {
    Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo")
}

fn tecla(e: &mut Ensayo, k: Named) {
    let _ = e.app.update(Msj::Tecla(Key::Named(k), Modifiers::empty(), iced::window::Id::unique()));
}

/// Una foto de cuadros blancos y negros: lo peor para leer encima.
fn foto(nombre: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("versebeam-fondo-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("carpeta");
    let ruta = dir.join(nombre);
    let px: Vec<u8> = (0..160 * 90)
        .flat_map(|i| if (i % 160 / 20 + i / 160 / 20) % 2 == 0 { [255; 4] } else { [0, 0, 0, 255] })
        .collect();
    versebeam::captura::guardar_png(&ruta, &px, 160, 90).expect("png");
    ruta
}

fn elegir_foto(e: &mut Ensayo, ruta: &std::path::Path) {
    let f = versebeam::imagen::Foto::leer(ruta).map_err(str::to_owned);
    let _ = e.app.update(Msj::FotoElegida(Some(f)));
}

/// Todas las teclas, en todos los pasos: el culto de verdad no se entera.
#[test]
fn guia_ninguna_tecla_llega_al_proyector() {
    let mut e = ensayo();
    e.app.abrir_guia();
    for paso in Paso::TODOS {
        assert_eq!(e.app.guia.as_ref().map(|g| g.paso), Some(paso));
        for k in [Named::F5, Named::F6, Named::ArrowDown, Named::ArrowUp, Named::Escape, Named::PageDown] {
            tecla(&mut e, k);
            assert!(!e.app.estado.presentando(), "{paso:?} {k:?}");
            assert!(e.app.estado.visible().is_none(), "{paso:?} {k:?}");
        }
        if paso == Paso::Practica {
            let _ = e.app.update(Msj::Guia(Toque::Practica(Mensaje::Escribir("jn316".into()))));
            for k in [Named::Enter, Named::ArrowDown, Named::Escape] {
                tecla(&mut e, k);
            }
            let g = e.app.guia.as_ref().expect("sigue abierta");
            assert!(g.practica.termino(), "van {}", g.practica.hechas);
            assert!(e.app.estado.visible().is_none() && e.app.estado.vivo().is_none());
            assert!(e.app.estado.consulta.is_empty(), "lo de la práctica quedó en el buscador");
        }
        tecla(&mut e, Named::Enter);
        if paso == Paso::Practica && e.app.guia.is_some() {
            let _ = e.app.update(Msj::Guia(Toque::Siguiente));
        }
    }
    assert!(e.app.guia.is_none(), "la guía no terminó");
}

#[test]
fn guia_guarda_la_iglesia_y_el_fondo_elegidos() {
    let mut e = ensayo();
    e.app.abrir_guia();
    let _ = e.app.update(Msj::BorradorNombre("Iglesia Central".into()));
    tecla(&mut e, Named::Enter);
    assert_eq!(e.app.estado.iglesia.as_ref().map(|i| i.nombre.as_str()), Some("Iglesia Central"));
    let _ = e.app.update(Msj::ElegirColor(color::MUESTRAS[0]));
    assert_eq!(e.app.estado.fondo, Fondo::Lamina, "todavía no se guardó");
    let _ = e.app.update(Msj::Guia(Toque::Siguiente));
    let propio = Propio::Color(color::MUESTRAS[0]);
    assert_eq!((e.app.estado.fondo, e.app.estado.propio), (Fondo::Propio(propio), Some(propio)));
    let _ = e.app.update(Msj::Guia(Toque::Atras));
    let _ = e.app.update(Msj::Guia(Toque::Fondo(Fondo::Claro)));
    let _ = e.app.update(Msj::Guia(Toque::Siguiente));
    assert_eq!((e.app.estado.fondo, e.app.estado.propio), (Fondo::Claro, Some(propio)));
    let _ = e.app.update(Msj::Guia(Toque::Saltar));
    assert_eq!(e.app.estado.iglesia.as_ref().map(|i| i.nombre.as_str()), Some("Iglesia Central"));
}

/// Dejar todo vacío es válido: se pasa sin error y sin portada.
#[test]
fn guia_se_puede_pasar_sin_llenar_nada() {
    let mut e = ensayo();
    e.app.abrir_guia();
    for _ in Paso::TODOS {
        let _ = e.app.update(Msj::Guia(Toque::Siguiente));
        assert_eq!(e.app.estado.aviso, None);
    }
    assert!(e.app.guia.is_none() && e.app.estado.iglesia.is_none());
}

/// Con el culto en marcha la guía taparía el panel.
#[test]
fn guia_no_se_abre_presentando() {
    let mut e = ensayo();
    e.enviar(Mensaje::Presentar);
    let _ = e.app.update(Msj::Guia(Toque::Abrir));
    assert!(e.app.guia.is_none() && e.app.estado.aviso.is_some());
}

/// Un logo que no se puede abrir se dice en el momento, y no deja pasar.
#[test]
fn guia_un_logo_roto_lo_dice_y_no_pasa() {
    let mut e = ensayo();
    e.app.abrir_guia();
    let ruta = foto("roto.png");
    std::fs::write(&ruta, "esto no es una imagen").expect("escribir");
    let _ = e.app.update(Msj::BorradorNombre("Iglesia Central".into()));
    let _ = e.app.update(Msj::LogoElegido(Some(ruta)));
    assert!(e.app.estado.aviso.is_some());
    let _ = e.app.update(Msj::Guia(Toque::Siguiente));
    assert_eq!(e.app.guia.as_ref().map(|g| g.paso), Some(Paso::Iglesia));
    assert!(e.app.estado.aviso.is_some() && e.app.estado.iglesia.is_none());
    let _ = e.app.update(Msj::QuitarLogo);
    let _ = e.app.update(Msj::Guia(Toque::Siguiente));
    assert_eq!(e.app.guia.as_ref().map(|g| g.paso), Some(Paso::Fondo));
}

/// Guardar un fondo nuevo en medio del culto no toca lo que se ve; Ctrl T sí.
#[test]
fn fondo_guardar_presentando_no_cambia_lo_que_se_ve() {
    let mut e = ensayo();
    e.enviar(Mensaje::Presentar);
    e.enviar(Mensaje::Escribir("jn316".into()));
    e.enviar(Mensaje::Enter);
    e.esperar(1000);
    let ajustar = |e: &mut Ensayo, ruta: &std::path::Path| {
        let _ = e.app.update(Msj::Estado(Mensaje::EditarIglesia));
        elegir_foto(e, ruta);
        let _ = e.app.update(Msj::GuardarPortada);
        assert!(!e.app.estado.editar_iglesia, "{:?}", e.app.estado.aviso);
        e.esperar(1000);
    };
    let antes = e.proyeccion().0;
    let primera = foto("primera.png");
    ajustar(&mut e, &primera);
    assert!(e.proyeccion().0 == antes, "guardar cambió lo que se ve");
    for _ in 0..3 {
        e.enviar(Mensaje::Fondo);
    }
    e.esperar(1000);
    assert!(matches!(e.app.estado.fondo, Fondo::Propio(Propio::Foto(_))), "{:?}", e.app.estado.fondo);
    let con_foto = e.proyeccion().0;
    assert!(con_foto != antes);

    // Con la foto al aire, cambiarla por otra tampoco se nota.
    let otra = foto("otra.png");
    versebeam::captura::guardar_png(&otra, &[90, 40, 200, 255].repeat(160 * 90), 160, 90).expect("png");
    ajustar(&mut e, &otra);
    assert!(e.proyeccion().0 == con_foto, "cambiar la foto guardada cambió la que se ve");
    // Ni quitarla.
    let _ = e.app.update(Msj::Estado(Mensaje::EditarIglesia));
    let _ = e.app.update(Msj::QuitarFondo);
    let _ = e.app.update(Msj::GuardarPortada);
    e.esperar(1000);
    assert!(e.proyeccion().0 == con_foto, "quitar la foto cambió lo que se ve");
}

/// El peor caso medido en la imagen final: blanco puro detrás de la letra.
#[test]
fn fondo_la_foto_nunca_tapa_la_letra() {
    let mut e = ensayo();
    elegir_foto(&mut e, &foto("blanco.png"));
    let _ = e.app.update(Msj::GuardarPortada);
    let (px, w, _) = e.proyeccion();
    let peor = px
        .chunks(4)
        .take(w as usize * 40)
        .map(|p| color::contraste(color::luminancia(color::LETRA_NOCHE), color::luminancia([p[0], p[1], p[2]])))
        .fold(f32::MAX, f32::min);
    assert!(peor >= 6.95, "contraste {peor:.2}");
}
