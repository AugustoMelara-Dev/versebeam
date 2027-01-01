//! Un himno se canta con su música: mandarlo la hace sonar, y la letra pasa de
//! estrofa con ella. No es la excepción a la promesa: el operador mandó ese
//! himno, y lo que sale es ese himno. Con el negro puesto la letra no se ve, y
//! las flechas mandan siempre.
//!
//! De los himnos del programa se sabe cuándo empieza cada estrofa. De los de la
//! iglesia se aprende: la primera vez el operador pasa las estrofas a mano, y
//! desde la segunda pasan solas.

use super::*;
use crate::himnario::Himno;

/// La letra aparece un poco antes de cantarla, para llegar a leerla.
const ADELANTO: f64 = 1.2;
/// Dos estrofas más juntas que esto no se cantaron: se estaban mirando.
const ESTROFA_CORTA: f64 = 3.0;

impl Mesa {
    /// Lo que se aprendió de la música de la iglesia: por la ruta del audio, en
    /// qué segundo empieza cada estrofa.
    pub fn aprendidos(&self) -> &BTreeMap<String, Vec<f64>> {
        &self.aprendidos
    }

    pub fn poner_aprendidos(&mut self, a: BTreeMap<String, Vec<f64>>) {
        self.aprendidos = a;
    }

    /// Cuándo empieza cada estrofa de este himno, si se sabe.
    pub fn tiempos_de(&self, h: &Himno) -> Option<Vec<f64>> {
        let n = h.letra.as_ref()?.estrofas().len();
        let del_programa = Some(&h.tiempos).filter(|t| !t.is_empty());
        let t = del_programa.or_else(|| self.aprendidos.get(h.audio.as_ref()?))?;
        // Si la letra cambió desde entonces, no sirve.
        (t.len() == n).then(|| {
            let antes = |(i, t): (usize, &f64)| if i == 0 { 0.0 } else { (t - ADELANTO).max(0.0) };
            if h.tiempos.is_empty() { t.clone() } else { t.iter().enumerate().map(antes).collect() }
        })
    }

    /// La letra puede ir con la música que suena.
    pub fn puede_seguir(&self) -> bool {
        self.himno_que_suena().is_some_and(|h| self.tiempos_de(h).is_some())
    }

    /// El himno en vivo, si es el de la música que suena.
    fn himno_que_suena(&self) -> Option<&Himno> {
        let n = self.musica.as_ref()?.himno?;
        let en_vivo = matches!(self.vivo()?.cosa, Cosa::Himno { numero, .. } if numero == n);
        self.himnario.himno(n).filter(|_| en_vivo)
    }

    /// Se mandó algo: la música del himno empieza, sigue o se corta con él.
    pub(super) fn musica_de_lo_mandado(&mut self, l: &Listo) {
        let numero = match l.cosa {
            Cosa::Himno { numero, .. } => numero,
            // La música que puso el operador aparte no es de nadie: sigue.
            _ => {
                if self.musica.as_ref().is_some_and(|m| m.sola) {
                    self.musica = None;
                }
                return;
            }
        };
        // Ya suena: mandar otra estrofa no la vuelve a empezar.
        if self.musica.as_ref().is_some_and(|m| m.himno == Some(numero)) {
            let ahora = self.donde_va_la_musica();
            if let Some(m) = &mut self.musica {
                m.corre = true;
                m.puesta = ahora;
            }
            return;
        }
        if self.con_musica {
            self.cantar(numero, l.i, true);
        } else if self.musica.as_ref().is_some_and(|m| m.sola) {
            self.musica = None;
        }
    }

    /// Pone la música de un himno, desde la estrofa que se ve.
    pub(super) fn cantar(&mut self, numero: u16, estrofa: usize, sola: bool) {
        let Some((m, tiempos)) = self.himnario.himno(numero).map(|h| (h.musica(), self.tiempos_de(h))) else { return };
        let Some(m) = m else {
            if self.musica.as_ref().is_some_and(|m| m.sola) {
                self.musica = None;
            }
            return;
        };
        self.poner_musica(m);
        let desde = tiempos.filter(|_| estrofa > 0).and_then(|t| t.get(estrofa).copied());
        if let Some(m) = &mut self.musica {
            (m.himno, m.sola) = (Some(numero), sola);
            if let Some(s) = desde {
                m.ir(s);
            }
            // Se empezó a mitad de la letra sin saber dónde va: no se aprende.
            m.aprende = estrofa == 0;
        }
        // Un paso a mano antes de la primera nota no se deshace.
        let ahora = self.donde_va_la_musica();
        if let Some(m) = &mut self.musica {
            m.puesta = ahora;
        }
    }

    /// La estrofa y la parte que se están cantando.
    fn donde_va_la_musica(&mut self) -> Option<(usize, usize)> {
        let h = self.himno_que_suena()?;
        let (tiempos, letra) = (self.tiempos_de(h)?, h.letra.clone()?);
        let m = self.musica.as_ref()?;
        let va = m.segundos;
        let i = tiempos.iter().rposition(|t| *t <= va)?;
        let desde = tiempos.get(i).copied()?;
        let hasta = tiempos.get(i + 1).copied().or(m.total).unwrap_or(f64::MAX);
        // Partida en varias pantallas, cada una dura según lo que dice.
        let largos = self.e.largos_de(&letra, i);
        let todo: usize = largos.iter().sum();
        let va = (va - desde) / (hasta - desde).max(1.0) * todo as f64;
        let mut hechas = 0;
        let parte = largos.iter().position(|n| {
            hechas += n;
            va < hechas as f64
        });
        Some((i, parte.unwrap_or(largos.len().saturating_sub(1))))
    }

    /// La música avanzó: si empezó otra estrofa, la letra pasa con ella. Lo que
    /// el operador adelantó o repitió a mano se queda hasta la próxima.
    pub(super) fn seguir_la_musica(&mut self) {
        if self.e.negro() || !self.musica.as_ref().is_some_and(|m| m.sigue && m.corre) {
            return;
        }
        let Some((i, parte)) = self.donde_va_la_musica() else { return };
        let Some(m) = self.musica.as_mut().filter(|m| m.puesta != Some((i, parte))) else { return };
        m.puesta = Some((i, parte));
        if self.e.canto_en(i, parte)
            && let Some(v) = &mut self.vivo
        {
            v.i = i;
        }
    }

    pub(super) fn poner_a_seguir(&mut self, si: bool) {
        if let Some(m) = &mut self.musica {
            m.sigue = si;
            m.puesta = None;
        }
        self.seguir_la_musica();
    }

    /// El operador pasó de estrofa mientras sonaba: así se aprende cuándo
    /// empieza cada una.
    pub(super) fn aprender(&mut self, antes: usize) {
        let Some((h, i)) = self.himno_que_suena().zip(self.vivo.as_ref().map(|v| v.i)) else { return };
        let (de_adentro, ya) = (!h.tiempos.is_empty(), self.tiempos_de(h).is_some());
        let cuantas = h.letra.as_ref().map_or(0, |c| c.estrofas().len());
        let Some(m) = self.musica.as_mut() else { return };
        // Si ya va sola, un toque a destiempo no la descompone.
        if i == antes || de_adentro || !m.aprende || (ya && m.sigue) {
            return;
        }
        // Movió la música a mano: los segundos ya no son los de cantarla.
        if m.saltos > 0 {
            m.aprende = false;
            return;
        }
        if i < antes {
            m.oidas.truncate(i);
            return;
        }
        let ultima = m.oidas.last().copied().unwrap_or_default();
        if i != m.oidas.len() + 1 || m.segundos < ultima + ESTROFA_CORTA {
            m.aprende = false;
            return;
        }
        m.oidas.push(m.segundos);
        if i + 1 == cuantas {
            let tiempos = std::iter::once(0.0).chain(m.oidas.iter().copied()).collect();
            m.sigue = true;
            m.puesta = Some((i, 0));
            self.aprendidos.insert(m.medio.ruta.clone(), tiempos);
            self.cambios.aprendidos += 1;
            self.avisar(t("musica.aprendida"));
        }
    }
}
