//! Lo que la app recuerda entre un culto y otro: el último capítulo, el fondo,
//! el tamaño de la letra y si busca versiones nuevas. Se guarda como texto
//! simple (`clave<TAB>valor`); lo que no se entiende se ignora.

use crate::estado::{Fondo, Propio};
use crate::maqueta::{Apariencia, TAMANOS};

#[derive(Clone, Debug, PartialEq)]
pub struct Preferencias {
    /// Libro (0 = Génesis) y capítulo de la página.
    pub capitulo: (usize, u16),
    pub fondo: Fondo,
    /// El color o la foto que eligió la iglesia.
    pub propio: Option<Propio>,
    pub tamano: i8,
    /// Al abrir, ver si hay una versión nueva (la única conexión de la app).
    pub buscar_novedades: bool,
    /// El logo chico en la esquina de cada versículo.
    pub logo_en_esquina: bool,
    /// La letra y la alineación de la proyección.
    pub apariencia: Apariencia,
}

impl Default for Preferencias {
    fn default() -> Self {
        Self {
            capitulo: (crate::estado::JUAN, 3),
            fondo: Fondo::Lamina,
            propio: None,
            tamano: 0,
            buscar_novedades: true,
            logo_en_esquina: false,
            apariencia: Apariencia::default(),
        }
    }
}

impl Preferencias {
    pub fn de_texto(texto: &str) -> Self {
        let mut p = Self::default();
        let mut con_propio = false;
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
                "propio" => p.propio = Propio::de_texto(valor),
                "fondo" => {
                    con_propio = valor == "propio";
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
                "tipo" => p.apariencia.sans = valor == "sin",
                "alineacion" => p.apariencia.centro = valor == "centro",
                "esquina" => p.logo_en_esquina = valor == "si",
                _ => {}
            }
        }
        // «propio» sin decir cuál no es nada: queda el de siempre.
        if let Some(x) = p.propio.filter(|_| con_propio) {
            p.fondo = Fondo::Propio(x);
        }
        p
    }

    pub fn a_texto(&self) -> String {
        let propio = self.propio.map_or(String::new(), |p| format!("propio\t{}\n", p.a_texto()));
        format!(
            "capitulo\t{} {}\nfondo\t{}\nletra\t{}\nnovedades\t{}\nesquina\t{}\ntipo\t{}\nalineacion\t{}\n{propio}",
            self.capitulo.0,
            self.capitulo.1,
            self.fondo.clave(),
            self.tamano,
            if self.buscar_novedades { "si" } else { "no" },
            if self.logo_en_esquina { "si" } else { "no" },
            if self.apariencia.sans { "sin" } else { "con" },
            if self.apariencia.centro { "centro" } else { "izquierda" }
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
            propio: Some(Propio::Foto(0xABC)),
            tamano: -2,
            buscar_novedades: false,
            logo_en_esquina: true,
            apariencia: Apariencia { sans: true, centro: true },
        };
        assert_eq!(Preferencias::de_texto(&p.a_texto()), p);
        for x in [Propio::Color([0, 0x1A, 0xFF]), Propio::Foto(u64::MAX)] {
            let p = Preferencias { fondo: Fondo::Propio(x), propio: Some(x), ..p };
            assert_eq!(Preferencias::de_texto(&p.a_texto()), p);
        }
    }

    #[test]
    fn lo_roto_queda_como_al_principio() {
        let p = Preferencias::de_texto("capitulo\tveinte\nfondo\trosa\nletra\t99\nbasura\n");
        assert_eq!(p.capitulo, (crate::estado::JUAN, 3));
        assert_eq!(p.fondo, Fondo::Lamina);
        for roto in ["fondo\tpropio\n", "fondo\tpropio\npropio\tcolor zzz\n", "propio\tfoto\nfondo\tpropio\n"] {
            let p = Preferencias::de_texto(roto);
            assert_eq!((p.fondo, p.propio), (Fondo::Lamina, None), "{roto}");
        }
        assert_eq!(p.tamano, *TAMANOS.end());
        assert!(p.buscar_novedades);
        assert!(!p.logo_en_esquina);
        assert_eq!(Preferencias::de_texto("tipo\trara\nalineacion\t\n").apariencia, Apariencia::default());
    }
}
