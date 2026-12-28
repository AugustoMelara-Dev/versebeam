//! Los archivos del programa que ya no están: se movieron, se borraron o se
//! sacó la memoria USB. Se mira en otro hilo, porque un disco puede tardar.

use super::orden::en_hilo;
use super::*;
use std::collections::HashSet;

/// Cada cuánto se vuelve a mirar, en milisegundos.
const CADA: u64 = 10_000;

#[derive(Default)]
pub struct Faltan {
    mirando: bool,
    mirado: Option<u64>,
    /// Con qué programa y qué cosa lista se miró.
    clave: (u64, String),
}

impl Culto {
    pub(super) fn mirar_si_faltan(&mut self) -> Vec<Tarea> {
        if self.faltan.mirando {
            return Vec::new();
        }
        let ruta = |c: &Cosa| match c {
            Cosa::Medio(m) => Some(m.ruta.clone()),
            _ => None,
        };
        let listo = self.mesa.listo().and_then(|l| ruta(&l.cosa));
        let clave = (self.mesa.cambios().programa, listo.clone().unwrap_or_default());
        let ahora = self.mesa.ahora();
        if clave == self.faltan.clave && self.faltan.mirado.is_some_and(|t| ahora < t + CADA) {
            return Vec::new();
        }
        (self.faltan.clave, self.faltan.mirado) = (clave, Some(ahora));
        let rutas: HashSet<String> = self.mesa.programa.filas().filter_map(|f| ruta(&f.cosa)).chain(listo).collect();
        if rutas.is_empty() {
            return Vec::new();
        }
        self.faltan.mirando = true;
        vec![en_hilo(move || {
            // Si no se pudo saber, se supone que está: al abrirlo se verá.
            let no_esta = |r: &String| std::path::Path::new(r).try_exists().is_ok_and(|si| !si);
            let hay: HashSet<String> = rutas.into_iter().filter(no_esta).collect();
            Box::new(move |c| {
                c.faltan.mirando = false;
                if c.mesa.poner_faltan(hay) {
                    c.enviado.programa = None;
                }
                Vec::new()
            })
        })]
    }
}
