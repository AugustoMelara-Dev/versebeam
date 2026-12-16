//! El ícono y la séptima columna: siete arcos de luz que suben desde abajo.

/// Colores de la columna con un versículo (en calma) y en la portada (encendida).
pub const CALMA: [u32; 7] = [0x003B5C, 0x054263, 0x0A4A6B, 0x105374, 0x175D7F, 0x20698B, 0x3381A6];
pub const LUZ: [u32; 7] = [0x003B5C, 0x06496D, 0x0E597F, 0x1B6B92, 0x3381A6, 0x5B9DBD, 0xF3F8FA];
/// Radios de los arcos de la columna, respecto al alto; centro en la esquina inferior derecha.
pub const RADIOS: [f32; 7] = [0.0, 0.86, 0.69, 0.53, 0.385, 0.255, 0.14];
/// Radios del ícono en un cuadro de 64, centro abajo al medio. A 16 px quedan tres arcos.
const ICONO: [f32; 7] = [0.0, 58.0, 47.0, 37.0, 27.5, 18.5, 10.0];
const ICONO_CHICO: [(f32, usize); 3] = [(54.0, 2), (36.0, 4), (16.0, 6)];

/// Píxeles RGBA de un ícono de `n`×`n`, con bordes redondeados y suavizado.
pub fn pixeles(n: u32) -> Vec<u8> {
    let arcos: Vec<(f32, usize)> = if n <= 16 { ICONO_CHICO.to_vec() } else { (1..7).map(|i| (ICONO[i], i)).collect() };
    let escala = 64.0 / n as f32;
    let mut out = Vec::with_capacity((n * n * 4) as usize);
    const M: u32 = 4;
    for y in 0..n {
        for x in 0..n {
            let (mut rgb, mut cubre) = ([0.0f32; 3], 0.0f32);
            for sy in 0..M {
                for sx in 0..M {
                    let px = (x as f32 + (sx as f32 + 0.5) / M as f32) * escala;
                    let py = (y as f32 + (sy as f32 + 0.5) / M as f32) * escala;
                    if !dentro_redondeado(px, py, 64.0, 14.0) {
                        continue;
                    }
                    let d = ((px - 32.0).powi(2) + (py - 64.0).powi(2)).sqrt();
                    let color = arcos.iter().rev().find(|(r, _)| d <= *r).map_or(LUZ[0], |&(_, i)| LUZ[i]);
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
    out
}

fn dentro_redondeado(x: f32, y: f32, lado: f32, r: f32) -> bool {
    let cx = x.clamp(r, lado - r);
    let cy = y.clamp(r, lado - r);
    (x - cx).powi(2) + (y - cy).powi(2) <= r * r
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn icono_esquinas_transparentes_y_luz_abajo_al_medio() {
        for n in [16, 24, 32, 48, 256] {
            let p = pixeles(n);
            assert_eq!(p.len(), (n * n * 4) as usize);
            assert_eq!(p[3], 0, "la esquina de {n} es transparente");
            let abajo = (((n - 1) * n + n / 2) * 4) as usize;
            assert_eq!(&p[abajo..abajo + 4], &[0xF3, 0xF8, 0xFA, 255], "a {n} px abajo al medio está el arco claro");
        }
    }
}
