//! El ícono: un proyector de cuadritos que tira haces grises, con tres
//! cuadritos celestes de luz, sobre un cuadrado casi negro.

const FONDO: u32 = 0x0B0B0D;
const BORDE: u32 = 0x27272A;

/// El dibujo, cuadrito por cuadrito: 15 de ancho por 13 de alto. «L» es el
/// proyector (claro), «G» los haces (gris) y «C» la luz (celeste).
const DIBUJO: [&str; 13] = [
    ".............GG",
    "..........GGG..",
    "........GG.....",
    "LLL...GG.......",
    "LLL.GG.........",
    "LLLG....C.C....",
    "LLLL.....C.....",
    "LLLG....C.C....",
    "LLL.GG.........",
    "LLL...GG.......",
    "........GG.....",
    "..........GGG..",
    ".............GG",
];

/// En un cuadro de 128: dónde empieza el primer cuadrito, cada cuánto se
/// repite y cuánto mide.
const DESDE: (f32, f32) = (19.0, 25.0);
const PASO: f32 = 6.0;
const LADO: f32 = 5.0;

fn color(letra: u8) -> Option<u32> {
    match letra {
        b'L' => Some(0xD4D4D8),
        b'G' => Some(0x52525B),
        b'C' => Some(0x1EC8F0),
        _ => None,
    }
}

fn cuadrito(x: f32, y: f32) -> Option<u32> {
    let (cx, cy) = (x - DESDE.0, y - DESDE.1);
    if cx < 0.0 || cy < 0.0 {
        return None;
    }
    let (col, fila) = ((cx / PASO) as usize, (cy / PASO) as usize);
    if cx - col as f32 * PASO >= LADO || cy - fila as f32 * PASO >= LADO {
        return None;
    }
    DIBUJO.get(fila).and_then(|f| f.as_bytes().get(col)).and_then(|&l| color(l))
}

/// Píxeles RGBA de un ícono de `n`×`n`, con bordes redondeados y suavizado.
/// A 24 px o menos cada cuadrito es un píxel entero, para que no se lave.
pub fn pixeles(n: u32) -> Vec<u8> {
    let chico = n <= 24;
    let escala = 128.0 / n as f32;
    let mut out = Vec::with_capacity((n * n * 4) as usize);
    const M: u32 = 4;
    for y in 0..n {
        for x in 0..n {
            let (mut rgb, mut cubre) = ([0.0f32; 3], 0.0f32);
            for sy in 0..M {
                for sx in 0..M {
                    let px = (x as f32 + (sx as f32 + 0.5) / M as f32) * escala;
                    let py = (y as f32 + (sy as f32 + 0.5) / M as f32) * escala;
                    let color = if !dentro_redondeado(px - 0.25, py - 0.25, 127.5, 28.75) {
                        continue;
                    } else if let Some(c) = cuadrito(px, py).filter(|_| !chico) {
                        c
                    } else if dentro_redondeado(px - 1.75, py - 1.75, 124.5, 27.25) {
                        FONDO
                    } else {
                        BORDE
                    };
                    for (c, v) in rgb.iter_mut().zip([color >> 16, color >> 8, color]) {
                        *c += (v & 0xFF) as f32;
                    }
                    cubre += 1.0;
                }
            }
            if cubre == 0.0 {
                out.extend([0, 0, 0, 0]);
            } else {
                out.extend(rgb.map(|c| (c / cubre).round() as u8));
                out.push((cubre / (M * M) as f32 * 255.0).round() as u8);
            }
        }
    }
    if chico {
        for (fila, f) in DIBUJO.iter().enumerate() {
            for (col, &l) in f.as_bytes().iter().enumerate() {
                let (x, y) = (col as u32 + (n.saturating_sub(14)) / 2, fila as u32 + n.saturating_sub(12) / 2);
                if let (Some(c), true) = (color(l), x < n && y < n) {
                    let i = ((y * n + x) * 4) as usize;
                    out[i..i + 4].copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]);
                }
            }
        }
    }
    out
}

fn dentro_redondeado(x: f32, y: f32, lado: f32, r: f32) -> bool {
    if x < 0.0 || y < 0.0 || x > lado || y > lado {
        return false;
    }
    let cx = x.clamp(r, lado - r);
    let cy = y.clamp(r, lado - r);
    (x - cx).powi(2) + (y - cy).powi(2) <= r * r
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn en(p: &[u8], n: u32, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * n + x) * 4) as usize;
        [p[i], p[i + 1], p[i + 2], p[i + 3]]
    }

    /// La identidad de diciembre de 2026: un proyector de cuadritos que tira
    /// haces grises con tres cuadritos celestes, sobre un cuadrado casi negro.
    #[test]
    fn icono_pixelado_como_el_dibujo() {
        let p = pixeles(128);
        assert_eq!(en(&p, 128, 0, 0)[3], 0, "la esquina es transparente");
        assert_eq!(en(&p, 128, 64, 12), [0x0B, 0x0B, 0x0D, 255], "fondo casi negro");
        assert_eq!(en(&p, 128, 21, 45), [0xD4, 0xD4, 0xD8, 255], "el proyector, claro");
        assert_eq!(en(&p, 128, 69, 57), [0x1E, 0xC8, 0xF0, 255], "un cuadrito celeste");
        assert_eq!(en(&p, 128, 75, 63), [0x1E, 0xC8, 0xF0, 255], "el celeste del medio");
        assert_eq!(en(&p, 128, 105, 27), [0x52, 0x52, 0x5B, 255], "la punta del haz, gris");
        assert_eq!(en(&p, 128, 72, 63), [0x0B, 0x0B, 0x0D, 255], "entre cuadritos se ve el fondo");
        // A 16 px cada cuadrito es un píxel entero: el celeste no se lava.
        let p = pixeles(16);
        assert_eq!(en(&p, 16, 10, 8), [0x1E, 0xC8, 0xF0, 255], "a 16 px el celeste del medio es nítido");
        assert_eq!(en(&p, 16, 1, 5), [0xD4, 0xD4, 0xD8, 255], "a 16 px el proyector es nítido");
    }

    #[test]
    fn icono_esquinas_transparentes_y_celeste_en_todas_las_medidas() {
        for n in [16, 24, 32, 48, 64, 68, 256] {
            let p = pixeles(n);
            assert_eq!(p.len(), (n * n * 4) as usize);
            assert_eq!(p[3], 0, "la esquina de {n} es transparente");
            let celeste = p
                .chunks(4)
                .filter(|c| i32::from(c[2]) - i32::from(c[0]) > 60 && i32::from(c[1]) - i32::from(c[0]) > 40)
                .count();
            assert!(celeste >= 3, "a {n} px se ven los cuadritos celestes ({celeste})");
        }
    }
}
