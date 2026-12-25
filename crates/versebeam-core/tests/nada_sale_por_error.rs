//! al proyector no llega nada que el operador no haya mandado.
//! 100.000 secuencias aleatorias de mensajes, con cambios de pantallas,
//! errores y cambios de Biblia. La portada sale solo con F6. El aviso de una
//! versión nueva nunca aparece ni se busca ni se instala mientras se presenta.

mod comun;
#[path = "comun/puede_cambiar.rs"]
mod permiso;

use comun::Azar;
use permiso::puede_cambiar;
use std::sync::Arc;
use versebeam_core::{
    Biblia,
    cancion::Cancion,
    cita::{self, Lectura},
    estado::{Cuadro, Efecto, Estado, Fondo, Hoja, Iglesia, Mensaje, Propio},
    maqueta::Medidor,
};

const SECUENCIAS: u64 = 100_000;

#[derive(Clone, Debug, PartialEq)]
enum Visto {
    Nada,
    Negro,
    Texto(String, String),
    Portada(Iglesia),
}

fn visto(e: &Estado) -> Visto {
    match e.visible() {
        None => Visto::Nada,
        Some(Cuadro::Negro) => Visto::Negro,
        Some(Cuadro::Portada(i)) => Visto::Portada(i.clone()),
        Some(c) => {
            let (t, cita) = c.contenido().unwrap();
            Visto::Texto(t, cita)
        }
    }
}

const CONSULTAS: [&str; 26] = [
    "santo",
    "digno de",
    "jn316",
    "sal 23",
    "1co13:4-7",
    "Juan 3:16-18",
    "judas 5",
    "gn11",
    "ap 22:21",
    "sal23",
    "est 8:9",
    "sal 119",
    "juan 22",
    "xyz",
    "3:16",
    "",
    ".",
    "b",
    "B",
    "jn",
    "jn3",
    "corintios 13",
    "jn 3:16 al 18",
    "1 de juan 4",
    "ab",
    "job 39:30",
];

const PROPIOS: [Option<Propio>; 3] = [None, Some(Propio::Color([200, 180, 90])), Some(Propio::Foto(7))];

/// Canciones de prueba; la segunda «Santo» es la primera, corregida.
fn canciones() -> [Arc<Cancion>; 4] {
    let letras = ["Santo, santo\nes el Señor\n\nCoro\nDigno de gloria", "Santo\n\nsea tu nombre", "Canta\n\ncanta"];
    let muchos = ["Aleluya, aleluya"; 24].join("\n");
    [("Santo", letras[0]), ("Santo", letras[1]), ("Canta", letras[2]), ("Aleluya", &muchos)]
        .map(|(t, l)| Arc::new(Cancion::new(t, "Anónimo", l, true).unwrap()))
}

fn mensaje(r: &mut Azar, otras: &[Arc<Biblia>]) -> Mensaje {
    fn mensaje_de_canciones(r: &mut Azar) -> Mensaje {
        let hay = canciones();
        let titulo = r.de(&["Santo", "Canta", "Aleluya", "Otra"]).to_string();
        match r.hasta(10) {
            0 | 1 => Mensaje::PrepararCancion { titulo, estrofa: r.hasta(4) },
            2 => Mensaje::Canciones(vec![r.de(&hay).clone()]),
            3 => Mensaje::VerCanciones,
            4 => Mensaje::AbrirHoja(*r.de(&[Hoja::Biblia, Hoja::Canciones, Hoja::Cancion])),
            5 => Mensaje::EditarCancion(r.hasta(3) > 0),
            6 => Mensaje::GuardarCancion { antes: (r.hasta(3) > 0).then_some(titulo), cancion: r.de(&hay).clone() },
            7 => Mensaje::BorrarCancion(titulo),
            8 => Mensaje::TocarLista(r.hasta(5)),
            _ => Mensaje::PegarLista("Santo\nJuan 3:16\nCanta".into()),
        }
    }
    match r.hasta(38) {
        34..=37 => mensaje_de_canciones(r),
        0..=4 => {
            let base = *r.de(&CONSULTAS);
            Mensaje::Escribir(if r.hasta(4) == 0 { format!("{base}{}", r.hasta(100)) } else { base.to_owned() })
        }
        5..=7 => Mensaje::Enter,
        8 => Mensaje::Siguiente,
        9 => Mensaje::Anterior,
        10 => Mensaje::Escape,
        11 => Mensaje::Negro,
        12 => Mensaje::Letra(if r.hasta(2) == 0 { 1 } else { -1 }),
        13 => Mensaje::Fondo,
        14 => Mensaje::Presentar,
        15 => Mensaje::Clic { versiculo: r.hasta(40) as u16, extender: r.hasta(2) == 0 },
        16 => Mensaje::ElegirOpcion(r.hasta(3)),
        17 => Mensaje::Pantallas(comun::pantallas(r)),
        18 => match r.hasta(4) {
            0 => Mensaje::BibliaLeida(Err("Línea 1: dañado.".into())),
            _ => Mensaje::BibliaLeida(Ok(r.de(otras).clone())),
        },
        19 => r
            .de(&[Mensaje::Confirmar, Mensaje::Cancelar, Mensaje::Cerrar, Mensaje::Extender, Mensaje::CambiarBiblia])
            .clone(),
        20 => Mensaje::ElegirPantalla(1 + r.hasta(3) as u32),
        21 => Mensaje::Portada,
        22 => match r.hasta(3) {
            0 => Mensaje::EditarIglesia,
            1 => Mensaje::GuardarIglesia(Iglesia::default()),
            _ => Mensaje::GuardarIglesia(Iglesia {
                nombre: r.de(&["Iglesia Central", "Betania", " "]).to_string(),
                ciudad: r.de(&["Tegucigalpa", ""]).to_string(),
            }),
        },
        23 => match r.hasta(5) {
            4 => Mensaje::NovedadBajada,
            0 => Mensaje::BuscarNovedades,
            1 => Mensaje::Novedad(Some("0.3.0".into())),
            2 => Mensaje::Novedad(None),
            _ => Mensaje::Actualizar,
        },
        24 => Mensaje::ElegirFondo(*r.de(&Fondo::TODOS)),
        26 => Mensaje::FondoPropio(*r.de(&PROPIOS)),
        27 => Mensaje::ElegirFondo(Fondo::Propio(Propio::Foto(r.n() % 3))),
        30 => r
            .de(&[
                Mensaje::Volver,
                Mensaje::Anotar,
                Mensaje::DeLaLista(1),
                Mensaje::DeLaLista(-1),
                Mensaje::QuitarDeLista(0),
                Mensaje::VaciarLista,
                Mensaje::DeshacerLista,
                Mensaje::PegarLista("Juan 3:16\nSalmos 23:1; Romanos 8:28".into()),
                Mensaje::Marcar(1),
                Mensaje::AbrirSegunda,
                Mensaje::Preparar(cita::Pasaje::versiculo(42, 3, 16)),
            ])
            .clone(),
        31 => Mensaje::Oido(r.de(&["juan tres dieciséis", "versículo cinco", "salmo cien", "buenos días"]).to_string()),
        32 => match r.hasta(5) {
            0 => Mensaje::SegundaLeida(Ok(r.de(otras).clone())),
            1 => Mensaje::QuitarSegunda,
            2 => Mensaje::Intercambiar,
            _ => Mensaje::Doble,
        },
        33 => match r.hasta(3) {
            0 => Mensaje::MarcarFrase,
            1 => Mensaje::Resaltar(None),
            _ => Mensaje::Resaltar(Some((r.hasta(12), r.hasta(12)))),
        },
        25 => Mensaje::Capitulo(if r.hasta(2) == 0 { 1 } else { -1 }),
        _ => Mensaje::Tic(r.n() % 100_000),
    }
}

/// El texto es parte de una estrofa de alguna canción y debajo va su título.
fn es_canto(texto: &str, titulo: &str) -> bool {
    canciones()
        .iter()
        .filter(|c| c.titulo() == titulo)
        .any(|c| c.estrofas().iter().any(|e| e.renglones.join(" ").contains(texto)))
}

/// El texto es parte de un versículo real y la cita es la suya.
fn es_versiculo(texto: &str, cita_txt: &str, biblias: &[Arc<Biblia>]) -> bool {
    biblias.iter().any(|b| match cita::leer(cita_txt, b) {
        Lectura::Pasaje(p) => b.versiculo(p.libro, p.capitulo, p.desde).is_some_and(|v| v.contains(texto)),
        _ => false,
    })
}

#[test]
fn nada_sale_sin_que_el_operador_lo_mande() {
    let rv = Arc::new(Biblia::rv1909());
    let otra = Arc::new(
        Biblia::leer_texto(
            "#nombre: Prueba\nJuan 3:16\tTexto de otra versión.\nJuan 3:17\tSigue.\nSalmos 23:1\tOtro salmo.\n",
        )
        .unwrap(),
    );
    let biblias = vec![rv.clone(), otra];
    let hilos = std::thread::available_parallelism().map_or(4, |n| n.get()) as u64;
    let resultados: Vec<(u64, u64, u64, Vec<String>)> = std::thread::scope(|s| {
        (0..hilos)
            .map(|h| {
                let (rv, biblias) = (rv.clone(), &biblias);
                s.spawn(move || {
                    let mut medidor = Medidor::default();
                    let (mut pasos, mut mostrados, mut cambios_pantalla) = (0u64, 0u64, 0u64);
                    let mut fallas = Vec::new();
                    'secuencias: for semilla in (h..SECUENCIAS).step_by(hilos as usize) {
                        let mut r = Azar(semilla.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
                        let mut e = Estado::con_medidor(rv.clone(), medidor);
                        e.actualizar(Mensaje::Pantallas(comun::pantallas(&mut r)));
                        e.actualizar(Mensaje::Canciones(canciones()[1..].to_vec()));
                        let mut historia = Vec::new();
                        // La portada que el operador pidió con F6 y que todavía vale.
                        let mut pedida: Option<Iglesia> = None;
                        // Cuándo dejó la voz lo que está listo.
                        let mut de_la_voz: Option<u64> = None;
                        for _ in 0..(5 + r.hasta(56)) {
                            let m = mensaje(&mut r, biblias);
                            let antes = visto(&e);
                            let (escribiendo, listo, destino) = (e.escribiendo(), e.listo, e.destino().cloned());
                            let canto_listo = e.canto_listo.clone();
                            let ahora = e.ahora;
                            historia.push(match &m {
                                Mensaje::BibliaLeida(Ok(b)) => format!("BibliaLeida({})", b.nombre),
                                otro => format!("{otro:?}"),
                            });
                            let iglesia = e.iglesia.clone();
                            let fondo = e.fondo;
                            let presentaba = e.presentando();
                            let efectos = e.actualizar(m.clone());
                            pasos += 1;
                            let despues = visto(&e);
                            if m == Mensaje::Portada && e.presentando() {
                                pedida = iglesia;
                            }
                            let falla = |q: &str| format!("semilla {semilla}: {q}\n  antes {antes:?}\n  después {despues:?}\n  pasos {historia:?}");
                            if matches!(m, Mensaje::Pantallas(_) | Mensaje::ElegirPantalla(_)) {
                                cambios_pantalla += 1;
                                if despues != antes && !matches!(despues, Visto::Nada | Visto::Negro) {
                                    fallas.push(falla("un cambio de pantalla mostró contenido"));
                                }
                            } else if !puede_cambiar(&m, escribiendo) && despues != antes {
                                fallas.push(falla("cambió el proyector sin que el operador lo mandara"));
                            }
                            if matches!(m, Mensaje::FondoPropio(_)) && presentaba && e.fondo != fondo {
                                fallas.push(falla("guardar el fondo propio cambió lo que se ve"));
                            }
                            if m == Mensaje::Enter && listo.is_none() && canto_listo.is_none() && despues != antes {
                                fallas.push(falla("Enter sin nada listo cambió el proyector"));
                            }
                            // Sale justo lo que estaba en «Sigue», y si lo puso
                            // la voz, con 0,6 s para mirarlo.
                            if m == Mensaje::Enter && despues != antes {
                                let titulo = canto_listo.as_ref().map(|(c, _)| c.titulo().to_owned());
                                let cita = titulo.or(listo.map(|p| p.cita(p.desde)));
                                if !matches!(&despues, Visto::Texto(_, c) if Some(c) == cita.as_ref()) {
                                    fallas.push(falla("Enter mandó otra cosa que la que estaba lista"));
                                }
                                if de_la_voz.is_some_and(|t| ahora < t + 600) {
                                    fallas.push(falla("Enter mandó lo que la voz acababa de poner"));
                                }
                            }
                            if matches!(m, Mensaje::Oido(_)) && e.listo != listo {
                                de_la_voz = Some(ahora);
                            } else if e.listo != listo
                                || e.canto_listo != canto_listo
                                || matches!(
                                    m,
                                    // El operador eligió eso mismo.
                                    Mensaje::Escribir(_)
                                        | Mensaje::Preparar(_)
                                        | Mensaje::DeLaLista(_)
                                        | Mensaje::TocarLista(_)
                                        | Mensaje::Volver
                                )
                            {
                                de_la_voz = None;
                            }
                            if !e.presentando() && despues != Visto::Nada {
                                fallas.push(falla("se proyecta sin estar presentando"));
                            }
                            if e.destino() != destino.as_ref()
                                && !e.superpuesta()
                                && !matches!(despues, Visto::Nada | Visto::Negro)
                            {
                                fallas.push(falla("la proyección cambió de pantalla con contenido"));
                            }
                            if presentaba
                                && efectos.iter().any(|f| matches!(f, Efecto::BuscarNovedades | Efecto::Actualizar(_) | Efecto::Instalar))
                            {
                                fallas.push(falla("se buscó o se instaló una versión nueva mientras se presentaba"));
                            }
                            if e.presentando() && e.aviso_novedad().is_some() {
                                fallas.push(falla("el aviso de versión nueva apareció mientras se presentaba"));
                            }
                            if !e.presentando() {
                                pedida = None;
                            }
                            if let Visto::Portada(i) = &despues
                                && pedida.as_ref() != Some(i)
                            {
                                fallas.push(falla("salió una portada que no se pidió con F6"));
                            }
                            if let Visto::Texto(t, c) = &despues {
                                pedida = None;
                                mostrados += 1;
                                if e.canto().is_some() == e.vivo().is_some() {
                                    fallas.push(falla("en vivo tiene que haber un versículo o una canción, no los dos"));
                                }
                                if !(if e.canto().is_some() { es_canto(t, c) } else { es_versiculo(t, c, biblias) }) {
                                    fallas.push(falla("se proyectó algo que no es un versículo con su cita ni una canción con su título"));
                                }
                            }
                            if fallas.len() > 5 {
                                break 'secuencias;
                            }
                        }
                        medidor = e.soltar_medidor();
                    }
                    (pasos, mostrados, cambios_pantalla, fallas)
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .map(|h| h.join().unwrap())
            .collect()
    });
    let pasos: u64 = resultados.iter().map(|r| r.0).sum();
    let mostrados: u64 = resultados.iter().map(|r| r.1).sum();
    let pantallas: u64 = resultados.iter().map(|r| r.2).sum();
    let fallas: Vec<String> = resultados.into_iter().flat_map(|r| r.3).collect();
    let informe = format!(
        "nada sale por error: {SECUENCIAS} secuencias, {pasos} mensajes, {pantallas} cambios de pantallas, {mostrados} pasos con versículo en pantalla, {} violaciones\n",
        fallas.len()
    );
    print!("{informe}");
    let _ = std::fs::create_dir_all("../../target/informes");
    let _ = std::fs::write("../../target/informes/nada_sale_por_error.txt", &informe);
    assert!(fallas.is_empty(), "{}", fallas[..fallas.len().min(3)].join("\n\n"));
}
