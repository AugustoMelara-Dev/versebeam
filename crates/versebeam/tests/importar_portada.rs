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
        sistema::exportar(&r, &e, None, None).expect("exportar");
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

    // Ronda 17: con un logo que no es imagen no se guarda nada: ni el nombre.
    let malo = base.join("malo.png");
    std::fs::write(&malo, "no soy una imagen").expect("logo");
    let otra = Iglesia { nombre: "Otra Iglesia".into(), ciudad: String::new() };
    assert!(sistema::guardar_iglesia(&otra, Some(&malo)).is_err());
    assert_eq!(sistema::leer_iglesia().map(|(i, _)| i.nombre), Some(nombre.clone()), "guardó el nombre sin el logo");

    // Ronda 17: importar mientras se presenta cambiaría lo que ve la iglesia
    // (fondo, letra, logo): no se importa y se dice por qué.
    let mut e = Estado::new(Arc::new(Biblia::rv1909()));
    e.iglesia = Some(Iglesia { nombre: "Iglesia Importada".into(), ciudad: String::new() });
    e.actualizar(versebeam_core::estado::Mensaje::ElegirFondo(versebeam_core::estado::Fondo::Claro));
    for _ in 0..3 {
        e.actualizar(versebeam_core::estado::Mensaje::Letra(1));
    }
    let claro = base.join("claro.config");
    sistema::exportar(&claro, &e, None, None).expect("exportar");
    let mut en = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    en.enviar(versebeam_core::estado::Mensaje::Presentar);
    en.enviar(versebeam_core::estado::Mensaje::Escribir("jn316".into()));
    en.enviar(versebeam_core::estado::Mensaje::Enter);
    let (fondo, letra, cuadro) = (en.app.estado.fondo, en.app.estado.tamano, en.app.estado.visible().cloned());
    let _ = en.app.update(Msj::Importado(Some(claro.clone())));
    assert_eq!((en.app.estado.fondo, en.app.estado.tamano), (fondo, letra), "cambió el fondo o la letra al aire");
    assert_eq!(en.app.estado.visible().cloned(), cuadro);
    assert!(en.app.estado.aviso.as_deref().is_some_and(|a| a.contains("terminá")), "{:?}", en.app.estado.aviso);
    assert_eq!(sistema::leer_iglesia().map(|(i, _)| i.nombre), Some(nombre.clone()), "importó igual");

    // Ronda 17: guardada con el Bloc de notas (con BOM) también se importa.
    let texto = std::fs::read_to_string(&claro).expect("leer");
    let bom = base.join("bom.config");
    std::fs::write(&bom, format!("\u{feff}{texto}")).expect("escribir");
    assert!(sistema::importar(&bom).is_ok(), "{:?}", sistema::importar(&bom).err());

    // Ronda 20: una configuración sin portada (la que exporta una computadora
    // donde se eligió «Ahora no») no toca la portada guardada ni su logo.
    let svg = base.join("verde.svg");
    std::fs::write(
        &svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><rect width="40" height="20" fill="#20e020"/></svg>"##,
    )
    .expect("logo");
    let con_logo = Iglesia { nombre: "Iglesia con logo".into(), ciudad: String::new() };
    let guardado = sistema::guardar_iglesia(&con_logo, Some(&svg)).expect("guardar").expect("logo guardado");
    let sin_portada = base.join("sin-portada.config");
    sistema::exportar(&sin_portada, &Estado::new(Arc::new(Biblia::rv1909())), None, None).expect("exportar");
    let mut en = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    en.app.estado.iglesia = Some(con_logo.clone());
    en.app.logo = versebeam::app::Logo::leer(guardado.clone());
    let _ = en.app.update(Msj::Importado(Some(sin_portada)));
    assert!(en.app.logo.is_some(), "importar sin portada sacó el logo");
    assert_eq!(en.app.logo_borrador.as_ref(), Some(&guardado), "Ajustes dice «Sin logo» y guardar lo borraría");
    assert_eq!(en.app.estado.iglesia.as_ref(), Some(&con_logo));
    assert_eq!(sistema::leer_iglesia().map(|(i, l)| (i.nombre, l.is_some())), Some((con_logo.nombre.clone(), true)));

    // Ronda 22: importar con algo escrito sin guardar en Ajustes (abierto, o
    // cerrado con Esc) lo pisaría sin avisar: no se importa y se dice qué hacer.
    let otra = base.join("otra.config");
    let mut e = Estado::new(Arc::new(Biblia::rv1909()));
    e.iglesia = Some(Iglesia { nombre: "Iglesia Importada".into(), ciudad: String::new() });
    sistema::exportar(&otra, &e, None, None).expect("exportar");
    for cerrar_con_esc in [false, true] {
        let mut en = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
        en.app.estado.iglesia = Some(con_logo.clone());
        let _ = en.app.update(Msj::Estado(versebeam_core::estado::Mensaje::EditarIglesia));
        let _ = en.app.update(Msj::BorradorNombre("Lo que escribí".into()));
        if cerrar_con_esc {
            let _ = en.app.update(Msj::Estado(versebeam_core::estado::Mensaje::Escape));
        }
        let _ = en.app.update(Msj::Importado(Some(otra.clone())));
        let aviso = en.app.estado.aviso.clone().unwrap_or_default();
        assert!(aviso.contains("Cancelar"), "esc {cerrar_con_esc}: {aviso:?}");
        if cerrar_con_esc {
            let _ = en.app.update(Msj::Estado(versebeam_core::estado::Mensaje::EditarIglesia));
        }
        assert_eq!(en.app.borrador.nombre, "Lo que escribí", "esc {cerrar_con_esc}: importar pisó lo escrito");
        assert_eq!(en.app.estado.iglesia.as_ref(), Some(&con_logo), "esc {cerrar_con_esc}: importó igual");
        assert_eq!(sistema::leer_iglesia().map(|(i, _)| i.nombre), Some(con_logo.nombre.clone()));
        // Con Cancelar, lo escrito se descarta a propósito y se importa.
        let _ = en.app.update(Msj::Estado(versebeam_core::estado::Mensaje::Cancelar));
        let _ = en.app.update(Msj::Importado(Some(otra.clone())));
        assert_eq!(en.app.estado.iglesia.as_ref().map(|i| i.nombre.as_str()), Some("Iglesia Importada"));
        sistema::guardar_iglesia(&con_logo, Some(&svg)).expect("volver a guardar");
    }

    // Escrita a mano en la carpeta tampoco entra.
    let portada = base.join("config").join("portada.txt");
    std::fs::write(&portada, "nombre\tIglesia \u{202E}Central\nciudad\tLima\n").expect("escribir");
    assert!(sistema::leer_iglesia().is_none_or(|(i, _)| !i.nombre.contains('\u{202E}')));
    let _ = std::fs::remove_dir_all(&base);
}
