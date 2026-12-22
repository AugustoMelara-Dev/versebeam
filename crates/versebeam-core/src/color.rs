//! Colores de la proyección: qué letra va sobre cada fondo para que siempre se
//! lea. La regla es una sola: contraste de 7:1 o más (WCAG 2.2, nivel AAA).

use std::sync::LazyLock;

pub type Rgb = [u8; 3];

/// Lo mínimo entre la letra y lo que tiene detrás.
pub const CONTRASTE: f32 = 7.0;
/// Fondo y letra de siempre.
pub const NOCHE: Rgb = [0x05, 0x09, 0x0D];
pub const LETRA_NOCHE: Rgb = [0xF3, 0xF1, 0xEC];
pub const LETRA_DIA: Rgb = [0x12, 0x17, 0x1C];

static LINEAL: LazyLock<[f32; 256]> = LazyLock::new(|| {
    std::array::from_fn(|i| {
        let c = i as f32 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    })
});

/// Luminancia relativa (0 a 1).
pub fn luminancia(c: Rgb) -> f32 {
    let l = &*LINEAL;
    0.2126 * l[c[0] as usize] + 0.7152 * l[c[1] as usize] + 0.0722 * l[c[2] as usize]
}

/// Contraste entre dos luminancias (1 a 21).
pub fn contraste(a: f32, b: f32) -> f32 {
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// La luminancia más alta que puede tener un fondo con letra clara encima.
pub fn techo() -> f32 {
    // Un poco menos que el límite: al achicar la imagen se redondea.
    (luminancia(LETRA_NOCHE) + 0.05) / (CONTRASTE * 1.06) - 0.05
}

/// «#1a2b3c», «1A2B3C» o «#abc».
pub fn de_hex(t: &str) -> Option<Rgb> {
    let t = t.trim().trim_start_matches('#');
    let largo: String = if t.len() == 3 { t.chars().flat_map(|c| [c, c]).collect() } else { t.to_owned() };
    if largo.len() != 6 || !largo.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let n = u32::from_str_radix(&largo, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

/// Los colores que se ofrecen: con todos se lee sin tocarlos.
pub const MUESTRAS: [Rgb; 7] = [
    [0x10, 0x24, 0x3E],
    [0x12, 0x37, 0x2A],
    [0x4A, 0x15, 0x25],
    [0x2E, 0x1A, 0x47],
    [0x3B, 0x26, 0x18],
    [0x2B, 0x2D, 0x31],
    [0xEF, 0xE6, 0xD5],
];

/// El fondo que más se parece a `c` donde la letra se lee, y esa letra. Un
/// color del medio no llega a 7:1 con ninguna: se oscurece o se aclara lo
/// justo, para el lado que lo cambia menos.
pub fn legible(c: Rgb) -> (Rgb, Rgb) {
    let mezcla = |a: u8, b: u8, k: u32| ((u32::from(a) * (255 - k) + u32::from(b) * k) / 255) as u8;
    let hacia = |destino: u8, k: u32| c.map(|x| mezcla(x, destino, k));
    // El primer paso que alcanza (cada paso acerca más al destino).
    let pasos = |destino: u8, letra: Rgb| {
        let l = luminancia(letra);
        let (mut a, mut b) = (0, 255);
        while a < b {
            let m = (a + b) / 2;
            if contraste(luminancia(hacia(destino, m)), l) >= CONTRASTE {
                b = m;
            } else {
                a = m + 1;
            }
        }
        a
    };
    let (oscurecer, aclarar) = (pasos(0, LETRA_NOCHE), pasos(255, LETRA_DIA));
    if oscurecer <= aclarar { (hacia(0, oscurecer), LETRA_NOCHE) } else { (hacia(255, aclarar), LETRA_DIA) }
}

/// De qué color a qué color va un fondo liso: lejos de la luz y cerca. Con los
/// dos se lee la misma letra que con `legible(c)`, y con todo lo del medio.
pub fn degradado(c: Rgb) -> [Rgb; 2] {
    let (c, letra) = legible(c);
    match c {
        NOCHE => return [NOCHE, [0x1E, 0x2B, 0x36]],
        [255, 255, 255] => return [c, [0xE0, 0xE7, 0xED]],
        _ => {}
    }
    let clara = letra == LETRA_NOCHE;
    let lejos = c.map(|x| if clara { x as f32 * 0.62 } else { x as f32 + (255 - x) as f32 * 0.55 } as u8);
    let meta = c.map(|x| if clara { (x as f32 * 1.55 + 16.0).min(255.0) } else { x as f32 * 0.86 } as u8);
    // Lo más cerca de la meta que todavía se lee.
    let (mut a, mut b) = (0u32, 256u32);
    let hasta = |k: u32| std::array::from_fn(|i| ((u32::from(c[i]) * (255 - k) + u32::from(meta[i]) * k) / 255) as u8);
    while a + 1 < b {
        let m = (a + b) / 2;
        if contraste(luminancia(hasta(m)), luminancia(letra)) >= CONTRASTE { a = m } else { b = m }
    }
    [lejos, hasta(a)]
}

fn suave(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Ruido parejo entre 0 y 1: al redondear con él, un degradado no hace franjas.
fn grano(x: u32, y: u32) -> f32 {
    (52.982_918 * (0.067_110_56 * x as f32 + 0.005_837_15 * y as f32).fract()).fract()
}

/// Un fondo liso con la luz que entra por arriba a la derecha, como en los
/// grabados.
pub fn pintar_degradado([lejos, cerca]: [Rgb; 2], w: u32, h: u32) -> Vec<u8> {
    let (ancho, foco) = (w.max(1) as f32, h as f32 * 0.12);
    let sale = lejos.map(f32::from);
    let sube: [f32; 3] = std::array::from_fn(|i| f32::from(cerca[i]) - sale[i]);
    let mut px = Vec::with_capacity(w as usize * h as usize * 4);
    for y in 0..h {
        let dy = (y as f32 - foco) / ancho;
        let dy2 = dy * dy * 1.3;
        for x in 0..w {
            let dx = (ancho - x as f32) / ancho;
            let t = suave(1.0 - (dx * dx + dy2).sqrt() / 1.05);
            let g = grano(x, y);
            for i in 0..3 {
                px.push((sale[i] + sube[i] * t + g).floor().min(f32::from(lejos[i].max(cerca[i]))) as u8);
            }
            px.push(255);
        }
    }
    px
}

/// Apaga una imagen RGBA hacia la izquierda, donde va la letra, como se funden
/// los grabados. Solo oscurece: lo que se leía se sigue leyendo.
pub fn fundir(rgba: &mut [u8], w: u32) {
    let quita: Vec<f32> = (0..w).map(|x| 0.78 * (1.0 - suave(x as f32 / (w as f32 * 0.85)))).collect();
    for (y, fila) in rgba.chunks_exact_mut((w as usize * 4).max(1)).enumerate() {
        for (x, (p, &k)) in fila.as_chunks_mut::<4>().0.iter_mut().zip(&quita).enumerate() {
            let g = grano(x as u32, y as u32);
            for i in 0..3 {
                let (antes, hasta) = (f32::from(p[i]), f32::from(NOCHE[i].min(p[i])));
                p[i] = p[i].min((antes + (hasta - antes) * k + g) as u8);
            }
        }
    }
}

/// Oscurece una imagen RGBA para que la letra clara se lea en cada píxel.
/// Primero parejo, según lo más claro de la foto (sin contar el 0,5 % de
/// destellos), y después, solo donde todavía no alcanza.
pub fn oscurecer(rgba: &mut [u8]) {
    let techo = techo();
    let (px, _) = rgba.as_chunks_mut::<4>();
    let mut cuantos = [0u32; 256];
    for p in px.iter() {
        cuantos[p[0].max(p[1]).max(p[2]) as usize] += 1;
    }
    let destellos = px.len() as u32 / 200;
    let mut suma = 0;
    let claro = (0..256).rev().find(|&i| {
        suma += cuantos[i];
        suma > destellos
    });
    let claro = claro.unwrap_or(0).max(1) as u8;
    let bajar = |p: [u8; 3]| {
        let (mut a, mut b) = (0u32, 256u32);
        while a + 1 < b {
            let m = (a + b) / 2;
            let c = p.map(|x| (u32::from(x) * m / 256) as u8);
            if luminancia(c) <= techo { a = m } else { b = m }
        }
        if luminancia(p) <= techo { 256 } else { a }
    };
    let parejo = bajar([claro; 3]);
    for p in px {
        let c = [p[0], p[1], p[2]].map(|x| (u32::from(x) * parejo / 256) as u8);
        let k = bajar(c);
        for (destino, x) in p.iter_mut().zip(c) {
            *destino = (u32::from(x) * k / 256) as u8;
        }
        p[3] = 255;
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Los 16.777.216 colores que se pueden elegir: con todos se lee, y el que
    /// ya se leía queda como es.
    #[test]
    fn color_con_cualquiera_se_lee() {
        let hilos = std::thread::available_parallelism().map_or(4, std::num::NonZero::get);
        let peor = std::thread::scope(|s| {
            let partes: Vec<_> = (0..hilos)
                .map(|h| {
                    s.spawn(move || {
                        let mut peor = f32::MAX;
                        for r in (h..256).step_by(hilos) {
                            for n in 0..65536usize {
                                let c = [r as u8, (n >> 8) as u8, n as u8];
                                let (fondo, letra) = legible(c);
                                let ya = [LETRA_NOCHE, LETRA_DIA]
                                    .iter()
                                    .any(|&l| contraste(luminancia(c), luminancia(l)) >= CONTRASTE);
                                assert!(!ya || fondo == c, "{c:?} ya se leía y cambió a {fondo:?}");
                                peor = peor.min(contraste(luminancia(fondo), luminancia(letra)));
                            }
                        }
                        peor
                    })
                })
                .collect();
            partes.into_iter().map(|p| p.join().expect("una parte se cayó")).fold(f32::MAX, f32::min)
        });
        println!("contraste mínimo en 16.777.216 colores: {peor:.3}:1");
        assert!(peor >= CONTRASTE, "{peor}");
    }

    /// Los dos extremos de miles de degradados: se leen, y se nota que hay luz.
    #[test]
    fn color_el_degradado_se_lee_entero() {
        let paso = |n: usize| (n * 17) as u8;
        let todos = (0..4096).map(|n| [paso(n >> 8), paso(n >> 4 & 15), paso(n & 15)]);
        for c in todos.chain(MUESTRAS).chain([NOCHE, [255; 3]]) {
            let [lejos, cerca] = degradado(c);
            let letra = luminancia(legible(c).1);
            for x in [lejos, cerca] {
                assert!(contraste(luminancia(x), letra) >= CONTRASTE, "{c:?}: {x:?}");
            }
            let salto: i32 = (0..3).map(|i| (i32::from(lejos[i]) - i32::from(cerca[i])).abs()).sum();
            assert!(salto >= 30 || c == [0; 3], "{c:?}: no se nota ({lejos:?} a {cerca:?})");
        }
    }

    /// Cada píxel queda entre los dos extremos y no hay escalones.
    #[test]
    fn color_el_degradado_no_tiene_franjas() {
        for c in [NOCHE, [255; 3], MUESTRAS[1], MUESTRAS[6]] {
            let [a, b] = degradado(c);
            let (w, h) = (640usize, 360);
            let px = pintar_degradado([a, b], w as u32, h);
            assert_eq!(px.len(), w * h as usize * 4);
            for (n, p) in px.as_chunks::<4>().0.iter().enumerate() {
                for i in 0..3 {
                    assert!((a[i].min(b[i])..=a[i].max(b[i])).contains(&p[i]), "{c:?}: {p:?}");
                    if n % w > 0 {
                        assert!(p[i].abs_diff(px[(n - 1) * 4 + i]) <= 2, "{c:?}: un escalón en {n}");
                    }
                }
            }
            // La luz está arriba a la derecha; la letra, del lado liso.
            let en = |x: usize, y: usize| {
                luminancia([px[(y * w + x) * 4], px[(y * w + x) * 4 + 1], px[(y * w + x) * 4 + 2]])
            };
            assert!((en(w - 1, 40) - en(0, 300)).abs() > (luminancia(a) - luminancia(b)).abs() * 0.8);
        }
    }

    #[test]
    fn color_en_hexadecimal() {
        assert_eq!(de_hex(" #1A2b3c "), Some([0x1A, 0x2B, 0x3C]));
        assert_eq!(de_hex("abc"), Some([0xAA, 0xBB, 0xCC]));
        for malo in ["", "#", "12345", "1234567", "+12345", "ñandú", "ñañ"] {
            assert_eq!(de_hex(malo), None, "{malo}");
        }
        for m in MUESTRAS {
            assert_eq!(legible(m).0, m, "una muestra no se ofrece si hay que corregirla");
        }
    }

    #[test]
    fn color_la_foto_oscurecida_se_lee_en_cada_pixel() {
        // Todos los grises, los colores puros y ruido, con y sin destellos.
        let mut fotos = vec![[255, 255, 255, 255].repeat(100), [0, 0, 0, 255].repeat(100)];
        let mut n = 7u32;
        let ruido: Vec<u8> = (0..40_000)
            .map(|_| {
                n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (n >> 24) as u8
            })
            .collect();
        fotos.push(ruido);
        let mut oscura = [30, 20, 10, 255].repeat(1000);
        oscura.extend([255, 255, 0, 255]);
        fotos.push(oscura);
        let letra = luminancia(LETRA_NOCHE);
        for f in &mut fotos {
            oscurecer(f);
            for p in f.as_chunks::<4>().0 {
                let c = contraste(luminancia([p[0], p[1], p[2]]), letra);
                assert!(c >= CONTRASTE, "{p:?}: {c}");
            }
        }
        assert_eq!(fotos[3][..3], [30, 20, 10], "un destello no apaga una foto que ya era oscura");
        assert!(fotos[0][0] > 60, "una foto blanca queda gris, no negra: {}", fotos[0][0]);
    }
}
