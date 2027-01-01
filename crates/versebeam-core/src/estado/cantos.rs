//! Las canciones en el estado: buscarlas, dejarlas listas, mandarlas y pasar
//! de estrofa. Las reglas son las de los versículos: nada sale sin Enter.

use super::*;

/// Algo encontrado al buscar por palabras.
#[derive(Clone, Debug, PartialEq)]
pub enum Hallazgo {
    /// La canción y la estrofa que lo dice.
    Canto(Arc<Cancion>, usize),
    Pasaje(Pasaje),
}

impl Estado {
    /// Lo que se ve en la página de la izquierda.
    pub fn hoja(&self) -> Hoja {
        self.hoja
    }

    /// La canción abierta en esa página.
    pub fn abierta(&self) -> Option<&Arc<Cancion>> {
        self.abierta.as_ref()
    }

    /// La canción de la iglesia que se llama así.
    pub fn cancion(&self, titulo: &str) -> Option<&Arc<Cancion>> {
        let k = cancion::clave(titulo);
        self.canciones.binary_search_by(|c| c.clave().cmp(&k)).ok().and_then(|i| self.canciones.get(i))
    }

    /// Lo encontrado, en el orden en que se ofrece: canciones por su título,
    /// versículos y canciones por su letra.
    pub fn hallazgos(&self) -> Vec<Hallazgo> {
        let cantos = |v: &[Hallada]| v.iter().map(|(c, i)| Hallazgo::Canto(c.clone(), *i)).collect::<Vec<_>>();
        let pasajes = match &self.lectura {
            Lectura::Opciones(o) | Lectura::Frases(o) => o.iter().copied().map(Hallazgo::Pasaje).collect(),
            _ => Vec::new(),
        };
        [cantos(&self.halladas.0), pasajes, cantos(&self.halladas.1)].concat()
    }

    /// Hay algo para elegir con Tab y Enter. Las lecturas de una cita dudosa
    /// no: esas se eligen con un clic.
    pub(super) fn hay_hallazgos(&self) -> bool {
        self.canto_listo.is_none()
            && (matches!(self.lectura, Lectura::Frases(_))
                || !self.halladas.0.is_empty()
                || !self.halladas.1.is_empty())
    }

    pub(super) fn item_listo(&self) -> Option<Item> {
        match &self.canto_listo {
            Some((c, _)) => Some(Item::Canto(c.titulo().to_owned())),
            None => self.listo.map(Item::Pasaje),
        }
    }

    /// Es lo que está en vivo.
    pub fn es_lo_de_vivo(&self, i: &Item) -> bool {
        match (self.canto(), self.vivo()) {
            (Some(c), _) => i.es_canto(&c.clave),
            (None, v) => v.is_some_and(|v| *i == v.pasaje),
        }
    }

    /// Qué estrofa de esta canción está en el proyector. En vivo hay una copia:
    /// si la canción se corrigió, se busca la que dice lo mismo.
    pub fn estrofa_en_vivo(&self, c: &Cancion) -> Option<usize> {
        let v = self.canto().filter(|v| v.clave == c.clave())?;
        v.cancion.donde_quedo(v.estrofa, c)
    }

    /// Una cita es una cita: las canciones se buscan solo si lo escrito no lo es.
    pub(super) fn buscar_canciones(&mut self) {
        self.halladas = match self.lectura {
            Lectura::Frases(_) | Lectura::Problema(_) => cancion::buscar(&self.canciones, &self.consulta),
            Lectura::Vacia | Lectura::Pasaje(_) | Lectura::Opciones(_) => Default::default(),
        };
    }

    /// Cambió la lista de canciones: lo buscado y lo abierto también. Lo que
    /// está en vivo es una copia y no se entera.
    pub(super) fn releer_canciones(&mut self) {
        self.buscar_canciones();
        self.marcado = self.marcado.min(self.hallazgos().len().saturating_sub(1));
        self.abierta = self.abierta.take().and_then(|c| self.cancion(c.titulo()).cloned());
        if self.hoja == Hoja::Cancion && self.abierta.is_none() {
            self.hoja = Hoja::Canciones;
        }
        if let Some((c, i)) = self.canto_listo.take() {
            let nueva = self.cancion(c.titulo()).cloned();
            self.seguir_lista(&c, i, nueva);
        }
    }

    /// La canción lista se corrigió: sigue lista la misma estrofa, aunque haya
    /// cambiado de lugar. Si no se sabe cuál es, ninguna: Enter no elige.
    fn seguir_lista(&mut self, c: &Arc<Cancion>, i: usize, nueva: Option<Arc<Cancion>>) {
        self.canto_listo = nueva.and_then(|n| {
            // Con la misma cantidad, la que está en su lugar es ella corregida,
            // salvo que sea otra que se movió.
            let corregida = || {
                let nueva = n.estrofas().get(i).filter(|_| n.estrofas().len() == c.estrofas().len())?;
                c.estrofas().iter().all(|e| e.renglones != nueva.renglones).then_some(i)
            };
            let i = c.donde_quedo(i, &n).or_else(corregida)?;
            Some((n, i))
        });
        match &self.canto_listo {
            Some((n, _)) => n.titulo().clone_into(&mut self.consulta),
            None => {
                self.consulta.clear();
                self.puesta = false;
            }
        }
    }

    pub(super) fn abrir_hoja(&mut self, h: Hoja) {
        self.hoja = match h {
            Hoja::Cancion if self.abierta.is_none() => Hoja::Canciones,
            h => h,
        };
    }

    pub(super) fn preparar_item(&mut self, i: Item) {
        match i {
            Item::Pasaje(p) => self.preparar(p),
            Item::Canto(c) => self.preparar_canto(&c, 0),
        }
    }

    /// Deja lista una estrofa. No se manda.
    pub(super) fn preparar_canto(&mut self, titulo: &str, estrofa: usize) {
        let Some(c) = self.cancion(titulo).cloned() else {
            // Lo que estaba listo ya no es lo que sigue: Enter no lo manda.
            self.consulta.clear();
            self.puesta = false;
            self.releer();
            self.aviso = Some(tf("cancion.no_esta", &[&titulo]));
            return;
        };
        let estrofa = estrofa.min(c.estrofas().len() - 1);
        c.titulo().clone_into(&mut self.consulta);
        self.puesta = true;
        self.lectura = Lectura::Vacia;
        self.listo = None;
        self.halladas = Default::default();
        self.marcado = 0;
        self.por_voz = None;
        self.aviso = None;
        self.abierta = Some(c.clone());
        self.hoja = Hoja::Cancion;
        self.canto_listo = Some((c, estrofa));
    }

    /// Enter con una canción lista.
    pub(super) fn mandar_canto(&mut self) {
        let Some(s) = self.sesion.as_mut() else {
            self.aviso = Some(t("aviso.presionar_f5").into());
            return;
        };
        let Some((cancion, estrofa)) = self.canto_listo.take() else { return };
        let titulo = cancion.titulo().to_owned();
        s.vivo = None;
        let clave = cancion.clave().to_owned();
        s.canto = Some(Canto { cancion, clave, estrofa, parte: 0, apariencia: self.apariencia, palabra: None });
        s.negro = false;
        s.portada = None;
        if s.superpuesta {
            s.superpuesta_visible = true;
        }
        self.mandados += 1;
        self.recordar(Item::Canto(titulo));
        self.por_voz = None;
        self.consulta.clear();
        self.puesta = false;
        self.antes_de_quitar.clear();
        self.aviso = None;
    }

    /// ↓ y ↑: la parte o la estrofa que sigue. En las puntas se queda.
    pub(super) fn mover_canto(&mut self, adelante: bool) {
        let Some(s) = self.sesion.as_mut() else { return };
        if s.negro {
            s.negro = false;
            return;
        }
        let Some(mut c) = s.canto.clone() else { return };
        let partes = |e: &mut Self, c: &Canto| e.maquetar_canto(&c.cancion, c.estrofa, c.apariencia).len();
        if adelante && c.parte + 1 < partes(self, &c) {
            c.parte += 1;
        } else if !adelante && c.parte > 0 {
            c.parte -= 1;
        } else {
            let destino = if adelante { Some(c.estrofa + 1) } else { c.estrofa.checked_sub(1) };
            let Some(i) = destino.filter(|&i| i < c.cancion.estrofas().len()) else { return };
            c.estrofa = i;
            c.apariencia = self.apariencia;
            c.parte = if adelante { 0 } else { partes(self, &c).saturating_sub(1) };
        }
        c.palabra = None;
        if let Some(s) = self.sesion.as_mut() {
            s.canto = Some(c);
            self.mandados += 1;
        }
    }

    pub(super) fn maquetar_canto(&mut self, c: &Cancion, estrofa: usize, a: Apariencia) -> Vec<Diapositiva> {
        let (w, h) = self.resolucion();
        self.medidor.apariencia = a;
        self.medidor.maquetar_canto(c, estrofa, w, h, self.tamano)
    }

    /// En cuántas pantallas sale entera.
    pub fn pantallas_de(&mut self, c: &Cancion) -> usize {
        (0..c.estrofas().len()).map(|i| self.maquetar_canto(c, i, self.apariencia).len()).sum()
    }

    pub(super) fn armar_canto(&mut self, c: &Canto) -> Cuadro {
        let mut d = self.maquetar_canto(&c.cancion, c.estrofa, c.apariencia);
        let (inicios, parte) = donde_sigue(&d, c.parte, c.palabra);
        if let Some(vivo) = self.sesion.as_mut().and_then(|s| s.canto.as_mut()) {
            vivo.parte = parte;
            vivo.palabra = c.palabra.or_else(|| inicios.get(parte).copied());
        }
        self.resto = d.get(parte + 1).and_then(|x| x.lineas.first()).map(|l| l.texto.clone());
        if d.is_empty() { Cuadro::Negro } else { Cuadro::Diapositiva(d.swap_remove(parte)) }
    }

    /// Guarda una canción nueva o corregida. El título es su nombre: no puede
    /// haber dos iguales, y la lista del culto lo sigue si cambia.
    pub(super) fn guardar_cancion(&mut self, antes: Option<&str>, nueva: Arc<Cancion>) {
        let nueva_clave = nueva.clave().to_owned();
        let vieja = antes.map(cancion::clave).filter(|k| self.canciones.iter().any(|c| c.clave() == k));
        if vieja.as_deref() != Some(nueva.clave()) && self.cancion(nueva.titulo()).is_some() {
            self.aviso = Some(tf("cancion.repetida", &[&nueva.titulo()]));
            return;
        }
        if vieja.is_none() && self.canciones.len() >= cancion::MAX_CANCIONES {
            self.aviso = Some(tf("cancion.llena", &[&cancion::MAX_CANCIONES]));
            return;
        }
        if let Some(k) = &vieja {
            self.canciones.retain(|c| c.clave() != k);
            let listas = self.antes_de_quitar.iter_mut().map(|(l, _)| l).chain([&mut self.lista, &mut self.mostrados]);
            for i in listas.flatten().filter(|i| i.es_canto(k)) {
                *i = Item::Canto(nueva.titulo().to_owned());
            }
            if let Some((c, i)) = self.canto_listo.clone().filter(|(c, _)| c.clave() == k) {
                self.seguir_lista(&c, i, Some(nueva.clone()));
            }
        }
        cancion::sumar(&mut self.canciones, vec![nueva.clone()]);
        self.abierta = Some(nueva.clone());
        self.hoja = Hoja::Cancion;
        self.editar_cancion = false;
        self.releer_canciones();
        // Lo que está al aire no cambia solo: se dice, para que no espere verlo.
        let al_aire = match self.sesion.as_mut().and_then(|s| s.canto.as_mut()) {
            Some(c) if Some(&c.clave) == vieja.as_ref() => {
                // Con otro título sigue siendo la misma.
                c.clave = nueva_clave;
                c.cancion != nueva
            }
            _ => false,
        };
        let clave = if al_aire { "cancion.guardada_en_vivo" } else { "cancion.guardada" };
        self.aviso = Some(tf(clave, &[&nueva.titulo()]));
    }

    /// Borra una canción y la saca de la lista del culto. Si está en vivo,
    /// sigue en el proyector.
    pub(super) fn borrar_cancion(&mut self, titulo: &str) {
        let Some(c) = self.cancion(titulo).cloned() else { return };
        let k = c.clave();
        self.canciones.retain(|x| x.clave() != k);
        // «Deshacer» la traería de vuelta sin letra.
        self.antes_de_quitar.clear();
        self.mostrados.retain(|i| !i.es_canto(k));
        let en = self.en_lista.map(|en| self.lista.iter().take(en + 1).filter(|i| !i.es_canto(k)).count());
        self.lista.retain(|i| !i.es_canto(k));
        self.en_lista = en.and_then(|n| n.checked_sub(1));
        self.editar_cancion = false;
        self.releer_canciones();
        self.aviso = Some(tf("cancion.borrada", &[&c.titulo()]));
    }
}
