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
    let archivo = |n: &str, letra| Archivo { nombre: n.into(), ruta: format!("{n}.x"), letra };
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
    m.hacer(Accion::Formulario { abierto: true });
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
