//! La lista del sermón, volver, las dos versiones, el resaltador y la voz,
//! contra el estado de verdad.

use std::sync::Arc;
use versebeam_core::{
    Biblia,
    cancion::Cancion,
    cita::{self, Lectura},
    estado::{Cuadro, Estado, Fondo, Mensaje, Pantalla, Pantallas},
};

fn estado() -> Estado {
    let mut e = Estado::new(Arc::new(Biblia::rv1909()));
    let lista = (0..2)
        .map(|i| Pantalla { id: i + 1, x: i as i32 * 1920, y: 0, ancho: 1920, alto: 1080, escala: 1.0 })
        .collect();
    e.actualizar(Mensaje::Pantallas(Pantallas { lista, duplicadas: false, panel: Some(1) }));
    e.actualizar(Mensaje::Presentar);
    e
}

fn listo(e: &Estado) -> String {
    e.listo.map_or("-".into(), |p| p.titulo())
}

fn al_aire(e: &Estado) -> String {
    match e.visible() {
        Some(Cuadro::Diapositiva(d)) => d.cita.texto.clone(),
        otro => format!("{otro:?}"),
    }
}

fn mandar(e: &mut Estado, cita: &str) {
    e.actualizar(Mensaje::Escribir(cita.into()));
    e.actualizar(Mensaje::Enter);
}

/// Otra «versión», con texto inventado para la prueba.
fn otra() -> Arc<Biblia> {
    Arc::new(
        Biblia::leer_texto(
            "#nombre: Versión de prueba\nJuan 3:16\tTexto de prueba para el dieciséis.\nJuan 3:17\tTexto de prueba para el diecisiete.\n",
        )
        .unwrap(),
    )
}

#[test]
fn por_palabras_hacen_falta_dos_enter() {
    let mut e = estado();
    mandar(&mut e, "jn316");
    e.actualizar(Mensaje::Escribir("no se turbe vuestro corazon".into()));
    assert!(matches!(&e.lectura, Lectura::Frases(v) if v.len() > 1), "{:?}", e.lectura);
    e.actualizar(Mensaje::Enter);
    assert_eq!((listo(&e).as_str(), al_aire(&e).as_str()), ("Juan 14:1", "Juan 3:16"));
    e.actualizar(Mensaje::Enter);
    assert_eq!(al_aire(&e), "Juan 14:1");
}

#[test]
fn tab_elige_otro_y_da_la_vuelta() {
    let mut e = estado();
    e.actualizar(Mensaje::Escribir("pedid y se os dara".into()));
    let Lectura::Frases(v) = e.lectura.clone() else { panic!("{:?}", e.lectura) };
    e.actualizar(Mensaje::Marcar(1));
    assert_eq!(e.marcado, 1);
    e.actualizar(Mensaje::Marcar(-1));
    e.actualizar(Mensaje::Marcar(-1));
    assert_eq!(e.marcado, v.len() - 1);
    e.actualizar(Mensaje::Marcar(1));
    e.actualizar(Mensaje::Marcar(1));
    e.actualizar(Mensaje::Enter);
    assert_eq!(listo(&e), v[1].titulo());
}

/// Un libro a medio escribir sigue siendo una cita; «amor» no es Amós.
#[test]
fn que_es_cita_y_que_son_palabras() {
    let b = Biblia::rv1909();
    for libro in ["juan", "corint", "1 co", "amos", "hechos", "primera de juan", "los salmos", "jn"] {
        assert!(matches!(cita::leer(libro, &b), Lectura::Problema(_)), "{libro}: {:?}", cita::leer(libro, &b));
    }
    for frase in ["amor", "la luz del mundo", "juan bautista", "\"amos", "los reyes de la tierra"] {
        assert!(matches!(cita::leer(frase, &b), Lectura::Frases(_)), "{frase}: {:?}", cita::leer(frase, &b));
    }
}

#[test]
fn citas_de_un_bosquejo_pegado() {
    let b = Biblia::rv1909();
    let bosquejo = "EL SÁBADO\n1. La creación (Génesis 2:1-3)\n- Éxodo 20:8-11\n\n\
        2. Jesús y el sábado: leer Lucas 4:16; Marcos 2:27, 28 y también 1 Corintios 13:4.\n\
        A las 10:30 oración. Daniel 45 años.\tJudas 24\nApocalipsis 14:12";
    let hay: Vec<String> = cita::citas_en(bosquejo, &b).iter().map(|p| p.titulo()).collect();
    assert_eq!(
        hay,
        [
            "Génesis 2:1-3",
            "Éxodo 20:8-11",
            "Lucas 4:16",
            "Marcos 2:27",
            "1 Corintios 13:4",
            "Judas 24",
            "Apocalipsis 14:12"
        ]
    );
}

#[test]
fn la_lista_se_recorre_sin_mandar_nada() {
    let mut e = estado();
    e.actualizar(Mensaje::PegarLista("Juan 3:16\nSalmos 23\nRomanos 8:28".into()));
    e.actualizar(Mensaje::DeLaLista(1));
    assert_eq!((listo(&e).as_str(), al_aire(&e).as_str()), ("Juan 3:16", "Some(Negro)"));
    e.actualizar(Mensaje::Enter);
    e.actualizar(Mensaje::DeLaLista(1));
    assert_eq!((listo(&e).as_str(), al_aire(&e).as_str()), ("Salmos 23", "Juan 3:16"));
    e.actualizar(Mensaje::QuitarDeLista(1));
    e.actualizar(Mensaje::DeLaLista(1));
    assert_eq!(listo(&e), "Romanos 8:28");
    e.actualizar(Mensaje::DeLaLista(1));
    assert_eq!(listo(&e), "Romanos 8:28");
    assert!(e.aviso.is_some());
}

#[test]
fn volver_deja_listo_el_de_antes() {
    let mut e = estado();
    e.actualizar(Mensaje::Volver);
    assert_eq!(listo(&e), "-");
    mandar(&mut e, "jn 3:16");
    e.actualizar(Mensaje::Siguiente);
    mandar(&mut e, "sal 23:1");
    mandar(&mut e, "ro 8:28");
    e.actualizar(Mensaje::Volver);
    assert_eq!((listo(&e).as_str(), al_aire(&e).as_str()), ("Salmos 23:1", "Romanos 8:28"));
    // Se había avanzado con la flecha: se vuelve a donde se estaba.
    e.actualizar(Mensaje::Volver);
    assert_eq!(listo(&e), "Juan 3:17");
    e.actualizar(Mensaje::Enter);
    assert_eq!(al_aire(&e), "Juan 3:17");
}

#[test]
fn dos_versiones_salen_con_lo_proximo_que_se_manda() {
    let mut e = estado();
    mandar(&mut e, "jn 3:16");
    let antes = e.visible().cloned();
    e.actualizar(Mensaje::SegundaLeida(Ok(otra())));
    assert_eq!(e.visible().cloned(), antes, "abrir la segunda versión cambió el proyector");
    e.actualizar(Mensaje::Siguiente);
    let Some(Cuadro::Diapositiva(d)) = e.visible() else { panic!() };
    let o = d.otra.as_ref().expect("falta la segunda versión");
    assert_eq!(o.texto(), "Texto de prueba para el diecisiete.");
    assert_eq!(o.biblia[0].texto, "Versión de prueba");
    // Un versículo que la segunda no tiene sale solo.
    mandar(&mut e, "sal 23:1");
    assert!(matches!(e.visible(), Some(Cuadro::Diapositiva(d)) if d.otra.is_none()));
    e.actualizar(Mensaje::Intercambiar);
    assert_eq!(e.biblia.nombre, "Versión de prueba");
    assert_eq!(al_aire(&e), "Salmos 23:1");
}

/// Los versículos largos, en dos versiones, no se salen de su mitad ni se pisan.
#[test]
fn dos_versiones_caben() {
    let b = Biblia::rv1909();
    let mut e = estado();
    let mut revisadas = 0;
    for (l, caps) in b.libros.iter().enumerate() {
        for (c, vs) in caps.iter().enumerate() {
            // Uno de cada nueve, y siempre los más largos.
            for (v, t) in vs.iter().enumerate().filter(|(v, t)| (l + c + v) % 9 == 0 || t.len() > 420) {
                let cita = cita::Pasaje::versiculo(l, c as u16 + 1, v as u16 + 1).titulo();
                for (w, h, tam) in [(1920, 1080, 0), (1024, 768, 3)] {
                    let ds = e.medidor().maquetar_doble(
                        [(t, &cita, "Reina-Valera 1909"), (t, &cita, "Otra versión")],
                        w,
                        h,
                        tam,
                    );
                    let todo: Vec<String> = ds.iter().map(|d| d.texto()).collect();
                    assert_eq!(todo.join(" "), t.split_whitespace().collect::<Vec<_>>().join(" "), "{cita}");
                    for d in &ds {
                        let o = d.otra.as_ref().unwrap();
                        let mitad = w as f32 / 2.0;
                        for (d, desde, hasta) in [(d, 0.0, mitad), (&**o, mitad, w as f32)] {
                            for x in d.lineas.iter().chain([&d.cita]).chain(&d.biblia) {
                                assert!(x.x >= desde && x.x + x.ancho <= hasta, "{cita} {w}×{h}: {x:?}");
                                assert!(x.y >= 0.0 && x.y + d.cita_alto_linea <= h as f32, "{cita} {w}×{h}: {x:?}");
                            }
                        }
                        revisadas += 1;
                    }
                }
            }
        }
    }
    println!("{revisadas} pantallas dobles revisadas");
    assert!(revisadas > 6000);
}

#[test]
fn marcar_una_frase_y_sacarla() {
    let mut e = estado();
    mandar(&mut e, "jn 3:16");
    let marcado = |e: &Estado| match e.visible() {
        Some(Cuadro::Diapositiva(d)) => d.marcas.iter().map(|m| m.marcado.texto.clone()).collect::<Vec<_>>().join(" "),
        _ => String::new(),
    };
    e.actualizar(Mensaje::Escribir("hijo unigenito".into()));
    e.actualizar(Mensaje::MarcarFrase);
    assert_eq!(marcado(&e), "Hijo unigénito,");
    assert!(e.consulta.is_empty());
    // Los pedazos arman el renglón entero, en su lugar.
    let Some(Cuadro::Diapositiva(d)) = e.visible().cloned() else { panic!() };
    for m in &d.marcas {
        let entero = [&m.antes.texto, &m.marcado.texto, &m.despues.texto];
        let entero: Vec<&str> = entero.into_iter().filter(|t| !t.is_empty()).map(String::as_str).collect();
        assert_eq!(entero.join(" "), d.lineas[m.renglon].texto);
        assert!(
            m.antes.x <= m.marcado.x
                && m.marcado.x + m.marcado.ancho <= d.lineas[m.renglon].x + d.lineas[m.renglon].ancho + 1.0
        );
    }
    // Un clic en el centro de lo marcado encuentra esas palabras.
    let m = &d.marcas[0];
    let (x, y) = ((m.marcado.x + 5.0) / 1920.0, (m.marcado.y + d.alto_linea / 2.0) / 1080.0);
    let n = e.palabra_en(x, y).unwrap();
    assert!(e.vivo().unwrap().resalte.unwrap().0 == n);
    e.actualizar(Mensaje::MarcarFrase);
    assert_eq!(marcado(&e), "");
    e.actualizar(Mensaje::Resaltar(Some((4, 2))));
    assert_ne!(marcado(&e), "");
    e.actualizar(Mensaje::Siguiente);
    assert_eq!(marcado(&e), "", "la marca pasó a otro versículo");
    e.actualizar(Mensaje::Resaltar(Some((0, 9999))));
    assert_eq!(marcado(&e), "");
}

#[test]
fn marcar_tambien_con_dos_versiones() {
    let mut e = estado();
    e.actualizar(Mensaje::SegundaLeida(Ok(otra())));
    mandar(&mut e, "jn 3:16");
    for fondo in [Fondo::Lamina, Fondo::Claro] {
        e.actualizar(Mensaje::Resaltar(None));
        e.actualizar(Mensaje::ElegirFondo(fondo));
        e.actualizar(Mensaje::Resaltar(Some((0, 3))));
        let Some(Cuadro::Diapositiva(d)) = e.visible() else { panic!() };
        assert!(d.otra.is_some() && !d.marcas.is_empty(), "{fondo:?}: {:?}", e.vivo().unwrap().resalte);
    }
}

#[test]
fn la_voz_prepara_y_nunca_manda() {
    let mut e = estado();
    e.actualizar(Mensaje::Tic(10_000));
    mandar(&mut e, "sal 23:1");
    e.actualizar(Mensaje::Oido("abramos la biblia en juan catorce tres".into()));
    assert_eq!((listo(&e).as_str(), al_aire(&e).as_str()), ("Juan 14:3", "Salmos 23:1"));
    // Cambió lo que estaba listo: un Enter apurado no manda lo que no se miró.
    e.actualizar(Mensaje::Oido("y también romanos ocho veintiocho".into()));
    e.actualizar(Mensaje::Enter);
    assert_eq!((listo(&e).as_str(), al_aire(&e).as_str()), ("Romanos 8:28", "Salmos 23:1"));
    e.actualizar(Mensaje::Tic(11_000));
    e.actualizar(Mensaje::Enter);
    assert_eq!(al_aire(&e), "Romanos 8:28");
    // La frase sigue y vuelve a llegar: lo que ya salió no se prepara otra vez.
    e.actualizar(Mensaje::Oido("y también romanos ocho veintiocho dice que".into()));
    assert_eq!(listo(&e), "-");
    // Lo que escribe el operador manda sobre lo que se oye.
    e.actualizar(Mensaje::Escribir("gn 1:1".into()));
    e.actualizar(Mensaje::Oido("juan tres dieciséis".into()));
    assert_eq!(listo(&e), "Génesis 1:1");
}

#[test]
fn quitar_y_vaciar_se_deshacen() {
    let mut e = estado();
    e.actualizar(Mensaje::PegarLista("Juan 3:16\nSalmos 23\nJudas 24".into()));
    e.actualizar(Mensaje::DeLaLista(1));
    let (lista, en) = (e.lista.clone(), e.en_lista);
    assert_eq!(e.se_puede_deshacer(), None);
    e.actualizar(Mensaje::QuitarDeLista(1));
    e.actualizar(Mensaje::VaciarLista);
    e.actualizar(Mensaje::VaciarLista);
    assert_eq!((e.lista.len(), e.se_puede_deshacer()), (0, Some(true)));
    e.actualizar(Mensaje::DeshacerLista);
    assert_eq!((e.lista.len(), e.se_puede_deshacer()), (2, Some(false)));
    e.actualizar(Mensaje::DeshacerLista);
    assert_eq!((&e.lista, e.en_lista, e.se_puede_deshacer()), (&lista, en, None));
    // Deshacer no puede pisar lo que se sumó después.
    e.actualizar(Mensaje::VaciarLista);
    e.actualizar(Mensaje::PegarLista("Romanos 8:28".into()));
    assert_eq!(e.se_puede_deshacer(), None);
}

#[test]
fn la_actualizacion_espera_a_que_nadie_presente() {
    use versebeam_core::estado::Efecto;
    let nuevo = || {
        let mut e = Estado::new(Arc::new(Biblia::rv1909()));
        e.actualizar(Mensaje::Novedad(Some("9.9.9".into())));
        assert_eq!(e.actualizar(Mensaje::Actualizar), [Efecto::Actualizar("9.9.9".into())]);
        e
    };
    // Mientras baja, el operador empieza el culto: no se cierra nada.
    let mut e = nuevo();
    e.actualizar(Mensaje::Presentar);
    assert_eq!(e.actualizar(Mensaje::NovedadBajada), []);
    assert_eq!(e.actualizar(Mensaje::Actualizar), []);
    // Al terminar tampoco se cierra sola: hace falta otro clic.
    assert_eq!(e.actualizar(Mensaje::Presentar), []);
    assert_eq!(e.aviso_novedad(), Some("9.9.9"));
    assert_eq!(e.actualizar(Mensaje::Actualizar), [Efecto::Instalar]);
    // Con Ajustes a medio llenar también espera.
    let mut e = nuevo();
    e.actualizar(Mensaje::EditarIglesia);
    assert_eq!(e.actualizar(Mensaje::NovedadBajada), []);
    assert_eq!(nuevo().actualizar(Mensaje::NovedadBajada), [Efecto::Instalar]);
}

#[test]
fn la_lista_guardada_se_lee_sin_mirar_la_biblia() {
    use cita::Pasaje;
    let e = estado();
    for t in ["Juan 14:1-3", "Salmos 23", "Judas 24", "1 Corintios 13:4"] {
        let p = cita::citas_en(t, &e.biblia)[0];
        assert_eq!(Pasaje::de_renglon(&p.renglon()), Some(p), "{t}");
        assert!(p.renglon().starts_with(t), "se tiene que poder leer: {}", p.renglon());
    }
    // 3 Juan 15 no está en la RV1909.
    let p = Pasaje::versiculo(63, 1, 15);
    assert_eq!(Pasaje::de_renglon(&p.renglon()), Some(p));
    for malo in ["", "Juan 3:16", "x\t66 1 1 1 0", "x\t42 0 1 1 0", "x\t42 3 5 4 0", "x\t42 3 1 1", "x\t42 3 1 1 2"] {
        assert_eq!(Pasaje::de_renglon(malo), None, "{malo:?}");
    }
}

#[test]
fn esc_apaga_aunque_la_voz_o_la_lista_hayan_puesto_una_cita() {
    let ponen = [
        Mensaje::Oido("juan catorce tres".into()),
        Mensaje::Preparar(cita::Pasaje::versiculo(42, 14, 3)),
        Mensaje::DeLaLista(1),
    ];
    for m in ponen {
        let mut e = estado();
        e.actualizar(Mensaje::PegarLista("Juan 14:3".into()));
        mandar(&mut e, "sal 23:1");
        e.actualizar(m.clone());
        assert_eq!(listo(&e), "Juan 14:3", "{m:?}");
        e.actualizar(Mensaje::Escape);
        assert_eq!(e.visible(), Some(&Cuadro::Negro), "{m:?}: hizo falta otro Esc");
        // Lo que estaba listo no se pierde.
        assert_eq!(listo(&e), "Juan 14:3", "{m:?}");
    }
    // Lo que escribe el operador se borra primero, como siempre.
    let mut e = estado();
    mandar(&mut e, "sal 23:1");
    e.actualizar(Mensaje::Escribir("jn 3".into()));
    e.actualizar(Mensaje::Escape);
    assert_eq!((e.consulta.as_str(), al_aire(&e).as_str()), ("", "Salmos 23:1"));
}

#[test]
fn escribir_reemplaza_la_cita_que_puso_la_app() {
    let mut e = estado();
    e.actualizar(Mensaje::Oido("juan catorce tres".into()));
    // El cursor está al final: el campo manda la cita con la letra nueva.
    e.actualizar(Mensaje::Escribir(format!("{}s", e.consulta)));
    assert_eq!(e.consulta, "s");
    e.actualizar(Mensaje::Escribir("sal 23:1".into()));
    assert_eq!(listo(&e), "Salmos 23:1");
    // Agregarle el final de un pasaje o borrar una letra sí la corrige.
    e.actualizar(Mensaje::Preparar(cita::Pasaje::versiculo(42, 14, 1)));
    e.actualizar(Mensaje::Escribir("Juan 14:1-".into()));
    e.actualizar(Mensaje::Escribir("Juan 14:1-3".into()));
    assert_eq!(listo(&e), "Juan 14:1-3");
    e.actualizar(Mensaje::Preparar(cita::Pasaje::versiculo(42, 14, 13)));
    e.actualizar(Mensaje::Escribir("Juan 14:1".into()));
    assert_eq!(listo(&e), "Juan 14:1");
}

#[test]
fn lo_que_pone_la_voz_se_mira_antes_de_mandarlo() {
    let mut e = estado();
    mandar(&mut e, "sal 23:1");
    e.actualizar(Mensaje::Oido("juan catorce tres".into()));
    e.actualizar(Mensaje::Enter);
    assert_eq!(al_aire(&e), "Salmos 23:1", "un Enter de más mandó algo que nadie miró");
    e.actualizar(Mensaje::Tic(600));
    e.actualizar(Mensaje::Enter);
    assert_eq!(al_aire(&e), "Juan 14:3");
}

#[test]
fn un_clic_no_toca_la_pagina_que_acaba_de_cambiar_la_voz() {
    let mut e = estado();
    mandar(&mut e, "sal 23:1");
    e.actualizar(Mensaje::Oido("juan catorce tres".into()));
    // El operador iba a tocar el 5 de Salmos 23.
    e.actualizar(Mensaje::Clic { versiculo: 5, extender: false });
    assert_eq!(listo(&e), "Juan 14:3");
    e.actualizar(Mensaje::Enter);
    assert_eq!(al_aire(&e), "Salmos 23:1");
    e.actualizar(Mensaje::Tic(600));
    e.actualizar(Mensaje::Clic { versiculo: 5, extender: false });
    assert_eq!(listo(&e), "Juan 14:5");
}

/// Lo que la voz va oyendo, palabra por palabra, como llega del reconocedor.
fn de_a_poco(e: &mut Estado, frase: &str) -> Vec<String> {
    use versebeam_core::voz::parte_firme;
    let ps: Vec<&str> = frase.split(' ').collect();
    let mut preparo = Vec::new();
    for n in 1..=ps.len() + 1 {
        let oido = if n > ps.len() { Some(frase.to_owned()) } else { parte_firme(&ps[..n].join(" ")) };
        e.actualizar(Mensaje::Tic(e.ahora + 300));
        if let Some(o) = oido {
            e.actualizar(Mensaje::Oido(o));
        }
        if e.listo.is_some() && preparo.last() != Some(&listo(e)) {
            preparo.push(listo(e));
        }
    }
    preparo
}

#[test]
fn una_frase_a_medias_que_no_es_cita_no_prepara_nada() {
    for f in [
        "juan tres veces me dijo que venía mañana",
        "mateo cinco panes y dos pescados tenía el muchacho",
        "lucas dos semanas después volvió a la iglesia",
        "daniel cuatro años estuvo trabajando en el campo",
        "los hechos dos hermanos los contaron en la reunión",
    ] {
        assert_eq!(de_a_poco(&mut estado(), f), Vec::<String>::new(), "{f}");
    }
    // Las citas de verdad siguen saliendo, también antes de terminar la frase.
    for (f, cita) in [
        ("vamos a mateo cinco hermanos", "Mateo 5"),
        ("leamos juan catorce", "Juan 14"),
        ("juan catorce tres dice que en la casa", "Juan 14:3"),
        ("romanos ocho treinta y ocho nos dice que", "Romanos 8:38"),
        ("en mateo cinco dice bienaventurados los pobres", "Mateo 5"),
    ] {
        assert_eq!(de_a_poco(&mut estado(), f), [cita], "{f}");
    }
}

/// Una frase larguísima con palabras que la Biblia no tiene trababa el panel.
#[test]
fn una_frase_larga_no_traba() {
    let raras: Vec<String> = (0..20).map(|i| format!("zarpandelo{}tuk", (b'a' + i) as char)).collect();
    let frase: Vec<String> =
        (0..131).map(|i| if i % 6 == 0 { raras[(i / 6) % 20].clone() } else { "caminando".into() }).collect();
    let frase = frase.join(" ");
    let mut e = estado();
    // La mejor de tres: otras pruebas corren al mismo tiempo.
    let ms = (0..3)
        .map(|_| {
            let t = std::time::Instant::now();
            e.actualizar(Mensaje::Oido(frase.clone()));
            t.elapsed().as_millis()
        })
        .min()
        .unwrap();
    println!("{ms} ms");
    assert!(ms < 100, "{ms} ms");
}

#[test]
fn tocar_un_versiculo_se_ve_tambien_en_el_buscador() {
    let mut e = estado();
    e.actualizar(Mensaje::Escribir("jn 3 17".into()));
    e.actualizar(Mensaje::Clic { versiculo: 20, extender: false });
    assert_eq!((listo(&e), e.consulta.as_str()), ("Juan 3:20".into(), "Juan 3:20"));
    e.actualizar(Mensaje::Clic { versiculo: 21, extender: true });
    assert_eq!((listo(&e), e.consulta.as_str()), ("Juan 3:20-21".into(), "Juan 3:20-21"));
    // Cambiar de versión no vuelve a lo que se había escrito antes.
    e.actualizar(Mensaje::SegundaLeida(Ok(Arc::new(Biblia::rv1909()))));
    e.actualizar(Mensaje::Intercambiar);
    assert_eq!(listo(&e), "Juan 3:20-21");
}

#[test]
fn esc_cancela_primero_la_pregunta() {
    let mut e = estado();
    mandar(&mut e, "jn 3:16");
    e.actualizar(Mensaje::Escribir("sal 23".into()));
    e.actualizar(Mensaje::Presentar);
    assert!(e.confirmar.is_some());
    e.actualizar(Mensaje::Escape);
    assert_eq!((e.confirmar, e.consulta.as_str()), (None, "sal 23"));
    assert_eq!(al_aire(&e), "Juan 3:16");
}

#[test]
fn desde_la_portada_se_vuelve_al_versiculo() {
    use versebeam_core::estado::Iglesia;
    let mut e = estado();
    e.iglesia = Some(Iglesia { nombre: "Iglesia Central".into(), ciudad: "Tela".into() });
    // Sin nada antes, F6 otra vez deja la portada.
    e.actualizar(Mensaje::Portada);
    e.actualizar(Mensaje::Portada);
    assert!(matches!(e.visible(), Some(Cuadro::Portada(_))));
    mandar(&mut e, "jn 3:16");
    e.actualizar(Mensaje::Portada);
    assert!(matches!(e.visible(), Some(Cuadro::Portada(_))));
    e.actualizar(Mensaje::Portada);
    assert_eq!(al_aire(&e), "Juan 3:16");
    // En negro, F6 muestra la portada: no salta al versículo.
    e.actualizar(Mensaje::Portada);
    e.actualizar(Mensaje::Negro);
    e.actualizar(Mensaje::Portada);
    assert!(matches!(e.visible(), Some(Cuadro::Portada(_))));
}

#[test]
fn pegar_dos_veces_no_duplica() {
    let mut e = estado();
    e.actualizar(Mensaje::PegarLista("Salmos 1:1".into()));
    for _ in 0..2 {
        e.actualizar(Mensaje::PegarLista("Juan 3:16; Salmos 23".into()));
        assert_eq!(e.lista.len(), 3);
    }
    let aviso = e.aviso.clone().unwrap_or_default();
    assert!(aviso.contains("ya est"), "no avisó: {aviso:?}");
    // La misma cita más adelante en el sermón sí se puede repetir.
    e.actualizar(Mensaje::PegarLista("Salmos 1:1".into()));
    assert_eq!(e.lista.len(), 4);
}

/// La segunda versión puede ocupar más pantallas: la primera se repite, y las
/// palabras marcadas siguen siendo las mismas.
#[test]
fn la_marca_queda_aunque_la_segunda_version_siga() {
    let mut e = estado();
    let larga = "palabra ".repeat(240);
    let b = Biblia::leer_texto(&format!("#nombre: Larga\nJuan 3:16\t{larga}\n")).unwrap();
    e.actualizar(Mensaje::SegundaLeida(Ok(Arc::new(b))));
    mandar(&mut e, "jn 3:16");
    e.actualizar(Mensaje::Resaltar(Some((1, 3))));
    let ver = |e: &Estado| match e.visible() {
        Some(Cuadro::Diapositiva(d)) => (d.parte, d.partes, d.marcas.iter().map(|m| m.marcado.texto.clone()).collect()),
        otro => panic!("{otro:?}"),
    };
    let (parte, partes, marcadas): (usize, usize, Vec<String>) = ver(&e);
    assert!(parte == 0 && partes > 1 || !marcadas.is_empty(), "{parte} {partes}");
    assert_eq!(marcadas.join(" "), "de tal manera");
    e.actualizar(Mensaje::Siguiente);
    assert_eq!(ver(&e).2.join(" "), "de tal manera", "se perdió la marca");
    // Marcar de nuevo no salta a otra pantalla.
    let otra = |e: &Estado| match e.visible() {
        Some(Cuadro::Diapositiva(d)) => d.otra.as_ref().map(|o| o.texto()),
        _ => None,
    };
    let antes = otra(&e);
    e.actualizar(Mensaje::Resaltar(Some((0, 1))));
    assert_eq!(otra(&e), antes);
    assert_eq!(ver(&e).2.join(" "), "Porque de");
}

/// En 4K un cuadro tarda más de la mitad de la transición: el cambio va
/// directo, sin saltos.
#[test]
fn en_4k_el_cambio_va_directo() {
    for (ancho, alto, fluida) in [(1920, 1080, true), (2560, 1440, true), (3840, 2160, false)] {
        let mut e = Estado::new(std::sync::Arc::new(versebeam_core::Biblia::rv1909()));
        let lista = [(1, 1366, 768), (2, ancho, alto)].map(|(id, ancho, alto)| versebeam_core::estado::Pantalla {
            id,
            x: 0,
            y: 0,
            ancho,
            alto,
            escala: 1.0,
        });
        let p = versebeam_core::estado::Pantallas { lista: lista.into(), duplicadas: false, panel: Some(1) };
        e.actualizar(Mensaje::Pantallas(p));
        e.actualizar(Mensaje::Presentar);
        for cita in ["jn 3:16", "jn 3:17"] {
            e.actualizar(Mensaje::Tic(e.ahora + 2000));
            e.actualizar(Mensaje::Escribir(cita.into()));
            e.actualizar(Mensaje::Enter);
        }
        e.actualizar(Mensaje::Tic(e.ahora + 50));
        assert_eq!(e.proyeccion().1.is_some(), fluida, "{ancho}×{alto}");
    }
}

fn canto(titulo: &str, letra: &str) -> Arc<Cancion> {
    Arc::new(Cancion::new(titulo, "", letra, true).unwrap())
}

fn con_canciones(c: &[(&str, &str)]) -> Estado {
    let mut e = estado();
    e.actualizar(Mensaje::Canciones(c.iter().map(|(t, l)| canto(t, l)).collect()));
    e
}

fn tocar(e: &mut Estado, titulo: &str, estrofa: usize) {
    e.actualizar(Mensaje::PrepararCancion { titulo: titulo.into(), estrofa });
}

fn que_sigue(e: &Estado) -> String {
    e.canto_listo.as_ref().map_or_else(|| listo(e), |(c, i)| format!("{} {i}", c.titulo()))
}

/// La lista nombra una canción que ya no está: lo anterior no queda listo,
/// así Enter no manda otra cosa que la que se ve elegida.
#[test]
fn una_cancion_que_no_esta_no_deja_listo_lo_anterior() {
    let mut e = con_canciones(&[("Perdida", "uno")]);
    e.actualizar(Mensaje::PegarLista("Juan 3:16\nPerdida".into()));
    e.canciones.clear();
    e.actualizar(Mensaje::DeLaLista(1));
    assert_eq!(que_sigue(&e), "Juan 3:16");
    e.actualizar(Mensaje::DeLaLista(1));
    assert!(e.aviso.as_deref().is_some_and(|a| a.contains("Perdida")), "{:?}", e.aviso);
    assert_eq!((que_sigue(&e).as_str(), e.consulta.as_str()), ("-", ""));
    let antes = e.visible().cloned();
    e.actualizar(Mensaje::Enter);
    assert_eq!(e.visible().cloned(), antes, "Enter mandó lo anterior");
}

#[test]
fn volver_no_saltea_ni_se_traba_con_las_canciones() {
    let hasta_santo = || {
        let mut e = con_canciones(&[("Santo", "uno")]);
        mandar(&mut e, "jn316");
        mandar(&mut e, "salmos 23");
        tocar(&mut e, "Santo", 0);
        e.actualizar(Mensaje::Enter);
        e
    };
    // La que está al aire se borró: se vuelve a lo último que queda.
    let mut e = hasta_santo();
    e.actualizar(Mensaje::BorrarCancion("Santo".into()));
    e.actualizar(Mensaje::Volver);
    assert_eq!(que_sigue(&e), "Salmos 23");
    // La misma canción escrita con otras mayúsculas sigue siendo la misma.
    let mut e = hasta_santo();
    e.actualizar(Mensaje::Canciones(vec![canto("SANTO", "uno")]));
    let mut vistos = Vec::new();
    for _ in 0..2 {
        e.actualizar(Mensaje::Volver);
        vistos.push(que_sigue(&e));
    }
    assert_eq!(vistos, ["Salmos 23", "Juan 3:16"]);
    let mut e = hasta_santo();
    e.actualizar(Mensaje::Presentar);
    e.actualizar(Mensaje::Confirmar);
    e.actualizar(Mensaje::Canciones(vec![canto("SANTO", "uno")]));
    vistos.clear();
    for _ in 0..3 {
        e.actualizar(Mensaje::Volver);
        vistos.push(que_sigue(&e));
    }
    assert_eq!(vistos, ["SANTO 0", "Salmos 23", "Juan 3:16"]);
}

#[test]
fn una_cancion_repetida_en_la_lista_no_pierde_el_lugar() {
    let mut e = con_canciones(&[("Santo", "uno\n\ndos")]);
    e.actualizar(Mensaje::PegarLista("Santo\nJuan 3:16\nSanto\nJudas 24".into()));
    e.actualizar(Mensaje::TocarLista(2));
    assert_eq!((e.en_lista, que_sigue(&e).as_str()), (Some(2), "Santo 0"));
    tocar(&mut e, "Santo", 1);
    assert_eq!((e.en_lista, que_sigue(&e).as_str()), (Some(2), "Santo 1"));
    e.actualizar(Mensaje::DeLaLista(1));
    assert_eq!(que_sigue(&e), "Judas 24");
    e.actualizar(Mensaje::TocarLista(0));
    assert_eq!(e.en_lista, Some(0));
    e.actualizar(Mensaje::TocarLista(9));
    assert_eq!(e.en_lista, Some(0));
}

#[test]
fn el_titulo_que_puso_la_app_no_se_marca_en_el_versiculo() {
    let mut e = con_canciones(&[("Dios", "uno")]);
    mandar(&mut e, "jn316");
    tocar(&mut e, "Dios", 0);
    e.actualizar(Mensaje::MarcarFrase);
    assert_eq!(e.vivo().and_then(|v| v.resalte), None);
    assert_eq!(que_sigue(&e), "Dios 0");
}

/// Con otro título sigue siendo la que está al aire: corregirla avisa siempre,
/// y la marca roja va en la estrofa que de verdad ve la iglesia.
#[test]
fn la_que_esta_en_vivo_se_reconoce_aunque_se_corrija() {
    let mut e = con_canciones(&[("Santo", "uno\n\ndos")]);
    tocar(&mut e, "Santo", 0);
    e.actualizar(Mensaje::Enter);
    let mut guardar = |antes: &str, titulo: &str, letra: &str| {
        e.actualizar(Mensaje::GuardarCancion { antes: Some(antes.into()), cancion: canto(titulo, letra) });
        let c = e.cancion(titulo).unwrap().clone();
        (e.aviso.as_deref().is_some_and(|a| a.contains("En el proyector sigue la de antes")), e.estrofa_en_vivo(&c))
    };
    assert_eq!(guardar("Santo", "Santo eres", "uno\n\ndos"), (true, Some(0)));
    assert_eq!(guardar("Santo eres", "Santo eres", "nueva\n\nuno\n\ndos"), (true, Some(1)));
    assert_eq!(guardar("Santo eres", "Santo eres", "otra\n\ndos"), (true, None));
}

/// Corregir la canción lista no cambia la estrofa que manda Enter.
#[test]
fn la_estrofa_lista_sigue_siendo_la_misma_al_corregir() {
    let corregir = |estrofa: usize, letra: &str| {
        let mut e = con_canciones(&[("Himno", "[Coro]\nCanta\n\nuno\n\n[Coro]\n\ndos")]);
        tocar(&mut e, "Himno", estrofa);
        e.actualizar(Mensaje::GuardarCancion { antes: Some("Himno".into()), cancion: canto("Himno 2", letra) });
        (que_sigue(&e), e.consulta.clone())
    };
    let si = |i: usize| (format!("Himno 2 {i}"), "Himno 2".to_owned());
    let con_otra = "nueva\n\n[Coro]\nCanta\n\nuno\n\n[Coro]\n\ndos";
    assert_eq!(corregir(3, con_otra), si(4));
    // El segundo coro sigue siendo el segundo.
    assert_eq!(corregir(2, con_otra), si(3));
    // La que se corrigió es ella misma; si ya no se sabe cuál es, ninguna.
    assert_eq!(corregir(3, "[Coro]\nCanta\n\nuno\n\n[Coro]\n\ndos, corregida"), si(3));
    for otra in ["[Coro]\nCanta\n\nuno", "dos, corregida\n\n[Coro]\nCanta\n\n[Coro]\n\nuno"] {
        assert_eq!(corregir(3, otra), ("-".to_owned(), String::new()));
    }
}
