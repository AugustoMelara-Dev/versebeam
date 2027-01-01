//! El material de la semana: se mira la carpeta de descargas y se propone. Al
//! programa entra solo lo que el operador elige.

use super::orden::en_hilo;
use super::*;
use std::collections::HashSet;
use versebeam_core::programa::Medio;
use versebeam_core::semana::{Propuesta, Que, proponer};
use versebeam_core::textos::tf;
use versebeam_sistema::semana as carpeta;

/// Cada cuánto se vuelve a mirar, en milisegundos.
const CADA: u64 = 60_000;

#[derive(Default)]
pub struct Semana {
    pub propuestas: Vec<Propuesta>,
    /// A esto ya se le dijo que no.
    no: HashSet<String>,
    /// Cuándo se miró, en el reloj de la mesa.
    mirado: Option<u64>,
    mirando: bool,
    /// Cambió algo desde la última vez que se armó la vista.
    cambio: bool,
    /// El programa con que se armó: lo agregado deja de ofrecerse.
    programa: u64,
}

/// Una elegida, con la sección donde va.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct Elegida {
    pub id: String,
    pub seccion: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SemanaVista {
    /// Dónde se busca, y si la eligió la iglesia.
    carpeta: String,
    propia: bool,
    /// Lo reconocido que todavía no se contestó.
    nuevas: usize,
    propuestas: Vec<PropuestaVista>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
struct PropuestaVista {
    id: String,
    que: Que,
    #[serde(flatten)]
    cosa: vista::CosaVista,
    /// Por qué se propone.
    porque: String,
    seccion: usize,
    elegida: bool,
}

impl Culto {
    fn carpeta_de_la_semana(&self) -> Option<std::path::PathBuf> {
        self.opciones.semana.clone().or_else(carpeta::descargas)
    }

    /// Mira la carpeta otra vez, en otro hilo.
    pub(super) fn mirar_la_semana(&mut self) -> Vec<Tarea> {
        let Some(r) = self.carpeta_de_la_semana().filter(|_| !self.semana.mirando) else { return Vec::new() };
        self.semana.mirando = true;
        self.semana.mirado = Some(self.mesa.ahora());
        vec![en_hilo(move || {
            let hay = carpeta::mirar(&r);
            let (hoy, sabado, n) = reloj::semana();
            Box::new(move |c| {
                c.semana.mirando = false;
                let p = proponer(&hay, hoy, sabado, n, &c.mesa.programa);
                // «misionero» en el buscador también los encuentra.
                c.mesa.biblioteca = p.iter().map(|x| x.medio.clone()).collect();
                if p != c.semana.propuestas {
                    c.semana.propuestas = p;
                    c.semana.cambio = true;
                }
                Vec::new()
            })
        })]
    }

    /// Mientras nadie presenta, se fija de vez en cuando si llegó algo.
    pub(super) fn semana_de_vez_en_cuando(&mut self) -> Vec<Tarea> {
        let toca = self.semana.mirado.is_some_and(|t| self.mesa.ahora() > t + CADA);
        if toca && !self.mesa.al_aire() { self.mirar_la_semana() } else { Vec::new() }
    }

    pub(super) fn agregar_la_semana(&mut self, elegidas: &[Elegida]) {
        let ruta = |id: &str| self.ruta(id);
        let hay: Vec<(usize, Medio)> = elegidas
            .iter()
            .filter_map(|e| {
                let r = ruta(&e.id)?;
                let p = self.semana.propuestas.iter().find(|p| p.medio.ruta == r)?;
                Some((e.seccion, p.medio.clone()))
            })
            .collect();
        self.mesa.listo_el_formulario();
        if hay.is_empty() {
            return;
        }
        // Lo que no se eligió ya se contestó: no se vuelve a avisar.
        self.no_por_ahora();
        self.mesa.agregar_en_secciones(hay);
    }

    /// El aviso se va; el material sigue en «Agregar».
    pub(super) fn no_por_ahora(&mut self) {
        self.semana.no.extend(self.semana.propuestas.iter().map(|p| p.medio.ruta.clone()));
        self.semana.cambio = true;
    }

    pub(super) fn carpeta_elegida_para_la_semana(&mut self, r: Option<std::path::PathBuf>) -> Vec<Tarea> {
        self.opciones.semana = r;
        self.semana.cambio = true;
        self.semana.mirando = false;
        self.mirar_la_semana()
    }

    /// `None`: no cambió nada desde la última vez.
    pub(super) fn vista_de_la_semana(&mut self) -> Option<SemanaVista> {
        let programa = self.mesa.cambios().programa;
        let de_nuevo = !self.enviado.partes.contains_key(&(Para::Panel, "semana"));
        let otro = std::mem::replace(&mut self.semana.programa, programa) != programa;
        if !std::mem::take(&mut self.semana.cambio) && !otro && !de_nuevo {
            return None;
        }
        let hoy = reloj::semana().0;
        // Lo que se agregó por otro lado ya no se ofrece.
        let esta = |r: &str| self.mesa.programa.filas().any(|f| matches!(&f.cosa, Cosa::Medio(m) if m.ruta == r));
        let faltan: Vec<Propuesta> = self.semana.propuestas.iter().filter(|p| !esta(&p.medio.ruta)).cloned().collect();
        let nuevas = faltan.iter().filter(|p| p.que != Que::Otro && !self.semana.no.contains(&p.medio.ruta)).count();
        let propuestas = faltan
            .into_iter()
            .map(|p| PropuestaVista {
                id: Self::id_de(&mut self.medios, &p.medio.ruta),
                porque: match hoy - p.dia {
                    _ if p.lo_dice => t("semana.lo_dice").to_owned(),
                    ..=0 => t("semana.hoy").to_owned(),
                    1 => t("semana.ayer").to_owned(),
                    n => tf("semana.hace", &[&n]),
                },
                que: p.que,
                seccion: p.seccion.min(self.mesa.programa.secciones.len().saturating_sub(1)),
                elegida: p.elegida,
                cosa: vista::CosaVista::de(&self.mesa, &Cosa::Medio(p.medio)),
            })
            .collect();
        let carpeta = self.carpeta_de_la_semana().map(|r| r.display().to_string()).unwrap_or_default();
        Some(SemanaVista { carpeta, propia: self.opciones.semana.is_some(), nuevas, propuestas })
    }
}
