//! El logo de la iglesia y el archivo para llevar la configuración a otra
//! computadora. Todo es local: nada sale de la máquina.

use crate::{estado::Iglesia, preferencias::Preferencias};

/// Placa detrás del logo cuando no se vería sobre el fondo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Placa {
    Blanca,
    Oscura,
}

/// Luminancia media (0 a 1) de lo que se ve de un logo RGBA: los píxeles
/// casi transparentes no cuentan. `None` si es todo transparente.
pub fn luminancia_media(rgba: &[u8]) -> Option<f32> {
    let (mut suma, mut peso) = (0.0f64, 0.0f64);
    for p in rgba.as_chunks::<4>().0 {
        let a = f64::from(p[3]) / 255.0;
        if a < 0.1 {
            continue;
        }
        let l = (0.2126 * f64::from(p[0]) + 0.7152 * f64::from(p[1]) + 0.0722 * f64::from(p[2])) / 255.0;
        suma += l * a;
        peso += a;
    }
    (peso > 0.0).then(|| (suma / peso) as f32)
}

/// Un logo oscuro sobre fondo oscuro lleva placa blanca, y uno claro sobre
/// fondo claro, placa oscura. El logo nunca se recolorea.
pub fn placa(luminancia_logo: f32, fondo_oscuro: bool) -> Option<Placa> {
    match fondo_oscuro {
        true if luminancia_logo < 0.35 => Some(Placa::Blanca),
        false if luminancia_logo > 0.8 => Some(Placa::Oscura),
        _ => None,
    }
}

/// Lo que va en el archivo exportado.
#[derive(Clone, Debug, PartialEq)]
pub struct Paquete {
    pub iglesia: Option<Iglesia>,
    pub preferencias: Preferencias,
    /// Bytes del logo y su extensión (`png` o `svg`).
    pub logo: Option<(Vec<u8>, String)>,
}

const CABEZA: &str = "versebeam-config 1";

impl Paquete {
    pub fn a_texto(&self) -> String {
        let mut t = format!("{CABEZA}\n");
        if let Some(i) = &self.iglesia {
            let limpio = |s: &str| s.replace(['\t', '\n', '\r'], " ");
            t.push_str(&format!("nombre\t{}\nciudad\t{}\n", limpio(&i.nombre), limpio(&i.ciudad)));
        }
        t.push_str(&self.preferencias.a_texto());
        if let Some((bytes, ext)) = &self.logo {
            t.push_str(&format!("logo\t{ext}\t{}\n", base64(bytes)));
        }
        t
    }

    pub fn de_texto(texto: &str) -> Result<Self, String> {
        let mut lineas = texto.lines();
        if lineas.next().map(str::trim) != Some(CABEZA) {
            return Err("Ese archivo no es una configuración de Versebeam.".into());
        }
        let resto: Vec<&str> = lineas.collect();
        let mut iglesia = Iglesia::default();
        let mut logo = None;
        for l in &resto {
            match l.split_once('\t') {
                Some(("nombre", v)) => iglesia.nombre = v.trim().to_owned(),
                Some(("ciudad", v)) => iglesia.ciudad = v.trim().to_owned(),
                Some(("logo", v)) => {
                    let (ext, datos) = v.split_once('\t').ok_or("El logo del archivo está roto.")?;
                    if ext != "png" && ext != "svg" {
                        return Err("El logo tiene que ser PNG o SVG.".into());
                    }
                    let bytes = de_base64(datos.trim()).ok_or("El logo del archivo está roto.")?;
                    logo = Some((bytes, ext.to_owned()));
                }
                _ => {}
            }
        }
        Ok(Self {
            iglesia: (!iglesia.nombre.is_empty()).then_some(iglesia),
            preferencias: Preferencias::de_texto(&resto.join("\n")),
            logo,
        })
    }
}

const LETRAS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64(b: &[u8]) -> String {
    let mut s = String::with_capacity(b.len().div_ceil(3) * 4);
    for t in b.chunks(3) {
        let n =
            (u32::from(t[0]) << 16) | (u32::from(*t.get(1).unwrap_or(&0)) << 8) | u32::from(*t.get(2).unwrap_or(&0));
        for i in 0..4 {
            if i <= t.len() {
                s.push(LETRAS[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

fn de_base64(s: &str) -> Option<Vec<u8>> {
    let s = s.trim_end_matches('=');
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0);
    for c in s.bytes() {
        let v = LETRAS.iter().position(|&l| l == c)? as u32;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::estado::Fondo;

    #[test]
    fn logo_oscuro_sobre_oscuro_lleva_placa_blanca() {
        let negro = [10, 10, 10, 255].repeat(16);
        let l = luminancia_media(&negro).unwrap();
        assert_eq!(placa(l, true), Some(Placa::Blanca));
        assert_eq!(placa(l, false), None);
        let blanco = [250, 250, 250, 255].repeat(16);
        let l = luminancia_media(&blanco).unwrap();
        assert_eq!(placa(l, true), None);
        assert_eq!(placa(l, false), Some(Placa::Oscura));
    }

    #[test]
    fn lo_transparente_no_cuenta() {
        let mut px = [0, 0, 0, 0].repeat(100);
        px.extend([255, 255, 255, 255]);
        assert!(luminancia_media(&px).unwrap() > 0.99);
        assert_eq!(luminancia_media(&[0, 0, 0, 0]), None);
    }

    #[test]
    fn base64_de_ida_y_vuelta() {
        for n in 0..20 {
            let b: Vec<u8> = (0..n).map(|i| (i * 37 + 11) as u8).collect();
            assert_eq!(de_base64(&base64(&b)), Some(b));
        }
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(de_base64("no válido"), None);
    }

    #[test]
    fn el_paquete_vuelve_igual() {
        let p = Paquete {
            iglesia: Some(Iglesia { nombre: "Iglesia Central".into(), ciudad: "Tegucigalpa".into() }),
            preferencias: Preferencias { capitulo: (0, 1), fondo: Fondo::Oscuro, ..Default::default() },
            logo: Some((vec![0x89, b'P', b'N', b'G', 0, 255], "png".into())),
        };
        assert_eq!(Paquete::de_texto(&p.a_texto()), Ok(p));
        assert!(Paquete::de_texto("hola").is_err());
        assert!(Paquete::de_texto("versebeam-config 1\nlogo\texe\tAAAA\n").is_err());
    }
}
