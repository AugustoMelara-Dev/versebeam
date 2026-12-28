//! Lo que las páginas ven del estado y lo que le pueden pedir.
//!
//! La lógica sigue en `versebeam-core`: acá solo se traduce. La página del
//! panel recibe una [`Vista`] y la dibuja; la de la proyección recibe un
//! [`CuadroVista`] con los renglones ya medidos por el núcleo.

use serde::{Deserialize, Serialize};
use versebeam_core::cita::{Lectura, Pasaje};
use versebeam_core::estado::{Cuadro, Estado, Mensaje, lamina_de};
use versebeam_core::maqueta::{Diapositiva, Linea};

/// Lo que el operador hizo en el panel.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "tipo", rename_all = "camelCase")]
pub enum Accion {
    Escribir { texto: String },
    Enter,
    Siguiente,
    Anterior,
    Escape,
    Negro,
    Presentar,
    Confirmar,
    Cancelar,
    Marcar { paso: i8 },
    ElegirOpcion { cual: usize },
    Clic { versiculo: u16, extender: bool },
}

impl From<Accion> for Mensaje {
    fn from(a: Accion) -> Self {
        match a {
            Accion::Escribir { texto } => Mensaje::Escribir(texto),
            Accion::Enter => Mensaje::Enter,
            Accion::Siguiente => Mensaje::Siguiente,
            Accion::Anterior => Mensaje::Anterior,
            Accion::Escape => Mensaje::Escape,
            Accion::Negro => Mensaje::Negro,
            Accion::Presentar => Mensaje::Presentar,
            Accion::Confirmar => Mensaje::Confirmar,
            Accion::Cancelar => Mensaje::Cancelar,
            Accion::Marcar { paso } => Mensaje::Marcar(paso),
            Accion::ElegirOpcion { cual } => Mensaje::ElegirOpcion(cual),
            Accion::Clic { versiculo, extender } => Mensaje::Clic { versiculo, extender },
        }
    }
}

/// Lo que pidió el panel, aplicado. Sin proyector no se empieza a presentar:
/// el núcleo taparía el panel, y esta ventana todavía no sabe hacerlo.
pub fn hacer(e: &mut Estado, a: Accion) {
    if a == Accion::Presentar && !e.presentando() && !e.hay_proyector() {
        return;
    }
    let _ = e.actualizar(a.into());
}

/// Un renglón con su lugar, en partes del ancho de la pantalla (de 0 a 1):
/// sirve igual para el proyector que para el monitor del panel.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Renglon {
    texto: String,
    x: f32,
    y: f32,
    tam: f32,
    alto: f32,
    familia: &'static str,
    peso: u16,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "tipo", rename_all = "camelCase")]
pub enum CuadroVista {
    Negro,
    Texto {
        /// Alto de la pantalla dividido su ancho.
        proporcion: f32,
        renglones: Vec<Renglon>,
        lamina: Option<&'static str>,
        fondo: &'static str,
    },
    Portada {
        nombre: String,
        ciudad: String,
    },
}

const LIBRO: &str = "Source Serif 4";
const PANEL: &str = "Source Sans 3";

impl CuadroVista {
    pub fn de(c: &Cuadro, e: &Estado) -> Self {
        match c {
            Cuadro::Negro => Self::Negro,
            Cuadro::Portada(i) => Self::Portada { nombre: i.nombre.clone(), ciudad: i.ciudad.clone() },
            Cuadro::Diapositiva(d) => Self::Texto {
                proporcion: d.alto as f32 / d.ancho as f32,
                renglones: renglones(d),
                lamina: lamina_de(c, e.fondo).map(|l| l.id),
                fondo: e.fondo.clave(),
            },
        }
    }
}

fn renglones(d: &Diapositiva) -> Vec<Renglon> {
    let w = d.ancho as f32;
    let uno = |l: &Linea, tam: f32, alto: f32, familia, peso| Renglon {
        texto: l.texto.clone(),
        x: l.x / w,
        y: l.y / w,
        tam: tam / w,
        alto: alto / w,
        familia,
        peso,
    };
    let familia = if d.sans { PANEL } else { LIBRO };
    let mut r: Vec<Renglon> = d.lineas.iter().map(|l| uno(l, d.tam, d.alto_linea, familia, d.peso)).collect();
    r.push(uno(&d.cita, d.cita_tam, d.cita_alto_linea, PANEL, 600));
    r.extend(d.biblia.iter().map(|l| uno(l, d.biblia_tam, d.cita_alto_linea, PANEL, 400)));
    r.extend(d.otra.iter().flat_map(|o| renglones(o)));
    r.retain(|l| !l.texto.is_empty());
    r
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hallado {
    cita: String,
    texto: String,
}

/// Todo lo que el panel dibuja.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Vista {
    consulta: String,
    presentando: bool,
    hay_proyector: bool,
    negro: bool,
    capitulo: String,
    biblia: String,
    versiculos: Vec<String>,
    /// Los elegidos en la página: desde y hasta.
    elegidos: Option<(u16, u16)>,
    /// Lo que saldría con Enter.
    listo: Option<(String, CuadroVista)>,
    /// Lo que ve la iglesia y cómo se llama.
    vivo: CuadroVista,
    cita_viva: Option<String>,
    versiculo_vivo: Option<u16>,
    hallados: Vec<Hallado>,
    marcado: usize,
    aviso: Option<String>,
    pregunta: bool,
}

impl Vista {
    pub fn de(e: &mut Estado) -> Self {
        let listo = e.vista_listo().map(|d| (d.cita.texto.clone(), Cuadro::Diapositiva(d)));
        let listo = listo.map(|(cita, c)| (cita, CuadroVista::de(&c, e)));
        let hallado = |p: &Pasaje| Hallado {
            cita: p.titulo(),
            texto: e.biblia.versiculo(p.libro, p.capitulo, p.desde).unwrap_or_default().to_owned(),
        };
        let (hallados, problema) = match &e.lectura {
            Lectura::Opciones(v) | Lectura::Frases(v) => (v.iter().map(hallado).collect(), None),
            Lectura::Problema(p) => (Vec::new(), Some(p.clone())),
            _ => (Vec::new(), None),
        };
        let (capitulo, versiculos) =
            e.capitulo_visible().map(|(t, v)| (t, v.iter().map(|x| x.to_string()).collect())).unwrap_or_default();
        let vivo = e.vivo().filter(|v| e.capitulo == Some((v.pasaje.libro, v.pasaje.capitulo)));
        Self {
            consulta: e.consulta.clone(),
            presentando: e.presentando(),
            hay_proyector: e.hay_proyector(),
            negro: e.negro(),
            capitulo,
            biblia: e.biblia.nombre.clone(),
            versiculos,
            elegidos: e.listo.filter(|p| e.capitulo == Some((p.libro, p.capitulo))).map(|p| (p.desde, p.hasta)),
            listo,
            vivo: proyectado(e),
            cita_viva: e.vivo().map(|v| v.pasaje.cita(v.versiculo)),
            versiculo_vivo: vivo.map(|v| v.versiculo),
            hallados,
            marcado: e.marcado,
            aviso: e.aviso.clone().or(problema),
            pregunta: e.confirmar.is_some(),
        }
    }
}

/// Lo que va a la ventana de proyección. Ante la duda, negro.
pub fn proyectado(e: &Estado) -> CuadroVista {
    e.visible().map_or(CuadroVista::Negro, |c| CuadroVista::de(c, e))
}
