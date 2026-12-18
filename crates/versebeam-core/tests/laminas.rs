//! Las láminas: los 66 libros tienen la suya, ningún capítulo tiene dos, cada
//! una dice de dónde viene, ninguna letra cae sobre una cara y el texto se lee
//! con contraste de 7:1 o más en todos los versículos.

use std::sync::atomic::{AtomicUsize, Ordering};
use versebeam_core::{
    Biblia,
    laminas::{self, LAMINAS, leer_uso},
    libros::LIBROS,
    maqueta::{Medidor, TAMANOS},
};

/// Pantallas donde puede proyectarse: las de la prueba `todo_cabe` y otras comunes.
const PANTALLAS: [(u32, u32); 9] = [
    (1920, 1080),
    (1366, 768),
    (1024, 768),
    (1280, 1024),
    (1280, 800),
    (1440, 900),
    (1600, 900),
    (1280, 720),
    (800, 600),
];
const TEXTO: [u8; 3] = [0xf3, 0xf1, 0xec];
const FONDO: [u8; 3] = [0x05, 0x09, 0x0d];
/// El peso de todas las láminas juntas.
const MAX_BYTES: usize = 15 * 1024 * 1024;

fn luminancia(c: [u8; 3]) -> f32 {
    let f = |v: u8| {
        let v = v as f32 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
}

fn contraste(a: f32, b: f32) -> f32 {
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn los_66_libros_tienen_lamina_sin_choques_y_con_procedencia() {
    let mut fallas = Vec::new();
    let b = Biblia::rv1909();
    for l in LAMINAS {
        if l.titulo.is_empty() || l.autor.is_empty() || l.licencia.is_empty() {
            fallas.push(format!("{}: falta título, autor o licencia", l.id));
        }
        if !l.fuente.starts_with("https://") {
            fallas.push(format!("{}: falta la fuente", l.id));
        }
        if !(1800..=1929).contains(&l.publicado) {
            fallas.push(format!("{}: publicada en {}, no consta el dominio público", l.id, l.publicado));
        }
        if l.jpg.is_empty() {
            fallas.push(format!("{}: falta laminas/img/{}.jpg (cargo xtask laminas)", l.id, l.id));
        }
        for u in l.usos.iter().filter(|u| **u != "portada") {
            match leer_uso(u) {
                None => fallas.push(format!("{}: uso «{u}» no se entiende", l.id)),
                Some(u2) => {
                    if let Some((_, hasta)) = u2.capitulos
                        && hasta > b.capitulos(u2.libro)
                    {
                        fallas.push(format!("{}: «{u}» pasa del último capítulo", l.id));
                    }
                }
            }
        }
    }
    for (i, libro) in LIBROS.iter().enumerate() {
        let usos: Vec<_> = LAMINAS
            .iter()
            .flat_map(|l| l.usos.iter().filter_map(move |u| leer_uso(u).map(|u| (l.id, u))))
            .filter(|(_, u)| u.libro == i)
            .collect();
        let enteros: Vec<_> = usos.iter().filter(|(_, u)| u.capitulos.is_none()).map(|(id, _)| *id).collect();
        if enteros.len() != 1 {
            fallas.push(format!("{}: {} láminas para todo el libro ({enteros:?})", libro.nombre, enteros.len()));
        }
        for c in 1..=b.capitulos(i) {
            let propias: Vec<_> = usos
                .iter()
                .filter(|(_, u)| u.capitulos.is_some_and(|(a, z)| (a..=z).contains(&c)))
                .map(|(id, _)| *id)
                .collect();
            if propias.len() > 1 {
                fallas.push(format!("{} {c}: chocan {propias:?}", libro.nombre));
            }
            if laminas::de(i, c).is_none() {
                fallas.push(format!("{} {c}: sin lámina", libro.nombre));
            }
        }
    }
    if LAMINAS.iter().filter(|l| l.usos.contains(&"portada")).count() != 1 {
        fallas.push("tiene que haber una sola lámina de portada".into());
    }
    let total: usize = LAMINAS.iter().map(|l| l.jpg.len()).sum();
    if total > MAX_BYTES {
        fallas.push(format!("las láminas pesan {:.1} MB (máximo 15)", total as f64 / 1048576.0));
    }
    println!("{} láminas, {:.1} MB", LAMINAS.len(), total as f64 / 1048576.0);
    assert!(fallas.is_empty(), "{}", fallas.join("\n"));
}

/// Lámina decodificada: luminancia máxima de cada franja de 8 filas, acumulada
/// desde la izquierda (lo más claro entre la columna 0 y la x).
struct Mapa {
    ancho: usize,
    alto: usize,
    franjas: Vec<Vec<f32>>,
}

const FRANJA: usize = 8;

fn mapa(jpg: &[u8]) -> Mapa {
    let img = image::load_from_memory(jpg).expect("JPEG").to_rgb8();
    let (ancho, alto) = (img.width() as usize, img.height() as usize);
    let franjas = (0..alto.div_ceil(FRANJA))
        .map(|f| {
            let mut acc = luminancia(FONDO);
            (0..ancho)
                .map(|x| {
                    for y in f * FRANJA..((f + 1) * FRANJA).min(alto) {
                        acc = acc.max(luminancia(img.get_pixel(x as u32, y as u32).0));
                    }
                    acc
                })
                .collect()
        })
        .collect();
    Mapa { ancho, alto, franjas }
}

impl Mapa {
    /// Hasta qué fracción del ancho de la lámina llega `x1`.
    fn fraccion(&self, w: f32, h: f32, x1: f32) -> f32 {
        let ancho = self.ancho as f32 * h / self.alto as f32;
        (x1 - (w - ancho)) / ancho
    }

    /// Lo más claro detrás de la caja `x0..x1 × y0..y1` (en la pantalla `w × h`,
    /// con la lámina a la altura de la pantalla y pegada a la derecha).
    fn max(&self, w: f32, h: f32, x1: f32, y0: f32, y1: f32) -> f32 {
        let escala = self.alto as f32 / h;
        let izq = w - self.ancho as f32 / escala;
        if x1 < izq {
            return luminancia(FONDO);
        }
        let ix = (((x1 - izq) * escala).ceil() as usize).min(self.ancho - 1);
        let f0 = ((y0.max(0.0) * escala) as usize / FRANJA).min(self.franjas.len() - 1);
        let f1 = (((y1 * escala).ceil() as usize) / FRANJA).min(self.franjas.len() - 1);
        (f0..=f1).map(|f| self.franjas[f][ix]).fold(0.0, f32::max)
    }
}

#[test]
fn ninguna_letra_cae_sobre_una_cara() {
    let e = Medidor::default().estilo;
    let mut fallas = Vec::new();
    for l in LAMINAS.iter().filter(|l| !l.jpg.is_empty()) {
        let m = mapa(l.jpg);
        let a = m.ancho as f32 / m.alto as f32;
        if !(0.75..=1.0).contains(&a) {
            fallas.push(format!("{}: proporción {a:.3}, tiene que estar entre 0,75 y 1", l.id));
        }
        for (w, h) in PANTALLAS {
            let (w, h) = (w as f32, h as f32);
            let (_, der, _, _) = e.caja(w, h, true);
            let caras = w - a * h + l.caras_desde * a * h;
            if der > caras {
                fallas.push(format!("{} {w}x{h}: el texto llega a {der:.0} y las caras empiezan en {caras:.0}", l.id));
            }
        }
    }
    assert!(fallas.is_empty(), "{}", fallas.join("\n"));
}

#[test]
fn contraste_de_7_a_1_en_cada_versiculo() {
    let b = Biblia::rv1909();
    let mapas: Vec<(&str, Mapa)> = LAMINAS.iter().filter(|l| !l.jpg.is_empty()).map(|l| (l.id, mapa(l.jpg))).collect();
    let mapa_de = |libro: usize, cap: u16| {
        let id = laminas::de(libro, cap).map(|l| l.id)?;
        mapas.iter().find(|(i, _)| *i == id).map(|(_, m)| m)
    };
    let texto = luminancia(TEXTO);
    let versiculos: Vec<(usize, u16, String, &str)> = b
        .libros
        .iter()
        .enumerate()
        .flat_map(|(l, caps)| {
            caps.iter().enumerate().flat_map(move |(c, vs)| {
                vs.iter()
                    .enumerate()
                    .map(move |(v, t)| (l, c as u16 + 1, format!("{} {}:{}", LIBROS[l].nombre, c + 1, v + 1), &**t))
            })
        })
        .collect();
    let hilos = std::thread::available_parallelism().map_or(4, |n| n.get());
    let renglones = AtomicUsize::new(0);
    let peor = std::sync::Mutex::new((f32::MAX, String::new()));
    let fallas = std::sync::Mutex::new(Vec::<String>::new());
    std::thread::scope(|s| {
        for trozo in versiculos.chunks(versiculos.len().div_ceil(hilos)) {
            let (renglones, peor, fallas, mapa_de) = (&renglones, &peor, &fallas, &mapa_de);
            s.spawn(move || {
                let mut m = Medidor::default();
                for (libro, cap, cita, t) in trozo {
                    let Some(mapa) = mapa_de(*libro, *cap) else {
                        fallas.lock().unwrap().push(format!("{cita}: sin lámina"));
                        continue;
                    };
                    for (w, h) in [(1920, 1080), (1366, 768), (1024, 768)] {
                        let (wf, hf) = (w as f32, h as f32);
                        for tam in TAMANOS {
                            for d in m.maquetar(t, cita, "Reina-Valera 1909", w, h, tam, true) {
                                // El renglón y un poco más, por las letras que sobresalen.
                                let cajas = d
                                    .lineas
                                    .iter()
                                    .map(|l| (l.x + l.ancho + d.tam * 0.1, l.y, l.y + d.alto_linea))
                                    .chain(
                                        std::iter::once(&d.cita)
                                            .chain(&d.biblia)
                                            .map(|l| (l.x + l.ancho + d.cita_tam * 0.1, l.y, l.y + d.cita_alto_linea)),
                                    );
                                for (x1, y0, y1) in cajas {
                                    renglones.fetch_add(1, Ordering::Relaxed);
                                    let c = contraste(texto, mapa.max(wf, hf, x1, y0, y1));
                                    if c < 7.0 {
                                        let u = mapa.fraccion(wf, hf, x1);
                                        fallas.lock().unwrap().push(format!(
                                            "{cita} {w}x{h} t{tam}: {c:.2}:1 (texto hasta {u:.3} de la lámina)"
                                        ));
                                    }
                                    let mut p = peor.lock().unwrap();
                                    if c < p.0 {
                                        *p = (c, format!("{cita} {w}x{h} t{tam}"));
                                    }
                                }
                            }
                        }
                    }
                }
            });
        }
    });
    let (minimo, donde) = peor.into_inner().unwrap();
    let fallas = fallas.into_inner().unwrap();
    let informe = format!(
        "contraste: {} versículos, {} renglones medidos (3 resoluciones × {} tamaños), mínimo {minimo:.2}:1 en {donde}, {} por debajo de 7:1\n",
        versiculos.len(),
        renglones.load(Ordering::Relaxed),
        TAMANOS.count(),
        fallas.len()
    );
    print!("{informe}");
    let _ = std::fs::create_dir_all("../../target/informes");
    let _ = std::fs::write("../../target/informes/contraste.txt", &informe);
    assert!(fallas.is_empty(), "primeras fallas:\n{}", fallas[..fallas.len().min(20)].join("\n"));
}
