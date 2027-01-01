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
    pub volumen: u8,
    pub volumen_musica: u8,
    /// Los himnos salen con su música.
    pub con_musica: bool,
    /// El programa a la vista. `None`: cuando hay algo en él.
    pub programa: Option<bool>,
    /// Cómo se llama la Biblia que abrió la iglesia.
    pub biblia_propia: Option<String>,
    /// Las dos Biblias que se usan, si ninguna es la de siempre: una está en
    /// `segunda.txt` y esta es la otra.
    pub companera: Option<String>,
    /// Con qué nombre se guarda solo el programa de hoy: a la tarde puede
    /// haber otro.
    pub del_dia: Option<String>,
    /// Por qué fila iba: si se cierra todo en medio del culto, sigue de ahí.
    pub iba: Option<usize>,
}

impl Default for Opciones {
    fn default() -> Self {
        Self {
            himnario: None,
            semana: None,
            volumen: 100,
            volumen_musica: 60,
            con_musica: true,
            programa: None,
            biblia_propia: None,
            companera: None,
            del_dia: None,
            iba: None,
        }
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
                "volumen" => o.volumen = volumen().unwrap_or(o.volumen),
                "musica" => o.volumen_musica = volumen().unwrap_or(o.volumen_musica),
                "himnos" => o.con_musica = valor.trim() != "letra",
                "programa" => o.programa = Some(valor.trim() == "si"),
                "biblia" => o.biblia_propia = Some(valor.trim().to_owned()).filter(|v| !v.is_empty()),
                "companera" => o.companera = Some(valor.trim().to_owned()).filter(|v| !v.is_empty()),
                "hoy" => o.del_dia = Some(valor.trim().to_owned()).filter(|v| !v.is_empty()),
                "iba" => o.iba = valor.trim().parse().ok(),
                _ => {}
            }
        }
        o
    }

    fn a_texto(&self) -> String {
        let mut s = format!("volumen\t{}\nmusica\t{}\n", self.volumen, self.volumen_musica);
        if !self.con_musica {
            s += "himnos\tletra\n";
        }
        if let Some(p) = self.programa {
            s += if p { "programa\tsi\n" } else { "programa\tno\n" };
        }
        if let Some(b) = &self.biblia_propia {
            s += &format!("biblia\t{}\n", b.replace(['\t', '\n', '\r'], " "));
        }
        if let Some(b) = &self.companera {
            s += &format!("companera\t{b}\n");
        }
        if let Some(d) = &self.del_dia {
            s += &format!("hoy\t{d}\n");
        }
        if let Some(i) = self.iba {
            s += &format!("iba\t{i}\n");
        }
        for (clave, ruta) in [("himnario", &self.himnario), ("semana", &self.semana)] {
            if let Some(r) = ruta {
                s += &format!("{clave}\t{}\n", r.display());
            }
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
            volumen: 80,
            volumen_musica: 5,
            con_musica: false,
            programa: Some(false),
            biblia_propia: Some("Mi versión".into()),
            companera: Some("gomez".into()),
            del_dia: Some("2027-01-02 (2)".into()),
            iba: Some(4),
        };
        assert_eq!(Opciones::de_texto(&o.a_texto()), o);
        assert_eq!(Opciones::de_texto("volumen\t300\nzzz\nmusica\tx"), Opciones::default());
    }
}
