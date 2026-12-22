//! Las canciones de la iglesia no se pierden: ni al cerrar, ni al importar, ni
//! a medio escribir, ni si el archivo está dañado.

use iced::keyboard::{Key, Modifiers, key::Named};
use iced::widget::text_editor::{Action, Edit};
use iced::window;
use std::path::Path;
use std::sync::Arc;
use versebeam::{
    app::{App, Msj},
    canciones::Escrito,
    sistema,
};
use versebeam_core::{
    Biblia,
    estado::{Estado, Hoja, Mensaje, Pantalla, Pantallas},
    maqueta::Apariencia,
};

fn abrir() -> App {
    let mut a = App::new(Estado::new(Arc::new(Biblia::vacia("Reina-Valera 1909"))));
    let p = sistema::leer_preferencias();
    a.estado.aplicar(&p);
    a.preferencias = Some(p);
    let _ = a.update(Msj::BibliaLista(Arc::new(Biblia::rv1909())));
    a
}

fn letra(x: &str) -> Msj {
    Msj::EscribirCancion(Escrito::Letra(Action::Edit(Edit::Paste(Arc::new(x.to_owned())))))
}

fn escribir(a: &mut App, titulo: &str, x: &str) {
    let _ = a.update(Msj::EditarCancion(None));
    let _ = a.update(Msj::EscribirCancion(Escrito::Titulo(titulo.into())));
    let _ = a.update(letra(x));
}

fn nueva(a: &mut App, titulo: &str, x: &str) {
    escribir(a, titulo, x);
    let _ = a.update(Msj::GuardarCancion);
    assert!(!a.estado.editar_cancion, "no se guardó: {:?}", a.estado.aviso);
}

fn titulos(a: &App) -> Vec<&str> {
    a.estado.canciones.iter().map(|c| c.titulo()).collect()
}

fn aviso(a: &App) -> &str {
    a.estado.aviso.as_deref().unwrap_or_default()
}

fn esc(a: &mut App) {
    let _ = a.update(Msj::Tecla(Key::Named(Named::Escape), Modifiers::empty(), window::Id::unique()));
}

fn siguen_al_volver_a_abrir_y_en_la_lista(_: &Path) {
    let mut a = abrir();
    nueva(&mut a, "Sublime gracia", "Uno\ndos\n\nCoro\nTres");
    let _ = a.update(Msj::Pegado(Some("Juan 3:16\nSublime gracia\nSalmos 23".into())));
    let b = abrir();
    assert_eq!(titulos(&b), ["Sublime gracia"]);
    assert_eq!(b.estado.canciones[0].estrofas().len(), 2);
    let lista: Vec<_> = b.estado.lista.iter().map(|i| i.titulo()).collect();
    assert_eq!(lista, ["Juan 3:16", "Sublime gracia", "Salmos 23"]);
    assert!(b.estado.aviso.is_none(), "{:?}", b.estado.aviso);
}

fn si_no_se_leen_no_se_pisan(dir: &Path) {
    for habia in [&[0xFF, 0xFE, 0x4A, 0xFF][..], b"otra cosa\n"] {
        std::fs::write(dir.join("canciones.txt"), habia).expect("escribir");
        let mut a = abrir();
        assert!(aviso(&a).contains("canciones"), "no avisó: {:?}", a.estado.aviso);
        nueva(&mut a, "Nueva", "Uno");
        assert_eq!(std::fs::read(dir.join("canciones.txt")).expect("leer"), habia, "pisó lo que no pudo leer");
    }
}

fn las_que_no_se_entienden_quedan_en_una_copia(dir: &Path) {
    let habia = "versebeam-canciones 1\ntitulo\tBuena\n\tUno\ntitulo\tSin letra\n";
    std::fs::write(dir.join("canciones.txt"), habia).expect("escribir");
    let mut a = abrir();
    assert_eq!(titulos(&a), ["Buena"]);
    assert!(aviso(&a).contains("canciones-sin-leer-1.txt"), "{:?}", a.estado.aviso);
    nueva(&mut a, "Otra", "Dos");
    assert_eq!(std::fs::read_to_string(dir.join("canciones-sin-leer-1.txt")).expect("copia"), habia);
    let b = abrir();
    assert_eq!((titulos(&b), aviso(&b)), (vec!["Buena", "Otra"], ""), "avisa de nuevo");
}

fn si_no_se_guardan_avisa_y_reintenta(dir: &Path) {
    let mut a = abrir();
    std::fs::create_dir_all(dir.join("canciones.txt/x")).expect("carpeta");
    nueva(&mut a, "Nueva", "Uno");
    assert!(aviso(&a).contains("guardar"), "no avisó: {:?}", a.estado.aviso);
    std::fs::remove_dir_all(dir.join("canciones.txt")).expect("quitar");
    let _ = a.update(Msj::Estado(Mensaje::Escribir("sal".into())));
    assert_eq!(titulos(&abrir()), ["Nueva"], "no lo volvió a intentar");
}

fn importar_no_pisa_lo_corregido(dir: &Path) {
    let mut a = abrir();
    nueva(&mut a, "Sublime gracia", "Letra corregida");
    let r = |n: &str| dir.join(n);
    std::fs::write(r("sublime gracia.txt"), "Letra de internet").expect("escribir");
    // Del Bloc de notas viejo (Windows-1252).
    std::fs::write(r("Canción.txt"), b"Se\xF1or, ten piedad\r\n\r\nCristo, ten piedad\r\n").expect("escribir");
    std::fs::write(r("vacia.txt"), "\n\n").expect("escribir");
    let traer = |n: &[&str]| sistema::traer_canciones(&n.iter().map(|n| r(n)).collect::<Vec<_>>());
    let _ = a.update(Msj::CancionesTraidas(traer(&["sublime gracia.txt", "Canción.txt", "vacia.txt", "no-está.txt"])));
    assert_eq!(titulos(&a), ["Canción", "Sublime gracia"]);
    assert_eq!(a.estado.canciones[0].estrofas()[0].renglones, ["Señor, ten piedad"]);
    assert_eq!(a.estado.canciones[1].letra().trim(), "Letra corregida", "pisó la corregida");
    for dice in ["Se sumó 1", "ya estaba", "vacia.txt", "no-está.txt"] {
        assert!(aviso(&a).contains(dice), "no dice «{dice}»: {}", aviso(&a));
    }
    assert_eq!(titulos(&abrir()), ["Canción", "Sublime gracia"]);
    // El archivo de otra computadora también sirve.
    std::fs::copy(r("canciones.txt"), r("todas.txt")).expect("copiar");
    assert_eq!(traer(&["todas.txt"]).canciones.len(), 2);
}

fn la_configuracion_lleva_las_canciones_y_la_letra(dir: &Path) {
    let mut a = abrir();
    nueva(&mut a, "Sublime gracia", "Uno\n\nDos");
    a.estado.apariencia = Apariencia { sans: true, centro: true };
    let config = dir.join("iglesia.config");
    sistema::exportar(&config, &a.estado, None, None).expect("exportar");
    // La otra computadora ya tiene una: se suman.
    let otra = dir.join("otra");
    std::fs::create_dir_all(&otra).expect("carpeta");
    // SAFETY: es la única prueba de este binario; ningún otro hilo lee variables.
    unsafe { std::env::set_var("VERSEBEAM_CONFIG", &otra) };
    let mut b = abrir();
    nueva(&mut b, "Aleluya", "Gloria");
    let _ = b.update(Msj::Importado(Some(config)));
    for b in [b, abrir()] {
        assert_eq!(titulos(&b), ["Aleluya", "Sublime gracia"]);
        assert_eq!(b.estado.apariencia, Apariencia { sans: true, centro: true });
    }
}

fn lo_que_se_escribe_no_se_pierde(_: &Path) {
    let mut a = abrir();
    let texto = |a: &App| a.borrador_cancion().map(|b| b.letra.text().trim().to_owned());
    // Esc, las pantallas duplicadas y otra canción en el medio.
    escribir(&mut a, "A medias", "Uno");
    esc(&mut a);
    assert!(!a.estado.editar_cancion && aviso(&a).contains("sin guardar"), "{:?}", a.estado.aviso);
    let _ = a.update(Msj::EditarCancion(None));
    assert_eq!(texto(&a).as_deref(), Some("Uno"));
    let p = |id, x| Pantalla { id, x, y: 0, ancho: 1366, alto: 768, escala: 1.0 };
    let dos = Pantallas { lista: vec![p(1, 0), p(2, 0)], duplicadas: true, panel: Some(1) };
    let _ = a.update(Msj::Estado(Mensaje::Presentar));
    let _ = a.update(Msj::EditarCancion(None));
    let _ = a.update(Msj::Estado(Mensaje::Pantallas(dos)));
    let _ = a.update(Msj::Estado(Mensaje::Cancelar));
    if !a.estado.editar_cancion {
        let _ = a.update(Msj::EditarCancion(None));
    }
    assert_eq!(texto(&a).as_deref(), Some("Uno"));
    // Lo que no se puede guardar no cierra el formulario.
    let _ = a.update(Msj::EscribirCancion(Escrito::Titulo("  ".into())));
    let _ = a.update(Msj::GuardarCancion);
    assert!(a.estado.editar_cancion && aviso(&a).contains("título"), "{:?}", a.estado.aviso);
    let _ = a.update(Msj::EscribirCancion(Escrito::Titulo("Una".into())));
    let _ = a.update(Msj::GuardarCancion);
    assert_eq!(titulos(&a), ["Una"]);
    // Cancelar sí tira lo escrito: lo eligió el operador.
    escribir(&mut a, "Otra", "Dos");
    let _ = a.update(Msj::SoltarCancion);
    let _ = a.update(Msj::EditarCancion(None));
    assert_eq!(texto(&a).as_deref(), Some(""));
    let _ = a.update(Msj::SoltarCancion);
    assert!(a.estado.aviso.is_none());
}

fn borrar_pregunta_y_no_en_el_mismo_lugar(_: &Path) {
    let mut a = abrir();
    nueva(&mut a, "Una", "Uno");
    let _ = a.update(Msj::BorrarCancion(true));
    assert_eq!(titulos(&a), ["Una"], "borró sin preguntar");
    let _ = a.update(Msj::BorrarCancion(false));
    let _ = a.update(Msj::Estado(Mensaje::AbrirHoja(Hoja::Cancion)));
    let _ = a.update(Msj::BorrarCancion(true));
    assert_eq!(titulos(&a), ["Una"], "borró después de cancelar");
    let _ = a.update(Msj::BorrarCancion(false));
    let _ = a.update(Msj::BorrarCancion(true));
    assert!(titulos(&a).is_empty());
    assert!(titulos(&abrir()).is_empty());
}

// Una sola prueba por binario: cambia una variable del proceso.
#[test]
fn las_canciones_no_se_pierden() {
    let base = std::env::temp_dir().join(format!("versebeam-canciones-{}", std::process::id()));
    type Caso = (&'static str, fn(&Path));
    let casos: [Caso; 8] = [
        ("siguen al volver a abrir y en la lista", siguen_al_volver_a_abrir_y_en_la_lista),
        ("si no se leen no se pisan", si_no_se_leen_no_se_pisan),
        ("las que no se entienden quedan en una copia", las_que_no_se_entienden_quedan_en_una_copia),
        ("si no se guardan avisa y reintenta", si_no_se_guardan_avisa_y_reintenta),
        ("importar no pisa lo corregido", importar_no_pisa_lo_corregido),
        ("la configuración lleva las canciones y la letra", la_configuracion_lleva_las_canciones_y_la_letra),
        ("lo que se escribe no se pierde", lo_que_se_escribe_no_se_pierde),
        ("borrar pregunta y no en el mismo lugar", borrar_pregunta_y_no_en_el_mismo_lugar),
    ];
    let mut mal = Vec::new();
    for (i, (nombre, caso)) in casos.into_iter().enumerate() {
        let dir = base.join(i.to_string());
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("carpeta");
        // SAFETY: es la única prueba de este binario; ningún otro hilo lee variables.
        unsafe { std::env::set_var("VERSEBEAM_CONFIG", &dir) };
        if std::panic::catch_unwind(|| caso(&dir)).is_err() {
            mal.push(nombre);
        }
    }
    let _ = std::fs::remove_dir_all(&base);
    assert!(mal.is_empty(), "{} de {} casos fallan: {mal:#?}", mal.len(), casos.len());
}
