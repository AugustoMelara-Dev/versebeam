//! Las reglas de la mesa, una por una. Las secuencias al azar están en
//! `tests/nada_sale_de_la_mesa.rs`.

use super::*;
use crate::estado::Pantalla;
use crate::himnario::Archivo;

fn pantalla(id: u32) -> Pantalla {
    Pantalla { id, x: id as i32 * 1920, y: 0, ancho: 1920, alto: 1080, escala: 1.0 }
}

fn pantallas(n: u32, duplicadas: bool) -> Pantallas {
    Pantallas { lista: (0..n).map(pantalla).collect(), duplicadas, panel: Some(0) }
}

fn sin_proyector() -> Mesa {
    let mut m = Mesa::new(Estado::new(Arc::new(Biblia::rv1909())));
    let letra = b"Uno, dos\ntres\n\nCoro\nCanta, canta\n\nCuatro, cinco".to_vec();
    let archivo = |n: &str, letra| Archivo { nombre: n.into(), ruta: format!("{n}.x"), letra, video: false };
    let (h, _) = Himnario::de_archivos(vec![
        archivo("331 - Firmes inventados", Some(letra)),
        archivo("331", None),
        archivo("005", None),
    ]);
    m.poner_himnario(h);
    m.sumar_canciones(vec![Arc::new(Cancion::new("Sublime prueba", "", "Una letra\n\nOtra letra", true).unwrap())]);
    m.pantallas(pantallas(1, false));
    m
}

fn mesa() -> Mesa {
    let mut m = sin_proyector();
    m.pantallas(pantallas(2, false));
    m
}

fn video(n: &str) -> Medio {
    Medio { clase: Clase::Video, titulo: n.into(), ruta: format!("/{n}.mp4"), segundos: Some(60) }
}

fn escribir(m: &mut Mesa, q: &str) {
    m.hacer(Accion::Escribir { texto: q.into() });
}

fn enter(m: &mut Mesa) {
    m.tic(m.ahora() + 1000);
    m.hacer(Accion::Enter);
}

fn mandar(m: &mut Mesa, q: &str) {
    escribir(m, q);
    enter(m);
}

fn ve(m: &Mesa) -> String {
    match m.visible() {
        Visible::Nada => "nada".into(),
        Visible::Negro => "negro".into(),
        Visible::Texto(c) => c.contenido().map(|(t, c)| if t.is_empty() { c } else { format!("{c}: {t}") }).unwrap(),
        Visible::Medio(r) => format!("{} {} {}", r.cosa.titulo(), if r.corre { "corre" } else { "quieto" }, r.pagina),
    }
}

fn aviso(m: &Mesa) -> &str {
    m.aviso().map_or("", |a| &a.texto)
}

fn titulos(m: &Mesa) -> Vec<String> {
    m.programa.filas().map(|f| f.cosa.titulo()).collect()
}

/// En la app de antes F6 mostraba la portada; en la mesa la deja lista.
#[test]
fn al_guardar_la_iglesia_dice_como_se_manda() {
    let mut m = mesa();
    m.hacer(Accion::PrepararPortada);
    enter(&mut m);
    assert!(m.aviso().unwrap().texto.contains("la deja lista"), "{:?}", m.aviso());
    m.guardar_iglesia(Iglesia { nombre: "Iglesia del Valle".into(), ..Iglesia::default() });
    assert!(m.aviso().unwrap().texto.ends_with("F6 y después Enter."), "{:?}", m.aviso());
}

#[test]
fn con_proyector_espera_en_negro_y_una_cita_sale_con_un_enter() {
    let mut m = mesa();
    assert_eq!(ve(&m), "negro");
    escribir(&mut m, "jn1415");
    assert_eq!(ve(&m), "negro", "escribir no muestra");
    assert_eq!(m.listo().unwrap().cosa.titulo(), "Juan 14:15");
    enter(&mut m);
    assert_eq!(ve(&m), "Juan 14:15: Si me amáis, guardad mis mandamientos;");
    assert!(m.listo().is_none() && m.consulta().is_empty());
}

#[test]
fn lo_encontrado_por_palabras_se_mira_antes_de_mandarlo() {
    let mut m = mesa();
    escribir(&mut m, "no se turbe vuestro corazon");
    m.hacer(Accion::Enter);
    assert_eq!((ve(&m).as_str(), m.listo().unwrap().cosa.titulo().as_str()), ("negro", "Juan 14:1"));
    // Un segundo Enter por nervios no lo manda.
    m.tic(m.ahora() + 200);
    m.hacer(Accion::Enter);
    assert_eq!(ve(&m), "negro");
    enter(&mut m);
    assert!(ve(&m).starts_with("Juan 14:1"));
}

#[test]
fn el_negro_se_saca_solo_si_lo_piden() {
    let mut m = mesa();
    mandar(&mut m, "jn316");
    let texto = ve(&m);
    for _ in 0..3 {
        m.hacer(Accion::Escape);
        assert_eq!(ve(&m), "negro", "Esc repetido sigue en negro");
        m.hacer(Accion::Apagar);
        assert_eq!(ve(&m), "negro");
        m.hacer(Accion::Paso { paso: 1 });
        assert_eq!(ve(&m), "negro", "las flechas no sacan el negro");
    }
    m.hacer(Accion::Volver);
    assert_eq!(ve(&m), texto);
}

#[test]
fn escape_borra_lo_escrito_y_no_toca_el_proyector() {
    let mut m = mesa();
    mandar(&mut m, "jn316");
    let texto = ve(&m);
    escribir(&mut m, "sal 23");
    m.hacer(Accion::Escape);
    assert_eq!((ve(&m), m.consulta(), m.listo()), (texto, "", None));
}

#[test]
fn borrar_lo_escrito_deja_listo_lo_de_antes() {
    let mut m = mesa();
    m.hacer(Accion::PrepararHimno { numero: 331 });
    escribir(&mut m, "sal 23");
    assert_eq!(m.listo().unwrap().cosa.titulo(), "Salmos 23");
    escribir(&mut m, "sal 23 pastor");
    assert_eq!(m.listo().unwrap().cosa.titulo(), "331. Firmes inventados");
    escribir(&mut m, "");
    assert_eq!(m.listo().unwrap().cosa.titulo(), "331. Firmes inventados");
    assert!(matches!(m.pagina(), Pagina::Cosa(Cosa::Himno { .. })));
}

#[test]
fn un_himno_por_su_numero_o_por_su_nombre() {
    let mut m = mesa();
    for q in ["h331", "331", "himno 331", "H 331"] {
        escribir(&mut m, q);
        assert!(m.exacta(), "{q}");
        assert_eq!(m.listo().unwrap().cosa.titulo(), "331. Firmes inventados", "{q}");
    }
    escribir(&mut m, "h999");
    assert!(!m.exacta() && m.listo().is_none());
    escribir(&mut m, "firmes");
    assert_eq!(m.hallados()[0].cosa.titulo(), "331. Firmes inventados");
    mandar(&mut m, "h331");
    assert!(ve(&m).ends_with("Uno, dos tres"), "{}", ve(&m));
    m.hacer(Accion::Paso { paso: 1 });
    assert!(ve(&m).ends_with("Canta, canta"), "{}", ve(&m));
    assert_eq!(m.vivo().unwrap().i, 1);
}

#[test]
fn un_solo_buscador_encuentra_canciones_y_videos() {
    let mut m = mesa();
    m.biblioteca = vec![video("Informativo misionero")];
    escribir(&mut m, "misione");
    assert!(m.hallados().iter().any(|h| h.cosa.titulo() == "Informativo misionero"));
    escribir(&mut m, "sublime");
    assert_eq!(m.hallados()[0].cosa.titulo(), "Sublime prueba");
    escribir(&mut m, "otra letra");
    let h = m.hallados().iter().find(|h| h.cosa.titulo() == "Sublime prueba").unwrap();
    assert_eq!((h.i, h.texto.as_str()), (1, "Otra letra"));
}

#[test]
fn el_fondo_elegido_sale_con_lo_proximo() {
    let mut m = mesa();
    mandar(&mut m, "jn316");
    m.hacer(Accion::ElegirFondo { fondo: "claro".into() });
    assert_eq!((m.fondo(), m.estado().fondo), (Fondo::Claro, Fondo::Lamina), "lo que está en vivo no cambia");
    mandar(&mut m, "jn317");
    assert_eq!(m.estado().fondo, Fondo::Claro);
    // Un envío que no sale tampoco cambia el fondo de lo que hay.
    m.hacer(Accion::ElegirFondo { fondo: "oscuro".into() });
    m.poner_iglesia(None);
    m.hacer(Accion::PrepararPortada);
    m.tic(m.ahora() + 1000);
    assert_eq!(m.hacer(Accion::Mandar), [Pedido::AbrirAjustes]);
    assert_eq!(m.estado().fondo, Fondo::Claro);
}

#[test]
fn todo_cambio_del_programa_se_deshace_paso_por_paso() {
    let mut m = mesa();
    for q in ["jn316", "h331", "sal 23"] {
        escribir(&mut m, q);
        m.hacer(Accion::Agregar { seccion: None });
    }
    assert_eq!(titulos(&m), ["Juan 3:16", "331. Firmes inventados", "Salmos 23"]);
    let ids: Vec<u32> = m.programa.filas().map(|f| f.id).collect();
    m.hacer(Accion::Mover { id: ids[2], seccion: 0, antes_de: None });
    m.hacer(Accion::Quitar { id: ids[0] });
    m.hacer(Accion::VaciarPrograma);
    assert!(m.programa.is_empty());
    m.hacer(Accion::Deshacer);
    assert_eq!(titulos(&m), ["Salmos 23", "331. Firmes inventados"]);
    m.hacer(Accion::Deshacer);
    m.hacer(Accion::Deshacer);
    assert_eq!(titulos(&m), ["Juan 3:16", "331. Firmes inventados", "Salmos 23"]);
}

#[test]
fn el_programa_sigue_por_donde_iba() {
    let mut m = mesa();
    m.hacer(Accion::PegarCitas { texto: "jn 3:16\nsal 23:1\nis 41:10".into(), seccion: Some(0) });
    let ids: Vec<u32> = m.programa.filas().map(|f| f.id).collect();
    let sigue = |m: &mut Mesa| {
        m.hacer(Accion::DelPrograma { paso: 1 });
        m.listo().map(|l| l.cosa.titulo()).unwrap_or_default()
    };
    assert_eq!(sigue(&mut m), "Juan 3:16");
    enter(&mut m);
    // Algo que no estaba en el programa no lo hace perder el lugar.
    mandar(&mut m, "gn 1:1");
    assert_eq!(sigue(&mut m), "Salmos 23:1");
    enter(&mut m);
    m.hacer(Accion::Quitar { id: ids[1] });
    assert_eq!(sigue(&mut m), "Isaías 41:10");
    m.hacer(Accion::DelPrograma { paso: 1 });
    assert_eq!(aviso(&m), t("programa.no_hay_mas"));
}

#[test]
fn un_video_corre_y_el_negro_lo_pausa() {
    let mut m = mesa();
    m.agregar_medios(vec![video("Informativo")], None);
    m.hacer(Accion::DelPrograma { paso: 1 });
    assert_eq!(ve(&m), "negro", "agregarlo y prepararlo no lo muestra");
    enter(&mut m);
    assert_eq!(ve(&m), "Informativo corre 0");
    let envio = m.rodando().unwrap().envio;
    m.avance(envio, 12.0, 90.0);
    assert_eq!(m.rodando().unwrap().falta(0), Some(78.0));
    m.hacer(Accion::Apagar);
    assert_eq!((ve(&m).as_str(), m.rodando().unwrap().corre), ("negro", false));
    m.hacer(Accion::Volver);
    assert_eq!(ve(&m), "Informativo corre 0");
    m.hacer(Accion::Pausa);
    m.hacer(Accion::Apagar);
    m.hacer(Accion::Volver);
    assert_eq!(ve(&m), "Informativo quieto 0", "estaba en pausa: vuelve en pausa");
    m.hacer(Accion::Pausa);
    m.termino(envio);
    assert_eq!(ve(&m), "negro", "al terminar queda en negro");
    assert_eq!(
        m.programa.filas().next().map(|f| &f.cosa),
        Some(&Cosa::Medio(Medio { segundos: Some(90), ..video("Informativo") }))
    );
}

#[test]
fn mandar_texto_saca_el_video_y_al_reves() {
    let mut m = mesa();
    m.agregar_medios(vec![video("Uno")], None);
    m.hacer(Accion::DelPrograma { paso: 1 });
    enter(&mut m);
    let envio = m.rodando().unwrap().envio;
    mandar(&mut m, "jn1415");
    assert!(ve(&m).starts_with("Juan 14:15") && m.rodando().is_none());
    // Un aviso atrasado del video anterior no toca lo de ahora.
    m.termino(envio);
    m.fallo(envio);
    assert!(ve(&m).starts_with("Juan 14:15"));
    m.hacer(Accion::LoDeAntes);
    enter(&mut m);
    assert_eq!(ve(&m), "Uno corre 0");
    m.hacer(Accion::Apagar);
    m.hacer(Accion::Volver);
    assert_eq!(ve(&m), "Uno corre 0", "el versículo de antes no reaparece");
}

#[test]
fn un_video_que_no_abre_queda_en_negro_y_se_dice() {
    let mut m = mesa();
    m.agregar_medios(vec![video("Roto")], None);
    m.hacer(Accion::DelPrograma { paso: 1 });
    enter(&mut m);
    m.fallo(m.rodando().unwrap().envio);
    assert_eq!(ve(&m), "negro");
    assert!(aviso(&m).contains("Roto") && m.aviso().unwrap().problema && m.vivo().is_none());
}

#[test]
fn la_musica_no_toca_la_pantalla() {
    let mut m = mesa();
    mandar(&mut m, "jn1415");
    let texto = ve(&m);
    m.hacer(Accion::MusicaDeHimno { numero: 331 });
    assert_eq!((ve(&m), m.musica.as_ref().unwrap().medio.titulo.as_str()), (texto.clone(), "331. Firmes inventados"));
    // Un himno del que solo está el audio: suena.
    mandar(&mut m, "h5");
    assert_eq!((ve(&m), m.musica.as_ref().unwrap().medio.ruta.as_str()), (texto, "005.x"));
    m.hacer(Accion::Apagar);
    assert!(m.musica.as_ref().unwrap().corre, "el negro no corta la música");
    m.termino(m.musica.as_ref().unwrap().envio);
    assert!(m.musica.is_none());
}

#[test]
fn la_cuenta_regresiva() {
    let mut m = mesa();
    m.poner_medianoche(-1000 * 60 * 60 * 9);
    m.hacer(Accion::AgregarCuenta { seccion: 0, titulo: String::new(), minutos: Some(5), hora: None });
    m.hacer(Accion::DelPrograma { paso: 1 });
    enter(&mut m);
    m.tic(m.ahora() + 60_000);
    assert_eq!(m.rodando().unwrap().falta(m.ahora()), Some(240.0));
    m.hacer(Accion::Pausa);
    m.tic(m.ahora() + 60_000);
    assert_eq!(m.rodando().unwrap().falta(m.ahora()), Some(240.0));
    m.hacer(Accion::Pausa);
    m.tic(m.ahora() + 40_000);
    assert_eq!(m.rodando().unwrap().falta(m.ahora()), Some(200.0));
    // La app se abrió a las 9:00: a las 9:30 faltan casi treinta minutos.
    let id = m.programa.filas().next().unwrap().id;
    let hora =
        |h| Accion::Corregir { id, titulo: "Empezamos".into(), texto: String::new(), minutos: None, hora: Some(h) };
    m.hacer(hora(9 * 60 + 30));
    m.hacer(Accion::TocarFila { id });
    enter(&mut m);
    let falta = m.rodando().unwrap().falta(m.ahora()).unwrap();
    assert!((1500.0..1800.0).contains(&falta), "{falta}");
    m.hacer(hora(8 * 60));
    m.hacer(Accion::TocarFila { id });
    enter(&mut m);
    assert_eq!(aviso(&m), t("cuenta.ya_paso"));
    assert!(ve(&m).starts_with("Empezamos corre"), "lo que estaba sigue");
}

#[test]
fn las_paginas_de_un_pdf() {
    let mut m = mesa();
    let pdf = Medio { clase: Clase::Pdf, titulo: "Anuncios".into(), ruta: "/a.pdf".into(), segundos: None };
    m.agregar_medios(vec![pdf], None);
    m.paginas("/a.pdf", 3);
    m.hacer(Accion::DelPrograma { paso: 1 });
    m.hacer(Accion::Empezar { paso: 1 });
    enter(&mut m);
    assert_eq!(ve(&m), "Anuncios quieto 1");
    for _ in 0..5 {
        m.hacer(Accion::Paso { paso: 1 });
    }
    assert_eq!(ve(&m), "Anuncios quieto 2");
}

#[test]
fn sin_proyector_no_se_dice_en_vivo_y_f5_usa_esta_pantalla() {
    let mut m = sin_proyector();
    mandar(&mut m, "jn1415");
    assert_eq!((ve(&m).as_str(), aviso(&m)), ("nada", t("mandar.sin_proyector")));
    assert!(m.vivo().is_none() && m.listo().is_some(), "lo listo no se pierde");
    m.hacer(Accion::Presentar);
    assert_eq!(ve(&m), "negro");
    enter(&mut m);
    assert!(ve(&m).starts_with("Juan 14:15"));
    m.hacer(Accion::Escape);
    assert_eq!(ve(&m), "nada", "Esc deja ver el panel");
    m.hacer(Accion::Escape);
    assert!(ve(&m).starts_with("Juan 14:15"));
    m.hacer(Accion::Presentar);
    assert_eq!(m.pregunta(), Some(Pregunta::Terminar));
    m.hacer(Accion::Confirmar);
    assert!(!m.estado().presentando());
}

#[test]
fn sacar_el_cable_deja_en_negro_y_no_reaparece_solo() {
    let mut m = mesa();
    m.agregar_medios(vec![video("Uno")], None);
    m.hacer(Accion::DelPrograma { paso: 1 });
    enter(&mut m);
    m.pantallas(pantallas(1, false));
    assert!(ve(&m) == "nada" && m.estado().proyector_desconectado() && !m.rodando().unwrap().corre);
    m.pantallas(pantallas(2, false));
    assert_eq!(ve(&m), "negro");
    m.hacer(Accion::Volver);
    assert_eq!(ve(&m), "Uno corre 0");
}

#[test]
fn f5_cierra_la_proyeccion_y_no_se_abre_sola() {
    let mut m = mesa();
    mandar(&mut m, "jn316");
    m.hacer(Accion::Presentar);
    assert!(m.al_aire(), "preguntar no cambia lo que se ve");
    m.hacer(Accion::Confirmar);
    m.pantallas(pantallas(1, false));
    m.pantallas(pantallas(2, false));
    assert_eq!(ve(&m), "nada");
    mandar(&mut m, "jn316");
    assert_eq!(aviso(&m), t("mandar.cerrada"));
    m.hacer(Accion::Presentar);
    assert_eq!(ve(&m), "negro", "se abre en negro, no con lo de antes");
}

#[test]
fn con_las_pantallas_duplicadas_se_pregunta() {
    let mut m = sin_proyector();
    m.pantallas(pantallas(1, true));
    m.hacer(Accion::Presentar);
    assert_eq!((m.pregunta(), ve(&m).as_str()), (Some(Pregunta::Duplicadas), "nada"));
    m.pantallas(pantallas(2, false));
    assert_eq!((m.pregunta(), ve(&m).as_str()), (None, "negro"), "Windows las extendió");
}

#[test]
fn la_voz_prepara_y_nunca_manda() {
    let mut m = mesa();
    mandar(&mut m, "sal 23");
    let texto = ve(&m);
    m.oido("vamos a leer juan capitulo catorce versiculo quince");
    assert_eq!((ve(&m), m.listo().unwrap().cosa.titulo().as_str()), (texto.clone(), "Juan 14:15"));
    m.hacer(Accion::Enter);
    assert_eq!((ve(&m), aviso(&m)), (texto, t("voz.recien_cambio")));
    enter(&mut m);
    assert!(ve(&m).starts_with("Juan 14:15"));
    // Lo que el operador preparó no se toca.
    m.hacer(Accion::PrepararHimno { numero: 331 });
    m.oido("genesis capitulo uno versiculo uno");
    assert_eq!(m.listo().unwrap().cosa.titulo(), "331. Firmes inventados");
}

#[test]
fn corregir_una_cancion_la_sigue_en_el_programa() {
    let mut m = mesa();
    m.hacer(Accion::PrepararCancion { titulo: "Sublime prueba".into(), estrofa: 1 });
    m.hacer(Accion::Agregar { seccion: None });
    enter(&mut m);
    let texto = ve(&m);
    let guardar = |antes: &str, titulo: &str, letra: &str| Accion::GuardarCancion {
        antes: Some(antes.into()),
        titulo: titulo.into(),
        autor: String::new(),
        letra: letra.into(),
        pie: true,
    };
    m.hacer(guardar("Sublime prueba", "Otro nombre", "Letra nueva"));
    assert_eq!((titulos(&m), ve(&m)), (vec!["Otro nombre".to_owned()], texto.clone()));
    m.hacer(guardar("Otro nombre", "Otro nombre", ""));
    assert!(m.aviso().unwrap().problema);
    m.hacer(Accion::BorrarCancion { titulo: "otro nombre".into() });
    assert!(m.programa.is_empty());
    m.hacer(Accion::Deshacer);
    assert!(m.programa.is_empty(), "no vuelve sin letra");
    assert_eq!(ve(&m), texto, "lo que está en vivo sigue");
}

#[test]
fn con_un_formulario_abierto_enter_no_manda() {
    let mut m = mesa();
    escribir(&mut m, "jn316");
    m.hacer(Accion::Formulario { cual: 1 });
    enter(&mut m);
    m.hacer(Accion::Mandar);
    assert_eq!(ve(&m), "negro");
}

#[test]
fn clic_y_shift_clic_eligen_un_rango() {
    let mut m = mesa();
    escribir(&mut m, "jn 14");
    m.hacer(Accion::Clic { versiculo: 3, extender: false });
    m.hacer(Accion::Clic { versiculo: 1, extender: true });
    assert_eq!(m.listo().unwrap().cosa.titulo(), "Juan 14:1-3");
    m.hacer(Accion::Clic { versiculo: 5, extender: true });
    assert_eq!(m.listo().unwrap().cosa.titulo(), "Juan 14:3-5", "el ancla no se mueve");
    m.hacer(Accion::Empezar { paso: 1 });
    assert_eq!(m.listo().unwrap().cosa.titulo(), "Juan 14:4-5");
    enter(&mut m);
    assert!(ve(&m).starts_with("Juan 14:4"));
}

#[test]
fn las_flechas_pasan_de_capitulo_y_la_pagina_las_sigue() {
    let mut m = mesa();
    mandar(&mut m, "jn 13:38");
    for _ in 0..4 {
        m.hacer(Accion::Paso { paso: 1 });
        if ve(&m).starts_with("Juan 14:1") {
            assert_eq!(m.pagina(), &Pagina::Capitulo(42, 14));
            assert_eq!(m.mostrados().last().unwrap().cosa.titulo(), "Juan 14:1");
            return;
        }
    }
    panic!("no llegó: {}", ve(&m));
}

#[test]
fn una_frase_se_marca_en_vivo() {
    let mut m = mesa();
    mandar(&mut m, "jn1415");
    escribir(&mut m, "guardad mis");
    m.hacer(Accion::MarcarFrase);
    assert_eq!((m.estado().vivo().unwrap().resalte, m.consulta()), (Some((3, 4)), ""));
    m.hacer(Accion::QuitarMarca);
    assert_eq!(m.estado().vivo().unwrap().resalte, None);
    escribir(&mut m, "zanahoria");
    m.hacer(Accion::MarcarFrase);
    assert_eq!((aviso(&m), m.consulta()), (t("resaltar.no_esta"), "zanahoria"));
}

#[test]
fn cerrar_con_algo_puesto_pregunta() {
    let mut m = mesa();
    assert_eq!(m.hacer(Accion::Cerrar), [Pedido::Salir]);
    mandar(&mut m, "jn316");
    assert!(m.hacer(Accion::Cerrar).is_empty());
    assert_eq!(m.pregunta(), Some(Pregunta::Cerrar));
    m.hacer(Accion::Escape);
    assert!(m.pregunta().is_none() && m.al_aire(), "Esc cierra la pregunta y nada más");
}

#[test]
fn la_version_nueva_no_se_ofrece_con_algo_puesto() {
    let mut m = mesa();
    m.poner_novedad(Some("1.1.0".into()));
    assert_eq!(m.novedad(), Some("1.1.0"));
    mandar(&mut m, "jn316");
    m.hacer(Accion::Apagar);
    assert_eq!(m.novedad(), None);
}

#[test]
fn un_aviso_se_va_solo_y_un_problema_se_queda() {
    let mut m = mesa();
    let pasan = |m: &mut Mesa, ms: u64| (0..ms / 500).for_each(|_| m.tic(m.ahora() + 500));
    escribir(&mut m, "jn316");
    m.hacer(Accion::Agregar { seccion: None });
    assert!(!aviso(&m).is_empty());
    pasan(&mut m, 8_000);
    assert!(!aviso(&m).is_empty(), "da tiempo a leerlo y a deshacer");
    // Otro aviso empieza su propia cuenta.
    escribir(&mut m, "sal231");
    m.hacer(Accion::Agregar { seccion: None });
    pasan(&mut m, 5_000);
    assert!(aviso(&m).contains("Salmos 23:1"), "{}", aviso(&m));
    pasan(&mut m, 6_000);
    assert_eq!(aviso(&m), "");

    escribir(&mut m, "zzzz");
    enter(&mut m);
    assert!(m.aviso().unwrap().problema);
    pasan(&mut m, 60_000);
    assert!(!aviso(&m).is_empty(), "un problema espera a que alguien lo vea");
}

fn de_lejos(m: &mut Mesa, q: &str) -> Result<(), String> {
    let h = m.buscar_aparte(q)?.into_iter().next().ok_or("nada")?;
    m.mandar_de_lejos(Listo { cosa: h.cosa, i: h.i, fila: h.fila })
}

/// El celular manda lo suyo y el operador no pierde lo que estaba haciendo.
#[test]
fn lo_del_celular_no_toca_lo_del_operador() {
    let mut m = mesa();
    escribir(&mut m, "sal 23:1");
    let (listo, pagina) = (m.listo().cloned(), m.pagina().clone());
    de_lejos(&mut m, "jn316").unwrap();
    assert!(ve(&m).starts_with("Juan 3:16"), "{}", ve(&m));
    assert_eq!((m.listo().cloned(), m.pagina().clone(), m.consulta()), (listo, pagina, "sal 23:1"));
    assert_eq!(m.mostrados().len(), 1, "queda en lo mostrado");
    enter(&mut m);
    assert!(ve(&m).starts_with("Salmos 23:1"), "su Enter manda lo suyo: {}", ve(&m));
}

#[test]
fn buscar_desde_el_celular_no_cambia_nada() {
    let mut m = mesa();
    mandar(&mut m, "h331");
    let antes = (ve(&m), m.listo().cloned(), m.pagina().clone(), m.consulta().to_owned());
    assert!(m.buscar_aparte("h331").unwrap()[0].cosa.titulo().contains("331"));
    assert_eq!(m.buscar_aparte("sublime").unwrap()[0].cosa, Cosa::Canto("Sublime prueba".into()));
    assert!(m.buscar_aparte("no se turbe").unwrap().len() > 1);
    assert!(m.buscar_aparte("juan 90").is_err());
    assert_eq!(m.buscar_aparte("").unwrap(), []);
    // Lo de descargas lo encuentra el operador; el celular, cuando está en el programa.
    m.biblioteca = vec![video("Recibo de sueldo")];
    let lo_halla = |m: &Mesa| m.buscar_aparte("recibo").unwrap().iter().any(|h| h.cosa.titulo() == "Recibo de sueldo");
    assert!(!lo_halla(&m));
    m.agregar_medios(vec![video("Recibo de sueldo")], None);
    assert!(lo_halla(&m));
    let antes = (antes.0, antes.1, m.pagina().clone(), antes.3);
    assert_eq!((ve(&m), m.listo().cloned(), m.pagina().clone(), m.consulta().to_owned()), antes);
}

#[test]
fn lo_que_no_sale_desde_el_celular_dice_por_que() {
    let mut m = mesa();
    m.avisar("algo del operador");
    let falta = Listo { cosa: Cosa::Himno { numero: 99, nombre: "No está".into() }, i: 0, fila: None };
    assert!(m.mandar_de_lejos(falta).unwrap_err().contains("99"));
    let portada = Listo { cosa: Cosa::Portada, i: 0, fila: None };
    assert!(!m.mandar_de_lejos(portada).unwrap_err().is_empty());
    assert_eq!(ve(&m), "negro");
    assert_eq!(m.aviso().unwrap().texto, "algo del operador");
    let mut m = sin_proyector();
    assert!(!de_lejos(&mut m, "jn316").unwrap_err().is_empty());
    assert_eq!(ve(&m), "nada");
}

/// Un audio desde el celular suena y la pantalla no cambia.
#[test]
fn la_musica_desde_el_celular_no_toca_la_pantalla() {
    let mut m = mesa();
    mandar(&mut m, "jn316");
    let antes = ve(&m);
    de_lejos(&mut m, "5").unwrap();
    assert!(m.musica.is_some());
    assert_eq!(ve(&m), antes);
}

// ---- Lo que encontró el primer revisor ----

fn cartel(m: &mut Mesa, titulo: &str) {
    m.hacer(Accion::AgregarAviso { seccion: 0, titulo: titulo.into(), texto: format!("Cartel {titulo}") });
}

#[test]
fn despues_de_la_musica_sigue_lo_que_sigue() {
    let mut m = mesa();
    cartel(&mut m, "Uno");
    let llamado = Medio { clase: Clase::Audio, titulo: "Llamado".into(), ruta: "/l.mp3".into(), segundos: Some(60) };
    m.agregar_medios(vec![llamado], None);
    cartel(&mut m, "Dos");
    let mut listos = Vec::new();
    for _ in 0..3 {
        m.hacer(Accion::DelPrograma { paso: 1 });
        listos.push(m.listo().unwrap().cosa.titulo());
        enter(&mut m);
    }
    assert_eq!(listos, ["Uno", "Llamado", "Dos"]);
}

#[test]
fn escribir_lo_que_seguia_avanza_el_programa() {
    let mut m = mesa();
    m.hacer(Accion::PegarCitas { texto: "Juan 3:16\nSalmos 23:1".into(), seccion: Some(0) });
    mandar(&mut m, "jn316");
    m.hacer(Accion::DelPrograma { paso: 1 });
    assert_eq!(m.listo().unwrap().cosa.titulo(), "Salmos 23:1");
}

#[test]
fn ctrl_abajo_y_enter_de_apuro_manda() {
    let mut m = mesa();
    cartel(&mut m, "Uno");
    m.hacer(Accion::DelPrograma { paso: 1 });
    m.hacer(Accion::Enter);
    assert_eq!(ve(&m), ": Cartel Uno");
    // Tocar la fila con el mouse, también.
    m.hacer(Accion::Apagar);
    let id = m.programa.filas().next().unwrap().id;
    m.hacer(Accion::TocarFila { id });
    m.hacer(Accion::Enter);
    assert_eq!(ve(&m), ": Cartel Uno");
}

#[test]
fn lo_pegado_no_pierde_lecturas() {
    let mut m = mesa();
    let pegar = |m: &mut Mesa, texto: &str| {
        m.hacer(Accion::VaciarPrograma);
        m.hacer(Accion::PegarCitas { texto: texto.into(), seccion: Some(0) });
        titulos(m)
    };
    let texto = "Hoy usamos Juan 3:16, Salmo 23, 1 Corintios 13:4-7 y Romanos 8.28. También Apoc 3:20.";
    let hay = pegar(&mut m, texto);
    assert_eq!(hay, ["Juan 3:16", "Salmos 23", "1 Corintios 13:4-7", "Romanos 8:28", "Apocalipsis 3:20"]);
    assert_eq!(pegar(&mut m, "Juan 3:16; 4:24"), ["Juan 3:16", "Juan 4:24"]);
    // Lo que no se entiende se dice.
    assert_eq!(pegar(&mut m, "Leer Juan 3:16-18, 20 juntos"), ["Juan 3:16-18"]);
    assert!(aviso(&m).contains("Juan 3:16-18, 20"), "{}", aviso(&m));
    assert!(m.se_puede_deshacer());
}

#[test]
fn los_himnos_tambien_se_pegan() {
    let mut m = mesa();
    let texto = "Himno 331\nJuan 3:16\nFirmes inventados\nCerramos con el himno N° 5 y Salmo 23\nHimno 500";
    m.hacer(Accion::PegarCitas { texto: texto.into(), seccion: Some(0) });
    assert_eq!(titulos(&m), ["331. Firmes inventados", "Juan 3:16", "331. Firmes inventados", "5", "Salmos 23"]);
    assert!(aviso(&m).contains("500"), "{}", aviso(&m));
}

#[test]
fn los_himnos_se_pegan_como_los_escribe_cada_uno() {
    let como = [
        "Himno inicial: 331",
        "Himno inicial 331 \"Firmes inventados\"",
        "Himno de apertura: Firmes inventados",
        "Himno Firmes inventados",
        "HA 331",
        "H. 331",
        "h 331",
        "h331",
        "- H331.",
    ];
    for texto in como {
        let mut m = mesa();
        m.hacer(Accion::PegarCitas { texto: texto.into(), seccion: Some(0) });
        assert_eq!(titulos(&m), ["331. Firmes inventados"], "{texto}");
        assert!(!m.aviso().unwrap().problema, "{texto}: {}", aviso(&m));
    }
    // El que no se entiende se nombra: callarlo es perderlo.
    let mut m = mesa();
    m.hacer(Accion::PegarCitas { texto: "Himno final: Uno que no está\nJuan 3:16".into(), seccion: Some(0) });
    assert_eq!(titulos(&m), ["Juan 3:16"]);
    assert!(aviso(&m).contains("Himno final: Uno que no está"), "{}", aviso(&m));
    // Nada de esto es un himno.
    for texto in ["Himno, Salmos 23", "Himno y Salmos 23", "Él ha 40 años que vino. Salmos 23"] {
        let mut m = mesa();
        m.hacer(Accion::PegarCitas { texto: texto.into(), seccion: Some(0) });
        assert_eq!(titulos(&m), ["Salmos 23"], "{texto}");
    }
}

/// Lo que carga un texto pegado, y lo que dice el aviso.
fn pegado(texto: &str) -> (Vec<String>, String) {
    let mut m = mesa();
    m.hacer(Accion::PegarCitas { texto: texto.into(), seccion: Some(0) });
    (titulos(&m), aviso(&m).to_owned())
}

#[test]
fn la_numeracion_de_una_lista_no_es_el_numero_del_libro() {
    for texto in [
        "1. Juan 3:16\n2. Mateo 5:3\n3. Juan 1:1\n4. Salmo 23",
        "1) Juan 3:16\n2) Mateo 5:3\n3) Juan 1:1\n4) Salmo 23",
        "1.- Juan 3:16\n2.- Mateo 5:3\n3.- Juan 1:1\n4.- Salmo 23",
        "1- Juan 3:16\n2- Mateo 5:3\n3- Juan 1:1\n4- Salmo 23",
        "1.Juan 3:16\n2.Mateo 5:3\n3.Juan 1:1\n4.Salmo 23",
        "Para el sermón:\n\n1. Juan 3:16\n2. Mateo 5:3\n\n3. Juan 1:1\n4. Salmo 23",
    ] {
        let (hay, dice) = pegado(texto);
        assert_eq!(hay, ["Juan 3:16", "Mateo 5:3", "Juan 1:1", "Salmos 23"], "{texto}");
        assert!(!dice.contains('«'), "{texto}: {dice}");
    }
    assert_eq!(pegado("1. 1 Juan 4:8\n2. 2 Corintios 5:17").0, ["1 Juan 4:8", "2 Corintios 5:17"]);
    assert_eq!(pegado("1. Himno 331\n2. Juan 3:16").0, ["331. Firmes inventados", "Juan 3:16"]);
    // En una lista no se sabe cuál Pedro: se nombra.
    let (hay, dice) = pegado("1. Pedro 1:5\n2. Mateo 5:3");
    assert_eq!(hay, ["Mateo 5:3"]);
    assert!(dice.contains("«Pedro 1:5»"), "{dice}");
    // Sola puede ser 1 Juan: se lee así, y se dice.
    let (hay, dice) = pegado("1. Juan 4:8");
    assert_eq!(hay, ["1 Juan 4:8"]);
    assert!(dice.contains("«1. Juan 4:8»"), "{dice}");
    // La que no puede ser otra cosa no molesta.
    let (hay, dice) = pegado("1. Pedro 5:7");
    assert_eq!(hay, ["1 Pedro 5:7"]);
    assert!(!dice.contains('«'), "{dice}");
    // Sin el punto no es una lista.
    assert_eq!(pegado("1 Juan 4:8\n2 Juan 5").0, ["1 Juan 4:8", "2 Juan 5"]);
}

/// Después de «himno 5,» viene otro himno o una cita: el 1 de «1 Juan 4:8» es
/// del libro, y sin él se proyecta Juan.
#[test]
fn el_numero_de_un_libro_no_es_un_himno() {
    for (texto, es) in [
        ("Himno 331, 1 Juan 4:8", &["331. Firmes inventados", "1 Juan 4:8"][..]),
        ("Himno 5 y 2 Juan 5", &["5", "2 Juan 5"]),
        ("#5, 1 Juan 4:8", &["5", "1 Juan 4:8"]),
        ("H. 5, 3 Juan 2", &["5", "3 Juan 2"]),
        ("Himno: 1 Juan 4:8", &["1 Juan 4:8"]),
        ("Himno 5, 1 San Juan 4:8", &["5", "1 Juan 4:8"]),
        ("Himno 5, 1 Jn4:8", &["5", "1 Juan 4:8"]),
        ("Himno 5, 2 Timoteo 3:16", &["5", "2 Timoteo 3:16"]),
        ("Himno 5, 2 Corintios 5:17", &["5", "2 Corintios 5:17"]),
        ("Himnos 331, 5 y 1 Corintios 13", &["331. Firmes inventados", "5", "1 Corintios 13"]),
        ("Himnos 331 y 5, Juan 3:16", &["331. Firmes inventados", "5", "Juan 3:16"]),
    ] {
        let (hay, dice) = pegado(texto);
        assert_eq!(hay, es, "{texto}");
        assert!(!dice.contains('«'), "{texto}: {dice}");
    }
    // Puede ser el himno 1 o la primera carta.
    let (hay, dice) = pegado("Himno 1 Juan 4:8\nRomanos 8:28");
    assert_eq!(hay, ["Romanos 8:28"]);
    assert!(dice.contains("«Himno 1 Juan 4:8»"), "{dice}");
    // Estos son el himno: entra, o se nombra porque no está.
    for texto in ["Himno 2 Juan 3:16", "Himno 1, Juan 3:16", "Himno N° 1 Juan 3:16", "Himnos 5, 2 Juan 3:16"] {
        let (hay, dice) = pegado(texto);
        assert_eq!(hay.last().map(String::as_str), Some("Juan 3:16"), "{texto}");
        assert!(hay[0].starts_with("1. ") || dice.contains("«Himno 2»"), "{texto}: {hay:?} {dice}");
    }
}

/// Sin espacio, el himno se perdía o el 1 se iba con él.
#[test]
fn el_numero_del_himno_pegado_a_lo_que_sigue() {
    for (texto, es) in [
        ("Himno 5,1 Juan 4:8", &["5", "1 Juan 4:8"][..]),
        ("Himno 5/1 Juan 4:8", &["5", "1 Juan 4:8"]),
        ("Himno 5—1ª Juan 4:8", &["5", "1 Juan 4:8"]),
        ("Himno 5- Salmo 23", &["5", "Salmos 23"]),
        ("Himno 5;Juan 3:16", &["5", "Juan 3:16"]),
        ("h5,1 Juan 4:8", &["5", "1 Juan 4:8"]),
        ("Himno 1/Juan 4:8", &["1", "Juan 4:8"]),
        ("Himno 1 (Juan 4:8)", &["1", "Juan 4:8"]),
        ("Himno N°331 y 1 Juan 4:8", &["331. Firmes inventados", "1 Juan 4:8"]),
        ("Himnos 5,331", &["5", "331. Firmes inventados"]),
        ("Himnos 5; 331", &["5", "331. Firmes inventados"]),
        ("Himno 5, 1 Juan cap. 4:8", &["5", "1 Juan 4:8"]),
        ("Himno 5 p. 5", &["5"]),
        ("Himno 331, 5 p. 7", &["331. Firmes inventados", "5"]),
    ] {
        let (hay, dice) = pegado(texto);
        let hay: Vec<&str> = hay.iter().map(|h| if h.starts_with("1. ") { "1" } else { h }).collect();
        assert_eq!(hay, es, "{texto}");
        assert!(!dice.contains('«'), "{texto}: {dice}");
    }
    assert_eq!(pegado("Himno 1 p. 5").0.len(), 1);
    assert!(pegado("Himno 1 p. 5").0[0].starts_with("1. "));
    assert!(pegado("Himnos 5-7").1.contains("«Himnos 5-7»"));
    // Una fecha.
    assert_eq!(pegado("Himno del 12/1 Juan 3:16").0, ["Juan 3:16"]);
}

#[test]
fn lo_que_no_se_entiende_al_pegar_se_nombra() {
    for (texto, falta) in [
        ("Juam Cris. 4:13", "Cris. 4:13"),
        ("1Cor13", "1Cor13"),
        ("Juan 30", "Juan 30"),
        ("Corintios 13:4", "Corintios 13:4"),
        ("Mateo 5:3-5, 7-9", "Mateo 5:3-5, 7-9"),
        ("Romanos 6:3, 21-22", "Romanos 6:3, 21-22"),
        ("Romanos 6:3, 7, 21-22", "Romanos 6:3, 7, 21-22"),
        ("Isaias 53;5", "Isaias 53; 5"),
        ("Juan 3:16; 18", "Juan 3:16; 18"),
        ("Himno de la tarde", "Himno de la tarde"),
        ("Marcos 16:15; vv. 17-18", "Marcos 16:15; vv. 17-18"),
        ("Mateo 5:3-5, 7-9 y 11", "Mateo 5:3-5, 7-9 y 11"),
        ("Lectura: Mateo 5-7", "Mateo 5-7"),
    ] {
        // Con otra que sí entra: sola, el cuadro queda abierto y ya lo dice.
        let (hay, dice) = pegado(&format!("{texto}\nRomanos 8:28"));
        assert_eq!(hay.last().map(String::as_str), Some("Romanos 8:28"), "{texto}");
        assert!(dice.contains(&format!("«{falta}»")), "{texto}: {dice}");
    }
}

#[test]
fn mas_formas_de_escribir_la_cita_al_pegar() {
    for (texto, es) in [
        ("Filp. 4:13", "Filipenses 4:13"),
        ("Juan 3 vv. 16-18", "Juan 3:16-18"),
        ("Leer Juan 3 vv. 16-18 juntos", "Juan 3:16-18"),
        ("Leer Juan capítulo 3, versículo 16, juntos", "Juan 3:16"),
        ("Him. 331", "331. Firmes inventados"),
        ("John 3:16", "Juan 3:16"),
        ("Leer James 1:5 y orar", "Santiago 1:5"),
    ] {
        let (hay, dice) = pegado(texto);
        assert_eq!(hay, [es], "{texto}");
        assert!(!dice.contains('«'), "{texto}: {dice}");
    }
}

#[test]
fn una_hora_o_un_telefono_no_son_una_cita() {
    for texto in [
        "Culto 10:30",
        "Una autora inventada, CC 45.2",
        "Escuela Sabática 9:00",
        "Ensayo el sábado 4:30 pm",
        "Nos vemos a las 5:15",
        "Llamar al 4555-1234",
        "9:30 Bienvenida",
        "Repaso 9:45 - 10:30",
        "Bienvenida",
        "RVR1960",
        "Daniel cumple 10 años",
    ] {
        let (hay, dice) = pegado(&format!("{texto}\nRomanos 8:28"));
        assert_eq!(hay, ["Romanos 8:28"], "{texto}");
        assert!(!dice.contains('«'), "{texto}: {dice}");
    }
}

#[test]
fn el_buscador_entiende_el_himno_como_lo_entiende_pegar() {
    let mut m = mesa();
    for q in
        ["himno #331", "himno: 331", "Himno No. 331", "himno n° 331", "himno número 331", "h. 331", "himno inicial 331"]
    {
        escribir(&mut m, q);
        assert!(m.exacta(), "{q}: {:?}", m.problema());
        assert_eq!(m.listo().unwrap().cosa.titulo(), "331. Firmes inventados", "{q}");
    }
    escribir(&mut m, "himno: 500");
    assert!(m.problema().unwrap().contains("500"), "{:?}", m.problema());
    // Dos himnos no son uno.
    escribir(&mut m, "himnos 331 y 5");
    assert!(!m.exacta());
}

#[test]
fn un_anuncio_corregido_con_algo_escrito_no_vuelve_con_el_texto_viejo() {
    for escrito in ["no se turbe", "jn 3:16", "ensayo"] {
        let mut m = mesa();
        m.hacer(Accion::AgregarAviso { seccion: 0, titulo: "Ensayo".into(), texto: "A las tres".into() });
        let id = m.programa.filas().next().unwrap().id;
        m.hacer(Accion::TocarFila { id });
        escribir(&mut m, escrito);
        let (titulo, texto) = ("Ensayo".into(), "A las cinco".into());
        m.hacer(Accion::Corregir { id, titulo, texto, minutos: None, hora: None });
        if escrito == "ensayo" {
            assert!(m.hallados().iter().any(|h| h.texto == "A las cinco"), "{:?}", m.hallados());
        }
        escribir(&mut m, "");
        let nueva = Cosa::Aviso { titulo: "Ensayo".into(), texto: "A las cinco".into() };
        assert_eq!(m.listo().unwrap().cosa, nueva, "{escrito}");
        assert_eq!(*m.pagina(), Pagina::Cosa(nueva), "{escrito}");
    }
}

/// El rótulo sale en el idioma de la Biblia que se lee, en el proyector y en
/// los avisos; con dos, cada una con el suyo.
#[test]
fn cada_biblia_rotula_en_su_idioma() {
    let de = |id: &str| Arc::new(Biblia::incluida(id).unwrap());
    let proyecta = |m: &Mesa| match m.visible() {
        Visible::Texto(Cuadro::Diapositiva(d)) => {
            (d.cita.texto.clone(), d.otra.as_ref().map(|o| o.cita.texto.clone()).unwrap_or_default())
        }
        otra => panic!("{otra:?}"),
    };
    let mut m = mesa();
    m.hacer(Accion::PegarCitas { texto: "Santiago 1:5".into(), seccion: Some(0) });
    m.leer_con(de("kjv"), None, false);
    escribir(&mut m, "juan 3:16");
    m.hacer(Accion::Enter);
    assert_eq!(proyecta(&m), ("John 3:16".into(), String::new()));
    escribir(&mut m, "judas 99");
    assert_eq!(m.problema(), Some("Jude tiene 25 versículos."));
    escribir(&mut m, "");
    m.hacer(Accion::PegarCitas { texto: "Salmo 23".into(), seccion: Some(0) });
    assert!(aviso(&m).contains("Psalms 23"), "{}", aviso(&m));
    // Lo que está en vivo no cambia al cambiar de Biblia; lo próximo, sí.
    m.leer_con(de("rv1909"), Some(de("kjv")), true);
    assert_eq!(proyecta(&m).0, "John 3:16");
    escribir(&mut m, "sal 23:1");
    m.hacer(Accion::Enter);
    assert_eq!(proyecta(&m), ("Salmos 23:1".into(), "Psalms 23:1".into()));
    // El archivo del programa se escribe como siempre, con cualquier Biblia.
    assert!(m.programa.a_texto().contains("pasaje\tSantiago 1:5\t"), "{}", m.programa.a_texto());
}

#[test]
fn versiculos_sueltos_separados_por_comas() {
    let pegar = |texto: &str| {
        let mut m = mesa();
        m.hacer(Accion::PegarCitas { texto: texto.into(), seccion: Some(0) });
        assert!(!m.aviso().unwrap().problema, "{texto}: {}", aviso(&m));
        titulos(&m)
    };
    assert_eq!(pegar("Romanos 8:28,31"), ["Romanos 8:28", "Romanos 8:31"]);
    assert_eq!(pegar("Leer Ro 8:28,31-33 juntos"), ["Romanos 8:28", "Romanos 8:31-33"]);
    assert_eq!(pegar("2 Timoteo 3:16 y 17"), ["2 Timoteo 3:16-17"]);
}

#[test]
fn lo_que_estorbaba_deja_de_decirse_cuando_se_arregla() {
    // Sin proyector, y después se enchufa.
    let mut m = sin_proyector();
    mandar(&mut m, "jn316");
    assert!(m.aviso().unwrap().problema);
    m.pantallas(pantallas(2, false));
    assert_eq!(m.aviso(), None);
    // Cerrada, y después se abre.
    m.hacer(Accion::Presentar);
    enter(&mut m);
    assert!(m.aviso().unwrap().problema);
    m.hacer(Accion::Presentar);
    assert_eq!(m.aviso(), None);
}

#[test]
fn ctrl_espacio_calla_la_musica_si_no_hay_un_video() {
    let mut m = mesa();
    m.hacer(Accion::MusicaDeHimno { numero: 331 });
    let suena = |m: &Mesa| m.musica.as_ref().unwrap().corre;
    m.hacer(Accion::Apagar);
    m.hacer(Accion::Pausa);
    assert!(!suena(&m));
    m.hacer(Accion::Pausa);
    assert!(suena(&m));
    // Con un video, es del video.
    m.agregar_medios(vec![video("Uno")], None);
    m.hacer(Accion::DelPrograma { paso: 1 });
    enter(&mut m);
    m.hacer(Accion::Pausa);
    assert_eq!((ve(&m).as_str(), suena(&m)), ("Uno quieto 0", false));
}

#[test]
fn un_archivo_danado_se_dice_antes_de_mandarlo() {
    let mut m = mesa();
    m.agregar_medios(vec![video("Uno"), video("Roto")], None);
    m.hacer(Accion::DelPrograma { paso: 1 });
    enter(&mut m);
    m.no_abre("/Roto.mp4");
    let roto = m.programa.filas().last().unwrap().id;
    m.hacer(Accion::TocarFila { id: roto });
    assert!(aviso(&m).contains("Roto") && m.aviso().unwrap().problema, "{}", aviso(&m));
    assert_eq!(ve(&m), "Uno corre 0", "lo que se ve sigue");
    // Si se arregló, no se dice más.
    m.duracion(Clase::Video, "/Roto.mp4", 30.0);
    m.hacer(Accion::TocarFila { id: roto });
    assert_eq!(m.aviso(), None);
}

#[test]
fn un_himno_que_no_esta_se_dice() {
    let mut m = mesa();
    // Con la carpeta de la iglesia puesta no se le pide que la ponga.
    for por in ["himno.no_en_carpeta", "himno.no_esta"] {
        for q in ["h500", "himno 500", "#500"] {
            escribir(&mut m, q);
            assert_eq!(m.problema(), Some(tf(por, &[&500]).as_str()), "{q}");
            assert_eq!(m.buscar_aparte(q), Err(tf(por, &[&500])), "{q}");
        }
        m.poner_himnario(Default::default());
    }
}

#[test]
fn los_problemas_de_un_anuncio_hablan_del_anuncio() {
    let mut m = mesa();
    for (titulo, texto) in [("a".repeat(200), "x"), ("A".into(), "Hola 🎉"), ("A".into(), "\n\n")] {
        m.hacer(Accion::AgregarAviso { seccion: 0, titulo, texto: texto.into() });
        let a = aviso(&m).to_lowercase();
        assert!(m.aviso().unwrap().problema && !a.contains("canción") && !a.contains("autor"), "{a}");
    }
}

#[test]
fn un_video_calla_la_musica() {
    let mut m = mesa();
    m.hacer(Accion::MusicaDeHimno { numero: 331 });
    m.agregar_medios(vec![video("Uno")], None);
    m.hacer(Accion::DelPrograma { paso: 1 });
    enter(&mut m);
    assert!(!m.musica.as_ref().unwrap().corre, "dos sonidos a la vez no los pidió nadie");
}

/// El último gesto gana: si el video vuelve a correr, la música se calla.
#[test]
fn un_video_que_sigue_calla_la_musica() {
    let con_video = |mut m: Mesa| {
        m.agregar_medios(vec![video("Uno")], None);
        m.hacer(Accion::DelPrograma { paso: 1 });
        enter(&mut m);
        m
    };
    let suena = |m: &Mesa| m.musica.as_ref().unwrap().corre;
    let musica = Accion::MusicaDeHimno { numero: 331 };

    let mut m = con_video(mesa());
    m.hacer(Accion::Apagar);
    m.hacer(musica.clone());
    assert!(suena(&m), "en negro se puede poner música");
    m.hacer(Accion::Volver);
    assert_eq!((ve(&m).as_str(), suena(&m)), ("Uno corre 0", false), "al volver del negro");

    let mut m = con_video(mesa());
    m.hacer(Accion::Pausa);
    m.hacer(musica.clone());
    m.hacer(Accion::Pausa);
    assert_eq!((ve(&m).as_str(), suena(&m)), ("Uno corre 0", false), "al seguirlo");
    // En pausa antes del negro: vuelve en pausa, y la música sigue.
    m.hacer(Accion::Pausa);
    m.hacer(musica.clone());
    m.hacer(Accion::Apagar);
    m.hacer(Accion::Volver);
    assert_eq!((ve(&m).as_str(), suena(&m)), ("Uno quieto 0", true));

    // Una sola pantalla: Esc destapa el panel y otra vez Esc lo tapa.
    let mut m = sin_proyector();
    m.hacer(Accion::Presentar);
    let mut m = con_video(m);
    m.hacer(Accion::Escape);
    m.hacer(musica);
    m.hacer(Accion::Escape);
    assert_eq!((ve(&m).as_str(), suena(&m)), ("Uno corre 0", false), "al tapar el panel");
}

/// A la hora que dice, aunque a mitad de la cuenta se corrija el reloj.
#[test]
fn la_cuenta_hasta_una_hora_aguanta_que_se_corrija_el_reloj() {
    const MIN: i64 = 60_000;
    let mut m = mesa();
    // Son las 9:00 y la cuenta es hasta las 9:30.
    m.poner_medianoche(-9 * 60 * MIN);
    m.hacer(Accion::AgregarCuenta { seccion: 0, titulo: String::new(), minutos: None, hora: Some(9 * 60 + 30) });
    m.hacer(Accion::DelPrograma { paso: 1 });
    enter(&mut m);
    let falta = |m: &Mesa| (m.rodando().unwrap().falta(0).unwrap() / 60.0).round();
    assert_eq!(falta(&m), 30.0);
    // Se adelanta diez minutos: son las 9:10.
    m.poner_medianoche(-(9 * 60 + 10) * MIN);
    assert_eq!(falta(&m), 20.0);
    // Se atrasa una hora: son las 8:10.
    m.poner_medianoche(-(8 * 60 + 10) * MIN);
    assert_eq!(falta(&m), 80.0);
    // Pasó la medianoche: el reloj es el mismo.
    m.poner_medianoche(-(8 * 60 + 10) * MIN + 24 * 60 * MIN);
    assert_eq!(falta(&m), 80.0);
    // La de tantos minutos no mira la hora.
    m.hacer(Accion::AgregarCuenta { seccion: 0, titulo: String::new(), minutos: Some(5), hora: None });
    m.hacer(Accion::DelPrograma { paso: 1 });
    enter(&mut m);
    let antes = m.rodando().unwrap().fin;
    m.poner_medianoche(0);
    assert_eq!(m.rodando().unwrap().fin, antes);
}

#[test]
fn un_archivo_que_ya_no_esta_no_se_manda() {
    let mut m = mesa();
    m.agregar_medios(vec![video("Uno"), video("Dos")], None);
    m.hacer(Accion::DelPrograma { paso: 1 });
    enter(&mut m);
    m.hacer(Accion::DelPrograma { paso: 1 });
    // Se saca la memoria USB con «Dos» listo.
    assert!(m.poner_faltan(["/Dos.mp4".to_owned()].into()));
    enter(&mut m);
    assert!(ve(&m).starts_with("Uno corre"), "lo que estaba sigue: {}", ve(&m));
    assert!(aviso(&m).contains("Dos"), "{}", aviso(&m));
    // Vuelve la memoria: se puede.
    m.poner_faltan(Default::default());
    m.hacer(Accion::DelPrograma { paso: 1 });
    enter(&mut m);
    assert!(ve(&m).starts_with("Dos corre"), "{}", ve(&m));
}

#[test]
fn se_sabe_si_hay_algo_antes_y_despues() {
    let mut m = mesa();
    let hay = |m: &Mesa| (m.hay_mas(false), m.hay_mas(true));
    mandar(&mut m, "gn 1:1");
    assert_eq!(hay(&m), (false, true));
    mandar(&mut m, "ap 22:21");
    assert_eq!(hay(&m), (true, false));
    mandar(&mut m, "sublime prueba");
    enter(&mut m);
    assert_eq!(hay(&m), (false, true));
    m.hacer(Accion::Paso { paso: 1 });
    assert_eq!(hay(&m), (true, false));
    // Un anuncio de una sola estrofa que no entra en una pantalla.
    let largo = "Un renglón para ocupar lugar\n".repeat(16);
    m.hacer(Accion::AgregarAviso { seccion: 0, titulo: "Largo".into(), texto: largo });
    assert_eq!(aviso(&m), tf("programa.agregado", &[&"Largo", &m.programa.secciones[0].nombre]));
    m.hacer(Accion::DelPrograma { paso: 1 });
    enter(&mut m);
    assert_eq!(hay(&m), (false, true));
    for _ in 0..20 {
        m.hacer(Accion::Paso { paso: 1 });
    }
    assert_eq!(hay(&m), (true, false));
    m.hacer(Accion::Apagar);
    assert_eq!(hay(&m), (false, false));
}

#[test]
fn el_mas_de_una_seccion_lleva_ahi_lo_que_se_busca() {
    let mut m = mesa();
    assert!(m.programa.secciones.len() > 1);
    m.hacer(Accion::ComoAgregar { seccion: 0 });
    assert!(aviso(&m).contains("Ctrl L") && aviso(&m).contains(&m.programa.secciones[0].nombre), "{}", aviso(&m));
    escribir(&mut m, "jn316");
    m.hacer(Accion::Agregar { seccion: None });
    assert_eq!(m.programa.secciones[0].filas.len(), 1);
    // Vale una vez.
    m.hacer(Accion::VaciarPrograma);
    escribir(&mut m, "h331");
    m.hacer(Accion::Agregar { seccion: None });
    assert_eq!(m.programa.secciones[0].filas.len(), 0);
}

// ---- Cantar con la música ----

fn himno(titulo: &str) -> u16 {
    crate::clasicos::todos().iter().find(|h| h.nombre.starts_with(titulo)).unwrap().numero
}

fn suena(m: &mut Mesa, segundos: f64) {
    let envio = m.musica.as_ref().unwrap().envio;
    m.avance(envio, segundos, 200.0);
}

fn en_estrofa(m: &Mesa) -> usize {
    m.vivo().unwrap().i
}

#[test]
fn un_himno_del_programa_sale_con_su_musica_y_la_letra_la_sigue() {
    let mut m = mesa();
    escribir(&mut m, "grato es contar");
    m.hacer(Accion::Ya { cual: None });
    assert!(ve(&m).contains("302. Grato es contar la historia"), "{}", ve(&m));
    let musica = m.musica.as_ref().unwrap();
    assert!(musica.corre && musica.medio.ruta == "incluido:302");
    assert!(m.puede_seguir());
    suena(&mut m, 9.0);
    assert_eq!(en_estrofa(&m), 0, "en la entrada");
    suena(&mut m, 48.0);
    assert_eq!(en_estrofa(&m), 1, "el coro, un poco antes de cantarlo");
    suena(&mut m, 70.0);
    assert_eq!(en_estrofa(&m), 2);
    // Otra cosa en el proyector: la música que vino con el himno se va.
    mandar(&mut m, "jn316");
    assert!(m.musica.is_none());
}

#[test]
fn las_flechas_mandan_mas_que_la_musica() {
    let mut m = mesa();
    m.hacer(Accion::PrepararHimno { numero: himno("Santo, santo") });
    m.hacer(Accion::Mandar);
    suena(&mut m, 10.0);
    m.hacer(Accion::Paso { paso: 1 });
    suena(&mut m, 12.0);
    assert_eq!(en_estrofa(&m), 1, "adelantó: no vuelve atrás");
    m.hacer(Accion::Paso { paso: 1 });
    suena(&mut m, 42.0);
    assert_eq!(en_estrofa(&m), 1, "en la que sigue se encuentran");
    m.hacer(Accion::SeguirMusica { si: false });
    suena(&mut m, 100.0);
    assert_eq!(en_estrofa(&m), 1);
    m.hacer(Accion::SeguirMusica { si: true });
    assert_eq!(en_estrofa(&m), 2);
    // En negro sigue la música y no se ve nada; al volver, está donde va.
    m.hacer(Accion::Apagar);
    suena(&mut m, 115.0);
    assert_eq!(ve(&m), "negro");
    m.hacer(Accion::Volver);
    assert_eq!(en_estrofa(&m), 3, "sin mostrar antes la que ya pasó");
    suena(&mut m, 115.2);
    assert_eq!(en_estrofa(&m), 3);
}

#[test]
fn mandar_otra_estrofa_no_vuelve_a_empezar_la_musica() {
    let mut m = mesa();
    let numero = himno("Santo, santo");
    m.hacer(Accion::PrepararHimno { numero });
    m.hacer(Accion::TocarEstrofa { estrofa: 2 });
    m.hacer(Accion::Mandar);
    let (envio, desde) = m.musica.as_ref().map(|m| (m.envio, m.salto_a)).unwrap();
    assert!((desde - 75.4).abs() < 0.2, "empieza en la que se mandó: {desde}");
    suena(&mut m, 80.0);
    m.hacer(Accion::TocarEstrofa { estrofa: 0 });
    m.hacer(Accion::Mandar);
    assert_eq!(m.musica.as_ref().unwrap().envio, envio);
    suena(&mut m, 81.0);
    assert_eq!(en_estrofa(&m), 0, "la que se mandó se queda");
}

#[test]
fn sin_musica_si_asi_lo_quieren() {
    let mut m = mesa();
    m.hacer(Accion::ConMusica { si: false });
    m.hacer(Accion::PrepararHimno { numero: himno("Roca") });
    m.hacer(Accion::Mandar);
    assert!(m.musica.is_none() && ve(&m).contains("Roca"));
    // La música de fondo que alguien puso aparte no se corta al mandar otra cosa.
    m.hacer(Accion::MusicaDeHimno { numero: 5 });
    mandar(&mut m, "jn316");
    assert!(m.musica.is_some());
}

#[test]
fn los_tiempos_de_la_musica_de_la_iglesia_se_aprenden_al_pasarla() {
    let mut m = mesa();
    mandar(&mut m, "h331");
    assert!(!m.puede_seguir() && m.musica.is_some());
    suena(&mut m, 20.0);
    assert_eq!(en_estrofa(&m), 0, "no se sabe: espera al operador");
    m.hacer(Accion::Paso { paso: 1 });
    suena(&mut m, 33.0);
    m.hacer(Accion::Paso { paso: 1 });
    suena(&mut m, 50.0);
    // El coro vuelve al final: son cuatro.
    m.hacer(Accion::Paso { paso: 1 });
    let aprendido: Vec<_> = m.aprendidos().values().cloned().collect();
    assert_eq!((aprendido, m.cambios().aprendidos), (vec![vec![0.0, 20.0, 33.0, 50.0]], 1));
    // La próxima vez va sola.
    mandar(&mut m, "jn316");
    mandar(&mut m, "h331");
    suena(&mut m, 34.0);
    assert_eq!(en_estrofa(&m), 2);
}

#[test]
fn mover_la_musica_o_correr_las_estrofas_no_ensena_nada() {
    let mut m = mesa();
    mandar(&mut m, "h331");
    for s in [5.0, 6.0, 7.0] {
        suena(&mut m, s);
        m.hacer(Accion::Paso { paso: 1 });
    }
    assert!(m.aprendidos().is_empty(), "las estaba mirando");
    mandar(&mut m, "jn316");
    mandar(&mut m, "h331");
    m.hacer(Accion::IrMusica { segundos: 30.0 });
    for s in [35.0, 45.0, 55.0] {
        suena(&mut m, s);
        m.hacer(Accion::Paso { paso: 1 });
    }
    assert!(m.aprendidos().is_empty());
}

#[test]
fn los_himnos_que_vienen_se_piden_por_su_numero_del_himnario() {
    let mut m = mesa();
    escribir(&mut m, "h378");
    m.hacer(Accion::Ya { cual: None });
    assert!(
        ve(&m).contains("378. ¡Oh, qué amigo nos es Cristo!") || ve(&m).contains("378. Oh, qué amigo"),
        "{}",
        ve(&m)
    );
    escribir(&mut m, "santo santo santo");
    assert_eq!(m.hallados()[0].cosa.titulo(), "61. Santo, santo, santo");
}

#[test]
fn ahora_es_ahora() {
    let mut m = mesa();
    escribir(&mut m, "no se turbe vuestro corazon");
    m.hacer(Accion::Ya { cual: None });
    assert!(ve(&m).starts_with("Juan 14:1"), "{}", ve(&m));
    escribir(&mut m, "jn316");
    m.hacer(Accion::Ya { cual: None });
    assert!(ve(&m).starts_with("Juan 3:16"));
    // Lo que no se encuentra no manda lo que había quedado listo.
    m.hacer(Accion::PrepararHimno { numero: 331 });
    escribir(&mut m, "zzzz qqqq");
    m.hacer(Accion::Ya { cual: None });
    assert!(ve(&m).starts_with("Juan 3:16"), "{}", ve(&m));
}

#[test]
fn un_paso_antes_de_la_primera_nota_no_se_deshace() {
    let mut m = mesa();
    m.hacer(Accion::PrepararHimno { numero: himno("Santo, santo") });
    m.hacer(Accion::Mandar);
    m.hacer(Accion::Paso { paso: 1 });
    suena(&mut m, 0.2);
    assert_eq!(en_estrofa(&m), 1);
}

/// Mirar otra pestaña es solo mirar: lo listo y lo que se ve quedan igual.
#[test]
fn las_pestanas_no_tocan_lo_que_esta_listo() {
    let mut m = mesa();
    escribir(&mut m, "jn 14:1");
    let (listo, se_ve) = (m.listo().cloned(), ve(&m));
    assert!(listo.is_some());
    for (que, pagina) in [
        (Hoja::Himnos, Pagina::Himnos),
        (Hoja::Canciones, Pagina::Canciones),
        (Hoja::Libros, Pagina::Libros),
        (Hoja::Biblia, Pagina::Capitulo(42, 14)),
        (Hoja::Inicio, Pagina::Inicio),
    ] {
        m.hacer(Accion::Ver { que });
        assert_eq!((m.pagina(), m.consulta()), (&pagina, ""));
        assert_eq!((m.listo().cloned(), ve(&m)), (listo.clone(), se_ve.clone()));
    }
    m.hacer(Accion::AbrirCapitulo { libro: 42, capitulo: 3 });
    let hay = m.pagina().clone();
    m.hacer(Accion::AbrirCapitulo { libro: 99, capitulo: 0 });
    assert_eq!(m.pagina(), &hay, "un capítulo que no existe no abre nada");
    assert_eq!(m.listo().cloned(), listo);
}

/// La última letra puede llegar entre que se ve la lista y que se la toca.
#[test]
fn lo_que_se_toca_es_de_la_lista_que_se_veia() {
    // Otra letra cambia la lista; una cita o borrar todo la sacan.
    for despues in ["se turbe", "jn316", ""] {
        for mandado in [false, true] {
            let mut m = mesa();
            escribir(&mut m, "se");
            let (lista, lugar) = (m.lista(), m.hallados().len() - 1);
            let vista = m.hallados()[lugar].cosa.clone();
            escribir(&mut m, despues);
            assert_ne!(m.hallados().get(lugar).map(|h| &h.cosa), Some(&vista));
            let cual = Tocado(lista, lugar);
            if mandado {
                m.hacer(Accion::Ya { cual: Some(cual) });
                assert_eq!(m.mostrados().last().map(|l| &l.cosa), Some(&vista), "{despues}");
            } else {
                m.hacer(Accion::ElegirHallado { cual });
                assert_eq!(m.listo().map(|l| &l.cosa), Some(&vista), "{despues}");
            }
        }
    }
}

/// Y si ya no está, o esa lista es de hace mucho, no queda nada listo.
#[test]
fn lo_que_se_toca_de_una_lista_que_ya_no_vale_no_sale() {
    let mut m = mesa();
    escribir(&mut m, "sublime");
    let cual = Tocado(m.lista(), 0);
    assert_eq!(m.hallados()[0].cosa.titulo(), "Sublime prueba");
    escribir(&mut m, "sublime p");
    m.hacer(Accion::BorrarCancion { titulo: "Sublime prueba".into() });
    m.hacer(Accion::Ya { cual: Some(cual) });
    assert_eq!((m.listo(), &*ve(&m)), (None, "negro"));

    escribir(&mut m, "se");
    let cual = Tocado(m.lista(), 0);
    for k in 0..40 {
        escribir(&mut m, if k % 2 == 0 { "no se" } else { "se" });
    }
    m.hacer(Accion::Ya { cual: Some(cual) });
    assert_eq!((m.listo(), &*ve(&m)), (None, "negro"));
}

/// Enter después de elegir manda lo elegido o nada, nunca lo de antes.
#[test]
fn si_lo_elegido_ya_no_esta_no_queda_listo_lo_de_antes() {
    for a in [
        Accion::TocarFila { id: 999 },
        Accion::PrepararHimno { numero: 613 },
        Accion::PrepararMostrado { cual: 40 },
        Accion::PrepararCancion { titulo: "No está".into(), estrofa: 0 },
        Accion::ElegirHallado { cual: Tocado(0, 40) },
    ] {
        let mut m = mesa();
        m.hacer(Accion::PrepararHimno { numero: 331 });
        assert!(m.listo().is_some());
        m.hacer(a.clone());
        m.tic(m.ahora() + 150);
        m.hacer(Accion::Mandar);
        assert_eq!(ve(&m), "negro", "{a:?}");
    }
}

#[test]
fn lo_corregido_mientras_se_busca_sale_corregido() {
    let mut m = mesa();
    let texto = |t: &str| Accion::AgregarAviso { seccion: 0, titulo: "Bienvenida".into(), texto: t.into() };
    m.hacer(texto("Hola a todo"));
    let id = m.programa.filas().next().unwrap().id;
    m.hacer(Accion::TocarFila { id });
    escribir(&mut m, "jn");
    m.hacer(Accion::Corregir {
        id,
        titulo: "Bienvenida".into(),
        texto: "Hola a todos".into(),
        minutos: None,
        hora: None,
    });
    escribir(&mut m, "");
    enter(&mut m);
    assert!(ve(&m).ends_with("Hola a todos"), "{}", ve(&m));
}

/// Se dice al agregarlo, cuando todavía hay tiempo de convertirlo.
#[test]
fn lo_que_no_abre_se_dice_apenas_se_sabe_y_con_que_hacer() {
    let mut m = mesa();
    let audio = Medio { clase: Clase::Audio, titulo: "Pista".into(), ruta: "/Pista.mp3".into(), segundos: None };
    m.agregar_medios(vec![video("Uno"), video("Roto"), audio], None);
    m.no_abre("/Roto.mp4");
    let a = m.aviso().unwrap();
    assert!(
        a.problema && a.deshace && a.texto.contains("3") && a.texto.contains("«Roto»") && a.texto.contains("MP4"),
        "{a:?}"
    );
    m.no_abre("/Pista.mp3");
    let a = aviso(&m);
    assert!(a.contains("3") && a.contains("«Roto» y «Pista»") && a.contains("MP3"), "{a}");
    assert_eq!(a.matches("«Roto»").count(), 1, "{a}");
    // Otra vez lo mismo no vuelve a avisar.
    m.callar();
    m.no_abre("/Roto.mp4");
    assert_eq!(m.aviso(), None);
}

#[test]
fn la_cancion_corregida_o_borrada_mientras_se_busca_tambien() {
    let guardar = Accion::GuardarCancion {
        antes: Some("Sublime prueba".into()),
        titulo: "Otro nombre".into(),
        autor: String::new(),
        letra: "Letra nueva".into(),
        pie: true,
    };
    for (a, queda) in
        [(guardar, Some("Otro nombre")), (Accion::BorrarCancion { titulo: "Sublime prueba".into() }, None)]
    {
        let mut m = mesa();
        m.hacer(Accion::PrepararCancion { titulo: "Sublime prueba".into(), estrofa: 0 });
        escribir(&mut m, "jn");
        m.hacer(a);
        escribir(&mut m, "");
        assert_eq!(m.listo().map(|l| l.cosa.titulo()).as_deref(), queda);
    }
}

/// Un himno, la oración y el sermón: lo que se proyecta y lo que no.
fn con_momentos() -> Mesa {
    let mut m = mesa();
    cartel(&mut m, "Uno");
    for (n, q, x) in [("Oración", "Ana", Some(3)), ("Sermón", "", None)] {
        m.hacer(Accion::AgregarMomento { seccion: 0, nombre: n.into(), quien: q.into(), minutos: x });
    }
    cartel(&mut m, "Dos");
    m
}

fn sigue(m: &mut Mesa) {
    m.hacer(Accion::DelPrograma { paso: 1 });
}

/// Pasar por la oración la marca y sigue: lo que ve la iglesia no cambia, ni
/// con Enter, ni con el botón, ni con la fila apretada.
#[test]
fn un_momento_se_marca_y_nunca_sale() {
    let mut m = con_momentos();
    sigue(&mut m);
    enter(&mut m);
    assert_eq!(ve(&m), ": Cartel Uno");
    for nombre in ["Oración", "Sermón"] {
        sigue(&mut m);
        assert_eq!(m.listo(), None, "{nombre}: nada quedó listo para Enter");
        assert_eq!(m.programa.fila(m.ultimo().unwrap()).unwrap().cosa.titulo(), nombre);
        assert!(aviso(&m).contains(nombre), "{}", aviso(&m));
        for a in [Accion::Enter, Accion::Mandar, Accion::Ya { cual: None }] {
            m.tic(m.ahora() + 1000);
            m.hacer(a);
            assert_eq!(ve(&m), ": Cartel Uno");
        }
    }
    sigue(&mut m);
    enter(&mut m);
    assert_eq!(ve(&m), ": Cartel Dos");
}

/// Enter o un clic en la fila: lo que estaba listo ya no es lo elegido.
#[test]
fn elegir_un_momento_suelta_lo_listo() {
    for a in [|id| Accion::TocarFila { id }, |id| Accion::EnterEnFila { id }] {
        let mut m = con_momentos();
        let filas: Vec<u32> = m.programa.filas().map(|f| f.id).collect();
        m.hacer(Accion::TocarFila { id: filas[3] });
        m.hacer(a(filas[1]));
        enter(&mut m);
        enter(&mut m);
        assert_eq!((ve(&m).as_str(), m.ultimo()), ("negro", Some(filas[1])));
    }
}

/// Lo mandado a mano que era lo próximo que se proyecta avanza el programa,
/// aunque en el medio haya una oración.
#[test]
fn a_mano_tambien_se_saltan_los_momentos() {
    let mut m = con_momentos();
    sigue(&mut m);
    enter(&mut m);
    let dos = m.programa.filas().last().unwrap().clone();
    m.mandar_de_lejos(Listo { cosa: dos.cosa, i: 0, fila: None }).unwrap();
    assert_eq!(m.ultimo(), Some(dos.id));
}

#[test]
fn un_momento_no_sale_desde_el_celular_ni_del_buscador() {
    let mut m = con_momentos();
    let f = m.programa.filas().nth(1).unwrap().clone();
    let r = m.mandar_de_lejos(Listo { cosa: f.cosa, i: 0, fila: Some(f.id) });
    assert_eq!((r, ve(&m).as_str()), (Err(t("momento.no_se_manda").to_owned()), "negro"));
    escribir(&mut m, "Oración");
    assert!(m.hallados().iter().all(|h| !h.cosa.es_momento()), "{:?}", m.hallados());
}

#[test]
fn un_momento_se_corrige_y_se_deshace() {
    let mut m = con_momentos();
    let id = m.programa.filas().nth(1).unwrap().id;
    m.hacer(Accion::Corregir {
        id,
        titulo: "Oración pastoral".into(),
        texto: String::new(),
        minutos: Some(9999),
        hora: None,
    });
    assert_eq!(m.programa.fila(id).unwrap().cosa, Cosa::momento("Oración pastoral", "", Some(600)).unwrap());
    m.hacer(Accion::Deshacer);
    assert_eq!(m.programa.fila(id).unwrap().cosa, Cosa::momento("Oración", "Ana", Some(3)).unwrap());
    m.hacer(Accion::AgregarMomento { seccion: 0, nombre: "  ".into(), quien: "Ana".into(), minutos: None });
    assert_eq!(m.programa.len(), 4);
}

/// «Himno por elegir»: lo que se agrega después va en ese lugar, una sola vez.
#[test]
fn un_momento_se_cambia_por_lo_que_se_elige() {
    let mut m = con_momentos();
    let id = m.programa.filas().nth(1).unwrap().id;
    m.hacer(Accion::LlenarMomento { id });
    escribir(&mut m, "jn316");
    m.hacer(Accion::Agregar { seccion: None });
    assert_eq!(titulos(&m), ["Uno", "Juan 3:16", "Sermón", "Dos"]);
    escribir(&mut m, "jn317");
    m.hacer(Accion::Agregar { seccion: None });
    assert_eq!(titulos(&m), ["Uno", "Juan 3:16", "Sermón", "Dos", "Juan 3:17"]);
    m.hacer(Accion::Deshacer);
    m.hacer(Accion::Deshacer);
    assert_eq!(titulos(&m), ["Uno", "Oración", "Sermón", "Dos"]);
    // Se fue a otra fila: aquello ya no cuenta.
    m.hacer(Accion::LlenarMomento { id });
    let uno = m.programa.filas().next().unwrap().id;
    m.hacer(Accion::TocarFila { id: uno });
    escribir(&mut m, "jn317");
    m.hacer(Accion::Agregar { seccion: None });
    assert_eq!(titulos(&m), ["Uno", "Oración", "Sermón", "Dos", "Juan 3:17"]);
}

/// Un video se elige en el menú de la sección: si es la del hueco, va ahí. En
/// otra sección, al final de esa.
#[test]
fn dicha_la_seccion_del_hueco_tambien_va_en_su_lugar() {
    for (seccion, queda) in
        [(0, ["Uno", "Juan 3:16", "Sermón", "Dos"].as_slice()), (1, &["Uno", "Oración", "Sermón", "Dos", "Juan 3:16"])]
    {
        let mut m = con_momentos();
        let id = m.programa.filas().nth(1).unwrap().id;
        m.hacer(Accion::LlenarMomento { id });
        escribir(&mut m, "jn316");
        m.hacer(Accion::Agregar { seccion: Some(seccion) });
        assert_eq!(titulos(&m), queda);
    }
}

/// A quién le toca lo que se ve, y con qué peso va la letra.
fn turno(m: &Mesa) -> Option<(String, u16)> {
    let Visible::Texto(Cuadro::Diapositiva(d)) = m.visible() else { return None };
    d.turno.as_ref().map(|l| (l.texto.clone(), d.peso))
}

/// Salmo 23 por turnos: uno el que dirige, otro todos, con su nombre y con
/// otra letra. Se pasa con ↓, y al salirse del pasaje ya no le toca a nadie.
#[test]
fn una_lectura_por_turnos_dice_a_quien_le_toca() {
    let mut m = mesa();
    escribir(&mut m, "sal 23:2-4");
    m.hacer(Accion::Agregar { seccion: Some(0) });
    let id = m.programa.filas().next().unwrap().id;
    m.hacer(Accion::PorTurnos { id: Some(id) });
    m.hacer(Accion::TocarFila { id });
    let previa = m.vista_de(&m.listo().unwrap().clone()).unwrap();
    assert_eq!(previa.turno.unwrap().texto, "Lector");
    enter(&mut m);
    let mut visto = Vec::new();
    for _ in 0..4 {
        let uno = turno(&m);
        if visto.last() != Some(&uno) {
            visto.push(uno);
        }
        while m.hay_mas(true) && turno(&m) == *visto.last().unwrap() {
            m.hacer(Accion::Paso { paso: 1 });
            if turno(&m).is_none() {
                break;
            }
        }
    }
    let (lector, todos) = (Some(("Lector".to_owned(), 400)), Some(("Todos".to_owned(), 600)));
    assert_eq!(visto[..4], [lector.clone(), todos, lector, None]);
}

/// La opción se guarda con la fila, se deshace, y no toca lo que se ve.
#[test]
fn los_turnos_se_guardan_con_la_fila() {
    let mut m = mesa();
    escribir(&mut m, "sal 23");
    m.hacer(Accion::Agregar { seccion: Some(0) });
    let id = m.programa.filas().next().unwrap().id;
    let por_turnos = |m: &Mesa| matches!(m.programa.fila(id).unwrap().cosa, Cosa::Pasaje(p) if p.turnos);
    m.hacer(Accion::TocarFila { id });
    enter(&mut m);
    let antes = (ve(&m), turno(&m));
    // Lo listo salió de esa fila: cambia con ella, y sigue siendo de ahí.
    m.hacer(Accion::TocarFila { id });
    m.hacer(Accion::PorTurnos { id: None });
    assert!(por_turnos(&m));
    assert_eq!(m.listo().unwrap().fila, Some(id));
    assert_eq!(m.vivo().unwrap().fila, Some(id), "lo vivo sigue siendo esa fila");
    assert_eq!((ve(&m), turno(&m)), antes, "lo que ve la iglesia no cambia hasta mandarlo");
    m.hacer(Accion::Deshacer);
    assert!(!por_turnos(&m));
    m.hacer(Accion::PorTurnos { id: Some(id) });
    m.hacer(Accion::PorTurnos { id: Some(id) });
    assert!(!por_turnos(&m));
}

/// Sin programa: se prepara el pasaje, se elige y se manda.
#[test]
fn lo_listo_se_puede_leer_por_turnos() {
    let mut m = mesa();
    escribir(&mut m, "sal 23:1-3");
    m.hacer(Accion::PorTurnos { id: None });
    enter(&mut m);
    assert_eq!(turno(&m).unwrap().0, "Lector");
    // Un solo versículo no tiene turnos.
    escribir(&mut m, "jn316");
    m.hacer(Accion::PorTurnos { id: None });
    enter(&mut m);
    assert_eq!(turno(&m), None);
}

/// Con el programa vacío, la plantilla entra de una. Con algo, primero se
/// pregunta: no se pisa el trabajo de nadie, y además se deshace.
#[test]
fn una_plantilla_no_pisa_el_programa_sin_preguntar() {
    let mut m = mesa();
    m.hacer(Accion::Formulario { cual: 7 });
    m.hacer(Accion::UsarPlantilla { cual: Plantilla::Breve });
    assert_eq!((m.pregunta(), m.formulario()), (None, 0));
    assert_eq!(titulos(&m)[..2], ["Anuncios", "Himno por elegir"]);
    assert!(m.aviso().unwrap().deshace);

    m.hacer(Accion::VaciarPrograma);
    cartel(&mut m, "Lo mío");
    m.hacer(Accion::UsarPlantilla { cual: Plantilla::Cena });
    assert_eq!((m.pregunta(), titulos(&m)), (Some(Pregunta::Plantilla), vec!["Lo mío".to_owned()]));
    m.hacer(Accion::Cancelar);
    m.hacer(Accion::Confirmar);
    assert_eq!(titulos(&m), ["Lo mío"], "dijo que no");
    m.hacer(Accion::UsarPlantilla { cual: Plantilla::Cena });
    m.hacer(Accion::Confirmar);
    assert_eq!(m.programa, Plantilla::Cena.programa());
    m.hacer(Accion::Deshacer);
    assert_eq!(titulos(&m), ["Lo mío"]);
}

/// Con una sola pantalla y la proyección corrida, Esc contesta que no y nada
/// más: no le tapa el panel a quien está armando el programa.
#[test]
fn decir_que_no_a_una_plantilla_no_tapa_el_panel() {
    let mut m = sin_proyector();
    cartel(&mut m, "Lo mío");
    m.hacer(Accion::Presentar);
    mandar(&mut m, "jn316");
    m.hacer(Accion::Escape);
    assert!(!m.estado().superpuesta_visible());
    m.hacer(Accion::UsarPlantilla { cual: Plantilla::Breve });
    m.hacer(Accion::Escape);
    assert_eq!((m.pregunta(), m.estado().superpuesta_visible()), (None, false));
}

/// El segundo Enter de los nervios llega cuando el cuadro ya se cerró: no
/// manda lo que había quedado listo. El botón es otro gesto.
#[test]
fn un_enter_de_mas_al_cerrar_un_cuadro_no_manda() {
    let momento = || Accion::AgregarMomento { seccion: 0, nombre: "Oración".into(), quien: "".into(), minutos: None };
    let cartel = || Accion::AgregarAviso { seccion: 0, titulo: "Cena".into(), texto: "A las 18".into() };
    let cierran: [fn(&mut Mesa); 5] = [
        |m| m.listo_el_formulario(),
        |m| _ = m.hacer(Accion::AgregarSeccion { nombre: "Jóvenes".into() }),
        |m| _ = m.hacer(Accion::PegarCitas { texto: "sal 23".into(), seccion: None }),
        |m| {
            m.hacer(Accion::UsarPlantilla { cual: Plantilla::Breve });
            m.tic(m.ahora() + 150);
            m.hacer(Accion::Confirmar);
        },
        |m| {
            m.hacer(Accion::UsarPlantilla { cual: Plantilla::Breve });
            m.tic(m.ahora() + 600);
            m.hacer(Accion::Cancelar);
        },
    ];
    let cierran = cierran.into_iter().map(|f| Box::new(f) as Box<dyn Fn(&mut Mesa)>);
    let guardan =
        [momento(), cartel()].map(|a| Box::new(move |m: &mut Mesa| _ = m.hacer(a.clone())) as Box<dyn Fn(&mut Mesa)>);
    for (i, cerrar) in guardan.into_iter().chain(cierran).enumerate() {
        for otra in [Accion::Enter, Accion::Ya { cual: None }] {
            let mut m = con_momentos();
            m.tic(5_000);
            m.hacer(Accion::PrepararHimno { numero: 331 });
            m.hacer(Accion::Formulario { cual: 7 });
            cerrar(&mut m);
            for _ in 0..2 {
                m.tic(m.ahora() + 150);
                m.hacer(otra.clone());
                assert_eq!(ve(&m), "negro", "{i}: {otra:?} de más");
            }
            m.tic(m.ahora() + 300);
            m.hacer(otra.clone());
            assert_ne!(ve(&m), "negro", "{i}: {otra:?} pasado el apuro");
        }
    }
    // Con Esc, con el mouse o eligiendo otra cosa no hay nada que esperar.
    let mut m = mesa();
    m.hacer(Accion::Formulario { cual: 7 });
    m.hacer(momento());
    escribir(&mut m, "jn316");
    m.hacer(Accion::Enter);
    assert!(ve(&m).starts_with("Juan 3:16"));
    m.hacer(Accion::PrepararHimno { numero: 331 });
    m.hacer(Accion::Formulario { cual: 8 });
    m.hacer(Accion::Formulario { cual: 0 });
    m.hacer(Accion::Enter);
    assert!(ve(&m).contains("331"), "{}", ve(&m));
    escribir(&mut m, "jn316");
    m.hacer(Accion::Formulario { cual: 9 });
    m.hacer(momento());
    m.hacer(Accion::Mandar);
    assert!(ve(&m).starts_with("Juan 3:16"));
    m.hacer(Accion::Formulario { cual: 10 });
    m.hacer(momento());
    m.hacer(Accion::PrepararHimno { numero: 331 });
    m.hacer(Accion::Enter);
    assert!(ve(&m).contains("331"), "{}", ve(&m));
}

/// «Poner algo en su lugar» y el + de una sección valen para lo próximo. Si se
/// mandó otra cosa o el programa es otro, ya no: los números se repiten.
#[test]
fn lo_pedido_para_un_hueco_no_queda_esperando() {
    let otro = || {
        let mut p = Programa::default();
        for n in ["Bienvenida", "Oración", "Sermón"] {
            p.agregar(0, Cosa::momento(n, "", None).unwrap());
        }
        p
    };
    let pasan: [fn(&mut Mesa, Programa); 5] = [
        |m, _| mandar(m, "h331"),
        |m, p| m.abrir_programa(p, None),
        |m, _| {
            m.hacer(Accion::UsarPlantilla { cual: Plantilla::Breve });
            m.hacer(Accion::Confirmar);
        },
        |m, _| _ = m.hacer(Accion::Deshacer),
        |m, p| {
            m.hacer(Accion::VaciarPrograma);
            m.abrir_programa(p, None);
        },
    ];
    for (i, pasa) in pasan.into_iter().enumerate() {
        for seccion in [false, true] {
            let mut m = con_momentos();
            let id = m.programa.filas().nth(1).unwrap().id;
            m.hacer(if seccion { Accion::ComoAgregar { seccion: 1 } } else { Accion::LlenarMomento { id } });
            pasa(&mut m, otro());
            let antes = titulos(&m);
            escribir(&mut m, "jn316");
            m.hacer(Accion::Agregar { seccion: None });
            let mut queda = antes.clone();
            queda.push("Juan 3:16".into());
            assert_eq!(titulos(&m), queda, "{i}: reemplazó otra parte");
            assert!(m.programa.secciones.get(1).is_none_or(|s| s.filas.is_empty()), "{i}: fue a la sección de antes");
        }
    }
    // Con el + de otra sección se agregó algo: eso era lo próximo.
    let mut m = con_momentos();
    let id = m.programa.filas().nth(1).unwrap().id;
    m.hacer(Accion::LlenarMomento { id });
    m.hacer(Accion::AgregarPortada { seccion: 1 });
    let mut queda = titulos(&m);
    escribir(&mut m, "jn316");
    m.hacer(Accion::Agregar { seccion: Some(0) });
    queda.insert(4, "Juan 3:16".into());
    assert_eq!(titulos(&m), queda);

    let mut m = con_momentos();
    let id = m.programa.filas().nth(1).unwrap().id;
    m.hacer(Accion::LlenarMomento { id });
    assert!(aviso(&m).contains("Ctrl L") && aviso(&m).contains("Oración"), "{}", aviso(&m));
}

/// Lo que ve la iglesia no cambia al corregirlo, y eso se dice.
#[test]
fn corregir_lo_que_esta_en_vivo_dice_que_el_proyector_sigue_igual() {
    let corregir = |m: &mut Mesa, id, texto: &str| {
        m.hacer(Accion::Corregir { id, titulo: "Cena".into(), texto: texto.into(), minutos: None, hora: None });
        aviso(m).to_owned()
    };
    let mut m = mesa();
    m.hacer(Accion::AgregarAviso { seccion: 0, titulo: "Cena".into(), texto: "A las 18".into() });
    let id = m.programa.filas().next().unwrap().id;
    assert!(!corregir(&mut m, id, "A las 17").contains("proyector"));
    m.hacer(Accion::TocarFila { id });
    enter(&mut m);
    for texto in ["A las 19", "A las 20"] {
        let dice = corregir(&mut m, id, texto);
        assert!(dice.contains("proyector") && dice.contains("Enter"), "{texto}: {dice}");
        assert!(m.aviso().unwrap().deshace);
        assert_eq!(ve(&m), ": A las 17");
        assert_eq!(m.listo(), None, "un Enter de más lo mandaría");
    }
    assert!(!corregir(&mut m, id, "A las 17").contains("proyector"), "ya es lo mismo que se ve");
}

/// Deshacer un cambio del programa no hace perder por dónde va el culto.
#[test]
fn deshacer_en_medio_del_culto_no_vuelve_al_principio() {
    let mut m = con_momentos();
    let ids: Vec<u32> = m.programa.filas().map(|f| f.id).collect();
    m.hacer(Accion::Corregir { id: ids[3], titulo: "Dos".into(), texto: "Otro".into(), minutos: None, hora: None });
    for id in &ids[..3] {
        m.hacer(Accion::TocarFila { id: *id });
        enter(&mut m);
    }
    assert_eq!(m.ultimo(), Some(ids[2]));
    m.hacer(Accion::Deshacer);
    assert_eq!(m.ultimo(), Some(ids[2]), "volvió a donde iba cuando se corrigió");
    // Quitar la fila por la que iba, y traerla: va por ella otra vez.
    m.hacer(Accion::Quitar { id: ids[2] });
    assert_eq!(m.ultimo(), Some(ids[1]));
    m.hacer(Accion::Deshacer);
    assert_eq!(m.ultimo(), Some(ids[2]));
    // En otro programa esos números son otras filas: vale lo de aquel.
    m.hacer(Accion::UsarPlantilla { cual: Plantilla::Breve });
    m.hacer(Accion::Confirmar);
    m.hacer(Accion::TocarFila { id: ids[0] });
    assert_eq!(m.ultimo(), Some(ids[0]));
    m.hacer(Accion::Deshacer);
    assert_eq!(m.ultimo(), Some(ids[2]));
}

/// Rehacer trae lo deshecho, paso por paso, hasta que hay un cambio nuevo.
#[test]
fn lo_deshecho_se_rehace_hasta_el_proximo_cambio() {
    let mut m = mesa();
    for n in ["Uno", "Dos", "Tres"] {
        cartel(&mut m, n);
    }
    let todo = m.programa.clone();
    m.hacer(Accion::Rehacer);
    assert_eq!(m.programa, todo, "no había nada deshecho");
    for _ in 0..5 {
        m.hacer(Accion::Deshacer);
    }
    assert!(m.programa.is_empty());
    m.hacer(Accion::Rehacer);
    assert_eq!(titulos(&m), ["Uno"]);
    for _ in 0..5 {
        m.hacer(Accion::Rehacer);
    }
    assert_eq!(m.programa, todo);
    m.hacer(Accion::Deshacer);
    assert_eq!(titulos(&m), ["Uno", "Dos"]);
    cartel(&mut m, "Otro");
    m.hacer(Accion::Rehacer);
    assert_eq!(titulos(&m), ["Uno", "Dos", "Otro"], "no pisa el cambio nuevo");
    m.hacer(Accion::Deshacer);
    assert_eq!(titulos(&m), ["Uno", "Dos"]);

    // También otro programa, y cada uno sigue siendo el que era.
    let cual = m.cual_programa();
    m.hacer(Accion::UsarPlantilla { cual: Plantilla::Breve });
    m.hacer(Accion::Confirmar);
    let plantilla = m.cual_programa();
    m.hacer(Accion::Deshacer);
    assert_eq!(m.cual_programa(), cual);
    m.hacer(Accion::Rehacer);
    assert_eq!((m.cual_programa(), &m.programa), (plantilla, &Plantilla::Breve.programa()));
}

/// Lo que cambia en todos los programas cambia también en los deshechos.
#[test]
fn rehacer_no_trae_una_cancion_borrada_ni_pierde_lo_leido() {
    let mut m = mesa();
    cartel(&mut m, "Uno");
    escribir(&mut m, "sublime prueba");
    m.hacer(Accion::Agregar { seccion: None });
    assert_eq!(titulos(&m), ["Uno", "Sublime prueba"]);
    m.hacer(Accion::Deshacer);
    m.hacer(Accion::BorrarCancion { titulo: "Sublime prueba".into() });
    let mut leido = Programa::default();
    leido.agregar(0, Cosa::momento("Leído", "", None).unwrap());
    m.poner_programa(leido, None);
    m.hacer(Accion::Rehacer);
    assert_eq!(titulos(&m), ["Leído", "Uno"]);
}

#[test]
fn rehacer_trae_la_cancion_con_el_nombre_nuevo() {
    let mut m = mesa();
    escribir(&mut m, "sublime prueba");
    m.hacer(Accion::Agregar { seccion: None });
    m.hacer(Accion::Deshacer);
    m.guardar_cancion(Some("Sublime prueba".into()), "Otro nombre", "", "Una letra", false);
    m.hacer(Accion::Rehacer);
    assert_eq!(titulos(&m), ["Otro nombre"]);
}

/// En medio del culto, deshacer y rehacer no cambian por dónde va.
#[test]
fn rehacer_sigue_por_donde_iba() {
    let mut m = con_momentos();
    let ids: Vec<u32> = m.programa.filas().map(|f| f.id).collect();
    m.hacer(Accion::Quitar { id: ids[1] });
    m.hacer(Accion::Deshacer);
    for id in &ids[..3] {
        m.hacer(Accion::TocarFila { id: *id });
        enter(&mut m);
    }
    let antes = ve(&m);
    m.hacer(Accion::Rehacer);
    assert_eq!((m.ultimo(), ve(&m)), (Some(ids[2]), antes));
    // Va por la que se quita al rehacer: queda en la de antes, y sigue la otra.
    m.hacer(Accion::Deshacer);
    m.hacer(Accion::TocarFila { id: ids[1] });
    assert_eq!(m.ultimo(), Some(ids[1]));
    m.hacer(Accion::Rehacer);
    assert_eq!(m.ultimo(), Some(ids[0]));
    m.hacer(Accion::Deshacer);
    assert_eq!(m.ultimo(), Some(ids[1]));
}

/// Si lo que se deshace es la fila por la que va, sigue por el lugar que tenía.
#[test]
fn deshacer_la_fila_por_la_que_va_no_vuelve_al_principio() {
    let mut m = con_momentos();
    let ids: Vec<u32> = m.programa.filas().map(|f| f.id).collect();
    m.hacer(Accion::LlenarMomento { id: ids[2] });
    escribir(&mut m, "jn316");
    m.hacer(Accion::Agregar { seccion: None });
    let llena = m.programa.filas().nth(2).unwrap().id;
    m.hacer(Accion::TocarFila { id: llena });
    enter(&mut m);
    assert_eq!(m.ultimo(), Some(llena));
    m.hacer(Accion::Deshacer);
    assert_eq!(m.ultimo(), Some(ids[2]));
    sigue(&mut m);
    assert_eq!(m.listo().map(|l| l.cosa.titulo()).as_deref(), Some("Dos"));

    // Una que se agregó no estaba en ningún lado: sigue por la de antes.
    escribir(&mut m, "sal231");
    m.hacer(Accion::Agregar { seccion: None });
    let nueva = m.programa.filas().next_back().unwrap().id;
    m.hacer(Accion::TocarFila { id: nueva });
    enter(&mut m);
    m.hacer(Accion::Deshacer);
    assert_eq!(m.ultimo(), Some(ids[3]));
}

/// Rehacer lo que llenó un «por elegir» por el que se iba no lo da por pasado.
#[test]
fn rehacer_lo_que_llena_un_momento_no_lo_saltea() {
    let mut m = con_momentos();
    let ids: Vec<u32> = m.programa.filas().map(|f| f.id).collect();
    m.hacer(Accion::TocarFila { id: ids[1] });
    m.hacer(Accion::LlenarMomento { id: ids[2] });
    escribir(&mut m, "jn316");
    m.hacer(Accion::Agregar { seccion: None });
    m.hacer(Accion::Deshacer);
    m.hacer(Accion::TocarFila { id: ids[2] });
    m.hacer(Accion::Rehacer);
    assert_eq!(m.ultimo(), Some(ids[1]));
    sigue(&mut m);
    assert_eq!(m.listo().and_then(|l| l.fila), m.programa.filas().nth(2).map(|f| f.id));
}

/// La fila que vuelve sigue siendo la que está en vivo.
#[test]
fn la_fila_en_vivo_que_vuelve_sigue_marcada() {
    let mut m = con_momentos();
    let id = m.programa.filas().last().unwrap().id;
    m.hacer(Accion::TocarFila { id });
    enter(&mut m);
    let fila = |m: &Mesa| m.vivo().and_then(|v| v.fila);
    assert_eq!(fila(&m), Some(id));
    m.hacer(Accion::Deshacer);
    assert_eq!(fila(&m), None);
    m.hacer(Accion::Rehacer);
    assert_eq!(fila(&m), Some(id));
    m.hacer(Accion::Quitar { id });
    assert_eq!(fila(&m), None);
    m.hacer(Accion::Deshacer);
    assert_eq!(fila(&m), Some(id));
}

#[test]
fn los_turnos_puestos_mientras_se_busca_no_se_pierden() {
    let mut m = mesa();
    escribir(&mut m, "sal 23:1-3");
    m.hacer(Accion::Agregar { seccion: Some(0) });
    let id = m.programa.filas().next().unwrap().id;
    for pedido in [Some(id), None] {
        m.hacer(Accion::TocarFila { id });
        escribir(&mut m, "amor");
        m.hacer(Accion::PorTurnos { id: pedido });
        m.hacer(Accion::Escape);
        enter(&mut m);
        assert_eq!(turno(&m).unwrap().0, "Lector", "volvió sin turnos");
        m.hacer(Accion::PorTurnos { id: Some(id) });
    }
    // Lo que se dejó listo antes y no es de esa fila, igual que estaba.
    m.hacer(Accion::PrepararHimno { numero: 331 });
    escribir(&mut m, "jn 3:16-18");
    m.hacer(Accion::PorTurnos { id: None });
    m.hacer(Accion::Escape);
    assert_eq!(m.listo().unwrap().cosa.titulo(), "331. Firmes inventados");
}

#[test]
fn ctrl_l_dos_veces_sobre_un_hueco_lo_agrega_una_vez() {
    let mut m = con_momentos();
    let id = m.programa.filas().nth(1).unwrap().id;
    m.hacer(Accion::LlenarMomento { id });
    escribir(&mut m, "jn316");
    for _ in 0..3 {
        m.hacer(Accion::Agregar { seccion: None });
        assert_eq!(titulos(&m), ["Uno", "Juan 3:16", "Sermón", "Dos"]);
    }
    assert!(aviso(&m).contains("ya está"), "{}", aviso(&m));
    // Otra vez a propósito, en otra sección o más tarde, sí.
    m.hacer(Accion::Agregar { seccion: Some(1) });
    escribir(&mut m, "h331");
    m.hacer(Accion::Agregar { seccion: Some(0) });
    escribir(&mut m, "jn316");
    m.hacer(Accion::Agregar { seccion: Some(0) });
    assert_eq!(titulos(&m), ["Uno", "Juan 3:16", "Sermón", "Dos", "331. Firmes inventados", "Juan 3:16", "Juan 3:16"]);
}

#[test]
fn los_avisos_del_programa_nombran_el_libro_como_la_fila() {
    let mut m = con_momentos();
    m.biblia_leida(Ok(Arc::new(Biblia::incluida("kjv").unwrap())));
    let id = m.programa.filas().nth(1).unwrap().id;
    m.hacer(Accion::LlenarMomento { id });
    escribir(&mut m, "psalms 23");
    m.hacer(Accion::Agregar { seccion: None });
    assert!(aviso(&m).starts_with("Psalms 23"), "{}", aviso(&m));
    let id = m.programa.filas().nth(1).unwrap().id;
    m.hacer(Accion::PorTurnos { id: Some(id) });
    assert!(aviso(&m).contains("«Psalms 23»"), "{}", aviso(&m));
}

/// Con la primera ya movida, la segunda «Oración» no es un clic de más.
#[test]
fn el_mismo_momento_entra_de_nuevo_si_el_anterior_se_movio() {
    let mut m = con_momentos();
    let ofrenda = || Accion::AgregarMomento { seccion: 0, nombre: "Ofrenda".into(), quien: "".into(), minutos: None };
    m.hacer(ofrenda());
    let (primera, id) = (m.programa.filas().next().unwrap().id, m.programa.filas().last().unwrap().id);
    m.hacer(Accion::Mover { id, seccion: 0, antes_de: Some(primera) });
    m.hacer(ofrenda());
    assert_eq!(titulos(&m).iter().filter(|t| *t == "Ofrenda").count(), 2, "{}", aviso(&m));
}
