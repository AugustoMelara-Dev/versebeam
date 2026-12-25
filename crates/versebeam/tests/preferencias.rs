//! Las preferencias, la portada y el logo se guardan en la carpeta de
//! configuración, vuelven igual y viajan en un solo archivo.

use std::sync::Arc;
use versebeam::{app::Logo, sistema};
use versebeam_core::{
    Biblia,
    estado::{Estado, Fondo, Iglesia, Propio},
    preferencias::Preferencias,
};

const LOGO: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 20"><rect width="40" height="20" fill="#203040"/></svg>"##;

// Una sola prueba por binario: cambia una variable del proceso.
#[test]
fn preferencias_portada_y_logo_vuelven_igual_y_se_exportan() {
    let base = std::env::temp_dir().join(format!("versebeam-pref-{}", std::process::id()));
    let (dir, otra) = (base.join("config"), base.join("otra"));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).expect("carpeta");
    // SAFETY: es la única prueba de este binario; ningún otro hilo lee variables.
    unsafe { std::env::set_var("VERSEBEAM_CONFIG", &dir) };

    // La primera vez no hay nada: preferencias de siempre y la bienvenida.
    assert!(sistema::primera_vez());
    assert_eq!(sistema::leer_preferencias(), Preferencias::default());
    // El fondo propio: una foto PNG que se guarda como JPG en la carpeta.
    assert!(sistema::foto_guardada().is_none());
    let png = base.join("fondo.png");
    versebeam::captura::guardar_png(&png, &[200, 120, 40, 255].repeat(64 * 36), 64, 36).expect("png");
    let foto = versebeam::imagen::Foto::leer(&png).expect("leer foto");
    sistema::guardar_foto(&foto).expect("guardar foto");
    let guardada =
        std::fs::read_dir(&dir).expect("carpeta").flatten().any(|f| f.path().extension().is_some_and(|e| e == "jpg"));
    assert!(guardada);
    let propio = Propio::Foto(foto.huella);
    let p = Preferencias {
        capitulo: (18, 23),
        fondo: Fondo::Propio(propio),
        propio: Some(propio),
        tamano: 2,
        buscar_novedades: false,
        logo_en_esquina: true,
        apariencia: versebeam_core::maqueta::Apariencia { sans: true, centro: true },
    };
    sistema::guardar_preferencias(&p).expect("guardar");
    assert_eq!(sistema::leer_preferencias(), p);
    assert!(!sistema::primera_vez(), "después de guardar ya no es la primera vez");

    // Portada con logo SVG, exportada a un archivo.
    let svg = base.join("mi-logo.svg");
    std::fs::write(&svg, LOGO).expect("logo");
    let iglesia = Iglesia { nombre: "Iglesia de Prueba".into(), ciudad: "La Ceiba".into() };
    let guardado = sistema::guardar_iglesia(&iglesia, Some(&svg)).expect("guardar portada").expect("ruta del logo");
    assert!(guardado.starts_with(&dir) && guardado.extension().is_some_and(|e| e == "svg"));
    let mut e = Estado::new(Arc::new(Biblia::rv1909()));
    e.aplicar(&p);
    e.iglesia = Some(iglesia.clone());
    let logo = Logo::leer(guardado).expect("leer logo");
    let archivo = base.join("iglesia.config");
    sistema::exportar(&archivo, &e, Some(&logo), Some(&foto)).expect("exportar");

    // En otra computadora (otra carpeta), importar deja todo igual.
    unsafe { std::env::set_var("VERSEBEAM_CONFIG", &otra) };
    assert!(sistema::primera_vez());
    let sistema::Importado { paquete, logo: ruta_logo, .. } = sistema::importar(&archivo).expect("importar");
    assert_eq!(paquete.iglesia, Some(iglesia.clone()));
    assert_eq!(paquete.preferencias, p);
    assert_eq!(sistema::leer_preferencias(), p);
    let ruta_logo = ruta_logo.expect("logo importado");
    assert!(ruta_logo.starts_with(&otra));
    assert_eq!(std::fs::read_to_string(&ruta_logo).expect("leer"), LOGO, "el logo no se toca");
    let importada = sistema::foto_guardada().expect("la foto viaja en el archivo");
    assert_eq!(importada.huella, foto.huella, "las preferencias dicen esta huella");
    assert_eq!(sistema::leer_iglesia().map(|(i, _)| i), Some(iglesia));

    // Un archivo que no es de Versebeam no cambia nada.
    let roto = base.join("roto.config");
    std::fs::write(&roto, "hola").expect("roto");
    assert!(sistema::importar(&roto).is_err());
    assert_eq!(sistema::leer_preferencias(), p);
    let _ = std::fs::remove_dir_all(&base);
}
