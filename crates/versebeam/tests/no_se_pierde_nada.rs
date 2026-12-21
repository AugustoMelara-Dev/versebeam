//! Lo que la iglesia ya guardó no se pierde si algo falla a mitad de camino.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use versebeam::{
    app::{App, Msj},
    captura::{Ensayo, guardar_png},
    guia::Toque,
    imagen::Foto,
    sistema,
};
use versebeam_core::{
    Biblia,
    estado::{Fondo, Mensaje, Propio},
    preferencias::Preferencias,
};

/// La app como al abrirla: lee lo que hay en la carpeta.
fn abrir() -> Ensayo {
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(1366, 768), (1920, 1080)], false);
    if let Some((i, logo)) = sistema::leer_iglesia() {
        e.app.estado.iglesia = Some(i);
        e.app.logo = logo.and_then(versebeam::app::Logo::leer);
    }
    let p = sistema::leer_preferencias();
    e.app.estado.aplicar(&p);
    e.app.preferencias = Some(p.clone());
    if let Some(Propio::Foto(_)) = p.propio {
        let _ = e.app.update(Msj::FotoLeida(sistema::foto_guardada()));
    }
    e
}

fn png(dir: &Path, nombre: &str, color: [u8; 4]) -> PathBuf {
    let r = dir.join(nombre);
    guardar_png(&r, &color.repeat(64 * 36), 64, 36).expect("png");
    r
}

fn elegir(a: &mut App, ruta: &Path) {
    let _ = a.update(Msj::FotoElegida(Some(Foto::leer(ruta).map_err(str::to_owned))));
}

fn ajustes(a: &mut App) {
    let _ = a.update(Msj::Estado(Mensaje::EditarIglesia));
}

fn guardar(a: &mut App) {
    let _ = a.update(Msj::GuardarPortada);
}

/// Con el nombre y una foto ya guardados.
fn con_foto(dir: &Path) -> Ensayo {
    let mut e = abrir();
    ajustes(&mut e.app);
    let _ = e.app.update(Msj::BorradorNombre("Iglesia Central".into()));
    elegir(&mut e.app, &png(dir, "a.png", [200, 120, 40, 255]));
    guardar(&mut e.app);
    assert!(matches!(e.app.estado.propio, Some(Propio::Foto(_))), "{:?}", e.app.estado.aviso);
    e
}

fn archivos(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|f| f.path().is_file())
        .map(|f| (f.file_name().to_string_lossy().into_owned(), std::fs::read(f.path()).unwrap_or_default()))
        .collect()
}

fn un_logo_malo_no_se_lleva_la_foto(t: &Path, _: &Path) {
    let mut e = con_foto(t);
    let antes = e.app.estado.propio;
    ajustes(&mut e.app);
    elegir(&mut e.app, &png(t, "b.png", [20, 40, 220, 255]));
    let malo = t.join("malo.png");
    std::fs::write(&malo, "no es una imagen").expect("malo");
    let _ = e.app.update(Msj::logo_elegido(malo));
    guardar(&mut e.app);
    assert!(e.app.estado.aviso.is_some(), "no avisó");
    let e = abrir();
    assert_eq!(e.app.estado.propio, antes, "al volver a abrir se perdió la foto: {:?}", e.app.estado.aviso);
}

fn el_nombre_y_el_logo_van_juntos(t: &Path, dir: &Path) {
    con_foto(t);
    // Una carpeta en el lugar del logo: escribirlo falla.
    std::fs::create_dir_all(dir.join("logo.png/x")).expect("carpeta");
    let mut e = abrir();
    ajustes(&mut e.app);
    let _ = e.app.update(Msj::BorradorNombre("Otro nombre".into()));
    let _ = e.app.update(Msj::logo_elegido(png(t, "logo-nuevo.png", [250, 250, 0, 255])));
    guardar(&mut e.app);
    assert!(e.app.estado.editar_iglesia && e.app.estado.aviso.is_some(), "no avisó");
    let nombre = sistema::leer_iglesia().map(|(i, _)| i.nombre);
    assert_eq!(nombre.as_deref(), Some("Iglesia Central"), "cambió el nombre sin el logo");
}

fn si_falta_la_foto_se_avisa_y_no_vuelve(t: &Path, dir: &Path) {
    con_foto(t);
    for n in archivos(dir).keys().filter(|n| n.starts_with("fondo")) {
        std::fs::remove_file(dir.join(n)).expect("borrar");
    }
    let mut e = abrir();
    assert!(e.app.estado.aviso.is_some());
    let _ = e.app.update(Msj::BibliaLista(Arc::new(Biblia::rv1909())));
    assert_eq!((e.app.estado.propio, e.app.estado.fondo), (None, Fondo::Lamina), "volvió la foto que ya no está");
    assert!(e.app.estado.aviso.is_some(), "se borró el aviso antes de que alguien lo lea");
    assert_eq!(sistema::leer_preferencias().propio, None, "avisaría cada vez que se abre");
}

fn importar_es_todo_o_nada(t: &Path, dir: &Path) {
    let e = con_foto(t);
    let config = t.join("iglesia.config");
    let foto = sistema::foto_guardada().expect("foto");
    sistema::exportar(&config, &e.app.estado, None, Some(&foto)).expect("exportar");
    let texto = std::fs::read_to_string(&config).expect("leer");
    let antes = archivos(dir);
    // Cortado a la mitad (un USB que se sacó antes) y sin la foto.
    let cortado = &texto[..texto.len() - (texto.len() - texto.find("foto\t").expect("foto")) / 2];
    let sin_foto: String = texto.lines().filter(|l| !l.starts_with("foto\t")).map(|l| format!("{l}\n")).collect();
    for (que, malo) in [("cortado", cortado), ("sin foto", &sin_foto)] {
        let malo = malo.replace("Iglesia Central", "Otra");
        std::fs::write(&config, malo).expect("escribir");
        assert!(sistema::importar(&config).is_err(), "{que}: lo aceptó");
        assert!(archivos(dir) == antes, "{que}: cambió archivos");
    }
    assert!(sistema::exportar(&config, &e.app.estado, None, None).is_err(), "exportó sin la foto y no lo dijo");
}

fn abrir_la_guia_no_borra_lo_escrito(_: &Path, _: &Path) {
    let mut e = abrir();
    ajustes(&mut e.app);
    let _ = e.app.update(Msj::BorradorNombre("Recién escrito".into()));
    let _ = e.app.update(Msj::Guia(Toque::Abrir));
    assert_eq!(e.app.borrador.nombre, "Recién escrito");
}

fn guardar_antes_de_leer_la_foto_no_la_quita(t: &Path, _: &Path) {
    let foto = con_foto(t).app.estado.propio;
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    let p = sistema::leer_preferencias();
    e.app.estado.aplicar(&p);
    e.app.preferencias = Some(p);
    ajustes(&mut e.app);
    let _ = e.app.update(Msj::BorradorNombre("Otro nombre".into()));
    guardar(&mut e.app);
    assert_eq!(e.app.estado.propio, foto, "se quitó sola");
    // Y un color guardado en esa ventana no lo pisa la foto que llega tarde.
    ajustes(&mut e.app);
    let _ = e.app.update(Msj::ElegirColor([0x10, 0x24, 0x3E]));
    let tarde = sistema::foto_guardada();
    guardar(&mut e.app);
    let _ = e.app.update(Msj::FotoLeida(tarde));
    assert_eq!(e.app.estado.propio, Some(Propio::Color([0x10, 0x24, 0x3E])));
}

fn ir_y_volver_en_la_guia_no_apaga_la_muestra(t: &Path, _: &Path) {
    let mut e = abrir();
    e.app.abrir_guia();
    let _ = e.app.update(Msj::Guia(Toque::Siguiente));
    elegir(&mut e.app, &png(t, "a.png", [200, 120, 40, 255]));
    let _ = e.app.update(Msj::Guia(Toque::Atras));
    let _ = e.app.update(Msj::Guia(Toque::Siguiente));
    let elegido = e.app.borrador_fondo.as_ref().map(|b| Fondo::Propio(b.propio()));
    assert_eq!(e.app.guia.as_ref().map(|g| g.fondo), elegido, "la muestra busca una foto que ya no está");
    let _ = e.app.update(Msj::Guia(Toque::Saltar));
    assert_eq!(e.app.estado.propio, None, "el fondo se guardó sin pasar por su paso");
}

fn un_color_a_medio_escribir_no_se_elige(t: &Path, _: &Path) {
    let mut e = con_foto(t);
    let foto = e.app.estado.propio;
    ajustes(&mut e.app);
    for n in 1..="#1a2b".len() {
        let _ = e.app.update(Msj::EscribirColor("#1a2b"[..n].into()));
    }
    guardar(&mut e.app);
    assert_eq!(e.app.estado.propio, foto);
    assert!(e.app.estado.editar_iglesia && e.app.estado.aviso.is_some(), "no dijo que el color está mal");
    let _ = e.app.update(Msj::EscribirColor("#abc".into()));
    guardar(&mut e.app);
    assert_eq!(e.app.estado.propio, Some(Propio::Color([0xAA, 0xBB, 0xCC])));
}

fn una_imagen_de_cero_pixeles_es_un_error(t: &Path, _: &Path) {
    // GIF con pantalla de 0×0 y un cuadro de 1×1.
    let mut gif = b"GIF89a\0\0\0\0\x80\0\0\0\0\0\xff\xff\xff".to_vec();
    gif.extend(b"\x2c\0\0\0\0\x01\0\x01\0\0\x02\x02\x44\x01\0\x3b");
    let ruta = t.join("cero.gif");
    std::fs::write(&ruta, &gif).expect("gif");
    if let Ok(mut f) = Foto::leer(&ruta) {
        f.preparar((1920, 1080));
        panic!("aceptó una foto de cero píxeles");
    }
    let mut e = abrir();
    let _ = e.app.update(Msj::logo_elegido(ruta));
    assert!(e.app.estado.aviso.is_some());
}

// Una sola prueba por binario: cambia una variable del proceso.
#[test]
fn no_se_pierde_nada_de_lo_guardado() {
    let base = std::env::temp_dir().join(format!("versebeam-pierde-{}", std::process::id()));
    type Caso = (&'static str, fn(&Path, &Path));
    let casos: [Caso; 9] = [
        ("un logo malo no se lleva la foto", un_logo_malo_no_se_lleva_la_foto),
        ("el nombre y el logo van juntos", el_nombre_y_el_logo_van_juntos),
        ("si falta la foto se avisa y no vuelve", si_falta_la_foto_se_avisa_y_no_vuelve),
        ("importar es todo o nada", importar_es_todo_o_nada),
        ("abrir la guía no borra lo escrito", abrir_la_guia_no_borra_lo_escrito),
        ("guardar antes de leer la foto no la quita", guardar_antes_de_leer_la_foto_no_la_quita),
        ("ir y volver en la guía no apaga la muestra", ir_y_volver_en_la_guia_no_apaga_la_muestra),
        ("un color a medio escribir no se elige", un_color_a_medio_escribir_no_se_elige),
        ("una imagen de cero píxeles es un error", una_imagen_de_cero_pixeles_es_un_error),
    ];
    let mut mal = Vec::new();
    for (i, (nombre, caso)) in casos.into_iter().enumerate() {
        let (t, dir) = (base.join(i.to_string()), base.join(format!("{i}/config")));
        let _ = std::fs::remove_dir_all(&t);
        std::fs::create_dir_all(&dir).expect("carpeta");
        // SAFETY: es la única prueba de este binario; ningún otro hilo lee variables.
        unsafe { std::env::set_var("VERSEBEAM_CONFIG", &dir) };
        assert_eq!(sistema::leer_preferencias(), Preferencias::default());
        if std::panic::catch_unwind(|| caso(&t, &dir)).is_err() {
            mal.push(nombre);
        }
    }
    let _ = std::fs::remove_dir_all(&base);
    assert!(mal.is_empty(), "{} de {} casos fallan: {mal:#?}", mal.len(), casos.len());
}
