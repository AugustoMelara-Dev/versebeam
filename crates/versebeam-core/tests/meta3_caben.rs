//! Meta 3: ninguna letra perdida ni cortada. Cada versículo, en cada
//! resolución y cada tamaño de letra, cabe dentro de los márgenes, y al unir
//! sus diapositivas sale el texto original.

use std::sync::atomic::{AtomicUsize, Ordering};
use versebeam_core::{
    Biblia,
    libros::LIBROS,
    maqueta::{Diapositiva, Medidor, TAMANOS},
};

const RESOLUCIONES: [(u32, u32); 3] = [(1920, 1080), (1366, 768), (1024, 768)];

#[test]
fn meta3_todo_cabe_en_todas_las_pantallas() {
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
    std::thread::scope(|s| {
        for trozo in versiculos.chunks(versiculos.len().div_ceil(hilos)) {
            let (casos, diapositivas, multiples, max_partes, fallas) =
                (&casos, &diapositivas, &multiples, &max_partes, &fallas);
            s.spawn(move || {
                let mut m = Medidor::default();
                let e = m.estilo;
                let fallar = |f: String| fallas.lock().unwrap().push(f);
                for (cita, texto) in trozo {
                    if !m.cubre(texto) {
                        fallar(format!("{cita}: la fuente no tiene todos los caracteres"));
                    }
                    for (w, h) in RESOLUCIONES {
                        let (wf, hf) = (w as f32, h as f32);
                        for tam in TAMANOS {
                            casos.fetch_add(1, Ordering::Relaxed);
                            let d: Vec<Diapositiva> = m.maquetar(texto, cita, w, h, tam);
                            diapositivas.fetch_add(d.len(), Ordering::Relaxed);
                            max_partes.fetch_max(d.len(), Ordering::Relaxed);
                            if d.len() > 1 {
                                multiples.fetch_add(1, Ordering::Relaxed);
                            }
                            let unido = d.iter().map(Diapositiva::texto).collect::<Vec<_>>().join(" ");
                            if unido != *texto {
                                fallar(format!("{cita} {w}x{h} t{tam}: el texto unido no es el original"));
                            }
                            for x in &d {
                                let util = wf * (1.0 - 2.0 * e.margen_x);
                                for l in x.lineas.iter() {
                                    let real = m.ancho_linea(&l.texto, x.tam, x.peso);
                                    if real > util + 0.5 {
                                        fallar(format!(
                                            "{cita} {w}x{h} t{tam}: línea de {real:.1} px > {util:.1}: «{}»",
                                            l.texto
                                        ));
                                    }
                                }
                                if x.cita.ancho > util {
                                    fallar(format!("{cita} {w}x{h} t{tam}: la cita no cabe"));
                                }
                                let arriba = x.lineas[0].y;
                                let abajo = x.cita.y + x.cita_alto_linea;
                                if arriba < hf * e.margen_y - 0.5 || abajo > hf * (1.0 - e.margen_y) + 0.5 {
                                    fallar(format!(
                                        "{cita} {w}x{h} t{tam}: bloque {arriba:.0}..{abajo:.0} fuera de márgenes"
                                    ));
                                }
                            }
                        }
                    }
                }
            });
        }
    });
    let fallas = fallas.into_inner().unwrap();
    let informe = format!(
        "meta3: {} casos ({} versículos × 3 resoluciones × {} tamaños), {} diapositivas, {} versículos repartidos en varias, máximo {} partes, {} fallas\n",
        casos.load(Ordering::Relaxed),
        versiculos.len(),
        TAMANOS.count(),
        diapositivas.load(Ordering::Relaxed),
        multiples.load(Ordering::Relaxed),
        max_partes.load(Ordering::Relaxed),
        fallas.len()
    );
    print!("{informe}");
    let _ = std::fs::create_dir_all("../../target/metas");
    let _ = std::fs::write("../../target/metas/meta3.txt", &informe);
    assert!(fallas.is_empty(), "primeras fallas:\n{}", fallas[..fallas.len().min(20)].join("\n"));
}
