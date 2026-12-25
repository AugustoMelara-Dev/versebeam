//! Las canciones en la app: lo que se está escribiendo, lo que se importa y
//! lo que se guarda. Las reglas de una canción están en `versebeam_core::cancion`.

use crate::app::{App, LETRA, Msj, TITULO};
use crate::sistema;
use iced::Task;
use iced::advanced::text::editor::{Action, Edit};
use iced::widget::{operation, text_editor};
use std::sync::Arc;
use versebeam_core::cancion::{Cancion, MAX_LETRA};
use versebeam_core::estado::{Hoja, Mensaje};
use versebeam_core::textos::{t, tf};

/// Una canción que se está escribiendo.
pub struct Borrador {
    /// La que se corrige, por su título; `None` si es nueva.
    pub antes: Option<String>,
    pub titulo: String,
    pub autor: String,
    pub letra: text_editor::Content,
    pub pie: bool,
    /// En cuántas pantallas sale; `None` si todavía no se puede saber.
    pub pantallas: Option<usize>,
    /// Los rótulos que no tienen letra ni repiten otra.
    pub sueltos: Vec<String>,
    /// En qué orden salen las estrofas.
    pub orden: String,
    /// Título, autor, letra y pie como estaban al abrirla.
    era: (String, String, String, bool),
}

impl Borrador {
    fn new(c: Option<&Cancion>) -> Self {
        let era = c.map_or_else(
            || (String::new(), String::new(), String::new(), true),
            |c| (c.titulo().to_owned(), c.autor().to_owned(), c.letra().to_owned(), c.pie()),
        );
        Self {
            antes: c.map(|c| c.titulo().to_owned()),
            titulo: era.0.clone(),
            autor: era.1.clone(),
            letra: text_editor::Content::with_text(&era.2),
            pie: era.3,
            pantallas: None,
            sueltos: Vec::new(),
            orden: String::new(),
            era,
        }
    }

    pub fn cambiado(&self) -> bool {
        let igual = self.titulo == self.era.0
            && self.autor == self.era.1
            && self.pie == self.era.3
            && self.letra.text().trim_end() == self.era.2.trim_end();
        !igual
    }
}

/// Lo que se escribe en el formulario.
#[derive(Debug, Clone)]
pub enum Escrito {
    Titulo(String),
    Autor(String),
    Letra(Action),
    Pie(bool),
}

/// Lo que trajeron los archivos elegidos.
#[derive(Debug, Clone, Default)]
pub struct Traidas {
    pub canciones: Vec<Arc<Cancion>>,
    /// El archivo y por qué no entró.
    pub fallidas: Vec<(String, String)>,
}

/// Las mismas canciones, sin comparar letra por letra: se mira en cada tecla.
pub(crate) fn iguales(a: &[Arc<Cancion>], b: &[Arc<Cancion>]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| Arc::ptr_eq(a, b))
}

impl App {
    /// La canción que se está escribiendo, si el formulario está abierto.
    pub fn borrador_cancion(&self) -> Option<&Borrador> {
        self.canciones_a_medias.last().filter(|_| self.estado.editar_cancion)
    }

    /// Abre el formulario. Lo que haya quedado sin guardar de esa canción
    /// sigue ahí.
    pub(crate) fn abrir_cancion(&mut self, titulo: Option<&str>) -> Task<Msj> {
        let cancion = titulo.and_then(|x| self.estado.cancion(x)).cloned();
        let antes = cancion.as_ref().map(|c| c.titulo().to_owned());
        let b = match self.canciones_a_medias.iter().position(|b| b.antes == antes) {
            Some(i) => self.canciones_a_medias.remove(i),
            None => Borrador::new(cancion.as_deref()),
        };
        // La última es la que se ve.
        self.canciones_a_medias.push(b);
        self.contar_pantallas();
        self.estado.actualizar(Mensaje::EditarCancion(true));
        operation::focus(if antes.is_some() { LETRA } else { TITULO })
    }

    /// Antes de cerrar o reiniciar: la primera vez nombra todo lo que se
    /// perdería y lo muestra. Un reinicio que no pidió el operador (`siempre`)
    /// espera las veces que haga falta, y no cuenta como una X.
    pub(crate) fn frenar_el_cierre(&mut self, siempre: bool) -> bool {
        if self.aviso_cerrar && !siempre {
            return false;
        }
        // Lo que no se pudo escribir en el disco también se perdería.
        let en_disco = match self.preferencias {
            Some(_) => self.guardar_canciones().and_then(|()| self.canciones_sin_leer()),
            None => Ok(None),
        };
        let a_medias = self.canciones_a_medias.iter().filter(|b| b.cambiado());
        let mut faltan: Vec<(&str, String)> = a_medias
            .map(|b| {
                let titulo = Some(b.titulo.trim()).filter(|t| !t.is_empty()).or(b.antes.as_deref());
                let titulo: String = titulo.unwrap_or(t("cancion.nueva")).chars().take(40).collect();
                ("cancion.sin_guardar", format!("«{titulo}»"))
            })
            .collect();
        let ajustes = self.ajustes_sin_guardar();
        if en_disco.is_err() {
            faltan.push(("canciones.sin_guardar", t("cierre.canciones").to_owned()));
        }
        if ajustes {
            faltan.push(("ajustes.sin_guardar", t("cierre.ajustes").to_owned()));
        }
        if self.lista_sin_guardar() {
            faltan.push(("lista.sin_guardar", t("cierre.lista").to_owned()));
        }
        if self.guardar_segunda().is_err() {
            faltan.push(("segunda.sin_guardar", t("cierre.segunda").to_owned()));
        }
        if self.guardar_preferencias().is_err() {
            faltan.push(("preferencias.sin_guardar", t("cierre.preferencias").to_owned()));
        }
        let pierde = match &faltan[..] {
            [] => None,
            [(sola, _)] => Some(t(sola).to_owned()),
            v => Some(tf("cierre.varias", &[&v.iter().map(|(_, x)| x.as_str()).collect::<Vec<_>>().join(", ")])),
        };
        let aviso: Vec<String> = [pierde, en_disco.unwrap_or_default()].into_iter().flatten().collect();
        if aviso.is_empty() {
            return false;
        }
        // La proyección tapa el panel: una X no se corre sin que se vea por qué,
        // y un formulario escondido recibiría lo que se escriba a ciegas.
        let se_ve = !self.estado.superpuesta_visible() || !siempre && self.estado.destapar_panel();
        if !se_ve {
            // Se lee al terminar; una X no alcanza para cerrar.
            self.estado.aviso = Some(if siempre { aviso.join(" ") } else { t("aviso.cerrar_con_f5").to_owned() });
            return true;
        }
        if let Some(i) = self.canciones_a_medias.iter().rposition(Borrador::cambiado) {
            // El formulario de la canción va adelante; lo escrito en Ajustes
            // queda para la próxima vez que se abra.
            self.guardar_lo_de_ajustes();
            self.guia = None;
            let b = self.canciones_a_medias.remove(i);
            self.canciones_a_medias.push(b);
            self.contar_pantallas();
            self.estado.actualizar(Mensaje::EditarCancion(true));
        } else if ajustes {
            self.mostrar_ajustes(siempre);
        }
        self.teclas = false;
        self.borrar_cancion = false;
        self.estado.aviso = Some(aviso.join(" "));
        self.aviso_cerrar |= !siempre;
        true
    }

    pub(crate) fn escribir_cancion(&mut self, e: Escrito) {
        self.aviso_cerrar = false;
        let Some(b) = self.canciones_a_medias.last_mut() else { return };
        let mut contar = true;
        // El tope solo evita pegar un libro entero.
        match e {
            Escrito::Titulo(x) => {
                b.titulo = x.chars().take(1000).collect();
                contar = false;
            }
            Escrito::Autor(x) => b.autor = x.chars().take(1000).collect(),
            Escrito::Pie(x) => b.pie = x,
            Escrito::Letra(a) => {
                contar = a.is_edit();
                let entra = (MAX_LETRA * 3).saturating_sub(b.letra.text().len());
                match a {
                    // Cortarla sería perder letra sin que se note.
                    Action::Edit(Edit::Paste(x)) if x.len() > entra => {
                        self.estado.aviso = Some(tf("cancion.letra_larga", &[&MAX_LETRA]));
                    }
                    a => b.letra.perform(a),
                }
            }
        }
        if contar {
            self.contar_pantallas();
        }
    }

    fn contar_pantallas(&mut self) {
        let Some(b) = self.canciones_a_medias.last() else { return };
        // El título puede faltar todavía o estar mal: no cambia cómo se reparte
        // la letra.
        let con = |titulo: &str| Cancion::new(titulo, &b.autor, &b.letra.text(), b.pie);
        let n = con(&b.titulo).or_else(|_| con("Título")).ok();
        let sueltos = n.as_ref().map_or_else(Vec::new, |c| c.sueltos().to_vec());
        let orden = n.as_ref().filter(|c| c.estrofas().len() > 1).map_or_else(String::new, Cancion::orden);
        let n = n.map(|c| self.estado.pantallas_de(&c));
        if let Some(b) = self.canciones_a_medias.last_mut() {
            b.pantallas = n;
            b.sueltos = sueltos;
            b.orden = orden;
        }
    }

    pub(crate) fn guardar_cancion(&mut self) -> Option<Mensaje> {
        let b = self.canciones_a_medias.last()?;
        match Cancion::new(&b.titulo, &b.autor, &b.letra.text(), b.pie) {
            Ok(c) => Some(Mensaje::GuardarCancion { antes: b.antes.clone(), cancion: Arc::new(c) }),
            Err(e) => {
                self.estado.aviso = Some(e);
                None
            }
        }
    }

    /// Se guardó o se canceló: lo escrito ya no hace falta.
    pub(crate) fn soltar_cancion(&mut self) {
        self.canciones_a_medias.pop();
        self.aviso_cerrar = false;
    }

    /// Lo que se trajo de archivos. Una que ya estaba queda como la tenían:
    /// puede estar corregida.
    pub(crate) fn sumar_traidas(&mut self, x: Traidas) {
        let Traidas { mut canciones, fallidas } = x;
        // Dos archivos con el mismo título: entran las dos.
        canciones = versebeam_core::cancion::sin_repetir(canciones);
        let antes = self.estado.canciones.len();
        let trajo = canciones.len();
        canciones.retain(|c| self.estado.cancion(c.titulo()).is_none());
        let ya_estaban = trajo - canciones.len();
        self.estado.aviso = None;
        self.estado.actualizar(Mensaje::Canciones(canciones));
        let llena = self.estado.aviso.take();
        let nuevas = self.estado.canciones.len() - antes;
        let cuantas = |n: usize, una: &str, varias: &str| match n {
            0 => None,
            1 => Some(t(una).to_owned()),
            n => Some(tf(varias, &[&n])),
        };
        let fallo = match &fallidas[..] {
            [] => None,
            [(archivo, e)] => Some(tf("canciones.no_entro", &[archivo, e])),
            v => {
                let mut nombres = v.iter().take(3).map(|(a, _)| a.as_str()).collect::<Vec<_>>().join(", ");
                if v.len() > 3 {
                    nombres.push('…');
                }
                Some(tf("canciones.no_entraron", &[&v.len(), &nombres]))
            }
        };
        let partes = [
            cuantas(nuevas, "canciones.sumada", "canciones.sumadas"),
            cuantas(ya_estaban, "canciones.ya_estaba", "canciones.ya_estaban"),
            llena,
            fallo,
        ];
        if trajo > 0 {
            self.estado.actualizar(Mensaje::AbrirHoja(Hoja::Canciones));
        }
        let aviso: Vec<String> = partes.into_iter().flatten().collect();
        self.estado.aviso = (!aviso.is_empty()).then(|| aviso.join(" "));
    }

    /// Al abrir, antes que la lista: así lo que nombra ya está. Devuelve lo
    /// que haya que avisar.
    pub(crate) fn leer_canciones(&mut self) -> Option<String> {
        match sistema::leer_canciones() {
            Ok((c, aviso)) => {
                self.estado.actualizar(Mensaje::Canciones(c));
                self.canciones_guardadas = Some(self.estado.canciones.clone());
                aviso
            }
            // Están y no se pudieron leer: `canciones_guardadas` queda en
            // `None` y nada las pisa hasta que se puedan leer.
            Err(e) => Some(tf("error.leer_canciones", &[&e])),
        }
    }

    /// Si las de antes no se pudieron leer al abrir, las de hoy no se guardan
    /// (el error lo dice). Cuando el archivo ya se puede leer (lo tenía otro
    /// programa) se juntan, sin que ninguna pise a otra; devuelve qué avisar.
    pub(crate) fn canciones_sin_leer(&mut self) -> Result<Option<String>, String> {
        let falta = self.preferencias.is_some() && self.canciones_guardadas.is_none();
        if !falta || self.estado.canciones.is_empty() {
            return Ok(None);
        }
        let (c, rotas) = sistema::leer_canciones().map_err(|e| tf("error.leer_canciones", &[&e]))?;
        let habia: std::collections::HashSet<_> =
            c.iter().chain(&self.estado.canciones).map(|c| c.clave().to_owned()).collect();
        let todas = versebeam_core::cancion::sin_repetir([&self.estado.canciones[..], &c[..]].concat());
        let otras: Vec<&str> = todas.iter().filter(|c| !habia.contains(c.clave())).map(|c| c.titulo()).collect();
        let otras = (!otras.is_empty()).then(|| tf("canciones.con_numero", &[&otras.join(", ")]));
        let aviso = self.estado.aviso.take();
        self.estado.actualizar(Mensaje::Canciones(todas));
        let llena = std::mem::replace(&mut self.estado.aviso, aviso);
        self.canciones_guardadas = Some(c);
        self.guardar_canciones().map_err(|e| tf("error.guardar", &[&e]))?;
        let partes: Vec<String> = [rotas, otras, llena].into_iter().flatten().collect();
        Ok((!partes.is_empty()).then(|| partes.join(" ")))
    }

    pub(crate) fn guardar_canciones(&mut self) -> Result<(), String> {
        let cambio = self.canciones_guardadas.as_ref().is_some_and(|g| !iguales(g, &self.estado.canciones));
        if self.preferencias.is_some() && cambio {
            sistema::guardar_canciones(&self.estado.canciones)?;
            self.canciones_guardadas = Some(self.estado.canciones.clone());
        }
        Ok(())
    }
}
