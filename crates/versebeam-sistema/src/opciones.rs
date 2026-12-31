//! Lo que recuerda la app nueva y la de antes no conoce. Va en su propio
//! archivo: las dos se pueden usar en la misma computadora.

use crate::archivos::{carpeta_config, carpeta_lista, escribir};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub struct Opciones {
    /// Dónde está el himnario de la iglesia.
    pub himnario: Option<PathBuf>,
    /// Dónde buscar el material de la semana, si no es Descargas.
    pub semana: Option<PathBuf>,
    /// De dónde es la puesta de sol que se anuncia.
    pub lugar: Option<String>,
    pub volumen: u8,
    pub volumen_musica: u8,
}

impl Default for Opciones {
    fn default() -> Self {
        Self { himnario: None, semana: None, lugar: None, volumen: 100, volumen_musica: 60 }
    }
}

impl Opciones {
    fn de_texto(texto: &str) -> Self {
        let mut o = Self::default();
        for (clave, valor) in texto.lines().filter_map(|r| r.split_once('\t')) {
            let volumen = || valor.trim().parse().ok().filter(|v| *v <= 100);
            match clave {
                "himnario" => o.himnario = Some(valor.into()),
                "semana" => o.semana = Some(valor.into()),
                "lugar" => o.lugar = Some(valor.into()),
                "volumen" => o.volumen = volumen().unwrap_or(o.volumen),
                "musica" => o.volumen_musica = volumen().unwrap_or(o.volumen_musica),
                _ => {}
            }
        }
        o
    }

    fn a_texto(&self) -> String {
        let mut s = format!("volumen\t{}\nmusica\t{}\n", self.volumen, self.volumen_musica);
        for (clave, ruta) in [("himnario", &self.himnario), ("semana", &self.semana)] {
            if let Some(r) = ruta {
                s += &format!("{clave}\t{}\n", r.display());
            }
        }
        if let Some(l) = &self.lugar {
            s += &format!("lugar\t{l}\n");
        }
        s
    }

    pub fn leer() -> Self {
        let texto = carpeta_config().and_then(|d| std::fs::read_to_string(d.join("opciones.txt")).ok());
        texto.map_or_else(Self::default, |t| Self::de_texto(&t))
    }

    pub fn guardar(&self) -> Result<(), String> {
        escribir(&[(carpeta_lista()?.join("opciones.txt"), self.a_texto().into_bytes())])
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn ida_y_vuelta() {
        let o = Opciones {
            himnario: Some("C:\\Himnos y más".into()),
            semana: None,
            lugar: Some("Danlí, Honduras".into()),
            volumen: 80,
            volumen_musica: 5,
        };
        assert_eq!(Opciones::de_texto(&o.a_texto()), o);
        assert_eq!(Opciones::de_texto("volumen\t300\nzzz\nmusica\tx"), Opciones::default());
    }
}
