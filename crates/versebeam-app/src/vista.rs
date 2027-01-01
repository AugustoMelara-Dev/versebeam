//! Lo que dibujan las páginas. Va en partes: cada una viaja solo cuando cambia,
//! así una letra en el buscador no manda ni redibuja el programa entero.

use crate::culto::Culto;
use serde::Serialize;
use versebeam_core::cancion::Cancion;
use versebeam_core::color::{self, Rgb};
use versebeam_core::estado::{Cuadro, Fondo, Iglesia, Propio, lamina_de};
use versebeam_core::libros::{self, Idioma};
use versebeam_core::maqueta::{BASE_PORTADA, Diapositiva, Estilo, LOGO_PORTADA, Linea, Portada, tam_ciudad};
use versebeam_core::mesa::{Aviso, Hallado, Mesa, Pagina, Pregunta, Rodando};
use versebeam_core::programa::{Clase, Cosa, Hasta};
use versebeam_core::textos::tf;
use versebeam_sistema::oido::Voz;

// ───────────────────────────── La proyección ─────────────────────────────

/// Un renglón con su lugar, en partes del ancho de la pantalla (de 0 a 1):
/// sirve igual para el proyector que para el monitor del panel.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Renglon {
    pub texto: String,
    x: f32,
    y: f32,
    tam: f32,
    alto: f32,
    familia: &'static str,
    peso: u16,
    /// Va sobre el resaltador: su ancho.
    marca: Option<f32>,
}

/// Un rectángulo, en partes del ancho de la pantalla.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Caja {
    x: f32,
    y: f32,
    ancho: f32,
    alto: f32,
}

/// El logo como se va a dibujar.
#[derive(Debug, Clone, PartialEq)]
pub struct Logo {
    /// Con qué número lo piden las páginas.
    pub id: String,
    /// Ancho dividido alto.
    pub aspecto: f32,
    /// La placa que necesita sobre un fondo oscuro, uno claro y el propio.
    pub placas: [Option<Rgb>; 3],
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LogoVista {
    id: String,
    #[serde(flatten)]
    caja: Caja,
    placa: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FondoVista {
    color: String,
    letra: String,
    lamina: Option<&'static str>,
    /// La foto de la iglesia o el degradado, por su número.
    imagen: Option<String>,
    claro: bool,
}

/// Un video, una imagen o un PDF.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MedioVista {
    pub envio: u64,
    pub clase: Clase,
    /// Con qué número lo pide la página.
    pub id: String,
    pub corre: bool,
    /// Un salto nuevo lleva el video a `desde`.
    pub saltos: u32,
    pub desde: f64,
    pub volumen: u8,
    pub pagina: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "tipo", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum CuadroVista {
    /// La página se pone negra. El video que había queda cargado y en pausa.
    Negro {
        detras: Option<MedioVista>,
    },
    Texto {
        /// Alto de la pantalla dividido su ancho.
        proporcion: f32,
        renglones: Vec<Renglon>,
        fondo: FondoVista,
        logo: Option<LogoVista>,
    },
    Medio(MedioVista),
    Cuenta {
        titulo: String,
        /// Cuándo llega a cero (milisegundos desde 1970) o, en pausa, cuántos
        /// segundos faltan.
        fin: Option<i64>,
        falta: Option<f64>,
        fondo: FondoVista,
    },
}

/// Ante la duda, negro.
impl Default for CuadroVista {
    fn default() -> Self {
        Self::Negro { detras: None }
    }
}

/// Lo que la proyección deja cargado para que lo próximo aparezca entero.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct Proxima {
    lamina: Option<&'static str>,
    imagen: Option<String>,
    medio: Option<MedioVista>,
}

const LIBRO: &str = "Source Serif 4";
const PANEL: &str = "Source Sans 3";

fn css(c: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

/// El número de un degradado: el mismo color da el mismo.
pub fn id_liso([a, b]: [Rgb; 2]) -> String {
    format!("liso-{}{}", &css(a)[1..], &css(b)[1..])
}

pub fn id_foto(huella: u64) -> String {
    format!("foto-{huella:016x}")
}

/// Los dos colores de un fondo sin imagen.
pub fn degradado(f: Fondo) -> Option<[Rgb; 2]> {
    match f {
        Fondo::Lamina | Fondo::Oscuro => Some(color::degradado(color::NOCHE)),
        Fondo::Claro => Some(color::degradado([255; 3])),
        Fondo::Propio(Propio::Color(c)) => Some(color::degradado(c)),
        Fondo::Propio(Propio::Foto(_)) => None,
    }
}

fn colores(f: Fondo) -> (Rgb, Rgb) {
    match f {
        Fondo::Claro => ([255; 3], color::LETRA_DIA),
        Fondo::Propio(Propio::Color(c)) => color::legible(c),
        _ => (color::NOCHE, color::LETRA_NOCHE),
    }
}

impl FondoVista {
    pub fn de(f: Fondo, lamina: Option<&'static str>) -> Self {
        let (fondo, letra) = colores(f);
        let imagen = match f {
            _ if lamina.is_some() => None,
            Fondo::Propio(Propio::Foto(h)) => Some(id_foto(h)),
            f => degradado(f).map(id_liso),
        };
        Self { color: css(fondo), letra: css(letra), lamina, imagen, claro: letra == color::LETRA_DIA }
    }
}

fn renglon(l: &Linea, w: f32, tam: f32, alto: f32, familia: &'static str, peso: u16) -> Renglon {
    let (texto, marca) = (l.texto.clone(), None);
    Renglon { texto, x: l.x / w, y: l.y / w, tam: tam / w, alto: alto / w, familia, peso, marca }
}

fn renglones(d: &Diapositiva) -> Vec<Renglon> {
    let w = d.ancho as f32;
    let (familia, peso) = (if d.sans { PANEL } else { LIBRO }, d.peso);
    let mut r = Vec::with_capacity(d.lineas.len() + 2);
    for (i, l) in d.lineas.iter().enumerate() {
        let uno = |l: &Linea| renglon(l, w, d.tam, d.alto_linea, familia, peso);
        match d.marcas.iter().find(|m| m.renglon == i) {
            Some(m) => {
                r.extend([uno(&m.antes), uno(&m.despues)]);
                r.push(Renglon { marca: Some(m.marcado.ancho / w), ..uno(&m.marcado) });
            }
            None => r.push(uno(l)),
        }
    }
    r.extend(d.turno.iter().map(|l| renglon(l, w, d.cita_tam, d.cita_alto_linea, PANEL, 600)));
    r.push(renglon(&d.cita, w, d.cita_tam, d.cita_alto_linea, PANEL, 600));
    r.extend(d.biblia.iter().map(|l| renglon(l, w, d.biblia_tam, d.cita_alto_linea, PANEL, 400)));
    r.extend(d.otra.iter().flat_map(|o| renglones(o)));
    r.retain(|l| !l.texto.is_empty());
    r
}

fn placa(l: &Logo, f: Fondo) -> Option<String> {
    let cual = match f {
        Fondo::Lamina | Fondo::Oscuro => 0,
        Fondo::Claro => 1,
        Fondo::Propio(_) => 2,
    };
    l.placas[cual].map(css)
}

impl CuadroVista {
    pub fn de_texto(d: &Diapositiva, fondo: Fondo, logo: Option<&Logo>) -> Self {
        let lamina = lamina_de(&Cuadro::Diapositiva(d.clone()), fondo).map(|l| l.id);
        let proporcion = d.alto as f32 / d.ancho as f32;
        // Con dos versiones el texto llega hasta esa esquina.
        let logo = logo.filter(|_| d.otra.is_none()).map(|l| {
            let ancho = (proporcion * 0.065 * l.aspecto).min(0.12);
            let caja = Caja { x: 0.97 - ancho, y: proporcion * 0.045, ancho, alto: ancho / l.aspecto };
            LogoVista { id: l.id.clone(), caja, placa: placa(l, fondo) }
        });
        Self::Texto { proporcion, renglones: renglones(d), fondo: FondoVista::de(fondo, lamina), logo }
    }

    /// La portada, con el nombre ya medido para esta pantalla.
    pub fn de_portada(i: &Iglesia, p: &Portada, fondo: Fondo, logo: Option<&Logo>) -> Self {
        let (w, h) = (p.ancho as f32, p.alto as f32);
        let lamina = lamina_de(&Cuadro::Portada(i.clone()), fondo).map(|l| l.id);
        let (izq, der, _, _) = Estilo::default().caja(w, h, fondo.lamina());
        let uno = |l: &Linea| renglon(l, w, p.tam_nombre, p.alto_nombre, LIBRO, 600);
        let mut r: Vec<Renglon> = p.nombre.iter().map(uno).collect();
        let (tam, alto) = (tam_ciudad(w, h), tam_ciudad(w, h) * 1.25);
        let ciudad = Linea { texto: i.ciudad.clone(), x: izq, y: h * BASE_PORTADA - alto, ancho: 0.0 };
        r.push(renglon(&ciudad, w, tam, alto, PANEL, 400));
        let logo = logo.map(|l| {
            let ancho = (h * LOGO_PORTADA * l.aspecto).min((der - izq) * 0.6);
            let alto = ancho / l.aspecto;
            let caja = Caja { x: izq / w, y: (p.pie_logo - alto) / w, ancho: ancho / w, alto: alto / w };
            LogoVista { id: l.id.clone(), caja, placa: placa(l, fondo) }
        });
        r.retain(|l| !l.texto.is_empty());
        Self::Texto { proporcion: h / w, renglones: r, fondo: FondoVista::de(fondo, lamina), logo }
    }

    pub fn cuenta(titulo: String, fin: Option<i64>, falta: Option<f64>, fondo: Fondo) -> Self {
        // En pausa vale lo que falta; corriendo, la hora en que termina.
        let falta = falta.filter(|_| fin.is_none());
        // Sobre un grabado los números no se leen de lejos: va el fondo liso.
        let fondo = if fondo.lamina() { Fondo::Oscuro } else { fondo };
        Self::Cuenta { titulo, fin, falta, fondo: FondoVista::de(fondo, None) }
    }

    /// Para dibujarlo hace falta ese archivo o esa imagen.
    pub fn usa(&self, id: &str) -> bool {
        let de_fondo = |f: &FondoVista| f.imagen.as_deref() == Some(id);
        match self {
            Self::Negro { .. } => false,
            Self::Texto { fondo, logo, .. } => de_fondo(fondo) || logo.as_ref().is_some_and(|l| l.id == id),
            Self::Cuenta { fondo, .. } => de_fondo(fondo),
            Self::Medio(m) => m.id == id,
        }
    }

    pub fn hace_falta(&self) -> Proxima {
        match self {
            Self::Negro { .. } => Proxima::default(),
            Self::Texto { fondo, .. } | Self::Cuenta { fondo, .. } => {
                Proxima { lamina: fondo.lamina, imagen: fondo.imagen.clone(), medio: None }
            }
            Self::Medio(m) => Proxima { medio: Some(m.clone()), ..Proxima::default() },
        }
    }
}

// ───────────────────────────── El panel ─────────────────────────────

/// Una cosa del culto, para nombrarla y ponerle su dibujo.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CosaVista {
    clase: &'static str,
    titulo: String,
    numero: Option<u16>,
    segundos: Option<u32>,
    /// El texto de un anuncio, o quién hace un momento.
    detalle: Option<String>,
    minutos: Option<u16>,
    hora: Option<u16>,
    /// Un pasaje de varios versículos: si se lee por turnos.
    turnos: Option<bool>,
}

impl CosaVista {
    /// Con los libros en el idioma de la Biblia que se lee.
    pub fn de(m: &Mesa, c: &Cosa) -> Self {
        Self::en(c, m.estado().biblia.idioma())
    }

    pub fn en(c: &Cosa, idioma: Idioma) -> Self {
        let mut v = Self {
            clase: "",
            titulo: c.titulo_en(idioma),
            numero: None,
            segundos: None,
            detalle: None,
            minutos: None,
            hora: None,
            turnos: None,
        };
        v.clase = match c {
            Cosa::Pasaje(p) => {
                v.turnos = p.de_varios().then_some(p.turnos);
                "biblia"
            }
            Cosa::Canto(_) => "cancion",
            Cosa::Himno { numero, nombre } => {
                v.numero = Some(*numero);
                v.titulo.clone_from(nombre);
                "himno"
            }
            Cosa::Portada => "portada",
            Cosa::Aviso { texto, .. } => {
                v.detalle = Some(texto.clone());
                "aviso"
            }
            Cosa::Cuenta { hasta, .. } => {
                match hasta {
                    Hasta::Minutos(m) => v.minutos = Some(*m),
                    Hasta::Hora(h) => v.hora = Some(*h),
                }
                "cuenta"
            }
            Cosa::Momento { quien, minutos, .. } => {
                v.detalle = Some(quien.clone()).filter(|q| !q.is_empty());
                v.minutos = *minutos;
                "momento"
            }
            Cosa::Medio(m) => {
                v.segundos = m.segundos;
                match m.clase {
                    Clase::Video => "video",
                    Clase::Audio => "audio",
                    Clase::Imagen => "imagen",
                    Clase::Pdf => "pdf",
                }
            }
        };
        v
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Busca {
    consulta: String,
    exacta: bool,
    marcado: usize,
    /// Para decir cuál se tocó (`Tocado`).
    lista: u64,
    hallados: Vec<HalladoVista>,
    problema: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HalladoVista {
    cosa: CosaVista,
    texto: String,
}

impl Busca {
    pub fn de(m: &Mesa) -> Self {
        let uno = |h: &Hallado| HalladoVista { cosa: CosaVista::de(m, &h.cosa), texto: h.texto.clone() };
        Self {
            consulta: m.consulta().to_owned(),
            exacta: m.exacta(),
            marcado: m.marcado(),
            lista: m.lista(),
            hallados: m.hallados().iter().map(uno).collect(),
            problema: m.problema().map(str::to_owned),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "tipo", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum PaginaVista {
    Inicio,
    Capitulo {
        titulo: String,
        biblia: String,
        libro: usize,
        capitulo: u16,
        /// Vacío: ese versículo no está en esta Biblia.
        versiculos: Vec<String>,
        /// El capítulo que se quería ver y esta Biblia no tiene.
        falta: Option<String>,
    },
    Canciones,
    Himnos,
    Libros,
    Letra {
        cosa: CosaVista,
        autor: String,
        letra: String,
        pie: bool,
        estrofas: Vec<(String, String)>,
        con_musica: bool,
        con_video: bool,
        /// Se sabe cuándo empieza cada estrofa: la letra va sola.
        sigue: bool,
    },
    Cosa {
        cosa: CosaVista,
        paginas: Option<usize>,
        /// Por qué no se puede mostrar.
        falta: Option<String>,
        id: Option<String>,
    },
}

/// Los nombres de las estrofas: el número o lo que diga su encabezado.
fn estrofas(c: &Cancion) -> Vec<(String, String)> {
    c.estrofas().iter().map(|e| (e.rotulo.clone(), e.renglones.join("\n"))).collect()
}

impl PaginaVista {
    /// `id`: el número de un archivo.
    pub fn de(m: &Mesa, id: impl FnOnce(&str) -> String) -> Self {
        match m.pagina() {
            Pagina::Inicio => Self::Inicio,
            Pagina::Canciones => Self::Canciones,
            Pagina::Himnos => Self::Himnos,
            Pagina::Libros => Self::Libros,
            Pagina::Capitulo(l, c) => {
                let b = &m.estado().biblia;
                let nombre = libros::nombre(*l, b.idioma());
                let titulo = tf("capitulo.titulo", &[&nombre, c]);
                let versiculos: Vec<String> =
                    b.capitulo(*l, *c).map(|v| v.iter().map(|x| x.to_string()).collect()).unwrap_or_default();
                let falta = versiculos.is_empty().then(|| {
                    if b.esta_vacia() {
                        versebeam_core::textos::t("biblia.cargando").to_owned()
                    } else {
                        tf("biblia.sin_capitulo", &[&titulo])
                    }
                });
                Self::Capitulo { titulo, biblia: b.nombre.clone(), libro: *l, capitulo: *c, versiculos, falta }
            }
            Pagina::Cosa(c) => {
                let cosa = CosaVista::de(m, c);
                match (m.letra_de(c), c) {
                    (Some(l), _) => {
                        let himno = cosa.numero.and_then(|n| m.himnario.himno(n));
                        Self::Letra {
                            con_musica: himno.is_some_and(|h| h.audio.is_some()),
                            con_video: himno.is_some_and(|h| h.video.is_some()),
                            sigue: himno.is_some_and(|h| h.audio.is_some() && m.tiempos_de(h).is_some()),
                            cosa,
                            autor: l.autor().to_owned(),
                            letra: l.letra().to_owned(),
                            pie: l.pie(),
                            estrofas: estrofas(&l),
                        }
                    }
                    (None, Cosa::Medio(x)) => {
                        Self::Cosa { cosa, paginas: m.paginas_de(&x.ruta), falta: None, id: Some(id(&x.ruta)) }
                    }
                    (None, _) => Self::Cosa { cosa, paginas: None, falta: None, id: None },
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SeccionVista {
    nombre: String,
    hora: String,
    filas: Vec<FilaVista>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilaVista {
    id: u32,
    #[serde(flatten)]
    cosa: CosaVista,
    /// De un video o un audio sin medir: la página dice cuánto dura.
    medir: Option<String>,
    /// El archivo no está donde estaba.
    no_esta: bool,
    /// Está, pero no se puede abrir.
    roto: bool,
}

pub fn programa(m: &Mesa, mut id: impl FnMut(&str) -> String) -> Vec<SeccionVista> {
    let mut fila = |f: &versebeam_core::programa::Fila| {
        let medir = match &f.cosa {
            Cosa::Medio(x) if f.cosa.corre() && x.segundos.is_none() => Some(id(&x.ruta)),
            _ => None,
        };
        FilaVista {
            id: f.id,
            cosa: CosaVista::de(m, &f.cosa),
            medir,
            no_esta: m.no_esta(&f.cosa),
            roto: m.esta_roto(&f.cosa),
        }
    };
    let seccion = |s: &versebeam_core::programa::Seccion| SeccionVista {
        nombre: s.nombre.clone(),
        hora: s.hora.clone(),
        filas: s.filas.iter().map(&mut fila).collect(),
    };
    m.programa.secciones.iter().map(seccion).collect()
}

/// Lo que está listo o en vivo, con dónde va.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Punto {
    cosa: CosaVista,
    fila: Option<u32>,
    /// La estrofa o la página.
    i: usize,
    /// De cuántas. 1: no hay otra.
    cuantas: usize,
    /// Qué versículos de qué capítulo.
    desde: u16,
    hasta: u16,
    libro: Option<usize>,
    capitulo: u16,
    /// «Coro», «Juan 3:16», «Página 2 de 5».
    lugar: String,
    /// El audio de este himno está en la carpeta.
    con_musica: bool,
    /// Si «Anterior» y «Siguiente» tienen a dónde ir. Solo en vivo.
    antes: bool,
    despues: bool,
}

pub fn listo(m: &Mesa) -> Option<Punto> {
    m.listo().map(|l| punto(m, &l.cosa, l.i, l.fila))
}

pub fn vivo(m: &Mesa) -> Option<Punto> {
    let l = m.vivo()?;
    let mut p = punto(m, &l.cosa, l.i, l.fila);
    // El versículo que se ve ahora, no todo el pasaje.
    if let (Cosa::Pasaje(_), Some(v)) = (&l.cosa, m.estado().vivo()) {
        (p.desde, p.hasta) = (v.versiculo, v.versiculo);
        // Como lo ve la iglesia, aunque después se haya elegido otra Biblia.
        p.cosa = CosaVista::en(&l.cosa, v.idioma);
        p.lugar = v.pasaje.cita_en(v.versiculo, v.idioma);
        if let Some(x) = v.pasaje.turno(v.versiculo) {
            p.lugar = format!("{} · {}", p.lugar, x.nombre());
        }
    }
    // Un versículo, una estrofa o un anuncio que no entra en una pantalla.
    let texto = matches!(l.cosa, Cosa::Pasaje(_) | Cosa::Canto(_) | Cosa::Himno { .. } | Cosa::Aviso { .. });
    if texto
        && let Some(Cuadro::Diapositiva(d)) = m.estado().visible().or(m.estado().debajo())
        && d.partes > 1
    {
        let (parte, partes) = (d.parte + 1, d.partes);
        if p.lugar.is_empty() && p.cuantas > 1 {
            p.lugar = tf("punto.de", &[&(p.i + 1), &p.cuantas]);
        }
        p.lugar = match p.lugar.as_str() {
            "" => tf("punto.de", &[&parte, &partes]),
            x => tf("vivo.parte", &[&x, &parte, &partes]),
        };
    }
    (p.antes, p.despues) = (m.hay_mas(false), m.hay_mas(true));
    Some(p)
}

fn punto(m: &Mesa, c: &Cosa, i: usize, fila: Option<u32>) -> Punto {
    // Lo buscado que además está en el programa se marca ahí. Por dónde va el
    // programa no cambia: eso lo sabe la mesa.
    let fila = fila.or_else(|| m.programa.filas().rfind(|f| f.cosa.es_lo_mismo(c)).map(|f| f.id));
    let mut p = Punto {
        cosa: CosaVista::de(m, c),
        fila,
        i,
        cuantas: 1,
        desde: 0,
        hasta: 0,
        libro: None,
        capitulo: 0,
        lugar: String::new(),
        con_musica: false,
        antes: false,
        despues: false,
    };
    match c {
        Cosa::Pasaje(x) => {
            (p.libro, p.capitulo, p.desde, p.hasta) = (Some(x.libro), x.capitulo, x.desde, x.hasta);
            p.cuantas = m.estado().biblia.capitulo(x.libro, x.capitulo).map_or(1, <[_]>::len);
            p.lugar = m.estado().biblia.nombre.clone();
        }
        Cosa::Medio(x) => {
            p.cuantas = m.paginas_de(&x.ruta).unwrap_or(1);
            if x.clase == Clase::Pdf {
                p.lugar = tf("pdf.pagina", &[&(i + 1), &p.cuantas]);
            }
        }
        c => {
            if let Some(l) = m.letra_de(c) {
                p.cuantas = l.estrofas().len();
                p.lugar = l.estrofas().get(i).map(|e| e.rotulo.clone()).unwrap_or_default();
            }
            if let Cosa::Himno { numero, .. } = c {
                p.con_musica = m.himnario.himno(*numero).is_some_and(|h| h.audio.is_some());
            }
        }
    }
    p
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EstadoVista {
    presentando: bool,
    hay_proyector: bool,
    desconectado: bool,
    duplicadas: bool,
    /// La proyección usa la pantalla del panel.
    superpuesta: bool,
    negro: bool,
    al_aire: bool,
    vivo: Option<Punto>,
    listo: Option<Punto>,
    /// Lo que sigue del programa.
    sigue: Option<CosaVista>,
    /// El momento por el que va el culto: oración, sermón…
    momento: Option<CosaVista>,
    ultimo: Option<u32>,
    seccion: usize,
    pregunta: Option<Pregunta>,
    /// Qué formulario está abierto, o 0. Cuando lo escrito se guarda, pasa a 0.
    formulario: u32,
    aviso: Option<AvisoVista>,
    fondo: &'static str,
    tiene_propio: bool,
    tamano: i8,
    biblia: String,
    segunda: Option<String>,
    doble: bool,
    /// Hay palabras marcadas en vivo.
    marcado: bool,
    por_voz: bool,
    novedad: Option<String>,
    se_puede_deshacer: bool,
    volumen: u8,
    volumen_musica: u8,
    /// Los himnos salen con su música.
    con_musica: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AvisoVista {
    texto: String,
    deshace: bool,
    problema: bool,
}

impl From<&Aviso> for AvisoVista {
    fn from(a: &Aviso) -> Self {
        Self { texto: a.texto.clone(), deshace: a.deshace, problema: a.problema }
    }
}

impl EstadoVista {
    pub fn de(m: &Mesa) -> Self {
        let e = m.estado();
        let sigue = m.programa.sigue(m.ultimo(), 1).map(|f| CosaVista::de(m, &f.cosa));
        Self {
            presentando: e.presentando(),
            hay_proyector: e.hay_proyector(),
            desconectado: e.proyector_desconectado(),
            duplicadas: e.pantallas.duplicadas,
            superpuesta: e.superpuesta(),
            negro: m.negro(),
            al_aire: m.al_aire(),
            vivo: vivo(m),
            listo: listo(m),
            sigue,
            momento: m.momento().map(|f| CosaVista::de(m, &f.cosa)),
            ultimo: m.ultimo(),
            seccion: m.seccion_actual(),
            pregunta: m.pregunta(),
            formulario: m.formulario(),
            aviso: m.aviso().map(Into::into),
            fondo: m.fondo().clave(),
            tiene_propio: e.propio.is_some(),
            tamano: e.tamano,
            biblia: e.biblia.nombre.clone(),
            segunda: e.segunda.as_ref().map(|b| b.nombre.clone()),
            doble: e.doble,
            marcado: e.vivo().is_some_and(|v| v.resalte.is_some()),
            por_voz: m.por_voz(),
            novedad: m.novedad().map(str::to_owned),
            se_puede_deshacer: m.se_puede_deshacer(),
            volumen: m.volumen,
            volumen_musica: m.volumen_musica,
            con_musica: m.con_musica,
        }
    }
}

/// Lo que cambia solo mientras algo corre.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tiempos {
    video: Option<Tiempo>,
    musica: Option<MusicaVista>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tiempo {
    corre: bool,
    segundos: f64,
    total: Option<f64>,
    /// La cuenta regresiva: cuándo llega a cero, o cuánto falta si está en pausa.
    fin: Option<i64>,
    falta: Option<f64>,
    termino: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MusicaVista {
    envio: u64,
    id: String,
    titulo: String,
    corre: bool,
    segundos: f64,
    total: Option<f64>,
    saltos: u32,
    desde: f64,
    /// La letra en vivo puede ir con ella, y si va.
    puede_seguir: bool,
    sigue: bool,
}

/// Cuándo termina una cuenta que corre, en milisegundos desde 1970.
pub fn fin_de(r: &Rodando, nacimiento: i64) -> Option<i64> {
    r.fin.filter(|_| r.corre).map(|f| nacimiento + f as i64)
}

impl Tiempos {
    pub fn de(m: &Mesa, nacimiento: i64, id: impl FnOnce(&str) -> String) -> Self {
        Self {
            video: m.rodando().filter(|r| r.cosa.corre()).map(|r| Tiempo {
                corre: r.corre,
                segundos: r.segundos,
                total: r.total,
                fin: fin_de(r, nacimiento),
                falta: r.fin.filter(|_| !r.corre).and_then(|_| r.falta(m.ahora())),
                termino: r.termino,
            }),
            musica: m.musica.as_ref().map(|x| MusicaVista {
                envio: x.envio,
                id: id(&x.medio.ruta),
                titulo: x.medio.titulo.clone(),
                corre: x.corre,
                segundos: x.segundos,
                total: x.total,
                saltos: x.saltos,
                desde: x.salto_a,
                puede_seguir: m.puede_seguir(),
                sigue: x.sigue,
            }),
        }
    }
}

/// Todo lo que se puede cantar: título, autor y, si es un himno, su número.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CantosVista {
    canciones: Vec<(String, String)>,
    /// Número, nombre, y si tiene letra, música y video.
    himnos: Vec<(u16, String, bool, bool, bool)>,
    /// De esos, los que trae el programa.
    incluidos: usize,
}

impl CantosVista {
    pub fn de(m: &Mesa) -> Self {
        Self {
            canciones: m.estado().canciones.iter().map(|c| (c.titulo().into(), c.autor().into())).collect(),
            himnos: m
                .himnario
                .todos()
                .iter()
                .map(|h| (h.numero, h.nombre.clone(), h.letra.is_some(), h.audio.is_some(), h.video.is_some()))
                .collect(),
            incluidos: versebeam_core::clasicos::todos().len(),
        }
    }
}

pub fn mostrados(m: &Mesa) -> Vec<CosaVista> {
    m.mostrados().iter().map(|l| CosaVista::de(m, &l.cosa)).collect()
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VozVista {
    como: &'static str,
    texto: String,
    va: u8,
}

impl From<&Voz> for VozVista {
    fn from(v: &Voz) -> Self {
        let uno = |como, texto: &str, va| Self { como, texto: texto.to_owned(), va };
        match v {
            Voz::Apagada => uno("apagada", "", 0),
            Voz::Pregunta => uno("pregunta", "", 0),
            Voz::Bajando(p) => uno("bajando", "", *p),
            Voz::Escuchando(t) => uno("escuchando", t, 0),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GuiaVista {
    pub consulta: String,
    /// Cuántas de las cuatro tareas van hechas.
    pub hechas: usize,
    pub cuadro: CuadroVista,
    pub previa: Option<CuadroVista>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct HimnarioVista {
    carpeta: String,
    letras: usize,
    audios: usize,
    videos: usize,
    sin_letra: Vec<u16>,
    sin_audio: Vec<u16>,
    rotas: Vec<String>,
    /// Los primeros que no se usaron, y cuántos son.
    sin_usar: Vec<String>,
    cuantos_sin_usar: usize,
    /// Entre esos hay de un PowerPoint viejo.
    ppt: bool,
    otro: bool,
}

/// Los libros de la Biblia que se lee y cuántos capítulos tiene cada uno. En
/// cero, esa Biblia no lo trae.
pub fn libros(m: &Mesa) -> Vec<(&'static str, u16)> {
    let b = &m.estado().biblia;
    (0..libros::LIBROS.len()).map(|l| (libros::nombre(l, b.idioma()), b.capitulos(l))).collect()
}

/// Una Biblia para elegir.
#[derive(Debug, Clone, PartialEq, Serialize)]
struct BibliaVista {
    id: &'static str,
    nombre: String,
    corto: String,
    detalle: &'static str,
}

fn biblias(propia: Option<&str>) -> Vec<BibliaVista> {
    use versebeam_core::textos::t;
    let de_adentro = versebeam_core::biblia::INCLUIDAS.iter().map(|i| BibliaVista {
        id: i.id,
        nombre: i.nombre.into(),
        corto: i.corto.into(),
        detalle: t(i.detalle),
    });
    let suya = propia.map(|n| BibliaVista {
        id: "propia",
        nombre: n.into(),
        corto: n.into(),
        detalle: t("biblia.detalle_propia"),
    });
    suya.into_iter().chain(de_adentro).collect()
}

#[derive(Debug, Clone, PartialEq, Serialize)]
struct PantallaVista {
    id: u32,
    ancho: u32,
    alto: u32,
    panel: bool,
    proyector: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AjustesVista {
    idioma: &'static str,
    abiertos: bool,
    falta_iglesia: bool,
    nombre: String,
    ciudad: String,
    /// El número del logo y su placa sobre el fondo oscuro.
    logo: Option<(String, Option<String>)>,
    esquina: bool,
    /// El color de la iglesia, si eligió uno.
    color: Option<String>,
    /// El color se corrió un poco para que la letra se lea.
    corregido: bool,
    foto: Option<String>,
    moderna: bool,
    centro: bool,
    novedades: bool,
    colores: Vec<String>,
    himnario: Option<HimnarioVista>,
    biblias: Vec<BibliaVista>,
    /// El programa a la vista; `null`, cuando hay algo en él.
    ver_programa: Option<bool>,
    pantallas: Vec<PantallaVista>,
    version: &'static str,
    muestra: Option<CuadroVista>,
    portada: Option<CuadroVista>,
}

impl AjustesVista {
    pub fn de(c: &Culto, muestra: Option<CuadroVista>, portada: Option<CuadroVista>) -> Self {
        let (a, o, logo) = c.elegido_en_ajustes();
        let e = c.mesa.estado();
        let i = e.iglesia.clone().unwrap_or_default();
        let (color, foto) = match e.propio {
            Some(Propio::Color(x)) => (Some(x), None),
            Some(Propio::Foto(h)) => (None, Some(id_foto(h))),
            None => (None, None),
        };
        let himnario = o.himnario.as_ref().zip(a.informe.as_ref()).map(|(r, x)| HimnarioVista {
            carpeta: r.display().to_string(),
            letras: x.letras,
            audios: x.audios,
            videos: x.videos,
            sin_letra: x.sin_letra.clone(),
            sin_audio: x.sin_audio.clone(),
            rotas: x.rotas.iter().map(|(n, e)| format!("{n}: {e}")).collect(),
            sin_usar: x.sin_usar.iter().take(5).cloned().collect(),
            cuantos_sin_usar: x.sin_usar.len(),
            ppt: versebeam_sistema::himnario::hay_ppt(x),
            otro: x.otro,
        });
        let destino = e.destino().map(|p| p.id);
        Self {
            idioma: versebeam_core::textos::actual(),
            abiertos: a.abiertos,
            falta_iglesia: a.falta_iglesia,
            nombre: i.nombre,
            ciudad: i.ciudad,
            logo: logo.map(|l| (l.id.clone(), placa(l, Fondo::Oscuro))),
            esquina: e.logo_en_esquina,
            color: color.map(css),
            corregido: color.is_some_and(|x| color::legible(x).0 != x),
            foto,
            moderna: e.apariencia.sans,
            centro: e.apariencia.centro,
            novedades: e.buscar_novedades,
            colores: color::MUESTRAS.iter().map(|x| css(*x)).collect(),
            himnario,
            biblias: biblias(o.biblia_propia.as_deref()),
            ver_programa: o.programa,
            pantallas: e
                .pantallas
                .lista
                .iter()
                .map(|p| PantallaVista {
                    id: p.id,
                    ancho: p.ancho,
                    alto: p.alto,
                    panel: Some(p.id) == e.pantallas.panel,
                    proyector: Some(p.id) == destino,
                })
                .collect(),
            version: env!("CARGO_PKG_VERSION"),
            muestra,
            portada,
        }
    }
}
