//! La puesta de sol del viernes y del sábado, como un aviso del programa.

use super::*;
use versebeam_core::mesa::Accion;
use versebeam_core::sol;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SolVista {
    lugar: String,
    /// Las horas, si se entendió el lugar.
    dice: Option<String>,
    ciudades: Vec<&'static str>,
}

/// Las dos puestas, y el lugar como se guarda.
fn horas(lugar: &str) -> Option<(String, String)> {
    let (l, nombre) = sol::lugar(lugar)?;
    Some((nombre.map_or_else(|| lugar.trim().to_owned(), str::to_owned), reloj::puestas_del_sabado(l)?))
}

impl Culto {
    pub(super) fn ver_sol(&mut self, lugar: String) {
        let lugar = if lugar.is_empty() { self.opciones.lugar.clone().unwrap_or_default() } else { lugar };
        self.sol = Some(SolVista {
            dice: horas(&lugar).map(|h| h.1),
            lugar,
            ciudades: sol::CIUDADES.iter().map(|c| c.0).collect(),
        });
    }

    pub(super) fn agregar_sol(&mut self, seccion: usize, lugar: &str) -> Vec<Tarea> {
        let Some((lugar, texto)) = horas(lugar) else {
            self.mesa.avisar_problema(t("sol.no_se"));
            return Vec::new();
        };
        self.opciones.lugar = Some(lugar);
        // La iglesia no ve el título: tiene que decirlo el texto.
        let texto = format!("{}\n{texto}", t("sol"));
        self.de_la_mesa(Accion::AgregarAviso { seccion, titulo: t("sol").to_owned(), texto })
    }
}
