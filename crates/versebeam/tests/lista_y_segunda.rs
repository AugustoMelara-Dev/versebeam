//! La lista del sermón y la segunda versión se preparan el viernes y siguen
//! ahí el sábado, en otra corrida del programa.

use std::sync::Arc;
use versebeam::{
    app::{App, Msj},
    sistema::{self, SegundaGuardada},
};
use versebeam_core::{
    Biblia,
    estado::{Estado, Mensaje},
    preferencias::Preferencias,
};

fn abrir() -> App {
    let mut a = App::new(Estado::new(Arc::new(Biblia::vacia("Reina-Valera 1909"))));
    a.preferencias = Some(Preferencias::default());
    let _ = a.update(Msj::BibliaLista(Arc::new(Biblia::rv1909())));
    a
}

fn otra() -> Arc<Biblia> {
    Arc::new(Biblia::leer_texto("#nombre: Versión de prueba\nJuan 3:16\tTexto de prueba.\n").expect("biblia"))
}

// Una sola prueba por binario: cambia una variable del proceso.
#[test]
fn la_lista_y_la_segunda_version_siguen_al_volver_a_abrir() {
    let dir = std::env::temp_dir().join(format!("versebeam-lista-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    // SAFETY: es la única prueba de este binario; ningún otro hilo lee variables.
    unsafe { std::env::set_var("VERSEBEAM_CONFIG", &dir) };

    let mut a = abrir();
    assert!(a.estado.lista.is_empty());
    let _ = a.update(Msj::Pegado(Some("Juan 3:16\nSalmos 23\nJudas 24".into())));
    let _ = a.update(Msj::SegundaElegida(dir.join("otra.txt"), Ok(otra())));
    let _ = a.update(Msj::Estado(Mensaje::Intercambiar));

    let b = abrir();
    let citas: Vec<String> = b.estado.lista.iter().map(|p| p.titulo()).collect();
    assert_eq!(citas, ["Juan 3:16", "Salmos 23", "Judas 24"]);
    assert!(b.estado.aviso.is_none(), "avisa algo que el operador no hizo: {:?}", b.estado.aviso);
    let guardado = std::fs::read_to_string(dir.join("segunda.txt")).expect("segunda.txt");
    assert!(guardado.contains("otra.txt") && guardado.contains("primera"), "{guardado}");

    // Vuelve como estaba: la elegida de primera y la RV1909 de segunda.
    let mut b = b;
    let g = SegundaGuardada { ruta: dir.join("otra.txt"), primera: true, doble: false };
    let _ = b.update(Msj::SegundaGuardada(g, otra()));
    assert_eq!(b.estado.biblia.nombre, "Versión de prueba");
    assert_eq!(b.estado.segunda.as_ref().map(|s| s.nombre.as_str()), Some("Reina-Valera 1909"));
    assert!(!b.estado.doble);

    // El archivo estaba en una memoria USB: vuelve de la copia propia.
    let texto = "#nombre: Versión de prueba\nJuan 3:16\tTexto de prueba.\n";
    let leida = || sistema::segunda_guardada().expect("hay una guardada");
    std::fs::write(dir.join("otra.txt"), texto).expect("usb");
    assert_eq!(leida().expect("del archivo").1.nombre, "Versión de prueba");
    std::fs::remove_file(dir.join("otra.txt")).expect("sin usb");
    let (g, b2) = leida().expect("de la copia");
    assert_eq!((b2.nombre.as_str(), g.primera), ("Versión de prueba", true));
    // Sin la copia ni el archivo se dice cuál falta.
    std::fs::remove_file(dir.join("segunda-biblia.txt")).expect("copia");
    assert_eq!(leida().map(|_| ()), Err("otra.txt".to_owned()));
    let mut c = abrir();
    let _ = c.update(Msj::SegundaPerdida("otra.txt".into()));
    assert!(c.estado.aviso.as_deref().is_some_and(|a| a.contains("otra.txt")), "{:?}", c.estado.aviso);
    assert!(dir.join("segunda.txt").exists(), "olvidó cuál era");
    sistema::copiar_segunda(texto.as_bytes());

    // Vaciar y quitar también se guardan.
    let _ = b.update(Msj::Estado(Mensaje::VaciarLista));
    let _ = b.update(Msj::Estado(Mensaje::QuitarSegunda));
    assert!(!dir.join("segunda.txt").exists() && !dir.join("segunda-biblia.txt").exists());
    assert!(abrir().estado.lista.is_empty());

    // Lo escrito mientras se leía la Biblia ya se ve chico al terminar, sin
    // esperar otra tecla.
    let mut d = App::new(Estado::new(Arc::new(Biblia::vacia("Reina-Valera 1909"))));
    d.preferencias = Some(Preferencias::default());
    let _ = d.update(Msj::Estado(Mensaje::Escribir("jn316".into())));
    let _ = d.update(Msj::BibliaLista(Arc::new(Biblia::rv1909())));
    assert!(d.estado.listo.is_some() && d.listo.is_some(), "«Sigue» quedó sin dibujo");

    // Una instancia de prueba o de captura no guarda nada.
    let mut c = App::new(Estado::new(Arc::new(Biblia::rv1909())));
    let _ = c.update(Msj::Pegado(Some("Juan 3:16".into())));
    assert_eq!(sistema::leer_lista(&c.estado.biblia), Ok(Vec::new()));
    let _ = std::fs::remove_dir_all(&dir);
}
