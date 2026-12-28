//! El puente no puede romper la promesa del núcleo.

use super::puente::{self, Accion, CuadroVista, Vista, proyectado};
use std::sync::Arc;
use versebeam_core::Biblia;
use versebeam_core::estado::{Estado, Mensaje, Pantalla, Pantallas};

fn con_proyector() -> Estado {
    let mut e = Estado::new(Arc::new(Biblia::rv1909()));
    let p = |id, x, ancho, alto| Pantalla { id, x, y: 0, ancho, alto, escala: 1.0 };
    let lista = vec![p(0, 0, 1366, 768), p(1, 1366, 1920, 1080)];
    e.actualizar(Mensaje::Pantallas(Pantallas { lista, duplicadas: false, panel: Some(0) }));
    e
}

fn hacer(e: &mut Estado, json: &str) -> CuadroVista {
    let a: Accion = serde_json::from_str(json).expect(json);
    puente::hacer(e, a);
    proyectado(e)
}

fn texto(c: &CuadroVista) -> String {
    serde_json::to_string(c).expect("json")
}

/// Escribir, elegir y hacer clic no cambian la proyección; Enter sí.
#[test]
fn solo_enter_llega_a_la_proyeccion() {
    let mut e = con_proyector();
    assert_eq!(hacer(&mut e, r#"{"tipo":"presentar"}"#), CuadroVista::Negro);
    assert_eq!(hacer(&mut e, r#"{"tipo":"escribir","texto":"jn316"}"#), CuadroVista::Negro);
    assert_eq!(hacer(&mut e, r#"{"tipo":"clic","versiculo":17,"extender":false}"#), CuadroVista::Negro);
    let mandado = hacer(&mut e, r#"{"tipo":"enter"}"#);
    assert!(texto(&mandado).contains("Juan 3:17"), "{}", texto(&mandado));
    assert_eq!(hacer(&mut e, r#"{"tipo":"escribir","texto":"sal 23"}"#), mandado);
    assert_eq!(hacer(&mut e, r#"{"tipo":"negro"}"#), CuadroVista::Negro);
}

/// Los renglones van en partes del ancho y con las palabras enteras.
#[test]
fn el_cuadro_lleva_los_renglones_medidos() {
    let mut e = con_proyector();
    for a in [r#"{"tipo":"presentar"}"#, r#"{"tipo":"escribir","texto":"ex208"}"#, r#"{"tipo":"enter"}"#] {
        hacer(&mut e, a);
    }
    let v: serde_json::Value = serde_json::to_value(proyectado(&e)).expect("json");
    assert_eq!((v["tipo"].as_str(), v["lamina"].as_str()), (Some("texto"), Some("tablas")));
    let r = v["renglones"].as_array().expect("renglones");
    let todo: Vec<_> = r.iter().filter_map(|x| x["texto"].as_str()).collect();
    assert_eq!(todo.join(" "), "Acordarte has del día del reposo, para santificarlo: Éxodo 20:8 Reina-Valera 1909");
    for x in r {
        let (izq, arriba) = (x["x"].as_f64().expect("x"), x["y"].as_f64().expect("y"));
        assert!((0.0..1.0).contains(&izq) && (0.0..0.5625).contains(&arriba), "{x}");
    }
}

/// Sin proyector conectado no hay nada que proyectar, aunque se mande.
#[test]
fn sin_ventana_es_negro() {
    let mut e = con_proyector();
    hacer(&mut e, r#"{"tipo":"presentar"}"#);
    hacer(&mut e, r#"{"tipo":"escribir","texto":"jn316"}"#);
    hacer(&mut e, r#"{"tipo":"enter"}"#);
    let solo = Pantallas {
        lista: vec![Pantalla { id: 0, x: 0, y: 0, ancho: 1366, alto: 768, escala: 1.0 }],
        duplicadas: false,
        panel: Some(0),
    };
    e.actualizar(Mensaje::Pantallas(solo));
    assert_eq!(proyectado(&e), CuadroVista::Negro);
}

/// El panel recibe lo encontrado por palabras, y nada queda listo solo.
#[test]
fn la_vista_dice_lo_encontrado() {
    let mut e = con_proyector();
    hacer(&mut e, r#"{"tipo":"escribir","texto":"no se turbe vuestro corazon"}"#);
    let v = serde_json::to_value(Vista::de(&mut e)).expect("json");
    assert_eq!(v["hallados"][0]["cita"], "Juan 14:1");
    assert_eq!(v["consulta"], "no se turbe vuestro corazon");
}

/// Con una sola pantalla no hay dónde proyectar: no se dice «en vivo» de algo
/// que la iglesia no ve, y se avisa por qué.
#[test]
fn con_una_pantalla_no_dice_en_vivo() {
    let mut e = Estado::new(Arc::new(Biblia::rv1909()));
    let lista = vec![Pantalla { id: 0, x: 0, y: 0, ancho: 1366, alto: 768, escala: 1.0 }];
    e.actualizar(Mensaje::Pantallas(Pantallas { lista, duplicadas: false, panel: Some(0) }));
    for a in [r#"{"tipo":"presentar"}"#, r#"{"tipo":"escribir","texto":"jn316"}"#, r#"{"tipo":"enter"}"#] {
        assert_eq!(hacer(&mut e, a), CuadroVista::Negro);
    }
    let v = serde_json::to_value(Vista::de(&mut e)).expect("json");
    assert_eq!((&v["vivo"]["tipo"], &v["citaViva"]), (&"negro".into(), &serde_json::Value::Null));
    assert!(!e.presentando());
}
