//! Lo que corre: videos, imágenes, PDF, cuenta regresiva y la música, que
//! suena aparte y no toca la pantalla. La página lo reproduce y cuenta por
//! dónde va; acá se decide si corre, dónde y cuándo se corta.

use super::*;

/// Lo que está puesto en el proyector y no es texto.
#[derive(Clone, Debug, PartialEq)]
pub struct Rodando {
    /// Distingue este envío de los anteriores: un aviso atrasado no lo toca.
    pub envio: u64,
    pub cosa: Cosa,
    pub corre: bool,
    /// Por dónde va, en segundos.
    pub segundos: f64,
    pub total: Option<f64>,
    /// Cuántas veces el operador lo llevó a otro punto, y a cuál la última.
    pub saltos: u32,
    pub salto_a: f64,
    pub pagina: usize,
    /// Cuándo llega a cero la cuenta, en el reloj de la mesa.
    pub fin: Option<u64>,
    pub termino: bool,
    /// En negro: corría y vuelve corriendo.
    corria: bool,
    /// La cuenta en pausa: lo que faltaba, en milisegundos.
    faltaba: u64,
}

impl Rodando {
    pub fn ruta(&self) -> &str {
        match &self.cosa {
            Cosa::Medio(m) => &m.ruta,
            _ => "",
        }
    }

    /// Cuánto falta, en segundos.
    pub fn falta(&self, ahora: u64) -> Option<f64> {
        match self.fin {
            Some(_) if !self.corre => Some(self.faltaba as f64 / 1000.0),
            Some(f) => Some(f.saturating_sub(ahora) as f64 / 1000.0),
            None => self.total.map(|t| (t - self.segundos).max(0.0)),
        }
    }

    pub(super) fn ir(&mut self, segundos: f64) {
        if self.fin.is_some() || !segundos.is_finite() || !self.cosa.corre() {
            return;
        }
        self.segundos = segundos.clamp(0.0, self.total.unwrap_or(f64::MAX));
        self.termino = false;
        self.salto_a = self.segundos;
        self.saltos += 1;
    }

    pub(super) fn pasar_pagina(&mut self, paso: i8, paginas: Option<usize>) {
        if let Cosa::Medio(Medio { clase: Clase::Pdf, .. }) = self.cosa
            && let Some(p) = self.pagina.checked_add_signed(paso.signum().into()).filter(|p| *p < paginas.unwrap_or(1))
        {
            self.pagina = p;
        }
    }

    fn parar(&mut self, ahora: u64) {
        if let Some(f) = self.fin.filter(|_| self.corre) {
            self.faltaba = f.saturating_sub(ahora);
        }
        self.corre = false;
    }

    fn seguir(&mut self, ahora: u64) {
        if self.fin.is_some() && !self.corre {
            self.fin = Some(ahora + self.faltaba);
        }
        if self.termino {
            (self.termino, self.segundos, self.salto_a) = (false, 0.0, 0.0);
            self.saltos += 1;
        }
        self.corre = true;
    }

    pub(super) fn volver_del_negro(&mut self) {
        // La cuenta siguió contando en negro: la hora no espera.
        if std::mem::take(&mut self.corria) {
            self.corre = true;
        }
    }
}

/// La música de llamado. Sigue aunque la pantalla esté en negro.
#[derive(Clone, Debug, PartialEq)]
pub struct Musica {
    pub envio: u64,
    pub medio: Medio,
    pub corre: bool,
    pub segundos: f64,
    pub total: Option<f64>,
    pub saltos: u32,
    pub salto_a: f64,
    /// Es la de este himno.
    pub himno: Option<u16>,
    /// Empezó sola, al mandar el himno: se va cuando se manda otra cosa.
    pub(super) sola: bool,
    /// La letra pasa de estrofa con ella.
    pub sigue: bool,
    /// La última estrofa y parte que puso la música.
    pub(super) puesta: Option<(usize, usize)>,
    /// Cuándo pasó de estrofa el operador, y si todavía sirve para aprender.
    pub(super) oidas: Vec<f64>,
    pub(super) aprende: bool,
}

impl Musica {
    pub(super) fn nueva(envio: u64, medio: Medio) -> Self {
        let total = medio.segundos.map(f64::from);
        Self {
            envio,
            medio,
            corre: true,
            segundos: 0.0,
            total,
            saltos: 0,
            salto_a: 0.0,
            himno: None,
            sola: false,
            sigue: true,
            puesta: None,
            oidas: Vec::new(),
            aprende: false,
        }
    }

    pub(super) fn ir(&mut self, segundos: f64) {
        if segundos.is_finite() {
            self.segundos = segundos.clamp(0.0, self.total.unwrap_or(f64::MAX));
            self.salto_a = self.segundos;
            self.saltos += 1;
        }
    }
}

impl Mesa {
    pub(super) fn poner_musica(&mut self, m: Medio) {
        self.envios += 1;
        self.musica = Some(Musica::nueva(self.envios, m));
    }

    pub(super) fn preparar_rodando(&mut self, l: &Listo) -> Result<Rodando, String> {
        let fin = match &l.cosa {
            Cosa::Cuenta { hasta: Hasta::Minutos(m), .. } => Some(self.ahora + u64::from(*m) * 60_000),
            Cosa::Cuenta { hasta: Hasta::Hora(m), .. } => {
                let f = self.medianoche + i64::from(*m) * 60_000;
                let f = u64::try_from(f).ok().filter(|f| *f > self.ahora);
                Some(f.ok_or_else(|| t("cuenta.ya_paso").to_owned())?)
            }
            _ => None,
        };
        self.envios += 1;
        let total = match &l.cosa {
            Cosa::Medio(m) => m.segundos.map(f64::from),
            _ => None,
        };
        Ok(Rodando {
            envio: self.envios,
            corre: l.cosa.corre(),
            cosa: l.cosa.clone(),
            segundos: 0.0,
            total,
            saltos: 0,
            salto_a: 0.0,
            pagina: l.i,
            fin,
            termino: false,
            corria: false,
            faltaba: 0,
        })
    }

    pub(super) fn pausa(&mut self) {
        let (ahora, negro) = (self.ahora, self.e.negro());
        if let Some(r) = self.rodando.as_mut().filter(|r| r.cosa.corre() && !negro) {
            if r.corre { r.parar(ahora) } else { r.seguir(ahora) }
        } else if let Some(m) = &mut self.musica {
            m.corre = !m.corre;
        }
    }

    /// En negro no se oye ni sigue un video que nadie ve. La cuenta sigue.
    pub(super) fn pausar_por_negro(&mut self) {
        if let Some(r) = self.rodando.as_mut().filter(|r| r.corre && r.fin.is_none()) {
            r.corre = false;
            r.corria = true;
        }
    }

    /// La página cuenta por dónde va el video.
    pub fn avance(&mut self, envio: u64, segundos: f64, total: f64) {
        let bien = |x: f64| x.is_finite() && x >= 0.0;
        let total = Some(total).filter(|t| bien(*t) && *t > 0.0);
        let mut dura = None;
        if let Some(r) = self.rodando.as_mut().filter(|r| r.envio == envio && r.fin.is_none() && bien(segundos)) {
            r.segundos = segundos;
            r.total = total.or(r.total);
            if let (Cosa::Medio(m), Some(t)) = (&r.cosa, total) {
                dura = Some((m.clase, m.ruta.clone(), t));
            }
        }
        if let Some(m) = self.musica.as_mut().filter(|m| m.envio == envio && bien(segundos)) {
            m.segundos = segundos;
            m.total = total.or(m.total);
            // Lo del programa no es un archivo de la iglesia: no se anota.
            if let Some(t) = total.filter(|_| m.himno.is_none()) {
                dura = Some((m.medio.clase, m.medio.ruta.clone(), t));
            }
        }
        if let Some((clase, ruta, t)) = dura {
            self.duracion(clase, &ruta, t);
        }
        if self.musica.as_ref().is_some_and(|m| m.envio == envio) {
            self.seguir_la_musica();
        }
    }

    /// Se supo cuánto dura un archivo.
    pub fn duracion(&mut self, clase: Clase, ruta: &str, segundos: f64) {
        if segundos.is_finite() && segundos > 0.0 && segundos < 1e6 {
            let s = segundos.round() as u32;
            self.cambios.programa += u64::from(self.rotos.remove(ruta));
            self.cambios.programa += u64::from(self.programa.anotar_duracion(clase, ruta, s));
            for m in self.biblioteca.iter_mut().filter(|m| m.ruta == ruta) {
                m.segundos = Some(s);
            }
        }
    }

    pub fn paginas(&mut self, ruta: &str, cuantas: usize) {
        self.paginas_de.insert(ruta.to_owned(), cuantas);
    }

    pub fn paginas_de(&self, ruta: &str) -> Option<usize> {
        self.paginas_de.get(ruta).copied()
    }

    /// Terminó un video: queda en negro. Terminó la música: se va.
    pub fn termino(&mut self, envio: u64) {
        if let Some(r) = self.rodando.as_mut().filter(|r| r.envio == envio) {
            (r.corre, r.corria, r.termino) = (false, false, true);
            if let Some(t) = r.total {
                r.segundos = t;
            }
            self.e.poner_negro(true);
        }
        if self.musica.as_ref().is_some_and(|m| m.envio == envio) {
            self.musica = None;
        }
    }

    /// La página de la proyección se cayó y se abre de nuevo: el video sigue por
    /// donde iba. Si se cayó `otra_vez`, puede ser por lo que muestra: negro, y
    /// un video ni se carga.
    pub fn se_cayo_la_proyeccion(&mut self, otra_vez: bool) {
        if !otra_vez {
            if let Some(r) = self.rodando.as_mut().filter(|r| !r.termino) {
                r.ir(r.segundos);
            }
            self.avisar_problema(t("caida.proyeccion"));
            return;
        }
        if self.rodando.take().is_some() {
            self.vivo = None;
        } else {
            self.apagar();
        }
        self.avisar_problema(t("caida.proyeccion_negro"));
    }

    /// La página del panel se abre de nuevo: los cuadros que tenía abiertos ya
    /// no están, y la música sigue por donde iba.
    pub fn se_abrio_el_panel(&mut self) {
        self.formulario = 0;
        if let Some(m) = self.musica.as_mut() {
            m.ir(m.segundos);
        }
    }

    /// La página no pudo abrirlo: queda en negro y se dice.
    pub fn fallo(&mut self, envio: u64) {
        let medio = match (&self.rodando, &self.musica) {
            (Some(Rodando { envio: e, cosa: Cosa::Medio(m), .. }), _) if *e == envio => m.clone(),
            (_, Some(m)) if m.envio == envio => m.medio.clone(),
            _ => return,
        };
        self.no_abre(&medio.ruta);
        if self.rodando.as_ref().is_some_and(|r| r.envio == envio) {
            (self.rodando, self.vivo) = (None, None);
        } else {
            self.musica = None;
        }
        self.avisar_problema(tf("medio.no_abre", &[&medio.titulo]));
    }
}
