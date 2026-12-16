//! Genera `docs/versebeam.gif` con la app de verdad dibujada sin pantalla: el
//! panel a la izquierda y lo que ve la iglesia a la derecha. No abre ventanas.
//! Uso: cargo run --release -p versebeam --example gif

use std::sync::Arc;
use versebeam::captura::Ensayo;
use versebeam_core::{Biblia, estado::Mensaje};

const W: u32 = 1366;
const H: u32 = 768;

/// Reduce a la mitad promediando de a cuatro píxeles.
fn mitad(rgba: &[u8], w: u32, h: u32) -> Vec<u8> {
    let (w2, h2) = (w / 2, h / 2);
    let mut out = vec![0u8; (w2 * h2 * 4) as usize];
    for y in 0..h2 {
        for x in 0..w2 {
            for c in 0..4 {
                let px = |dx: u32, dy: u32| u32::from(rgba[(((y * 2 + dy) * w + x * 2 + dx) * 4 + c) as usize]);
                out[((y * w2 + x) * 4 + c) as usize] = ((px(0, 0) + px(1, 0) + px(0, 1) + px(1, 1)) / 4) as u8;
            }
        }
    }
    out
}

fn cuadro(e: &mut Ensayo) -> Vec<u8> {
    let (panel, pw, ph) = e.panel();
    let (proy, qw, qh) = e.proyeccion();
    let (a, b) = (mitad(&panel, pw, ph), mitad(&proy, qw, qh));
    let (w2, h2) = (W / 2, H / 2);
    let mut out = Vec::with_capacity((W * h2 * 4) as usize);
    for y in 0..h2 as usize {
        let fila = |v: &[u8]| v[y * w2 as usize * 4..(y + 1) * w2 as usize * 4].to_vec();
        out.extend(fila(&a));
        out.extend(fila(&b));
    }
    out
}

fn main() {
    let mut e = Ensayo::new(Arc::new(Biblia::rv1909())).expect("ensayo");
    e.pantallas(&[(W, H), (W, H)], false);
    e.app.estado.iglesia = Some(versebeam_core::estado::Iglesia {
        nombre: "Iglesia de la Esperanza".into(),
        ciudad: "San Pedro Sula".into(),
    });
    // (mensaje, centésimas que se muestra el cuadro)
    let mut pasos: Vec<(Option<Mensaje>, u16)> =
        vec![(None, 80), (Some(Mensaje::Presentar), 60), (Some(Mensaje::Portada), 140)];
    for t in ["j", "jn", "jn3", "jn31", "jn316"] {
        pasos.push((Some(Mensaje::Escribir(t.into())), 25));
    }
    pasos.push((None, 80));
    pasos.push((Some(Mensaje::Enter), 0));
    let mut archivo = Vec::new();
    {
        let mut g = gif::Encoder::new(&mut archivo, W as u16, (H / 2) as u16, &[]).expect("gif");
        g.set_repeat(gif::Repeat::Infinite).expect("repetir");
        let mut poner = |e: &mut Ensayo, centesimas: u16| {
            let mut px = cuadro(e);
            let mut f = gif::Frame::from_rgba_speed(W as u16, (H / 2) as u16, &mut px, 10);
            f.delay = centesimas.max(4);
            g.write_frame(&f).expect("cuadro");
        };
        for (m, d) in pasos {
            if let Some(m) = m {
                e.enviar(m);
            }
            if d > 0 {
                poner(&mut e, d);
            }
        }
        // La transición de 250 ms, cuadro por cuadro, y después el versículo.
        for _ in 0..6 {
            e.esperar(50);
            poner(&mut e, 5);
        }
        e.esperar(500);
        poner(&mut e, 200);
        // ↓: el versículo siguiente, con su transición.
        e.enviar(Mensaje::Siguiente);
        for _ in 0..6 {
            e.esperar(50);
            poner(&mut e, 5);
        }
        e.esperar(500);
        poner(&mut e, 200);
        // Esc: negro.
        e.enviar(Mensaje::Escape);
        e.esperar(500);
        poner(&mut e, 150);
    }
    let ruta = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/versebeam.gif");
    std::fs::create_dir_all(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs")).expect("docs");
    std::fs::write(ruta, archivo).expect("escribir el gif");
    println!("GIF guardado en docs/versebeam.gif");
}
