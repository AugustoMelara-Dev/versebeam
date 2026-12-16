//! Lo que la app recuerda entre un culto y otro: el último capítulo, el fondo,
//! el tamaño de la letra y si busca versiones nuevas. Se guarda como texto
//! simple (`clave<TAB>valor`); lo que no se entiende se ignora.

use crate::estado::Fondo;
use crate::maqueta::TAMANOS;

#[derive(Clone, Debug, PartialEq)]
pub struct Preferencias {
    /// Libro (0 = Génesis) y capítulo de la página.
    pub capitulo: (usize, u16),
    pub fondo: Fondo,
    pub tamano: i8,
    /// Al abrir, ver si hay una versión nueva (la única conexión de la app).
    pub buscar_novedades: bool,
    /// El logo chico en la esquina de cada versículo.
    pub logo_en_esquina: bool,
}

impl Default for Preferencias {
    fn default() -> Self {
        Self {
            capitulo: (crate::estado::JUAN, 3),
            fondo: Fondo::Lamina,
            tamano: 0,
            buscar_novedades: true,
            logo_en_esquina: false,
        }
    }
}

impl Preferencias {
    pub fn de_texto(texto: &str) -> Self {
        let mut p = Self::default();
        for linea in texto.lines() {
            let Some((clave, valor)) = linea.split_once('\t') else { continue };
            let valor = valor.trim();
            match clave {
                "capitulo" => {
                    if let Some((l, c)) = valor.split_once(' ')
                        && let (Ok(l), Ok(c)) = (l.parse(), c.parse())
                    {
                        p.capitulo = (l, c);
                    }
                }
                "fondo" => {
                    if let Some(f) = Fondo::TODOS.into_iter().find(|f| f.clave() == valor) {
                        p.fondo = f;
                    }
                }
                "letra" => {
                    if let Ok(t) = valor.parse::<i8>() {
                        p.tamano = t.clamp(*TAMANOS.start(), *TAMANOS.end());
                    }
                }
                "novedades" => p.buscar_novedades = valor != "no",
                "esquina" => p.logo_en_esquina = valor == "si",
                _ => {}
            }
        }
        p
    }

    pub fn a_texto(&self) -> String {
        format!(
            "capitulo\t{} {}\nfondo\t{}\nletra\t{}\nnovedades\t{}\nesquina\t{}\n",
            self.capitulo.0,
            self.capitulo.1,
            self.fondo.clave(),
            self.tamano,
            if self.buscar_novedades { "si" } else { "no" },
            if self.logo_en_esquina { "si" } else { "no" }
        )
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn ida_y_vuelta() {
        let p = Preferencias {
            capitulo: (18, 23),
            fondo: Fondo::Claro,
            tamano: -2,
            buscar_novedades: false,
            logo_en_esquina: true,
        };
        assert_eq!(Preferencias::de_texto(&p.a_texto()), p);
    }

    #[test]
    fn lo_roto_queda_como_al_principio() {
        let p = Preferencias::de_texto("capitulo\tveinte\nfondo\trosa\nletra\t99\nbasura\n");
        assert_eq!(p.capitulo, (crate::estado::JUAN, 3));
        assert_eq!(p.fondo, Fondo::Lamina);
        assert_eq!(p.tamano, *TAMANOS.end());
        assert!(p.buscar_novedades);
        assert!(!p.logo_en_esquina);
    }
}
