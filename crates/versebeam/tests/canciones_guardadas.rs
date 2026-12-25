//! Las canciones de la iglesia no se pierden: ni al cerrar, ni al importar, ni
//! a medio escribir, ni si el archivo está dañado.

use iced::futures::{FutureExt, StreamExt};
use iced::keyboard::{Key, Modifiers, key::Named};
use iced::widget::text_editor::{Action, Edit};
use iced::window;
use iced_test::runtime::{Action as Pedido, task};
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

fn cerrar(a: &mut App) -> bool {
    let id = window::Id::unique();
    a.panel = Some(id);
    let tarea = a.update(Msj::CerrarVentana(id));
    // Cerrar es pedir la salida: abrir un formulario también deja tareas (el foco).
    let Some(mut pedidos) = task::into_stream(tarea) else { return false };
    while let Some(Some(x)) = pedidos.next().now_or_never() {
        if matches!(x, Pedido::Exit) {
            return true;
        }
    }
    false
}

/// «Está guardada» solo si está en el disco; y cerrar avisa lo que se perdería.
fn no_dice_guardada_si_no_lo_esta(dir: &Path) {
    let ruta = dir.join("canciones.txt");
    std::fs::write(&ruta, "otra cosa").expect("escribir");
    let mut a = abrir();
    for n in ["Una", "Dos"] {
        nueva(&mut a, n, "Uno");
        assert!(aviso(&a).contains("no se guardan"), "{n}: {:?}", a.estado.aviso);
    }
    assert!(!cerrar(&mut a) && aviso(&a).contains("no se pudieron guardar"), "{:?}", a.estado.aviso);
    // Se siguió trabajando: la próxima X avisa de nuevo. Dos seguidas cierran.
    let _ = a.update(Msj::Estado(Mensaje::Escribir("sal".into())));
    assert!(!cerrar(&mut a));
    assert!(cerrar(&mut a), "la segunda X seguida no cerró");
    // El archivo se arregló: se juntan las de antes y las de hoy.
    std::fs::write(&ruta, "versebeam-canciones 1\ntitulo\tDe antes\n\tA\n").expect("escribir");
    nueva(&mut a, "Tres", "Uno");
    assert!(aviso(&a).contains("está guardada"), "{:?}", a.estado.aviso);
    assert_eq!(titulos(&abrir()), ["De antes", "Dos", "Tres", "Una"]);

    // Falla la escritura: cada canción lo dice, no solo la primera.
    std::fs::remove_file(&ruta).expect("quitar");
    let mut a = abrir();
    std::fs::create_dir_all(ruta.join("x")).expect("carpeta");
    for n in ["Una", "Dos"] {
        nueva(&mut a, n, "Uno");
        assert!(aviso(&a).contains("No se pudo guardar"), "{n}: {:?}", a.estado.aviso);
    }
    assert!(!cerrar(&mut a), "cerró sin avisar");
}

/// El archivo no se podía leer al abrir y ahora sí: ninguna pisa a otra.
fn juntar_las_de_antes_y_las_de_hoy_no_pierde_ninguna(dir: &Path) {
    let ruta = dir.join("canciones.txt");
    let config = dir.join("iglesia.config");
    let mut otra = abrir();
    nueva(&mut otra, "Sublime gracia", "Del archivo");
    sistema::exportar(&config, &otra.estado, None, None).expect("exportar");
    let con_ilegible = || {
        std::fs::write(&ruta, "otra cosa").expect("escribir");
        abrir()
    };
    let bueno = "versebeam-canciones 1\ntitulo\tSublime gracia\n\tCorregida\ntitulo\tRota\n";
    let mut a = con_ilegible();
    std::fs::write(&ruta, bueno).expect("escribir");
    nueva(&mut a, "Sublime gracia", "De hoy");
    for dice in ["está guardada", "Sublime gracia (2)", "canciones-sin-leer-1.txt"] {
        assert!(aviso(&a).contains(dice), "no dice «{dice}»: {}", aviso(&a));
    }
    let b = abrir();
    let hay: Vec<_> = b.estado.canciones.iter().map(|c| (c.titulo(), c.letra())).collect();
    assert_eq!(hay, [("Sublime gracia", "De hoy"), ("Sublime gracia (2)", "Corregida")]);

    // Importar una configuración: la de hoy queda en la copia.
    let mut a = con_ilegible();
    nueva(&mut a, "Sublime gracia", "De hoy");
    let _ = a.update(Msj::Importado(Some(config.clone())));
    assert_eq!(a.estado.canciones[0].letra(), "De hoy", "importó sin poder guardar la de hoy");
    std::fs::remove_file(&ruta).expect("quitar");
    let _ = a.update(Msj::Importado(Some(config)));
    assert_eq!(a.estado.canciones[0].letra(), "Del archivo");
    let copia = std::fs::read_to_string(dir.join("canciones-de-antes-1.txt")).expect("copia");
    assert!(copia.contains("De hoy"), "{copia}");
}

/// Entre las dos X puede pasar todo el culto: tiene que avisar de nuevo.
fn solo_dos_x_seguidas_cierran(_: &Path) {
    let mut a = abrir();
    nueva(&mut a, "Una", "Uno");
    escribir(&mut a, "Una", "Otra letra");
    assert!(!cerrar(&mut a));
    let _ = a.update(Msj::GuardarCancion);
    assert!(aviso(&a).contains("Ya hay"), "{:?}", a.estado.aviso);
    assert!(!cerrar(&mut a), "perdió la letra que no se pudo guardar");
    let tecla = |k, m| Msj::Tecla(Key::Named(k), m, window::Id::unique());
    let _ = a.update(tecla(Named::F5, Modifiers::empty()));
    assert!(!cerrar(&mut a), "una tecla no contó como seguir trabajando");
    // Alt F4 dos veces cierra, igual que la X.
    let _ = a.update(tecla(Named::Alt, Modifiers::ALT));
    let _ = a.update(tecla(Named::F4, Modifiers::ALT));
    assert!(cerrar(&mut a), "Alt F4 no puede cerrar");
    // Con la hoja de teclas abierta, el primer Esc cierra el formulario.
    esc(&mut a);
    let _ = a.update(tecla(Named::F1, Modifiers::empty()));
    assert!(!cerrar(&mut a) && a.estado.editar_cancion);
    esc(&mut a);
    assert!(!a.estado.editar_cancion, "Esc no hizo nada");
}

/// Lo de Ajustes, la guía y la lista también se perdería.
fn la_x_avisa_por_ajustes_la_guia_y_la_lista(dir: &Path) {
    let nombre = || Msj::BorradorNombre("Iglesia Nueva".into());
    for con_esc in [false, true] {
        let mut a = abrir();
        let _ = a.update(Msj::Estado(Mensaje::EditarIglesia));
        let _ = a.update(nombre());
        if con_esc {
            esc(&mut a);
        }
        assert!(!cerrar(&mut a) && aviso(&a).contains("Ajustes"), "{:?}", a.estado.aviso);
        assert!(a.estado.editar_iglesia && a.borrador.nombre == "Iglesia Nueva");
        assert!(cerrar(&mut a), "la segunda X seguida no cerró");
    }
    let mut a = abrir();
    a.abrir_guia();
    assert!(cerrar(&mut a), "sin nada escrito no hay qué avisar");
    let _ = a.update(nombre());
    // Tampoco se reinicia sola para actualizar.
    let _ = a.update(Msj::Estado(Mensaje::NovedadBajada));
    assert!(aviso(&a).contains("Ajustes"), "{:?}", a.estado.aviso);
    let _ = a.update(nombre());
    assert!(!cerrar(&mut a) && a.guia.is_some());

    let lista = |x: &str| Msj::Pegado(Some(x.into()));
    let mut a = abrir();
    std::fs::create_dir_all(dir.join("lista.txt/x")).expect("carpeta");
    let _ = a.update(lista("Juan 3:16"));
    assert!(!cerrar(&mut a) && aviso(&a).contains("lista"), "{:?}", a.estado.aviso);
    assert!(cerrar(&mut a));
    // La segunda versión también.
    std::fs::remove_dir_all(dir.join("lista.txt")).expect("carpeta");
    let mut b = abrir();
    std::fs::create_dir_all(dir.join("segunda.txt/x")).expect("carpeta");
    let _ = b.update(Msj::SegundaElegida("/x.xml".into(), Ok(Arc::new(Biblia::vacia("Otra")))));
    assert!(!cerrar(&mut b) && aviso(&b).contains("segunda"), "{:?}", b.estado.aviso);
    assert!(cerrar(&mut b));
    std::fs::remove_dir_all(dir.join("segunda.txt")).expect("carpeta");
    std::fs::create_dir_all(dir.join("lista.txt/x")).expect("carpeta");
    // Y si no se pudo leer al abrir.
    let mut a = abrir();
    let _ = a.update(lista("Juan 3:17"));
    assert!(!cerrar(&mut a) && aviso(&a).contains("lista"), "{:?}", a.estado.aviso);
}

/// Con varias cosas sin guardar, la X las nombra todas.
fn la_x_nombra_todo_lo_que_falta_guardar(dir: &Path) {
    let mut a = abrir();
    nueva(&mut a, "Una", "Uno");
    let _ = a.update(Msj::EditarCancion(Some("Una".into())));
    let _ = a.update(letra("corregida"));
    esc(&mut a);
    escribir(&mut a, "Nueva", "Dos");
    esc(&mut a);
    let _ = a.update(Msj::Estado(Mensaje::EditarIglesia));
    // Un color corto también cuenta.
    let _ = a.update(Msj::EscribirColor("#abc".into()));
    esc(&mut a);
    std::fs::create_dir_all(dir.join("lista.txt/x")).expect("carpeta");
    let _ = a.update(Msj::Pegado(Some("Juan 3:16".into())));
    // Un reinicio frenado no cuenta como la primera X.
    let _ = a.update(Msj::Estado(Mensaje::NovedadBajada));
    assert!(!cerrar(&mut a));
    for dice in ["«Una»", "«Nueva»", "Ajustes", "lista"] {
        assert!(aviso(&a).contains(dice), "no nombra «{dice}»: {}", aviso(&a));
    }
    assert!(a.estado.editar_cancion && cerrar(&mut a), "la segunda X seguida no cerró");
    // Al cerrar se juntaron las de antes: el cambio de nombre se dice.
    let ruta = dir.join("canciones.txt");
    std::fs::write(&ruta, "otra cosa").expect("escribir");
    let mut a = abrir();
    nueva(&mut a, "Santo", "De hoy");
    std::fs::write(&ruta, "versebeam-canciones 1\ntitulo\tSanto\n\tDe antes\n").expect("escribir");
    assert!(!cerrar(&mut a) && aviso(&a).contains("Santo (2)"), "{:?}", a.estado.aviso);
    assert!(cerrar(&mut a));
}

/// El reinicio frenado muestra lo escrito, no lo guardado; lo que ya guardó la
/// guía no falta; y las preferencias que no entran en el disco se nombran.
fn el_cierre_no_pisa_ajustes_ni_inventa(dir: &Path) {
    let nombre = |x: &str| Msj::BorradorNombre(x.into());
    let mut a = abrir();
    let _ = a.update(Msj::Estado(Mensaje::EditarIglesia));
    let _ = a.update(nombre("Iglesia Nueva"));
    esc(&mut a);
    let _ = a.update(Msj::Estado(Mensaje::NovedadBajada));
    assert!(a.estado.editar_iglesia && a.borrador.nombre == "Iglesia Nueva", "{:?}", a.borrador.nombre);
    assert!(!cerrar(&mut a) && cerrar(&mut a));

    let mut a = abrir();
    a.abrir_guia();
    let _ = a.update(nombre("Iglesia Nueva "));
    let _ = a.update(Msj::Guia(versebeam::guia::Toque::Siguiente));
    assert!(cerrar(&mut a), "ya estaba guardado: {:?}", a.estado.aviso);

    let mut a = abrir();
    let _ = std::fs::remove_file(dir.join("preferencias.txt"));
    std::fs::create_dir_all(dir.join("preferencias.txt/x")).expect("carpeta");
    // La segunda vez también: «Listo» sería mentira.
    for otra in [false, true] {
        let _ = a.update(Msj::Estado(Mensaje::EditarIglesia));
        a.borrador_apariencia.sans = true;
        a.borrador_apariencia.centro = otra;
        let _ = a.update(Msj::GuardarPortada);
        assert!(aviso(&a).contains("No se pudo guardar"), "{:?}", a.estado.aviso);
    }
    let _ = a.update(Msj::Estado(Mensaje::Escape));
    assert!(!cerrar(&mut a) && cerrar(&mut a));
}

/// La proyección encima del panel se va para que el aviso se vea.
fn la_x_se_ve_con_una_sola_pantalla(_: &Path) {
    let tecla = |k, m| Msj::Tecla(Key::Named(k), m, window::Id::unique());
    let p = |id, x| Pantalla { id, x, y: 0, ancho: 1366, alto: 768, escala: 1.0 };
    for duplicadas in [false, true] {
        let mut a = abrir();
        escribir(&mut a, "Nueva", "Dos");
        esc(&mut a);
        let lista = if duplicadas { vec![p(1, 0), p(2, 0)] } else { vec![p(1, 0)] };
        let _ = a.update(Msj::Estado(Mensaje::Pantallas(Pantallas { lista, duplicadas, panel: Some(1) })));
        let _ = a.update(Msj::Estado(Mensaje::Presentar));
        if duplicadas {
            let _ = a.update(Msj::Estado(Mensaje::Confirmar));
        }
        assert!(a.estado.superpuesta_visible() && a.proyeccion.is_some(), "falta la proyección encima");
        let _ = cerrar(&mut a);
        assert!(a.proyeccion.is_none(), "la ventana de la proyección tapa el aviso");
        assert!(a.estado.editar_cancion && aviso(&a).contains("sin guardar"));
        assert!(cerrar(&mut a), "la segunda X no cerró");
    }
    // Con un versículo al aire, la X no cambia lo que ve la iglesia ni deja una
    // pregunta escondida que trabe el teclado; F5 pregunta a la vista y cierra.
    for (duplicadas, a_medias) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut a = abrir();
        if a_medias {
            escribir(&mut a, "Nueva", "Dos");
            esc(&mut a);
        }
        let lista = if duplicadas { vec![p(1, 0), p(2, 0)] } else { vec![p(1, 0)] };
        let _ = a.update(Msj::Estado(Mensaje::Pantallas(Pantallas { lista, duplicadas, panel: Some(1) })));
        let _ = a.update(Msj::Estado(Mensaje::Presentar));
        if duplicadas {
            let _ = a.update(Msj::Estado(Mensaje::Confirmar));
        }
        let _ = a.update(Msj::Estado(Mensaje::Escribir("juan 3 16".into())));
        let _ = a.update(Msj::Estado(Mensaje::Enter));
        for _ in 0..2 {
            let _ = cerrar(&mut a);
            assert!(a.estado.superpuesta_visible() && a.estado.vivo().is_some() && !a.estado.negro());
            assert!(a.estado.confirmar.is_none() && !a.estado.editar_cancion && aviso(&a).contains("F5"));
        }
        let antes = a.estado.vivo().cloned();
        let _ = a.update(tecla(Named::ArrowDown, Modifiers::empty()));
        assert_ne!(a.estado.vivo().cloned(), antes, "la flecha quedó trabada");
        // Terminar y cerrar.
        for _ in 0..3 {
            let _ = a.update(tecla(Named::F5, Modifiers::empty()));
            if a.estado.confirmar.is_some() {
                assert!(!a.estado.superpuesta_visible(), "la pregunta de F5 no se ve");
                let _ = a.update(Msj::Estado(Mensaje::Confirmar));
            }
            if !a.estado.presentando() {
                break;
            }
        }
        assert!(!a.estado.presentando());
        assert_eq!(cerrar(&mut a), !a_medias);
        assert!(cerrar(&mut a));
    }
    // Otro capítulo empieza desde arriba: desplazar y foco.
    let mut a = abrir();
    let _ = a.update(Msj::Estado(Mensaje::Escribir("juan 3 36".into())));
    let tareas = a.update(Msj::Estado(Mensaje::Capitulo(1))).units();
    assert_eq!(tareas, 2, "el capítulo nuevo se abrió por la mitad");
    // Con la hoja de las canciones a la vista, su lista se queda donde estaba.
    let mut a = abrir();
    let _ = a.update(Msj::Estado(Mensaje::Escribir("salmos 23 6".into())));
    let _ = a.update(Msj::Estado(Mensaje::Presentar));
    let _ = a.update(Msj::Estado(Mensaje::Enter));
    let _ = a.update(Msj::Estado(Mensaje::AbrirHoja(versebeam_core::estado::Hoja::Canciones)));
    let antes = a.estado.capitulo;
    let tareas = a.update(Msj::Estado(Mensaje::Siguiente)).units();
    assert_ne!(a.estado.capitulo, antes);
    assert_eq!(tareas, 1, "la lista de canciones saltó");
    // El orden se muestra aunque el título todavía no valga.
    let mut a = abrir();
    escribir(&mut a, &"x".repeat(90), "uno\n\nCoro\nA\n\ndos\n\nCoro");
    assert_eq!(a.borrador_cancion().map(|b| b.orden.as_str()), Some("uno · Coro (A) · dos · Coro (A)"));
    // Esc a la pregunta de borrar es seguir trabajando.
    let mut a = abrir();
    escribir(&mut a, "Nueva", "Dos");
    esc(&mut a);
    a.borrar_cancion = true;
    assert!(!cerrar(&mut a) && !a.borrar_cancion);
    esc(&mut a);
    assert!(!a.estado.editar_cancion && !cerrar(&mut a));
}

fn la_x_avisa_cada_vez_que_se_perderia_algo(_: &Path) {
    let mut a = abrir();
    escribir(&mut a, "A medias", "Uno");
    esc(&mut a);
    for _ in 0..2 {
        assert!(!cerrar(&mut a) && a.estado.editar_cancion, "cerró con la canción a medias");
        esc(&mut a);
        let _ = a.update(Msj::Pegado(Some("Juan 3:16".into())));
    }
    assert!(!cerrar(&mut a));
    assert!(cerrar(&mut a), "la segunda X seguida no cerró");
    // Lo escrito en Ajustes tampoco se pierde.
    esc(&mut a);
    let _ = a.update(Msj::Estado(Mensaje::EditarIglesia));
    let _ = a.update(Msj::BorradorNombre("Iglesia Nueva".into()));
    assert!(!cerrar(&mut a));
    let _ = a.update(Msj::SoltarCancion);
    let _ = a.update(Msj::Estado(Mensaje::EditarIglesia));
    assert_eq!(a.borrador.nombre, "Iglesia Nueva");
}

fn con_la_guia_abierta_la_x_muestra_la_cancion(_: &Path) {
    let mut a = abrir();
    escribir(&mut a, "A medias", "Uno");
    esc(&mut a);
    a.abrir_guia();
    assert!(!cerrar(&mut a));
    assert!(a.guia.is_none() && a.estado.editar_cancion, "la guía tapa la canción");
}

fn lo_muy_largo_no_se_corta_en_silencio(_: &Path) {
    let mut a = abrir();
    escribir(&mut a, "Largo", &"Letra de himno ".repeat(4200));
    assert!(aviso(&a).contains("20000"), "{:?}", a.estado.aviso);
    let _ = a.update(Msj::GuardarCancion);
    assert!(titulos(&a).is_empty(), "guardó una parte");
}

fn dos_archivos_con_el_mismo_titulo_entran_los_dos(dir: &Path) {
    let mut a = abrir();
    let rutas = [("Santo.txt", "Letra A"), ("¡Santo!.txt", "Letra B")].map(|(n, x)| {
        std::fs::write(dir.join(n), x).expect("escribir");
        dir.join(n)
    });
    let _ = a.update(Msj::CancionesTraidas(sistema::traer_canciones(&rutas)));
    assert_eq!(titulos(&a), ["Santo", "¡Santo! (2)"]);
    assert!(aviso(&a).contains("Se sumaron 2"), "{:?}", a.estado.aviso);
}

fn importar_la_configuracion_deja_copia_de_las_que_cambia(dir: &Path) {
    let mut a = abrir();
    nueva(&mut a, "Sublime gracia", "De afuera");
    nueva(&mut a, "Igual", "Uno");
    let config = dir.join("iglesia.config");
    sistema::exportar(&config, &a.estado, None, None).expect("exportar");
    let _ = a.update(Msj::EditarCancion(Some("Sublime gracia".into())));
    let _ = a.update(Msj::EscribirCancion(Escrito::Letra(Action::SelectAll)));
    let _ = a.update(letra("Corregida"));
    let _ = a.update(Msj::GuardarCancion);
    let _ = a.update(Msj::Importado(Some(config.clone())));
    assert_eq!(a.estado.canciones[1].letra(), "De afuera");
    assert!(aviso(&a).contains("1 canci") && aviso(&a).contains("canciones-de-antes-1.txt"), "{:?}", a.estado.aviso);
    let copia = std::fs::read_to_string(dir.join("canciones-de-antes-1.txt")).expect("copia");
    assert!(copia.contains("Corregida"));
    // Si no cambia ninguna, no hay copia ni aviso.
    let _ = a.update(Msj::Importado(Some(config)));
    assert!(!aviso(&a).contains("copia") && !dir.join("canciones-de-antes-2.txt").exists(), "{:?}", a.estado.aviso);
}

fn cancelar_no_habla_de_otra_cancion(_: &Path) {
    let mut a = abrir();
    nueva(&mut a, "Una", "Uno");
    escribir(&mut a, "A medias", "hola");
    esc(&mut a);
    let _ = a.update(Msj::EditarCancion(Some("Una".into())));
    let _ = a.update(Msj::SoltarCancion);
    assert_eq!(a.estado.aviso, None);
    let _ = a.update(Msj::EditarCancion(None));
    assert_eq!(a.borrador_cancion().map(|b| b.titulo.as_str()), Some("A medias"), "se perdió la otra");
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
    let casos: [Caso; 21] = [
        ("siguen al volver a abrir y en la lista", siguen_al_volver_a_abrir_y_en_la_lista),
        ("si no se leen no se pisan", si_no_se_leen_no_se_pisan),
        ("las que no se entienden quedan en una copia", las_que_no_se_entienden_quedan_en_una_copia),
        ("si no se guardan avisa y reintenta", si_no_se_guardan_avisa_y_reintenta),
        ("importar no pisa lo corregido", importar_no_pisa_lo_corregido),
        ("la configuración lleva las canciones y la letra", la_configuracion_lleva_las_canciones_y_la_letra),
        ("lo que se escribe no se pierde", lo_que_se_escribe_no_se_pierde),
        ("no dice guardada si no lo está", no_dice_guardada_si_no_lo_esta),
        ("juntar no pierde ninguna", juntar_las_de_antes_y_las_de_hoy_no_pierde_ninguna),
        ("solo dos X seguidas cierran", solo_dos_x_seguidas_cierran),
        ("la X avisa por Ajustes, la guía y la lista", la_x_avisa_por_ajustes_la_guia_y_la_lista),
        ("la X nombra todo lo que falta guardar", la_x_nombra_todo_lo_que_falta_guardar),
        ("el cierre no pisa Ajustes ni inventa", el_cierre_no_pisa_ajustes_ni_inventa),
        ("la X se ve con una sola pantalla", la_x_se_ve_con_una_sola_pantalla),
        ("la X avisa cada vez que se perdería algo", la_x_avisa_cada_vez_que_se_perderia_algo),
        ("con la guía abierta la X muestra la canción", con_la_guia_abierta_la_x_muestra_la_cancion),
        ("lo muy largo no se corta en silencio", lo_muy_largo_no_se_corta_en_silencio),
        ("dos archivos con el mismo título entran los dos", dos_archivos_con_el_mismo_titulo_entran_los_dos),
        ("importar la configuración deja copia", importar_la_configuracion_deja_copia_de_las_que_cambia),
        ("cancelar no habla de otra canción", cancelar_no_habla_de_otra_cancion),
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
