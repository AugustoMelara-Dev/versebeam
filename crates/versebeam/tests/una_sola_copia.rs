//! Abrir la app dos veces trae al frente la primera. Con procesos de verdad,
//! pero sin ventanas: la «otra copia» es este mismo binario.
#![cfg(windows)]

use iced::futures::{StreamExt as _, executor::block_on};
use std::process::Command;
use versebeam::{app::Msj, sistema};

const OTRA: &str = "VERSEBEAM_PRUEBA_OTRA_COPIA";
const SE_ABRE: i32 = 40;
const YA_ESTABA: i32 = 41;

// Una sola prueba por binario: cambia una variable del proceso.
#[test]
fn la_segunda_copia_llama_a_la_primera() {
    if std::env::var_os(OTRA).is_some() {
        std::process::exit(if sistema::unica() { SE_ABRE } else { YA_ESTABA });
    }
    let dir = std::env::temp_dir().join(format!("versebeam-copia-{}", std::process::id()));
    // SAFETY: es la única prueba de este binario; ningún otro hilo lee variables.
    unsafe {
        std::env::remove_var("VERSEBEAM_ARRANQUE");
        std::env::set_var("VERSEBEAM_CONFIG", &dir);
    }
    let abrir = |config: &std::path::Path| {
        let yo = std::env::current_exe().expect("este binario");
        Command::new(yo).env(OTRA, "1").env("VERSEBEAM_CONFIG", config).output().expect("otra copia").status.code()
    };

    assert!(sistema::unica(), "la primera no se abrió");
    assert_eq!(abrir(&dir), Some(YA_ESTABA), "se abrieron dos copias");
    // La primera se entera, también la segunda vez.
    let mut avisos = Box::pin(sistema::esperar_otra_copia());
    assert!(matches!(block_on(avisos.next()), Some(Msj::AlFrente)));
    assert_eq!(abrir(&dir), Some(YA_ESTABA));
    assert!(matches!(block_on(avisos.next()), Some(Msj::AlFrente)));
    // Con otra carpeta de configuración no se pisan nada: se abre.
    assert_eq!(abrir(&dir.with_extension("otra")), Some(SE_ABRE));
}
