//! El botón «Escuchar»: no baja ni escucha nada sin que el operador lo pida,
//! y lo que oye nunca llega solo al proyector.

use std::sync::Arc;
use versebeam::{
    app::{App, Msj},
    sistema::oido::{Aviso, PIEZAS, Voz},
};
use versebeam_core::{
    Biblia,
    estado::{Cuadro, Estado, Mensaje, Pantalla, Pantallas},
};

// Una sola prueba por binario: cambia una variable del proceso.
#[test]
fn voz_solo_cuando_se_pide_y_nunca_manda() {
    let dir = std::env::temp_dir().join(format!("versebeam-voz-app-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    // SAFETY: es la única prueba de este binario; ningún otro hilo lee variables.
    unsafe { std::env::set_var("VERSEBEAM_CONFIG", &dir) };
    let mut a = App::new(Estado::new(Arc::new(Biblia::rv1909())));
    let lista = (0..2)
        .map(|i| Pantalla { id: i + 1, x: i as i32 * 1920, y: 0, ancho: 1920, alto: 1080, escala: 1.0 })
        .collect();
    let _ = a.update(Msj::Estado(Mensaje::Pantallas(Pantallas { lista, duplicadas: false, panel: Some(1) })));
    let _ = a.update(Msj::Estado(Mensaje::Presentar));
    let oido = |t: &str| Msj::Voz(Aviso::Oido(t.into(), Some(t.into())));

    // Apagada de entrada, y lo que llegue no hace nada.
    assert_eq!(a.voz, Voz::Apagada);
    let _ = a.update(oido("juan catorce tres"));
    assert_eq!(a.estado.listo, None);
    // Sin el reconocedor pregunta; cancelar no baja nada.
    let _ = a.update(Msj::Microfono);
    assert_eq!(a.voz, Voz::Pregunta);
    let _ = a.update(Msj::BajarVoz(false));
    assert_eq!(a.voz, Voz::Apagada);
    let _ = a.update(Msj::BajarVoz(true));
    assert_eq!(a.voz, Voz::Apagada, "bajó sin preguntar");
    // Recién bajado tampoco escucha: falta el clic.
    let _ = a.update(Msj::Voz(Aviso::Listo));
    assert_eq!(a.voz, Voz::Apagada);

    // Una carpeta a medias no cuenta: se ofrece bajarlo otra vez.
    std::fs::create_dir_all(dir.join("voz")).expect("carpeta");
    let _ = a.update(Msj::Microfono);
    assert_eq!(a.voz, Voz::Pregunta);
    // Bajar se puede cortar, y lo que venía en camino no cambia nada. (La
    // tarea no se corre: esta prueba no usa la red.)
    let _ = a.update(Msj::BajarVoz(true));
    let _ = a.update(Msj::Voz(Aviso::Bajado(40)));
    assert_eq!(a.voz, Voz::Bajando(40));
    let _ = a.update(Msj::BajarVoz(false));
    assert_eq!(a.voz, Voz::Apagada);
    let _ = a.update(Msj::Voz(Aviso::Bajado(41)));
    assert_eq!(a.voz, Voz::Apagada);

    for (ruta, bytes) in PIEZAS {
        let ruta = dir.join("voz").join(ruta);
        std::fs::create_dir_all(ruta.parent().expect("carpeta")).expect("carpeta");
        std::fs::File::create(ruta).and_then(|f| f.set_len(bytes)).expect("pieza");
    }
    // Entero pero no abre: se dice y se ofrece bajarlo.
    let _ = a.update(Msj::Microfono);
    let _ = a.update(Msj::Voz(Aviso::Roto("no abre".into())));
    assert_eq!((&a.voz, a.estado.aviso.as_deref()), (&Voz::Pregunta, Some("no abre")));
    let _ = a.update(Msj::BajarVoz(false));

    let _ = a.update(Msj::Microfono);
    assert_eq!(a.voz, Voz::Escuchando(String::new()));
    let _ = a.update(oido("abramos la biblia en juan catorce tres"));
    assert_eq!(a.voz, Voz::Escuchando("abramos la biblia en juan catorce tres".into()));
    assert_eq!(a.estado.listo.map(|p| p.titulo()).as_deref(), Some("Juan 14:3"));
    assert_eq!(a.estado.visible(), Some(&Cuadro::Negro), "la voz llegó sola al proyector");
    // Un Enter apurado no lo manda: pasan 0,6 s para mirarlo.
    let _ = a.update(Msj::Estado(Mensaje::Enter));
    assert_eq!(a.estado.visible(), Some(&Cuadro::Negro), "salió sin mirarlo");
    let _ = a.update(Msj::Estado(Mensaje::Tic(a.estado.ahora + 600)));
    let _ = a.update(Msj::Estado(Mensaje::Enter));
    assert!(matches!(a.estado.visible(), Some(Cuadro::Diapositiva(d)) if d.cita.texto == "Juan 14:3"));

    // Apagar corta en el acto: lo que venía en camino no entra.
    let _ = a.update(Msj::Microfono);
    assert_eq!(a.voz, Voz::Apagada);
    let _ = a.update(oido("romanos ocho veintiocho"));
    assert_eq!(a.estado.listo, None);
    // Si el micrófono falla, se apaga y se dice.
    let _ = a.update(Msj::Microfono);
    let _ = a.update(Msj::Voz(Aviso::Fallo("falló".into())));
    assert_eq!((a.voz, a.estado.aviso.as_deref()), (Voz::Apagada, Some("falló")));
    let _ = std::fs::remove_dir_all(&dir);
}
