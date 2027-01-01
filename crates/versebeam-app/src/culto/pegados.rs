//! Los versículos que la iglesia pega de otra versión.

use super::orden::en_hilo;
use super::*;
use versebeam_core::cita::Pasaje;
use versebeam_core::pegados::Lugar;
use versebeam_core::textos::tf;
use versebeam_sistema::archivos;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PegadoVista {
    lugar: Lugar,
    cita: String,
    version: &'static str,
    texto: String,
}

impl Culto {
    pub(super) fn ver_pegados(&mut self) {
        let uno = |((l, c, v), version, texto): (Lugar, _, &str)| PegadoVista {
            lugar: (l, c, v),
            cita: Pasaje::versiculo(l, c, v).titulo_en(self.base.idioma()),
            version,
            texto: texto.to_owned(),
        };
        self.pegados_vistos = Some(self.pegados.todos().map(uno).collect());
    }

    pub(super) fn pegar_versiculos(&mut self, version: &str, texto: &str) -> Vec<Tarea> {
        // Sin la Biblia leída no se sabe qué versículos hay.
        if self.leyendo {
            self.mesa.avisar_problema(t("biblia.cargando"));
            return Vec::new();
        }
        if self.pegados_sin_leer {
            // Guardar pisaría los que están en el disco.
            self.mesa.avisar_problema(t("pegados.no_se_tocan"));
            return Vec::new();
        }
        let mut p = self.pegados.clone();
        match p.pegar(version, texto, &self.base) {
            Ok(n) => {
                let dice =
                    if n == 1 { tf("pegados.sumado", &[&version]) } else { tf("pegados.sumados", &[&n, &version]) };
                self.cambiar_pegados(p, dice)
            }
            Err(e) => {
                self.mesa.avisar_problema(e);
                Vec::new()
            }
        }
    }

    pub(super) fn quitar_pegado(&mut self, lugar: Lugar) -> Vec<Tarea> {
        let mut p = self.pegados.clone();
        if self.leyendo || !p.quitar(lugar) {
            return Vec::new();
        }
        let (l, c, v) = lugar;
        self.cambiar_pegados(p, tf("pegados.quitado", &[&Pasaje::versiculo(l, c, v).titulo(), &self.base.nombre]))
    }

    /// Primero al disco. Lo que está en el proyector queda como está: el texto
    /// nuevo sale con lo próximo que se mande.
    fn cambiar_pegados(&mut self, p: Pegados, dice: String) -> Vec<Tarea> {
        if self.guardado.guarda
            && let Err(e) = archivos::guardar_pegados(&p)
        {
            self.mesa.avisar_problema(tf("error.guardar", &[&e]));
            return Vec::new();
        }
        self.pegados = p.clone();
        let base = self.base.clone();
        vec![en_hilo(move || {
            let b = p.sobre(&base);
            b.indice();
            Box::new(move |c| {
                // Dos cambios seguidos pueden terminar en otro orden.
                if c.pegados == p {
                    c.mesa.renovar_biblia(Arc::new(b));
                    // Recién ahora: lo que está en la lista ya sale al mandarlo.
                    c.ver_pegados();
                    c.vuelta += 1;
                    c.ajustes.cambio();
                    c.mesa.avisar(dice);
                }
                Vec::new()
            })
        })]
    }
}
