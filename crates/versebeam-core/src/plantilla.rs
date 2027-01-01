//! Programas para empezar: las partes de cada culto, en orden. Lo que se
//! proyecta queda por elegir; nada trae nombres ni textos de nadie.
//!
//! El orden es el que recomienda el Manual de la Iglesia, dicho con las
//! palabras de siempre. Cada iglesia lo cambia como quiera.

use crate::cita::Pasaje;
use crate::programa::{Cosa, Programa};
use crate::textos::t;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "camelCase"))]
pub enum Plantilla {
    /// Escuela Sabática y culto, con el orden largo.
    Sabado,
    Breve,
    Cena,
    Oracion,
    Jovenes,
    Campana,
}

/// Una parte: la clave de su nombre y, si el Manual lo dice, cuánto dura.
type Parte = (&'static str, Option<u16>);
type Seccion = (&'static str, &'static [Parte]);

const SABADO: &[Seccion] = &[
    (
        "programa.escuela",
        &[
            ("parte.bienvenida", None),
            ("parte.himno", None),
            ("parte.lectura", None),
            ("parte.oracion", None),
            ("parte.horizonte", None),
            ("parte.canto", None),
            ("parte.misionero", None),
            ("parte.informe", None),
            ("parte.memoria", None),
            ("parte.leccion", Some(30)),
            ("parte.himno", None),
            ("parte.oracion_final", None),
        ],
    ),
    (
        "programa.culto",
        &[
            ("parte.preludio", None),
            ("parte.anuncios", None),
            ("parte.entrada", None),
            ("parte.doxologia", None),
            ("parte.invocacion", None),
            ("parte.lectura", None),
            ("parte.himno", None),
            ("parte.oracion", None),
            ("parte.canto", None),
            ("parte.ofrenda", None),
            ("parte.consagracion", None),
            ("parte.sermon", None),
            ("parte.himno", None),
            ("parte.bendicion", None),
            ("parte.silencio", None),
            ("parte.posludio", None),
        ],
    ),
];

const BREVE: &[Seccion] = &[(
    "programa.culto",
    &[
        ("parte.anuncios", None),
        ("parte.himno", None),
        ("parte.oracion", None),
        ("parte.ofrenda", None),
        ("parte.canto", None),
        ("parte.sermon", None),
        ("parte.himno", None),
        ("parte.bendicion", None),
    ],
)];

const CENA: &[Seccion] = &[
    (
        "programa.culto",
        &[
            ("parte.anuncios", None),
            ("parte.himno", None),
            ("parte.oracion", None),
            ("parte.ofrenda", None),
            ("parte.sermon_corto", None),
        ],
    ),
    ("parte.lavamiento", &[("parte.lavamiento", None)]),
    (
        "plantilla.cena",
        &[("parte.himno", None), (INSTITUCION, None), ("parte.pan", None), ("parte.vino", None), ("parte.himno", None)],
    ),
];

const ORACION: &[Seccion] = &[(
    "plantilla.oracion",
    &[
        ("parte.himno", None),
        ("parte.oracion", None),
        ("parte.estudio", Some(20)),
        ("parte.testimonios", None),
        ("parte.orar", None),
        ("parte.himno", None),
        ("parte.oracion_final", None),
    ],
)];

const JOVENES: &[Seccion] = &[(
    "plantilla.jovenes",
    &[
        ("parte.bienvenida", None),
        ("parte.himno", None),
        ("parte.lectura", None),
        ("parte.oracion", None),
        ("parte.anuncios", None),
        ("parte.canto", None),
        ("parte.tema", None),
        ("parte.himno", None),
        ("parte.oracion_final", None),
    ],
)];

const CAMPANA: &[Seccion] = &[(
    "plantilla.campana",
    &[
        ("parte.bienvenida", None),
        ("parte.himno", None),
        ("parte.oracion", None),
        ("parte.testimonios", None),
        ("parte.canto", None),
        ("parte.lectura", None),
        ("parte.tema", None),
        ("parte.llamado", None),
        ("parte.oracion_final", None),
        ("parte.despedida", None),
    ],
)];

/// La lectura de la Santa Cena es siempre la misma: va lista para proyectar.
const INSTITUCION: &str = "1 Corintios 11:23-26";

impl Plantilla {
    pub const TODAS: [Self; 6] = [Self::Sabado, Self::Breve, Self::Cena, Self::Oracion, Self::Jovenes, Self::Campana];

    fn secciones(self) -> &'static [Seccion] {
        match self {
            Self::Sabado => SABADO,
            Self::Breve => BREVE,
            Self::Cena => CENA,
            Self::Oracion => ORACION,
            Self::Jovenes => JOVENES,
            Self::Campana => CAMPANA,
        }
    }

    pub fn nombre(self) -> &'static str {
        t(match self {
            Self::Sabado => "plantilla.sabado",
            Self::Breve => "plantilla.breve",
            Self::Cena => "plantilla.cena",
            Self::Oracion => "plantilla.oracion",
            Self::Jovenes => "plantilla.jovenes",
            Self::Campana => "plantilla.campana",
        })
    }

    pub fn programa(self) -> Programa {
        let secciones = self.secciones();
        let nombres: Vec<_> = secciones.iter().map(|(n, _)| (t(n).to_owned(), String::new())).collect();
        let mut p = Programa::con_secciones(&nombres);
        for (k, (_, partes)) in secciones.iter().enumerate() {
            for (clave, minutos) in *partes {
                let cosa = if *clave == INSTITUCION {
                    Some(Cosa::Pasaje(Pasaje { hasta: 26, ..Pasaje::versiculo(45, 11, 23) }))
                } else {
                    Cosa::momento(t(clave), "", *minutos)
                };
                cosa.and_then(|c| p.agregar(k, c));
            }
        }
        p
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Ninguna parte se pierde por una clave mal escrita, y el archivo la
    /// guarda y la lee igual.
    #[test]
    fn cada_plantilla_sale_entera() {
        for x in Plantilla::TODAS {
            let p = x.programa();
            let partes: usize = x.secciones().iter().map(|(_, s)| s.len()).sum();
            assert_eq!((p.secciones.len(), p.len()), (x.secciones().len(), partes), "{x:?}");
            assert!(!x.nombre().is_empty());
            assert_eq!(Programa::de_texto(&p.a_texto()), Some((p, 0)), "{x:?}");
        }
        let cena = Plantilla::Cena.programa();
        assert!(cena.filas().any(|f| f.cosa.titulo() == INSTITUCION), "el pasaje es ese");
    }
}
