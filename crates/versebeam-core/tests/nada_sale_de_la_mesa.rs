//! La promesa, contra la mesa: 100.000 secuencias al azar de todo lo que el
//! operador y la computadora pueden hacer. Lo que ve la iglesia cambia solo con
//! un gesto de mandar, avanzar, negro o volver; y sale lo que estaba listo.

mod comun;

use comun::Azar;
use std::sync::Arc;
use versebeam_core::cancion::Cancion;
use versebeam_core::estado::{Estado, Iglesia, Propio};
use versebeam_core::himnario::{Archivo, Himnario};
use versebeam_core::maqueta::Medidor;
use versebeam_core::mesa::{Accion, Hoja, Mesa, Tocado, Visible};
use versebeam_core::plantilla::Plantilla;
use versebeam_core::programa::{Clase, Cosa, Medio, Programa};
use versebeam_core::{Biblia, estado::Cuadro};

const SECUENCIAS: usize = 100_000;
const HILOS: usize = 4;

#[derive(Clone, Debug, PartialEq)]
enum Visto {
    Nada,
    Negro,
    Texto(String, String),
    /// Qué se envió y en qué página va. Correr o no correr no cambia qué es.
    Medio(u64, usize),
}

fn visto(m: &Mesa) -> Visto {
    match m.visible() {
        Visible::Nada => Visto::Nada,
        Visible::Negro => Visto::Negro,
        Visible::Medio(r) => Visto::Medio(r.envio, r.pagina),
        Visible::Texto(c) => {
            assert_ne!(*c, Cuadro::Negro);
            let (t, c) = c.contenido().unwrap();
            Visto::Texto(t, c)
        }
    }
}

/// ¿Puede cambiar lo que ve la iglesia? Sin `_`: una acción nueva no compila
/// hasta que se decide acá.
fn puede_cambiar(a: &Accion) -> bool {
    match a {
        Accion::Enter
        | Accion::Mandar
        | Accion::Ya { .. }
        // Con el himno en vivo y su música sonando: la letra va a donde va ella.
        | Accion::SeguirMusica { .. }
        | Accion::Paso { .. }
        | Accion::Apagar
        | Accion::Volver
        | Accion::Escape
        | Accion::Presentar
        | Accion::Confirmar
        // Con otra letra, un versículo largo puede partirse en otro lugar.
        | Accion::Letra { .. }
        // Otra pantalla: la proyección cambia de lugar, en negro.
        | Accion::ElegirPantalla { .. } => true,
        Accion::Escribir { .. }
        | Accion::Marcar { .. }
        | Accion::ElegirHallado { .. }
        | Accion::Cancelar
        | Accion::Cerrar
        | Accion::Extender
        | Accion::TocarFila { .. }
        | Accion::EnterEnFila { .. }
        | Accion::DelPrograma { .. }
        | Accion::Empezar { .. }
        | Accion::Clic { .. }
        | Accion::TocarEstrofa { .. }
        | Accion::PrepararPortada
        | Accion::PrepararCancion { .. }
        | Accion::PrepararHimno { .. }
        | Accion::PrepararMostrado { .. }
        | Accion::LoDeAntes
        | Accion::Agregar { .. }
        | Accion::AgregarHallado { .. }
        | Accion::AgregarAviso { .. }
        | Accion::AgregarCuenta { .. }
        | Accion::AgregarPortada { .. }
        | Accion::AgregarMomento { .. }
        | Accion::LlenarMomento { .. }
        | Accion::PorTurnos { .. }
        | Accion::UsarPlantilla { .. }
        | Accion::Corregir { .. }
        | Accion::PegarCitas { .. }
        | Accion::Quitar { .. }
        | Accion::Mover { .. }
        | Accion::Correr { .. }
        | Accion::Deshacer
        | Accion::Rehacer
        | Accion::VaciarPrograma
        | Accion::NombrarSeccion { .. }
        | Accion::AgregarSeccion { .. }
        | Accion::QuitarSeccion { .. }
        | Accion::MoverSeccion { .. }
        | Accion::Capitulo { .. }
        | Accion::VerCanciones
        | Accion::Ver { .. }
        | Accion::AbrirCapitulo { .. }
        | Accion::AbrirCancion { .. }
        | Accion::GuardarCancion { .. }
        | Accion::BorrarCancion { .. }
        | Accion::Formulario { .. }
        | Accion::OtroFondo
        | Accion::ElegirFondo { .. }
        | Accion::Doble
        | Accion::Intercambiar
        | Accion::QuitarSegunda
        | Accion::MarcarFrase
        | Accion::Resaltar { .. }
        | Accion::QuitarMarca
        | Accion::Pausa
        | Accion::Ir { .. }
        | Accion::Volumen { .. }
        | Accion::PausaMusica
        | Accion::IrMusica { .. }
        | Accion::PararMusica
        | Accion::VolumenMusica { .. }
        | Accion::MusicaDeHimno { .. }
        | Accion::VideoDeHimno { .. }
        | Accion::ConMusica { .. }
        | Accion::ComoAgregar { .. } => false,
    }
}

const CONSULTAS: [&str; 19] = [
    "jn316",
    "sal 23",
    "1co13:4-7",
    "Juan 3:16-18",
    "ap 22:21",
    "xyz",
    "",
    ".",
    "b",
    "h1",
    "2",
    "santo",
    "digno de",
    "video",
    "corintios 13",
    "est 8:9",
    "portada",
    "himno 1",
    "grato es decir",
];

fn cancion(t: &str, l: &str) -> Arc<Cancion> {
    Arc::new(Cancion::new(t, "Anónimo", l, true).unwrap())
}

/// `listas`: las de encontrados que se vieron. A veces se toca una que ya cambió.
fn accion(r: &mut Azar, listas: &[(u64, Vec<Cosa>)]) -> Accion {
    let (lista, largo) = listas.iter().rev().nth(r.hasta(3)).map_or((0, 0), |(n, l)| (*n, l.len()));
    let id = r.hasta(12) as u32;
    let paso = if r.hasta(3) == 0 { -1 } else { 1 };
    let seccion = r.hasta(3);
    let segundos = *r.de(&[0.0, 5.0, 1e9, -3.0, f64::NAN]);
    let titulo = (*r.de(&["Santo", "Canta", "Otra"])).to_owned();
    // Lo que más se usa, más veces.
    match r.hasta(77) {
        0..=9 => Accion::Escribir { texto: (*r.de(&CONSULTAS)).into() },
        10..=17 => Accion::Enter,
        18 => Accion::Mandar,
        19 => Accion::Ya { cual: (r.hasta(4) > 0 && largo > 0).then(|| Tocado(lista, r.hasta(largo + 1))) },
        20..=23 => Accion::Paso { paso },
        24 | 25 => Accion::Apagar,
        26 | 27 => Accion::Volver,
        28 | 29 => Accion::Escape,
        30 => Accion::Presentar,
        31 => Accion::Confirmar,
        32 => Accion::Cancelar,
        33 => Accion::Cerrar,
        34 => Accion::Extender,
        35 => Accion::ElegirPantalla { id: 1 + r.hasta(3) as u32 },
        36 => Accion::TocarFila { id },
        37 => Accion::EnterEnFila { id },
        38..=40 => Accion::DelPrograma { paso },
        41 => Accion::Empezar { paso },
        42 => Accion::Clic { versiculo: r.hasta(30) as u16, extender: r.hasta(2) == 0 },
        43 => Accion::TocarEstrofa { estrofa: r.hasta(4) },
        44 => Accion::PrepararPortada,
        45 => Accion::PrepararCancion { titulo, estrofa: r.hasta(4) },
        46 => Accion::PrepararHimno { numero: *r.de(&[1, 2, 3, 61, 302]) },
        47 => Accion::PrepararMostrado { cual: r.hasta(4) },
        48 => Accion::LoDeAntes,
        49 if seccion == 0 => Accion::ComoAgregar { seccion },
        49 => Accion::Agregar { seccion: Some(seccion).filter(|s| *s > 0) },
        50 => Accion::AgregarHallado { cual: Tocado(lista, r.hasta(4)), seccion: None },
        51 => match r.hasta(7) {
            0 => Accion::AgregarAviso { seccion, titulo: "Bienvenida".into(), texto: "Feliz sábado".into() },
            1 => Accion::AgregarCuenta { seccion, titulo: String::new(), minutos: Some(1), hora: None },
            2 => Accion::AgregarPortada { seccion },
            3 => Accion::AgregarMomento { seccion, nombre: "Oración".into(), quien: titulo, minutos: Some(3) },
            4 => Accion::LlenarMomento { id },
            5 => Accion::PorTurnos { id: Some(id).filter(|i| i % 2 == 0) },
            _ => Accion::Corregir { id, titulo, texto: "Otro texto".into(), minutos: None, hora: Some(600) },
        },
        52 => Accion::PegarCitas { texto: "Santo\nJuan 3:16\nCanta".into(), seccion: None },
        53 => Accion::Quitar { id },
        54 => Accion::Mover { id, seccion, antes_de: Some(r.hasta(12) as u32) },
        55 => Accion::Correr { id, paso },
        56 => [Accion::Deshacer, Accion::Rehacer][r.hasta(2)].clone(),
        57 => match r.hasta(6) {
            0 => Accion::VaciarPrograma,
            1 => Accion::NombrarSeccion { seccion, nombre: titulo, hora: "9:00".into() },
            2 => Accion::AgregarSeccion { nombre: titulo },
            3 => Accion::QuitarSeccion { seccion },
            4 => Accion::UsarPlantilla { cual: *r.de(&Plantilla::TODAS) },
            _ => Accion::MoverSeccion { seccion, paso },
        },
        58 => Accion::Capitulo { paso },
        59 => match r.hasta(3) {
            0 => Accion::VerCanciones,
            1 => Accion::Ver { que: *r.de(&[Hoja::Inicio, Hoja::Biblia, Hoja::Libros, Hoja::Himnos, Hoja::Canciones]) },
            _ => Accion::AbrirCapitulo { libro: *r.de(&[18, 42, 70]), capitulo: *r.de(&[0, 3, 14]) },
        },
        60 => Accion::AbrirCancion { titulo },
        61 => Accion::GuardarCancion {
            antes: (r.hasta(3) > 0).then(|| titulo.clone()),
            titulo,
            autor: String::new(),
            letra: (*r.de(&["Una\n\ndos", "", "Canta\n\nCoro\nGloria"])).into(),
            pie: true,
        },
        62 => Accion::BorrarCancion { titulo },
        63 => Accion::Formulario { cual: u32::from(r.hasta(4) == 0) },
        64 => Accion::OtroFondo,
        65 => Accion::ElegirFondo { fondo: (*r.de(&["lamina", "oscuro", "claro", "propio", "zzz"])).into() },
        66 => Accion::Letra { paso },
        67 => (r.de(&[Accion::Doble, Accion::Intercambiar, Accion::QuitarSegunda])).clone(),
        68 => (r.de(&[Accion::MarcarFrase, Accion::QuitarMarca, Accion::Resaltar { desde: 0, hasta: 2 }])).clone(),
        69 | 70 => Accion::Pausa,
        71 => {
            (r.de(&[Accion::Ir { segundos }, Accion::IrMusica { segundos }, Accion::Volumen { volumen: 200 }])).clone()
        }
        72 => (r.de(&[Accion::PausaMusica, Accion::PararMusica, Accion::VolumenMusica { volumen: 3 }])).clone(),
        73 => Accion::ConMusica { si: r.hasta(4) > 0 },
        74 => Accion::SeguirMusica { si: r.hasta(4) > 0 },
        75 => Accion::VideoDeHimno { numero: r.hasta(4) as u16 },
        _ => Accion::MusicaDeHimno { numero: *r.de(&[1, 2, 3, 61, 302]) },
    }
}

/// Lo que llega sin que el operador haga nada. Solo puede dejar en negro.
fn solo(m: &mut Mesa, r: &mut Azar, otra: &Arc<Biblia>, h: &Himnario) -> &'static str {
    let envio = m.rodando().map_or(1, |x| x.envio) + r.n() % 2;
    match r.hasta(18) {
        12..=17 => {
            if let Some(envio) = m.musica.as_ref().map(|x| x.envio) {
                m.avance(envio, *r.de(&[3.0, 12.0, 45.0, 90.0, 170.0, f64::NAN]), 200.0);
            }
            "música"
        }
        0 | 1 => {
            m.pantallas(comun::pantallas(r));
            "pantallas"
        }
        2 => {
            let b = if r.hasta(3) == 0 { Err("Línea 1: dañado.".into()) } else { Ok(otra.clone()) };
            if r.hasta(2) == 0 {
                m.biblia_leida(b)
            } else {
                m.segunda_leida(b)
            }
            "biblia"
        }
        3 | 4 => {
            m.oido(r.de(&["juan capitulo tres versiculo dieciseis", "salmo veintitres versiculo dos", "hola"]));
            "voz"
        }
        5 => {
            m.avance(envio, *r.de(&[1.0, -1.0, f64::NAN]), 60.0);
            if m.musica.as_ref().is_some_and(|x| x.envio == envio) { "música" } else { "avance" }
        }
        6 => {
            m.termino(envio);
            "terminó"
        }
        7 => {
            m.fallo(envio);
            "falló"
        }
        8 => {
            m.poner_himnario(if r.hasta(3) == 0 { Himnario::default() } else { h.clone() });
            "himnario"
        }
        9 => {
            m.sumar_canciones(vec![cancion("Santo", r.de(&["Santo, santo\n\nDigno de gloria", "Otra letra"]))]);
            "canciones"
        }
        10 => {
            m.abrir_programa(Programa::default(), None);
            "programa"
        }
        _ => {
            m.fondo_propio(*r.de(&[None, Some(Propio::Color([1, 2, 3])), Some(Propio::Foto(7))]));
            m.poner_novedad(Some("9.9.9".into()));
            m.guardar_iglesia(Iglesia { nombre: "Betania".into(), ciudad: String::new() });
            "ajustes"
        }
    }
}

fn mesa(e: Estado, h: &Himnario) -> Mesa {
    let mut m = Mesa::new(e);
    m.poner_himnario(h.clone());
    m.sumar_canciones(vec![
        cancion("Santo", "Santo, santo\n\nCoro\nDigno de gloria"),
        cancion("Canta", "Canta\n\ncanta"),
    ]);
    let medio = |clase, t: &str| Medio { clase, titulo: t.into(), ruta: format!("/{t}"), segundos: Some(30) };
    m.biblioteca = vec![medio(Clase::Video, "video uno"), medio(Clase::Pdf, "video en pdf")];
    m.agregar_medios(
        vec![medio(Clase::Video, "video uno"), medio(Clase::Audio, "llamado"), medio(Clase::Imagen, "foto")],
        Some(0),
    );
    m.agregar_medios(vec![medio(Clase::Pdf, "video en pdf")], Some(1));
    m.paginas("/video en pdf", 3);
    m
}

#[test]
fn nada_sale_sin_que_lo_manden() {
    let biblia = Arc::new(Biblia::rv1909());
    let texto = "#nombre: Otra\nJuan 3:16\tDe la otra.\nSalmos 23:1\tDe la otra, el salmo.\n";
    let otra = Arc::new(Biblia::leer_texto(texto).unwrap());
    let archivo = |n: &str, l: Option<&str>| Archivo {
        nombre: n.into(),
        ruta: n.into(),
        letra: l.map(|l| l.as_bytes().to_vec()),
        video: false,
    };
    let (h, _) = Himnario::de_archivos(vec![
        archivo("1 - Himno santo", Some("Uno\n\ndos\n\ntres")),
        archivo("1", None),
        archivo("2", None),
    ]);
    std::thread::scope(|s| {
        for hilo in 0..HILOS {
            let (biblia, otra, h) = (&biblia, &otra, &h);
            s.spawn(move || probar(hilo, biblia, otra, h));
        }
    });
}

fn probar(hilo: usize, biblia: &Arc<Biblia>, otra: &Arc<Biblia>, h: &Himnario) {
    let mut medidor = Medidor::default();
    let (mut envios, mut medios, mut cantadas, mut tocadas) = (0, 0, 0, 0);
    for n in (hilo..SECUENCIAS).step_by(HILOS) {
        let mut r = Azar(0x9E37_79B9_7F4A_7C15 ^ (n as u64 + 1).wrapping_mul(0x2545_F491));
        let mut m = mesa(Estado::con_medidor(biblia.clone(), medidor), h);
        let mut historia: Vec<String> = Vec::new();
        let mut listas: Vec<(u64, Vec<Cosa>)> = Vec::new();
        // La mayoría empieza con el proyector puesto, como un sábado.
        while !m.estado().hay_proyector() && r.hasta(8) > 0 {
            m.pantallas(comun::pantallas(&mut r));
        }
        for _ in 0..25 {
            let antes = visto(&m);
            m.tic(m.ahora() + *r.de(&[0, 100, 700, 700, 5000]));
            assert_eq!(visto(&m), antes, "el reloj cambió algo: {historia:?}");
            if r.hasta(5) == 0 {
                let himno = m.vivo().filter(|v| matches!(v.cosa, Cosa::Himno { .. })).map(|v| v.cosa.clone());
                let que = solo(&mut m, &mut r, otra, h);
                historia.push(que.into());
                let ahora = visto(&m);
                // La música de un himno lleva su letra: solo la suya, y nunca saca el negro.
                if que == "música" && ahora != antes {
                    let suena = m.musica.as_ref().and_then(|x| x.himno);
                    assert!(
                        matches!((&antes, &ahora), (Visto::Texto(..), Visto::Texto(..))),
                        "secuencia {n}: {historia:?}"
                    );
                    assert!(
                        matches!(&himno, Some(Cosa::Himno { numero, .. }) if suena == Some(*numero))
                            && m.vivo().map(|v| &v.cosa) == himno.as_ref(),
                        "secuencia {n}: {historia:?}"
                    );
                    cantadas += 1;
                    continue;
                }
                assert!(
                    ahora == antes || matches!(ahora, Visto::Negro | Visto::Nada),
                    "secuencia {n}: «{que}» mostró {ahora:?} en lugar de {antes:?}\n{historia:?}"
                );
                continue;
            }
            let encontrados: Vec<Cosa> = m.hallados().iter().map(|h| h.cosa.clone()).collect();
            if !encontrados.is_empty() {
                listas.retain(|(n, _)| *n != m.lista());
                listas.push((m.lista(), encontrados));
            }
            let a = accion(&mut r, &listas);
            let listo = m.listo().cloned();
            let mandados = m.mostrados().last().cloned();
            m.hacer(a.clone());
            historia.push(format!("{a:?}"));
            let ahora = visto(&m);
            let donde = || format!("secuencia {n}: {a:?} pasó de {antes:?} a {ahora:?}\n{historia:?}");
            assert!(ahora == antes || puede_cambiar(&a), "{}", donde());
            let muestra = !matches!(ahora, Visto::Negro | Visto::Nada) && ahora != antes;
            match a {
                Accion::Apagar | Accion::Confirmar | Accion::Presentar | Accion::ElegirPantalla { .. } => {
                    assert!(!muestra, "{}", donde());
                }
                // Lo que sale con Enter es lo que estaba listo, y nada más.
                Accion::Enter | Accion::Mandar if muestra => {
                    let l = listo.unwrap_or_else(|| panic!("no había nada listo. {}", donde()));
                    assert_eq!(m.vivo().map(|v| &v.cosa), Some(&l.cosa), "{}", donde());
                    if let Cosa::Pasaje(p) = &l.cosa {
                        assert!(matches!(&ahora, Visto::Texto(_, c) if *c == p.cita(p.desde)), "{}", donde());
                    }
                    envios += 1;
                    medios += usize::from(matches!(ahora, Visto::Medio(..)));
                }
                // Buscado y mandado en un solo gesto. Lo que se tocó, no lo que
                // hay ahora en ese lugar.
                Accion::Ya { cual } if muestra => {
                    if let Some(Tocado(lista, lugar)) = cual {
                        let tocada = listas.iter().find(|(n, _)| *n == lista).and_then(|(_, l)| l.get(lugar));
                        assert_eq!(m.vivo().map(|v| &v.cosa), tocada, "{}", donde());
                        tocadas += 1;
                    }
                    envios += 1;
                    medios += usize::from(matches!(ahora, Visto::Medio(..)));
                }
                // En negro, avanzar no muestra nada.
                Accion::Paso { .. } | Accion::SeguirMusica { .. } => {
                    assert!(!muestra || antes != Visto::Negro, "{}", donde())
                }
                // Con proyector, Esc solo apaga. Con una sola pantalla, corre la proyección.
                Accion::Escape => assert!(!muestra || antes == Visto::Nada, "{}", donde()),
                Accion::Volver => assert_eq!(m.mostrados().last(), mandados.as_ref(), "{}", donde()),
                _ => {}
            }
            // «En vivo» solo con algo que la iglesia ve.
            assert!(!m.al_aire() || m.vivo().is_some(), "{}", donde());
        }
        medidor = m.soltar_medidor();
    }
    // Si casi nada saliera, la prueba no probaría nada.
    assert!(envios > SECUENCIAS / HILOS / 2 && medios > 500, "salieron {envios}, {medios} de ellos medios");
    assert!(tocadas > 100, "de lo encontrado salieron {tocadas}");
    assert!(cantadas > 100, "la música pasó {cantadas} estrofas");
}
