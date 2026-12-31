//! Lo que la mesa (`crate::mesa`) le pide al estado sin pasar por el buscador:
//! poner algo al aire, dejarlo en negro y saber cómo se vería. Acá no se decide
//! nada: qué sale y cuándo lo decide la mesa.

use super::*;

impl Estado {
    /// Deja la proyección abierta y en negro.
    pub fn abrir_sesion(&mut self) {
        self.empezar();
        self.refrescar();
    }

    pub fn cerrar_sesion(&mut self) {
        self.terminar();
        self.refrescar();
    }

    /// Con una sola pantalla: si la proyección tapa el panel.
    pub fn tapar_panel(&mut self, tapa: bool) {
        if let Some(s) = self.sesion.as_mut().filter(|s| s.superpuesta) {
            s.superpuesta_visible = tapa;
        }
        self.refrescar();
    }

    pub fn poner_negro(&mut self, negro: bool) {
        if let Some(s) = self.sesion.as_mut() {
            s.negro = negro;
        }
        self.refrescar();
    }

    /// Manda un pasaje. Devuelve si salió.
    pub fn poner_pasaje(&mut self, p: Pasaje, fondo: Fondo) -> bool {
        self.canto_listo = None;
        self.listo = Some(p);
        self.poner(fondo)
    }

    pub fn poner_canto(&mut self, c: Arc<Cancion>, estrofa: usize, fondo: Fondo) -> bool {
        let estrofa = estrofa.min(c.estrofas().len().saturating_sub(1));
        self.canto_listo = Some((c, estrofa));
        self.poner(fondo)
    }

    fn poner(&mut self, fondo: Fondo) -> bool {
        let antes = (self.mandados, self.fondo);
        self.mandar();
        let salio = self.mandados != antes.0;
        self.fondo = if salio { fondo } else { antes.1 };
        (self.listo, self.canto_listo) = (None, None);
        self.refrescar();
        salio
    }

    /// La portada sale solo con los datos de la iglesia guardados.
    pub fn poner_portada(&mut self, fondo: Fondo) -> bool {
        let Some((s, i)) = self.sesion.as_mut().zip(self.iglesia.clone()) else { return false };
        *s = Sesion {
            portada: Some(i),
            superpuesta: s.superpuesta,
            superpuesta_visible: s.superpuesta,
            ..Sesion::default()
        };
        self.fondo = fondo;
        self.mandados += 1;
        self.refrescar();
        true
    }

    /// Saca lo que hubiera y deja lugar para un video o una imagen, que los
    /// dibuja la mesa. Devuelve si hay dónde.
    pub fn despejar(&mut self) -> bool {
        let Some(s) = self.sesion.as_mut() else { return false };
        *s = Sesion { superpuesta: s.superpuesta, superpuesta_visible: s.superpuesta, ..Sesion::default() };
        self.mandados += 1;
        self.refrescar();
        true
    }

    /// Lo que sigue o lo de antes. En negro no pasa nada: se vuelve con otro gesto.
    pub fn avanzar(&mut self, adelante: bool) {
        if !self.negro() && self.portada().is_none() {
            self.mostrar_superpuesta();
            self.mover(adelante);
            self.refrescar();
        }
    }

    /// La estrofa y la parte que se están cantando. Dice si había una canción.
    pub fn canto_en(&mut self, estrofa: usize, parte: usize) -> bool {
        let a = self.apariencia;
        let Some(c) = self.sesion.as_mut().and_then(|s| s.canto.as_mut()) else { return false };
        if estrofa >= c.cancion.estrofas().len() {
            return false;
        }
        if c.estrofa != estrofa {
            c.apariencia = a;
        }
        (c.estrofa, c.parte, c.palabra) = (estrofa, parte, None);
        self.mandados += 1;
        self.refrescar();
        true
    }

    /// Cuántas letras tiene cada pantalla de una estrofa.
    pub fn largos_de(&mut self, c: &Cancion, estrofa: usize) -> Vec<usize> {
        let a = self.apariencia;
        let pantallas = self.maquetar_canto(c, estrofa, a);
        pantallas.into_iter().filter_map(|d| Cuadro::Diapositiva(d).contenido()).map(|(t, _)| t.len()).collect()
    }

    /// Si lo que está al aire tiene algo más para ese lado: otra pantalla,
    /// otra estrofa u otro versículo.
    pub fn hay_mas(&self, adelante: bool) -> bool {
        let d = [self.visible(), self.debajo()].into_iter().flatten().find_map(|c| match c {
            Cuadro::Diapositiva(d) => Some(d),
            _ => None,
        });
        if d.is_some_and(|d| if adelante { d.parte + 1 < d.partes } else { d.parte > 0 }) {
            return true;
        }
        match (self.canto(), self.vivo()) {
            (Some(c), _) if adelante => c.estrofa + 1 < c.cancion.estrofas().len(),
            (Some(c), _) => c.estrofa > 0,
            (None, Some(v)) => self.versiculo_que_sigue(v, adelante).is_some(),
            (None, None) => false,
        }
    }

    /// Marca una frase en el versículo al aire. Devuelve si la encontró.
    pub fn resaltar_frase(&mut self, frase: &str) -> bool {
        let esta = self.marcar(frase);
        self.refrescar();
        esta
    }

    /// Cómo se vería un pasaje con ese fondo. No toca lo que está al aire.
    pub fn como_pasaje(&mut self, p: Pasaje, fondo: Fondo) -> Option<Diapositiva> {
        let antes = std::mem::replace(&mut self.fondo, fondo);
        let d = self.vista_pasaje(p);
        self.fondo = antes;
        d
    }

    pub fn como_canto(&mut self, c: &Cancion, estrofa: usize, fondo: Fondo) -> Option<Diapositiva> {
        let antes = std::mem::replace(&mut self.fondo, fondo);
        let d = self.vista_canto(c, estrofa);
        self.fondo = antes;
        d
    }
}
