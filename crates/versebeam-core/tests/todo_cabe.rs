//! ninguna letra perdida ni cortada. Cada versículo, en cada
//! resolución, cada tamaño de letra y con lámina o sin ella, cabe dentro de
//! los márgenes, y al unir sus diapositivas sale el texto original. Con
//! lámina, ninguna letra llega a la parte de la lámina que puede tener caras.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use versebeam_core::{
    Biblia,
    cita::Turno,
    libros::LIBROS,
    maqueta::{Apariencia, Diapositiva, LAMINA_MAX, Medidor, SIN_CARAS, TAMANOS, fuentes, lamina_cabe},
};

// Las tres de siempre, un monitor 5:4 (el más angosto con lámina), un
// televisor girado y un monitor cuadrado (sin lugar para la lámina: se arma
// como sin ella).
const RESOLUCIONES: [(u32, u32); 6] =
    [(1920, 1080), (1366, 768), (1024, 768), (1280, 1024), (1080, 1920), (1200, 1200)];

#[test]
fn todo_cabe_en_todas_las_pantallas() {
    let b = Biblia::rv1909();
    let versiculos: Vec<(String, &str)> = b
        .libros
        .iter()
        .enumerate()
        .flat_map(|(l, caps)| {
            caps.iter().enumerate().flat_map(move |(c, vs)| {
                vs.iter().enumerate().map(move |(v, t)| (format!("{} {}:{}", LIBROS[l].nombre, c + 1, v + 1), &**t))
            })
        })
        .collect();
    let hilos = std::thread::available_parallelism().map_or(4, |n| n.get());
    let (casos, diapositivas, multiples, max_partes) =
        (AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0));
    let fallas = std::sync::Mutex::new(Vec::<String>::new());
    let siguiente = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..hilos {
            let (casos, diapositivas, multiples, max_partes, fallas, siguiente) =
                (&casos, &diapositivas, &multiples, &max_partes, &fallas, &siguiente);
            let versiculos = &versiculos;
            s.spawn(move || {
                let mut m = Medidor::default();
                let e = m.estilo;
                let fallar = |f: String| fallas.lock().unwrap().push(f);
                // El mismo texto con la misma letra mide lo mismo: se mide una vez.
                let mut medidas = HashMap::<(String, u32, u16), f32>::new();
                // De a uno: con partes iguales, los núcleos lentos terminaban
                // mucho después que los demás.
                while let Some((cita, texto)) = versiculos.get(siguiente.fetch_add(1, Ordering::Relaxed)) {
                    medidas.clear();
                    if !m.cubre(texto) {
                        fallar(format!("{cita}: la fuente no tiene todos los caracteres"));
                    }
                    let combinaciones = RESOLUCIONES
                        .into_iter()
                        .flat_map(|r| TAMANOS.flat_map(move |t| [(r, t, true), (r, t, false)]));
                    // Sin lugar para la lámina, el reparto «con» y «sin» es el
                    // mismo: se comprueba que sea idéntico y no se mide dos veces.
                    let mut con_lamina: Vec<Diapositiva> = Vec::new();
                    for ((w, h), tam, lamina) in combinaciones {
                        let (wf, hf) = (w as f32, h as f32);
                        {
                            casos.fetch_add(1, Ordering::Relaxed);
                            let d: Vec<Diapositiva> = m.maquetar(texto, cita, "Reina-Valera 1909", w, h, tam, lamina);
                            diapositivas.fetch_add(d.len(), Ordering::Relaxed);
                            max_partes.fetch_max(d.len(), Ordering::Relaxed);
                            if d.len() > 1 {
                                multiples.fetch_add(1, Ordering::Relaxed);
                            }
                            if !lamina && !lamina_cabe(wf, hf) && d == con_lamina {
                                continue;
                            }
                            let unido = d.iter().map(Diapositiva::texto).collect::<Vec<_>>().join(" ");
                            if unido != *texto {
                                fallar(format!("{cita} {w}x{h} t{tam} {lamina}: el texto unido no es el original"));
                            }
                            for x in &d {
                                // La caja del texto, y aparte el borde duro: donde la lámina
                                // puede tener caras, o el margen derecho sin lámina.
                                let (izq, der, sup, inf) = e.caja(wf, hf, lamina);
                                let septima = if lamina && lamina_cabe(wf, hf) {
                                    wf - LAMINA_MAX * hf * (1.0 - SIN_CARAS)
                                } else {
                                    wf * (1.0 - e.margen_x)
                                };
                                let fuera = |que: &str, x0: f32, ancho: f32| {
                                    if x0 < izq - 0.5 || x0 + ancho > der + 0.5 || x0 + ancho >= septima {
                                        fallar(format!(
                                            "{cita} {w}x{h} t{tam}: {que} de {x0:.1} a {:.1} sale de {izq:.1}..{der:.1}",
                                            x0 + ancho
                                        ));
                                    }
                                };
                                for l in x.lineas.iter() {
                                    let real = *medidas
.entry((l.texto.clone(), x.tam.to_bits(), x.peso))
.or_insert_with(|| m.ancho_linea(&l.texto, x.tam, x.peso));
                                    fuera(&format!("la línea «{}»", l.texto), l.x, real);
                                }
                                let real_cita = *medidas
.entry((x.cita.texto.clone(), x.cita_tam.to_bits(), 600))
.or_insert_with(|| m.ancho(&x.cita.texto, x.cita_tam, fuentes::PANEL, 600));
                                fuera("la cita", x.cita.x, real_cita);
                                for b in &x.biblia {
                                    if b.texto.contains('…') {
                                        fallar(format!("{cita} {w}x{h} t{tam}: el nombre de la Biblia se cortó: {}", b.texto));
                                    }
                                    // 1400: la fuente del panel, para no confundirla con la del versículo.
let real_biblia = *medidas
.entry((b.texto.clone(), x.biblia_tam.to_bits(), 1400))
.or_insert_with(|| m.ancho(&b.texto, x.biblia_tam, fuentes::PANEL, 400));
                                    fuera("el nombre de la Biblia", b.x, real_biblia);
                                }
                                let arriba = x.lineas[0].y;
                                let abajo =
                                    x.biblia.iter().map(|b| b.y).fold(x.cita.y, f32::max) + x.cita_alto_linea;
                                if arriba < sup - 0.5 || abajo > inf + 0.5 {
                                    fallar(format!(
                                        "{cita} {w}x{h} t{tam}: bloque {arriba:.0}..{abajo:.0} fuera de márgenes"
                                    ));
                                }
                            }
                            if lamina {
                                con_lamina = d;
                            }
                        }
                    }
                }
            });
        }
    });
    let fallas = fallas.into_inner().unwrap();
    assert_eq!(casos.load(Ordering::Relaxed), versiculos.len() * RESOLUCIONES.len() * TAMANOS.count() * 2);
    let informe = format!(
        "caben: {} casos ({} versículos × {} resoluciones × {} tamaños × con y sin lámina), {} diapositivas, {} versículos repartidos en varias, máximo {} partes, {} fallas\n",
        casos.load(Ordering::Relaxed),
        versiculos.len(),
        RESOLUCIONES.len(),
        TAMANOS.count(),
        diapositivas.load(Ordering::Relaxed),
        multiples.load(Ordering::Relaxed),
        max_partes.load(Ordering::Relaxed),
        fallas.len()
    );
    print!("{informe}");
    let _ = std::fs::create_dir_all("../../target/informes");
    let _ = std::fs::write("../../target/informes/caben.txt", &informe);
    let _ = std::fs::write("../../target/informes/caben-fallas.txt", fallas.join("\n"));
    assert!(fallas.is_empty(), "primeras fallas:\n{}", fallas[..fallas.len().min(20)].join("\n"));
}

/// Con la otra letra o el texto al centro también cabe todo. Se prueba con los
/// versículos más largos y uno de cada veinte de los demás.
#[test]
fn todo_cabe_con_cualquier_apariencia() {
    let b = Biblia::rv1909();
    let mut todos: Vec<&str> = b.libros.iter().flatten().flatten().map(|t| &**t).collect();
    todos.sort_by_key(|t| std::cmp::Reverse(t.len()));
    let elegidos: Vec<&str> =
        todos.iter().enumerate().filter(|(i, _)| *i < 60 || i % 20 == 0).map(|(_, t)| *t).collect();
    let formas = [(true, false), (false, true), (true, true)];
    let mal: Vec<String> = std::thread::scope(|s| {
        let hilos = formas.map(|(sans, centro)| {
            let elegidos = &elegidos;
            s.spawn(move || {
                let mut m = Medidor::default();
                m.apariencia = Apariencia { sans, centro };
                let mut mal = Vec::new();
                for texto in elegidos {
                    for ((w, h), tam, lamina) in
                        RESOLUCIONES.into_iter().flat_map(|r| [(r, 0, true), (r, 3, false), (r, -3, true)])
                    {
                        let (wf, hf) = (w as f32, h as f32);
                        let d = m.maquetar(texto, "Juan 3:16", "Reina-Valera 1909", w, h, tam, lamina);
                        let unido = d.iter().map(Diapositiva::texto).collect::<Vec<_>>().join(" ");
                        let borde =
                            if lamina && lamina_cabe(wf, hf) { wf - LAMINA_MAX * hf * (1.0 - SIN_CARAS) } else { wf };
                        let (_, _, arriba, abajo) = m.estilo.caja(wf, hf, lamina);
                        let bien = unido == **texto
                            && d.iter().all(|x| {
                                let pie = x.biblia.iter().map(|b| b.y).fold(x.cita.y, f32::max) + x.cita_alto_linea;
                                let logo = !centro || lamina && lamina_cabe(wf, hf) || {
                                    // Al centro, el texto no llega al logo de la esquina.
                                    x.lineas.iter().all(|l| l.x + l.ancho <= wf * 0.851)
                                };
                                logo && x.lineas[0].y >= arriba - 0.5
                                    && pie <= abajo + 0.5
                                    && x.lineas.iter().all(|l| {
                                        let real = m.ancho_en(x, &l.texto);
                                        l.x >= 0.0 && l.x + real < borde && (real - l.ancho).abs() < wf * 0.02
                                    })
                                    && [&x.cita]
                                        .into_iter()
                                        .chain(&x.biblia)
                                        .all(|l| l.x >= 0.0 && l.x + l.ancho < borde)
                            });
                        if !bien {
                            mal.push(format!("{w}x{h} t{tam} lámina {lamina} sans {sans} centro {centro}: {texto}"));
                        }
                    }
                }
                mal
            })
        });
        hilos.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    assert!(mal.is_empty(), "{} casos: {:#?}", mal.len(), &mal[..mal.len().min(5)]);
}

/// En una lectura por turnos hay un renglón más arriba y otra letra: también
/// cabe todo, en una versión o en dos, y cada turno se distingue sin el color.
#[test]
fn todo_cabe_por_turnos() {
    let b = Biblia::rv1909();
    let mut todos: Vec<&str> = b.libros.iter().flatten().flatten().map(|t| &**t).collect();
    todos.sort_by_key(|t| std::cmp::Reverse(t.len()));
    let elegidos: Vec<&str> =
        todos.iter().enumerate().filter(|(i, _)| *i < 60 || i % 40 == 0).map(|(_, t)| *t).collect();
    let formas = [(false, false), (true, false), (false, true), (true, true)];
    let mal: Vec<String> = std::thread::scope(|s| {
        let hilos = formas.map(|(sans, centro)| {
            let elegidos = &elegidos;
            s.spawn(move || {
                let mut m = Medidor::default();
                m.apariencia = Apariencia { sans, centro };
                let mut mal = Vec::new();
                let casos = RESOLUCIONES.into_iter().flat_map(|r| {
                    [(r, 0, true, false), (r, 3, false, false), (r, -3, true, false), (r, 3, false, true)]
                });
                for ((w, h), tam, lamina, doble) in casos {
                    let (wf, hf) = (w as f32, h as f32);
                    let borde =
                        if lamina && lamina_cabe(wf, hf) { wf - LAMINA_MAX * hf * (1.0 - SIN_CARAS) } else { wf };
                    let (_, _, arriba, abajo) = m.estilo.caja(wf, hf, lamina);
                    for texto in elegidos {
                        let mut pesos = Vec::new();
                        for turno in [Turno::Lector, Turno::Todos] {
                            m.turno = Some(turno);
                            let d = if doble {
                                m.maquetar_doble([(texto, "Juan 3:16", "Una"), (texto, "Juan 3:16", "Otra")], w, h, tam)
                            } else {
                                m.maquetar(texto, "Juan 3:16", "Reina-Valera 1909", w, h, tam, lamina)
                            };
                            let partes: Vec<&Diapositiva> =
                                d.iter().flat_map(|x| [Some(x), x.otra.as_deref()]).flatten().collect();
                            pesos.push(d[0].peso);
                            let unido = d.iter().map(Diapositiva::texto).collect::<Vec<_>>().join(" ");
                            let bien = unido == **texto
                                && partes.iter().all(|x| {
                                    let pie = x.biblia.iter().map(|b| b.y).fold(x.cita.y, f32::max) + x.cita_alto_linea;
                                    x.turno.as_ref().is_some_and(|t| {
                                        t.y >= arriba - 0.5
                                            && t.y + x.cita_alto_linea <= x.lineas[0].y + 0.5
                                            && t.x >= 0.0
                                            && t.x + m.ancho(&t.texto, x.cita_tam, fuentes::PANEL, 600) < borde
                                    }) && pie <= abajo + 0.5
                                        && x.lineas.iter().all(|l| {
                                            let real = m.ancho_en(x, &l.texto);
                                            l.x >= 0.0 && l.x + real < borde && (real - l.ancho).abs() < wf * 0.02
                                        })
                                });
                            if !bien {
                                mal.push(format!(
                                    "{w}x{h} t{tam} {turno:?} doble {doble} sans {sans} centro {centro}: {texto}"
                                ));
                            }
                        }
                        if pesos[0] == pesos[1] {
                            mal.push(format!("los dos turnos van con el mismo peso (sans {sans})"));
                        }
                    }
                }
                mal
            })
        });
        hilos.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    assert!(mal.is_empty(), "{} casos: {:#?}", mal.len(), &mal[..mal.len().min(5)]);
}
