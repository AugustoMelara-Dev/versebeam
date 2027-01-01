//! Lo que se prepara para el sermón: la lista, la segunda versión, la frase
//! resaltada y lo que se oye.

use super::*;

impl Estado {
    pub(super) fn sumar_a_la_lista(&mut self, pasajes: &[Item]) {
        // Pegar o anotar dos veces seguidas no repite.
        if self.lista.ends_with(pasajes) {
            self.aviso = Some(t("lista.ya_estaba").into());
            return;
        }
        let entran = pasajes.len().min(MAX_LISTA.saturating_sub(self.lista.len()));
        self.lista.extend_from_slice(&pasajes[..entran]);
        self.antes_de_quitar.clear();
        self.aviso = Some(match (entran, pasajes) {
            (n, _) if n < pasajes.len() => tf("lista.llena", &[&MAX_LISTA]),
            (1, [p]) => tf("lista.sumado", &[&p.titulo()]),
            (n, _) => tf("lista.sumados", &[&n]),
        });
    }

    pub(super) fn recordar_lista(&mut self) {
        // «Deshacer» sale donde van los avisos: uno viejo lo taparía.
        self.aviso = None;
        self.antes_de_quitar.push((self.lista.clone(), self.en_lista));
        if self.antes_de_quitar.len() > MAX_DESHACER {
            self.antes_de_quitar.remove(0);
        }
    }

    /// La misma versión, con otros versículos pegados por la iglesia. Lo que ya
    /// se ve queda como está.
    pub fn renovar(&mut self, b: Arc<Biblia>) {
        if self.biblia.nombre == b.nombre {
            self.biblia = b;
        } else if let Some(s) = self.segunda.as_mut().filter(|s| s.nombre == b.nombre) {
            *s = b;
        }
        self.releer_sin_aviso();
    }

    /// El versículo en la segunda versión, si se muestran las dos y lo tiene.
    pub(super) fn en_la_segunda(&self, libro: usize, cap: u16, vers: u16) -> Option<(String, String, Idioma)> {
        let b = self.segunda.as_ref().filter(|_| self.doble)?;
        Some((b.versiculo(libro, cap, vers)?.to_owned(), b.nombre_en(libro, cap, vers).to_owned(), b.idioma()))
    }

    /// Busca la frase escrita en el versículo al aire y la marca.
    pub(super) fn marcar_frase(&mut self) {
        // El título de la canción lista lo puso la app: no es una búsqueda.
        let frase = if self.canto_listo.is_some() { String::new() } else { self.consulta.clone() };
        if self.marcar(&frase) {
            self.consulta.clear();
            self.releer();
        }
    }

    /// Marca la frase en el versículo al aire; vacía, saca la marca. Devuelve
    /// si la encontró.
    pub(super) fn marcar(&mut self, frase: &str) -> bool {
        let buscada = crate::buscar::palabras(frase);
        let Some(v) = self.sesion.as_mut().and_then(|s| s.vivo.as_mut()) else {
            self.aviso = Some(t("resaltar.sin_vivo").into());
            return false;
        };
        if buscada.is_empty() {
            v.resalte = None;
            return false;
        }
        // Cada palabra como se ve, con su puntuación pegada.
        let dice: Vec<String> = v.texto.split_whitespace().map(|p| crate::buscar::palabras(p).concat()).collect();
        let lugar = dice.windows(buscada.len()).position(|w| {
            let (ultima, antes) = (w.len() - 1, &w[..w.len() - 1]);
            *antes == buscada[..ultima] && w[ultima].starts_with(&buscada[ultima])
        });
        match lugar {
            Some(i) => {
                v.resalte = Some((i, i + buscada.len() - 1));
                true
            }
            None => {
                self.aviso = Some(t("resaltar.no_esta").into());
                false
            }
        }
    }

    /// Lo oído deja un versículo listo; nunca lo manda. Lo que el operador
    /// escribió o preparó no se toca.
    pub(super) fn oir(&mut self, texto: &str) {
        let Some(p) = crate::voz::entender(texto, &mut self.hablando_de, &self.biblia) else { return };
        let libre = self.consulta.is_empty() && self.listo.is_none() && self.canto_listo.is_none();
        if self.editar_iglesia || self.editar_cancion || self.listo == Some(p) || !(libre || self.por_voz.is_some()) {
            return;
        }
        // La misma frase llega varias veces mientras se dice: lo que ya se
        // mandó o se descartó no vuelve a aparecer.
        let repetido = self.ultimo_oido.is_some_and(|(q, t)| q == p && self.ahora < t + MS_MISMA_FRASE);
        if repetido || self.vivo().is_some_and(|v| v.pasaje == p) {
            return;
        }
        self.ultimo_oido = Some((p, self.ahora));
        self.preparar(p);
        // También si no había nada listo: el operador puede estar repitiendo el
        // Enter de lo que mandó recién, sin haber visto esto.
        self.por_voz = Some(self.ahora + MS_PARA_MIRAR);
    }
}
