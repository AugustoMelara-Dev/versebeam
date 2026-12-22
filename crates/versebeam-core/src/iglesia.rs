//! El logo de la iglesia y el archivo para llevar la configuración a otra
//! computadora. Todo es local: nada sale de la máquina.

use crate::{
    cancion::{self, Cancion},
    color::{self, Rgb},
    estado::Iglesia,
    preferencias::Preferencias,
    textos::t,
};
use std::sync::Arc;

/// Placa detrás del logo cuando no se vería sobre el fondo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placa {
    Blanca,
    Oscura,
    /// Gris: para un logo con partes negras y partes blancas a la vez.
    Media,
}

impl Placa {
    pub const TODAS: [Placa; 3] = [Placa::Blanca, Placa::Oscura, Placa::Media];

    pub fn color(self) -> Rgb {
        match self {
            Placa::Blanca => [255; 3],
            Placa::Oscura => color::NOCHE,
            Placa::Media => [0x76; 3],
        }
    }
}

/// Con menos contraste que esto, una parte del logo no se distingue del fondo.
const SE_DISTINGUE: f32 = 1.6;
/// Cuánto del logo se puede perder sin que haga falta una placa.
const SE_PUEDE_PERDER: f32 = 0.05;

/// Qué parte del logo (0 a 1) se confunde con el fondo. Cuenta lo que tiene
/// poco contraste con el fondo y además lo toca: las letras negras adentro
/// de un escudo blanco se ven aunque el fondo sea negro.
pub fn perdido(rgba: &[u8], ancho: usize, fondo: Rgb) -> f32 {
    let (px, _) = rgba.as_chunks::<4>();
    let alto = px.len() / ancho.max(1);
    let l_fondo = color::luminancia(fondo);
    let vacio = |i: usize| px[i][3] < 26;
    let confunde = |i: usize| {
        let a = u32::from(px[i][3]);
        let c = std::array::from_fn(|k| ((u32::from(px[i][k]) * a + u32::from(fondo[k]) * (255 - a)) / 255) as u8);
        color::contraste(color::luminancia(c), l_fondo) < SE_DISTINGUE
    };
    let mut visto = vec![false; px.len()];
    let mut cola: Vec<usize> = Vec::new();
    // Se entra desde el borde de la imagen y desde lo transparente.
    for (i, visto) in visto.iter_mut().enumerate().take(alto * ancho) {
        let (x, y) = (i % ancho, i / ancho);
        if vacio(i) || ((x == 0 || y == 0 || x + 1 == ancho || y + 1 == alto) && confunde(i)) {
            *visto = true;
            cola.push(i);
        }
    }
    let (mut perdido, mut total) = (0u64, 0u64);
    while let Some(i) = cola.pop() {
        if !vacio(i) {
            perdido += u64::from(px[i][3]);
        }
        let (x, y) = (i % ancho, i / ancho);
        let vecinos = [
            (x > 0).then(|| i - 1),
            (x + 1 < ancho).then_some(i + 1),
            (y > 0).then(|| i - ancho),
            (y + 1 < alto).then_some(i + ancho),
        ];
        for v in vecinos.into_iter().flatten() {
            if !visto[v] && confunde(v) {
                visto[v] = true;
                cola.push(v);
            }
        }
    }
    for p in px.iter().filter(|p| p[3] >= 26) {
        total += u64::from(p[3]);
    }
    if total == 0 { 0.0 } else { perdido as f32 / total as f32 }
}

/// La placa que hace falta para que el logo se vea entero sobre todos esos
/// fondos, o ninguna. El logo nunca se recolorea.
pub fn placa(rgba: &[u8], ancho: usize, fondos: &[Rgb]) -> Option<Placa> {
    let sin = fondos.iter().map(|&f| perdido(rgba, ancho, f)).fold(0.0, f32::max);
    if sin <= SE_PUEDE_PERDER {
        return None;
    }
    let con = Placa::TODAS.map(|p| (perdido(rgba, ancho, p.color()), p));
    let alcanza = con.iter().find(|(x, _)| *x <= SE_PUEDE_PERDER);
    let (x, p) = *alcanza.or_else(|| con.iter().min_by(|a, b| a.0.total_cmp(&b.0)))?;
    (x < sin).then_some(p)
}

/// Lo que va en el archivo exportado.
#[derive(Clone, Debug, PartialEq)]
pub struct Paquete {
    pub iglesia: Option<Iglesia>,
    pub preferencias: Preferencias,
    /// Bytes del logo y su extensión (`png` o `svg`).
    pub logo: Option<(Vec<u8>, String)>,
    /// La foto de fondo (JPG), si eligió una.
    pub foto: Option<Vec<u8>>,
    /// Las canciones y los anuncios de la iglesia.
    pub canciones: Vec<Arc<Cancion>>,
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
        if let Some(bytes) = &self.foto {
            t.push_str(&format!("foto\t{}\n", base64(bytes)));
        }
        if !self.canciones.is_empty() {
            t.push_str(&format!("canciones\t{}\n", base64(cancion::a_texto(&self.canciones).as_bytes())));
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
        let (mut logo, mut foto) = (None, None);
        let mut canciones = Vec::new();
        for l in &resto {
            match l.split_once('\t') {
                Some(("nombre", v)) => iglesia.nombre = v.trim().to_owned(),
                Some(("ciudad", v)) => iglesia.ciudad = v.trim().to_owned(),
                Some(("foto", v)) => {
                    foto = Some(de_base64(v.trim()).ok_or("La foto de fondo del archivo está rota.")?);
                }
                Some(("canciones", v)) => {
                    let leidas = de_base64(v.trim()).and_then(|b| String::from_utf8(b).ok());
                    match leidas.as_deref().and_then(cancion::de_texto) {
                        Some((c, 0)) => canciones = c,
                        _ => return Err(t("error.canciones_rotas").to_owned()),
                    }
                }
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
            foto,
            canciones,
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

    const NOCHE: &[Rgb] = &[color::NOCHE];
    const DIA: &[Rgb] = &[[255; 3]];

    /// Un logo dibujado con letras: `.` nada, `n` negro, `b` blanco, `r` rojo.
    fn logo(filas: &[&str]) -> (Vec<u8>, usize) {
        let px = |c| match c {
            'n' => [10, 10, 10, 255],
            'b' => [250, 250, 250, 255],
            'r' => [230, 60, 50, 255],
            _ => [0, 0, 0, 0],
        };
        (filas.iter().flat_map(|f| f.chars()).flat_map(px).collect(), filas[0].len())
    }

    #[test]
    fn logo_oscuro_sobre_oscuro_lleva_placa_blanca() {
        let (negro, w) = logo(&["nnnn", "nnnn"]);
        assert_eq!(placa(&negro, w, NOCHE), Some(Placa::Blanca));
        assert_eq!(placa(&negro, w, DIA), None);
        let (blanco, w) = logo(&["bbbb", "bbbb"]);
        assert_eq!(placa(&blanco, w, NOCHE), None);
        assert_eq!(placa(&blanco, w, DIA), Some(Placa::Oscura));
    }

    /// M4: decidía por la luminancia media, y un logo mitad negro y mitad
    /// blanco no llevaba placa: la mitad negra se perdía.
    #[test]
    fn logo_con_negro_y_blanco_se_ve_entero() {
        let (px, w) = logo(&["nnn.bbb", "nnn.bbb"]);
        assert_eq!(placa(&px, w, NOCHE), Some(Placa::Media));
        assert_eq!(placa(&px, w, DIA), Some(Placa::Media));
        // Un ícono de color con las letras negras: en fondo oscuro, blanca.
        let (px, w) = logo(&["rr.nnnn", "rr.nnnn"]);
        assert_eq!(placa(&px, w, NOCHE), Some(Placa::Blanca));
        assert_eq!(placa(&px, w, DIA), None);
    }

    /// Lo de adentro de un escudo se ve por el escudo, no por el fondo.
    #[test]
    fn logo_negro_dentro_de_un_escudo_blanco_no_necesita_placa() {
        let (px, w) = logo(&["bbbbbb", "bnnnnb", "bnbbnb", "bnnnnb", "bbbbbb"]);
        assert_eq!(placa(&px, w, NOCHE), None);
        assert_eq!(placa(&px, w, DIA), Some(Placa::Oscura));
    }

    #[test]
    fn lo_transparente_no_cuenta() {
        let (px, w) = logo(&["......", ".b....", "......"]);
        assert_eq!(perdido(&px, w, color::NOCHE), 0.0);
        assert_eq!(perdido(&px, w, [255; 3]), 1.0);
        assert_eq!(perdido(&[0, 0, 0, 0], 1, color::NOCHE), 0.0);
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
            foto: Some(vec![0xFF, 0xD8, 1, 2]),
            canciones: vec![Arc::new(Cancion::new("Santo", "", "Uno\n\nDos", false).unwrap())],
        };
        assert_eq!(Paquete::de_texto(&p.a_texto()), Ok(p));
        assert!(Paquete::de_texto("hola").is_err());
        assert!(Paquete::de_texto("versebeam-config 1\ncanciones\tAAAA\n").is_err(), "canciones rotas");
        assert!(Paquete::de_texto("versebeam-config 1\nlogo\texe\tAAAA\n").is_err());
    }
}
