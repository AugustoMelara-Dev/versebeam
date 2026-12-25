//! Lo que se le pide a lo ya dibujado: mover la página y pasar de campo.

use super::*;

/// Mueve la página hasta el comienzo exacto de un versículo.
pub struct AlVersiculo {
    filas: Vec<iced::widget::Id>,
    contenido: Option<f32>,
    fila: Option<(usize, f32)>,
}

impl AlVersiculo {
    pub fn new(desde: u16) -> Self {
        // Si un versículo está vacío no tiene fila: sirve el siguiente.
        let filas = (desde..desde.saturating_add(4)).map(fila_id).collect();
        Self { filas, contenido: None, fila: None }
    }
}

impl iced::advanced::widget::Operation for AlVersiculo {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn iced::advanced::widget::Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        id: Option<&iced::widget::Id>,
        _: Rectangle,
        contenido: Rectangle,
        _: iced::Vector,
        _: &mut dyn iced::advanced::widget::operation::Scrollable,
    ) {
        if id == Some(&iced::widget::Id::new(LISTA)) {
            self.contenido = Some(contenido.y);
        }
    }

    fn container(&mut self, id: Option<&iced::widget::Id>, limites: Rectangle) {
        if let Some(i) = id.and_then(|id| self.filas.iter().position(|f| f == id))
            && self.fila.is_none_or(|(j, _)| i < j)
        {
            self.fila = Some((i, limites.y));
        }
    }

    fn finish(&self) -> iced::advanced::widget::operation::Outcome<()> {
        use iced::advanced::widget::operation::{Outcome, scrollable::scroll_to};
        match (self.contenido, self.fila) {
            (Some(c), Some((_, y))) => Outcome::Chain(Box::new(scroll_to(
                iced::widget::Id::new(LISTA),
                iced::widget::scrollable::AbsoluteOffset { x: None, y: Some((y - c).max(0.0)) },
            ))),
            _ => Outcome::None,
        }
    }
}

/// Un clic afuera le saca el foco al campo: si después nadie lo tiene, vuelve
/// al que corresponde. Con el formulario abierto, el buscador de atrás no cuenta.
pub struct SiNadie {
    campo: iced::widget::Id,
    alguno: bool,
}

impl SiNadie {
    pub fn new(campo: iced::widget::Id) -> Self {
        Self { campo, alguno: false }
    }
}

impl iced::advanced::widget::Operation for SiNadie {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn iced::advanced::widget::Operation)) {
        operate(self);
    }

    fn focusable(
        &mut self,
        id: Option<&iced::widget::Id>,
        _: Rectangle,
        campo: &mut dyn iced::advanced::widget::operation::Focusable,
    ) {
        let buscador = iced::widget::Id::new(BUSCAR);
        let de_atras = self.campo != buscador && id == Some(&buscador);
        self.alguno |= campo.is_focused() && !de_atras;
    }

    fn finish(&self) -> iced::advanced::widget::operation::Outcome<()> {
        use iced::advanced::widget::operation::{Outcome, focusable::focus};
        if self.alguno {
            return Outcome::None;
        }
        Outcome::Chain(Box::new(focus(self.campo.clone())))
    }
}

/// Tab y Shift Tab entre los campos de Ajustes y de la guía. No sirve el de
/// iced: pasa también por el buscador, que está detrás.
pub struct PasarCampo {
    adelante: bool,
    hay: Vec<iced::widget::Id>,
    en: Option<usize>,
}

impl PasarCampo {
    pub fn new(adelante: bool) -> Self {
        Self { adelante, hay: Vec::new(), en: None }
    }
}

impl iced::advanced::widget::Operation for PasarCampo {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn iced::advanced::widget::Operation)) {
        operate(self);
    }

    fn focusable(
        &mut self,
        id: Option<&iced::widget::Id>,
        _: Rectangle,
        campo: &mut dyn iced::advanced::widget::operation::Focusable,
    ) {
        let Some(id) = id.filter(|id| **id != iced::widget::Id::new(BUSCAR)) else { return };
        if campo.is_focused() {
            self.en = Some(self.hay.len());
        }
        self.hay.push(id.clone());
    }

    fn finish(&self) -> iced::advanced::widget::operation::Outcome<()> {
        use iced::advanced::widget::operation::{Outcome, focusable::focus};
        let n = self.hay.len();
        if n == 0 {
            return Outcome::None;
        }
        let i = match (self.en, self.adelante) {
            (Some(i), true) => (i + 1) % n,
            (Some(i), false) => (i + n - 1) % n,
            (None, true) => 0,
            (None, false) => n - 1,
        };
        Outcome::Chain(Box::new(focus(self.hay[i].clone())))
    }
}
