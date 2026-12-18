//! Una configuración importada pasa por las mismas reglas que el formulario
//! de la portada: lo largo se acorta y se avisa, y lo que no se puede
//! dibujar se nombra y no entra.

use std::sync::Arc;
use versebeam::{app::Msj, captura::Ensayo, sistema};
use versebeam_core::{
    Biblia,
    estado::{Estado, Iglesia},
};

// Una sola prueba por binario: cambia una variable del proceso.
#[test]
fn importar_la_portada_pasa_por_las_reglas_del_formulario() {
    let base = std::env::temp_dir().join(format!("versebeam-importar-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).expect("carpeta");
    // SAFETY: es la única prueba de este binario; ningún otro hilo lee variables.
    unsafe { std::env::set_var("VERSEBEAM_CONFIG", base.join("config")) };
    let exportar = |nombre: &str, archivo: &str| {
        let mut e = Estado::new(Arc::new(Biblia::rv1909()));
        e.iglesia = Some(Iglesia { nombre: nombre.into(), ciudad: "Lima".into() });
        let r = base.join(archivo);
        sistema::exportar(&r, &e, None).expect("exportar");
        r
    };
    let importar = |r| {
        let mut en = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
        let _ = en.app.update(Msj::Importado(Some(r)));
        (en.app.estado.iglesia.clone(), en.app.estado.aviso.clone().unwrap_or_default())
    };

    // Más de 80 letras: se acorta entre palabras y se avisa.
    let largo = "Iglesia ".repeat(50);
    let (iglesia, aviso) = importar(exportar(largo.trim(), "largo.config"));
    let nombre = iglesia.map(|i| i.nombre).unwrap_or_default();
    assert!(nombre.chars().count() <= 80 && largo.starts_with(&nombre) && !nombre.ends_with(' '), "{nombre}");
    assert!(aviso.contains("80 letras"), "{aviso}");
    assert_eq!(sistema::leer_iglesia().map(|(i, _)| i.nombre), Some(nombre.clone()), "en el disco quedó otra");

    // Un carácter que da vuelta el texto: no entra y el aviso dice cuál es.
    let (iglesia, aviso) = importar(exportar("Iglesia \u{202E}Central", "raro.config"));
    assert!(aviso.contains("U+202E"), "{aviso}");
    assert!(iglesia.is_none_or(|i| !i.nombre.contains('\u{202E}')));
    assert_eq!(sistema::leer_iglesia().map(|(i, _)| i.nombre), Some(nombre.clone()), "se guardó en el disco");

    // Escrita a mano en la carpeta tampoco entra.
    let portada = base.join("config").join("portada.txt");
    let texto = std::fs::read_to_string(&portada).expect("portada");
    std::fs::write(&portada, texto.replace(&nombre, "Iglesia \u{202E}Central")).expect("escribir");
    assert!(sistema::leer_iglesia().is_none_or(|(i, _)| !i.nombre.contains('\u{202E}')));
    let _ = std::fs::remove_dir_all(&base);
}
