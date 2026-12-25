//! La lista del sermón no se pierde en silencio: ni si no se puede guardar, ni
//! si no se puede leer, ni si tiene citas que la Reina-Valera 1909 no tiene.

use std::path::Path;
use std::sync::Arc;
use versebeam::app::{App, Msj};
use versebeam_core::{
    Biblia,
    cancion::Item,
    estado::{Estado, Mensaje},
    preferencias::Preferencias,
};

fn abrir() -> App {
    let mut a = App::new(Estado::new(Arc::new(Biblia::vacia("Reina-Valera 1909"))));
    a.preferencias = Some(Preferencias::default());
    let _ = a.update(Msj::BibliaLista(Arc::new(Biblia::rv1909())));
    a
}

fn citas(a: &App) -> Vec<String> {
    a.estado.lista.iter().map(|p| p.titulo()).collect()
}

fn si_no_se_guarda_avisa_y_reintenta(dir: &Path) {
    let mut a = abrir();
    // Una carpeta en el lugar del archivo: guardar falla.
    std::fs::create_dir_all(dir.join("lista.txt/x")).expect("carpeta");
    let _ = a.update(Msj::Pegado(Some("Juan 3:16".into())));
    let aviso = a.estado.aviso.clone().unwrap_or_default();
    assert!(aviso.contains("guardar"), "no avisó: {aviso:?}");
    std::fs::remove_dir_all(dir.join("lista.txt")).expect("quitar");
    let _ = a.update(Msj::Estado(Mensaje::Escribir("sal".into())));
    assert_eq!(citas(&abrir()), ["Juan 3:16"], "no lo volvió a intentar");
}

fn si_no_se_lee_no_se_pisa(dir: &Path) {
    // No es texto: leerla falla, pero ahí hay algo.
    let habia = [0xFF, 0xFE, 0x4A, 0xFF];
    std::fs::write(dir.join("lista.txt"), habia).expect("escribir");
    let mut a = abrir();
    assert!(a.estado.aviso.is_some(), "no avisó");
    let _ = a.update(Msj::Pegado(Some("Juan 3:16".into())));
    assert_eq!(std::fs::read(dir.join("lista.txt")).expect("leer"), habia, "pisó la lista que no pudo leer");
}

fn una_cita_de_otra_version_sigue_al_volver(dir: &Path) {
    // La Reina-Valera 1909 llega a 3 Juan 14.
    let otra = "#nombre: Otra numeración\n3 Juan 1:14\tCatorce.\n3 Juan 1:15\tQuince.\n";
    let mut a = abrir();
    let _ = a.update(Msj::SegundaElegida(dir.join("o.txt"), Ok(Arc::new(Biblia::leer_texto(otra).expect("biblia")))));
    let _ = a.update(Msj::Estado(Mensaje::Intercambiar));
    let _ = a.update(Msj::Pegado(Some("3 Juan 15".into())));
    let _ = a.update(Msj::Pegado(Some("Juan 3:16".into())));
    assert_eq!(citas(&a), ["3 Juan 15"], "la prueba necesita una Biblia que la tenga");
    let mut b = abrir();
    assert_eq!(citas(&b), ["3 Juan 15"]);
    // Prepararla con la RV1909 dice qué pasa, y no la borra.
    let Item::Pasaje(p) = b.estado.lista[0].clone() else { panic!("no es una cita") };
    let _ = b.update(Msj::Estado(Mensaje::Preparar(p)));
    assert!(b.estado.listo.is_none());
    assert_eq!(citas(&abrir()), ["3 Juan 15"]);
}

fn una_lista_de_antes_se_lee_igual(dir: &Path) {
    std::fs::write(dir.join("lista.txt"), "Juan 14:1-3\nSalmos 23\nJudas 24\n").expect("escribir");
    assert_eq!(citas(&abrir()), ["Juan 14:1-3", "Salmos 23", "Judas 24"]);
}

// Una sola prueba por binario: cambia una variable del proceso.
#[test]
fn la_lista_no_se_pierde_en_silencio() {
    let base = std::env::temp_dir().join(format!("versebeam-guardado-{}", std::process::id()));
    type Caso = (&'static str, fn(&Path));
    let casos: [Caso; 4] = [
        ("si no se guarda avisa y reintenta", si_no_se_guarda_avisa_y_reintenta),
        ("si no se lee no se pisa", si_no_se_lee_no_se_pisa),
        ("una cita de otra versión sigue", una_cita_de_otra_version_sigue_al_volver),
        ("una lista de antes se lee igual", una_lista_de_antes_se_lee_igual),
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
