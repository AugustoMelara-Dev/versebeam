//! El estado de Versebeam y los mensajes que lo cambian.
//!
//! La promesa: al proyector solo llega lo que el operador mandó. Lo que se
//! proyecta sale de `vivo` (un versículo) o de `canto` (una canción), y esos
//! dos solo cambian con Enter, avanzar y retroceder. Negro, letra, tema y F5 cambian cómo se ve. Nada más lo toca.

use crate::textos::{t, tf};
use crate::{
    Biblia,
    cancion::{self, Cancion, Hallada, Item},
    cita::{self, Lectura, Pasaje},
    color::Rgb,
    libros::{self, Idioma, LIBROS},
    maqueta::{Apariencia, Diapositiva, Medidor, TAMANOS},
};
use std::sync::Arc;

/// El fondo que eligió la iglesia: un color o una foto suya.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Propio {
    Color(Rgb),
    /// La huella de la foto: la imagen la tiene la app.
    Foto(u64),
}

impl Propio {
    /// Cómo se escribe en el archivo de preferencias.
    pub fn a_texto(self) -> String {
        match self {
            Propio::Color([r, g, b]) => format!("color {r:02x}{g:02x}{b:02x}"),
            Propio::Foto(h) => format!("foto {h:016x}"),
        }
    }

    pub fn de_texto(t: &str) -> Option<Self> {
        match t.trim().split_once(' ')? {
            ("color", c) => crate::color::de_hex(c).map(Propio::Color),
            ("foto", h) => u64::from_str_radix(h, 16).ok().map(Propio::Foto),
            _ => None,
        }
    }
}

/// Detrás del versículo: el grabado del libro, oscuro, claro o el propio.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Fondo {
    #[default]
    Lamina,
    Oscuro,
    Claro,
    Propio(Propio),
}

impl Fondo {
    /// Los que trae la app.
    pub const TODOS: [Fondo; 3] = [Fondo::Lamina, Fondo::Oscuro, Fondo::Claro];

    /// Ctrl T: el siguiente. El propio va al final, si hay.
    pub fn siguiente(self, propio: Option<Propio>) -> Self {
        match self {
            Fondo::Lamina => Fondo::Oscuro,
            Fondo::Oscuro => Fondo::Claro,
            Fondo::Claro => propio.map_or(Fondo::Lamina, Fondo::Propio),
            Fondo::Propio(_) => Fondo::Lamina,
        }
    }

    pub fn lamina(self) -> bool {
        self == Fondo::Lamina
    }

    /// Nombre en el archivo de preferencias.
    pub fn clave(self) -> &'static str {
        match self {
            Fondo::Lamina => "lamina",
            Fondo::Oscuro => "oscuro",
            Fondo::Claro => "claro",
            Fondo::Propio(_) => "propio",
        }
    }
}

/// Una pantalla conectada, en unidades lógicas.
#[derive(Clone, Debug, PartialEq)]
pub struct Pantalla {
    pub id: u32,
    pub x: i32,
    pub y: i32,
    pub ancho: u32,
    pub alto: u32,
    pub escala: f32,
}

/// Cómo están conectadas las pantallas.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Pantallas {
    pub lista: Vec<Pantalla>,
    /// Windows muestra lo mismo en todas: la gente vería el panel.
    pub duplicadas: bool,
    /// Pantalla donde está el panel.
    pub panel: Option<u32>,
}

/// Lo que muestra la portada: lo escribe cada iglesia y se guarda en su computadora.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Iglesia {
    pub nombre: String,
    pub ciudad: String,
}

/// Qué se ve en la página de la izquierda.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Hoja {
    #[default]
    Biblia,
    /// La lista de las canciones de la iglesia.
    Canciones,
    /// Las estrofas de la canción abierta.
    Cancion,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Mensaje {
    /// Nuevo texto del buscador.
    Escribir(String),
    Enter,
    Siguiente,
    Anterior,
    Escape,
    Negro,
    /// Letra más grande (+1) o más chica (-1).
    Letra(i8),
    /// Ctrl T: el fondo siguiente.
    Fondo,
    ElegirFondo(Fondo),
    /// Ajustes guardó (o quitó) el fondo propio. Mientras se presenta no
    /// cambia lo que se ve: sale con Ctrl T.
    FondoPropio(Option<Propio>),
    /// F5 o el botón Presentar.
    Presentar,
    /// F6 o el botón Portada: el nombre de la iglesia en el proyector.
    Portada,
    /// Clic derecho en «Portada»: cambiar nombre, ciudad o logo.
    EditarIglesia,
    /// El operador guardó los datos de la portada.
    GuardarIglesia(Iglesia),
    /// Clic en un versículo del capítulo; con Shift extiende el pasaje.
    Clic {
        versiculo: u16,
        extender: bool,
    },
    ElegirOpcion(usize),
    /// Tab: marca otro de los versículos encontrados por sus palabras.
    Marcar(i8),
    /// Ctrl L: lo que está listo se suma a la lista del culto.
    Anotar,
    /// Las citas que haya en un texto pegado van al final de la lista.
    PegarLista(String),
    QuitarDeLista(usize),
    VaciarLista,
    /// Vuelve la lista a como estaba antes de quitar o vaciar.
    DeshacerLista,
    /// Clic en la lista o en lo ya mostrado: queda listo, no se manda.
    Preparar(Pasaje),
    /// Canciones leídas del disco o importadas. Se suman a las que hay; la que
    /// tiene el mismo título la reemplaza.
    Canciones(Vec<Arc<Cancion>>),
    /// F7 o el botón Canciones: de la Biblia a las canciones y al revés.
    VerCanciones,
    /// Abre una hoja en particular.
    AbrirHoja(Hoja),
    /// Clic en una canción o en una de sus estrofas: queda lista, no se manda.
    PrepararCancion {
        titulo: String,
        estrofa: usize,
    },
    /// Abre (o cierra) el formulario de una canción.
    EditarCancion(bool),
    /// El operador guardó una canción; `antes` es el título que tenía.
    GuardarCancion {
        antes: Option<String>,
        cancion: Arc<Cancion>,
    },
    BorrarCancion(String),
    /// Un clic en una fila de la lista: queda listo eso. No se manda.
    TocarLista(usize),
    /// Ctrl ↓ y Ctrl ↑: queda listo el siguiente o el anterior de la lista.
    DeLaLista(i8),
    /// Ctrl Z: queda listo lo que se mostró antes.
    Volver,
    /// Ctrl M: marca en lo que está al aire la frase escrita en el buscador.
    /// Sin nada escrito, saca la marca.
    MarcarFrase,
    /// Marca (o saca) esas palabras del versículo al aire: de la primera a la última.
    Resaltar(Option<(usize, usize)>),
    /// Botón «Segunda versión».
    AbrirSegunda,
    SegundaLeida(Result<Arc<Biblia>, String>),
    QuitarSegunda,
    /// Ctrl B: la segunda versión pasa a ser la primera.
    Intercambiar,
    /// Ctrl D: lo próximo que se mande sale en una versión o en las dos.
    Doble,
    /// Lo que se oyó decir, ya en palabras.
    Oido(String),
    /// Flechas de la página: el capítulo anterior (-1) o el siguiente (+1).
    Capitulo(i8),
    /// Botón «Cambiar Biblia».
    CambiarBiblia,
    /// Resultado de leer el archivo elegido.
    BibliaLeida(Result<Arc<Biblia>, String>),
    Pantallas(Pantallas),
    ElegirPantalla(u32),
    /// Botón «Extender pantallas».
    Extender,
    Confirmar,
    Cancelar,
    /// El operador quiere cerrar el panel.
    Cerrar,
    /// El reloj llegó a este milisegundo.
    Tic(u64),
    /// Al abrir: ver si hay una versión nueva.
    BuscarNovedades,
    /// Resultado de buscar: la versión nueva, o nada (sin internet o al día).
    Novedad(Option<String>),
    /// Clic en «Actualizar».
    Actualizar,
    /// La versión nueva ya se bajó; falta instalarla.
    NovedadBajada,
}

/// Lo que la app tiene que hacer afuera del estado.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Efecto {
    ElegirArchivo,
    /// Elegir el archivo de la segunda versión.
    ElegirSegunda,
    /// Guardar los datos de la portada en esta computadora.
    GuardarIglesia(Iglesia),
    ExtenderPantallas,
    Salir,
    /// Consultar si hay una versión nueva (la única conexión de la app).
    BuscarNovedades,
    /// Bajar esta versión. No cierra nada.
    Actualizar(String),
    /// Instalar lo que se bajó: cierra la app y la vuelve a abrir.
    Instalar,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confirmacion {
    Terminar,
    Cerrar,
    Duplicadas,
}

/// Lo que muestra el proyector en un instante.
#[derive(Clone, Debug, PartialEq)]
pub enum Cuadro {
    Negro,
    Diapositiva(Diapositiva),
    /// La portada, con los datos que había cuando se apretó F6.
    Portada(Iglesia),
}

impl Cuadro {
    /// Texto y cita visibles (para comparar contenidos).
    pub fn contenido(&self) -> Option<(String, String)> {
        match self {
            Cuadro::Negro => None,
            Cuadro::Diapositiva(d) => Some((d.texto(), d.cita.texto.clone())),
            Cuadro::Portada(i) => Some((i.nombre.clone(), i.ciudad.clone())),
        }
    }
}

/// El versículo que está en vivo.
#[derive(Clone, Debug, PartialEq)]
pub struct Vivo {
    pub pasaje: Pasaje,
    pub versiculo: u16,
    pub parte: usize,
    texto: String,
    /// Nombre de la Biblia de la que salió el texto: no cambia si después se
    /// carga otra.
    biblia: String,
    /// La letra y la alineación con que se mandó: cambiarlas en Ajustes no
    /// toca lo que la iglesia está viendo.
    apariencia: Apariencia,
    /// En el de esa Biblia se nombra el libro.
    pub idioma: Idioma,
    /// El mismo versículo en la segunda versión, cómo se llama y su idioma.
    segundo: Option<(String, String, Idioma)>,
    /// Las palabras marcadas, de la primera a la última.
    pub resalte: Option<(usize, usize)>,
    /// Primera palabra de la parte que se ve. Al cambiar la letra o la pantalla
    /// se busca la parte que la contiene, así la iglesia no salta de lugar.
    palabra: Option<usize>,
}

/// La canción que está en vivo. Es una copia: corregirla o borrarla en el
/// panel no cambia lo que la iglesia está cantando.
#[derive(Clone, Debug, PartialEq)]
pub struct Canto {
    /// Como estaba al mandarla.
    pub cancion: Arc<Cancion>,
    /// Cómo se llama ahora entre las canciones de la iglesia (`cancion::clave`).
    clave: String,
    pub estrofa: usize,
    pub parte: usize,
    apariencia: Apariencia,
    /// Como en `Vivo`: la primera palabra de lo que se ve.
    palabra: Option<usize>,
}

impl Mensaje {
    /// Llega sin que el operador haga nada.
    pub fn llega_solo(&self) -> bool {
        matches!(self, Mensaje::Tic(_) | Mensaje::Oido(_) | Mensaje::Pantallas(_) | Mensaje::Novedad(_))
    }
}

/// La transición del texto dura 250 ms en total (la columna no se mueve).
pub const DURACION_MS: u64 = 250;
/// Más grande que esto (4K), dibujar un cuadro lleva más de la mitad de la
/// transición: se vería a saltos, así que el cambio va directo.
const PIXELES_CON_TRANSICION: u32 = 2560 * 1600;

/// Qué está en vivo, si hay negro, la resolución y el tamaño de letra.
/// Lo que define el cuadro: el texto entra también, porque el mismo pasaje en
/// otra Biblia es otro cuadro.
type ClaveCuadro = (Option<ClaveVivo>, Option<ClaveCanto>, Option<Iglesia>, bool, (u32, u32), i8, Fondo);
type ClaveVivo = (Pasaje, u16, usize, String, Option<(String, String, Idioma)>, Option<(usize, usize)>, Apariencia);
type ClaveCanto = (Arc<Cancion>, usize, usize, Apariencia);
/// Cuántos versículos ya mostrados se recuerdan.
const MAX_MOSTRADOS: usize = 40;
/// Cuántos entran en la lista del culto.
pub const MAX_LISTA: usize = 200;
/// Cuántas veces se puede deshacer.
const MAX_DESHACER: usize = 20;
/// Un Enter o un clic que llega antes de esto después de que la voz dejó algo
/// listo no vale: el operador todavía miraba lo anterior.
const MS_PARA_MIRAR: u64 = 600;
/// Lo que puede durar una frase dicha de corrido.
const MS_MISMA_FRASE: u64 = 15_000;
const MAX_CONSULTA: usize = 120;
/// Letras como máximo del nombre y de la ciudad de la portada: con más, tapaban la séptima columna.
pub const MAX_IGLESIA: usize = 80;

/// Las reglas de la portada, para el formulario y para lo que llega de un
/// archivo (importado o escrito a mano). Una letra que las fuentes no tienen,
/// un carácter de control o marcas apiladas no entran: el error dice cuál es.
/// Lo que pasa de MAX_IGLESIA letras se acorta entre palabras (o por letras,
/// si es una sola palabra); el `bool` dice si se acortó. Sin ninguna letra
/// que se vea, la ciudad queda vacía y el nombre es un error.
pub fn revisar_iglesia(i: &Iglesia) -> Result<(Iglesia, bool), String> {
    // Solo el tabulador y el salto de línea pasan a espacio; otro carácter de
    // control se nombra (por su código, con `tf`).
    if let Some(c) = (i.nombre.chars().chain(i.ciudad.chars()))
        .find(|&c| !matches!(c, '\t' | '\n' | '\r') && !crate::biblia::se_puede_dibujar(c))
    {
        return Err(tf("aviso.portada_letra", &[&c.to_string()]));
    }
    if crate::biblia::marcas_apiladas(&i.nombre) || crate::biblia::marcas_apiladas(&i.ciudad) {
        return Err(t("aviso.portada_marcas").into());
    }
    let mut acortado = false;
    let mut corto = |t: &str| {
        // Un tabulador o un salto de renglón son un espacio, y los espacios
        // seguidos, uno.
        let t: String = t.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
        let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
        let t = t.as_str();
        // Se cuentan letras, no las tildes sueltas de un texto descompuesto.
        if crate::biblia::letras(t) <= MAX_IGLESIA {
            return t.to_owned();
        }
        acortado = true;
        // Donde empieza la letra que ya no entra.
        let fin =
            t.char_indices().filter(|&(_, c)| !crate::biblia::es_marca(c)).nth(MAX_IGLESIA).map_or(t.len(), |(k, _)| k);
        let entra = &t[..fin];
        let corte = if t[fin..].starts_with(' ') { entra } else { entra.rsplit_once(' ').map_or(entra, |(a, _)| a) };
        corte.trim_end().to_owned()
    };
    let mut i = Iglesia { nombre: corto(&i.nombre), ciudad: corto(&i.ciudad) };
    // Sin ninguna letra que se vea (una tilde suelta, un guion invisible) es
    // como vacío.
    if !i.ciudad.chars().any(char::is_alphanumeric) {
        i.ciudad.clear();
    }
    if !i.nombre.chars().any(char::is_alphanumeric) {
        return Err(t("aviso.falta_nombre").into());
    }
    Ok((i, acortado))
}

/// Lo que existe solo mientras se presenta. Sin sesión no hay nada en vivo,
/// ni negro, ni portada: el tipo no deja escribir otra cosa.
///
/// ```compile_fail
/// // «En vivo sin estar presentando» no compila: `vivo` vive en la sesión.
/// fn en_vivo_sin_presentar(e: &mut versebeam_core::estado::Estado) {
///     e.vivo = None;
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Sesion {
    pub vivo: Option<Vivo>,
    /// La canción en vivo. Nunca a la vez que `vivo`.
    pub canto: Option<Canto>,
    pub negro: bool,
    /// La portada que está en el proyector (se copió al apretar F6).
    pub portada: Option<Iglesia>,
    /// Una sola pantalla: la proyección tapa el panel.
    pub superpuesta: bool,
    pub superpuesta_visible: bool,
}

pub struct Estado {
    pub biblia: Arc<Biblia>,
    pub consulta: String,
    /// La cita del buscador la puso la app (la voz, la lista, volver), no el
    /// operador: lo que se escriba la reemplaza y Esc no se gasta en borrarla.
    puesta: bool,
    pub lectura: Lectura,
    /// Lo que saldría con Enter.
    pub listo: Option<Pasaje>,
    /// La canción y la estrofa que saldrían con Enter. Nunca a la vez que `listo`.
    pub canto_listo: Option<(Arc<Cancion>, usize)>,
    /// Las canciones de la iglesia, por orden de título.
    pub canciones: Vec<Arc<Cancion>>,
    /// Lo buscado: las que lo dicen en el título y las que lo dicen en la letra.
    halladas: (Vec<Hallada>, Vec<Hallada>),
    /// Qué se ve a la izquierda.
    hoja: Hoja,
    /// La canción abierta a la izquierda.
    abierta: Option<Arc<Cancion>>,
    /// El panel muestra el formulario de una canción.
    pub editar_cancion: bool,
    ancla: Option<u16>,
    /// Cuál de los versículos encontrados está marcado (Tab).
    pub marcado: usize,
    /// Los versículos y las canciones del culto, en orden.
    pub lista: Vec<Item>,
    /// El último de la lista que se preparó.
    pub en_lista: Option<usize>,
    /// La lista antes de cada cosa que se quitó, lo último al final.
    antes_de_quitar: Vec<(Vec<Item>, Option<usize>)>,
    /// Lo ya mostrado, lo último al final. Dura hasta cerrar la app.
    pub mostrados: Vec<Item>,
    /// La segunda versión, si se abrió una.
    pub segunda: Option<Arc<Biblia>>,
    /// Lo próximo que se mande sale en las dos versiones.
    pub doble: bool,
    /// Lo que está listo lo preparó la voz, y desde cuándo vale el Enter.
    pub por_voz: Option<u64>,
    /// Libro y capítulo de los que se viene hablando («versículo cinco»).
    hablando_de: Option<(usize, u16)>,
    /// Lo último que preparó la voz, y cuándo.
    ultimo_oido: Option<(Pasaje, u64)>,
    /// Capítulo que se ve a la izquierda.
    pub capitulo: Option<(usize, u16)>,
    /// `Some` mientras se presenta.
    sesion: Option<Sesion>,
    pub pantallas: Pantallas,
    pub elegida: Option<u32>,
    pub fondo: Fondo,
    /// El fondo que eligió la iglesia, si eligió uno.
    pub propio: Option<Propio>,
    pub tamano: i8,
    /// Ver al abrir si hay una versión nueva (se apaga en Ajustes).
    pub buscar_novedades: bool,
    pub logo_en_esquina: bool,
    /// La letra y la alineación de lo próximo que se mande.
    pub apariencia: Apariencia,
    /// Una versión nueva que se puede instalar.
    novedad: Option<String>,
    /// Ya está bajada: instalarla no espera nada.
    bajada: bool,
    pub ahora: u64,
    pub duracion: u64,
    pub aviso: Option<String>,
    pub confirmar: Option<Confirmacion>,
    /// Datos guardados de la portada.
    pub iglesia: Option<Iglesia>,
    /// El panel muestra el formulario de la portada.
    pub editar_iglesia: bool,
    cuadro: Cuadro,
    /// En negro: lo que «Mostrar» proyectaría (el panel lo muestra tenue).
    debajo: Option<Cuadro>,
    /// Cómo empieza lo que falta de la estrofa en vivo, si no entró entera.
    resto: Option<String>,
    anterior: Option<(Cuadro, u64)>,
    /// Lo que determinó el cuadro actual; si no cambia, no se recalcula.
    clave_cuadro: Option<ClaveCuadro>,
    /// Cuántas veces se mandó algo al aire (Enter, ↓ ↑, F6).
    mandados: u64,
    medidor: Medidor,
    /// La proyección se corrió para que se vea una pregunta: si se cancela,
    /// vuelve a tapar.
    destapada: bool,
    /// Pantalla en la que ya se avisó que la ciudad de la portada se corta.
    ciudad_avisada: Option<(u32, u32)>,
}

impl Estado {
    /// Lo que se recuerda para la próxima vez.
    pub fn preferencias(&self) -> crate::preferencias::Preferencias {
        crate::preferencias::Preferencias {
            capitulo: self.capitulo.unwrap_or((JUAN, 3)),
            fondo: self.fondo,
            propio: self.propio,
            tamano: self.tamano,
            buscar_novedades: self.buscar_novedades,
            logo_en_esquina: self.logo_en_esquina,
            apariencia: self.apariencia,
        }
    }

    /// Vuelve a lo recordado. Un capítulo que no existe en esta Biblia se ignora.
    pub fn aplicar(&mut self, p: &crate::preferencias::Preferencias) {
        let (libro, cap) = p.capitulo;
        if self.biblia.libros.get(libro).is_some_and(|caps| (1..=caps.len()).contains(&usize::from(cap))) {
            self.capitulo = Some((libro, cap));
        }
        self.fondo = p.fondo;
        self.propio = p.propio;
        self.tamano = p.tamano.clamp(*TAMANOS.start(), *TAMANOS.end());
        self.buscar_novedades = p.buscar_novedades;
        self.logo_en_esquina = p.logo_en_esquina;
        self.apariencia = p.apariencia;
    }

    pub fn new(biblia: Arc<Biblia>) -> Self {
        Self::con_medidor(biblia, Medidor::default())
    }

    pub fn con_medidor(biblia: Arc<Biblia>, medidor: Medidor) -> Self {
        Self {
            biblia,
            consulta: String::new(),
            puesta: false,
            lectura: Lectura::Vacia,
            listo: None,
            canto_listo: None,
            canciones: Vec::new(),
            halladas: Default::default(),
            hoja: Hoja::Biblia,
            abierta: None,
            editar_cancion: false,
            ancla: None,
            marcado: 0,
            lista: Vec::new(),
            en_lista: None,
            antes_de_quitar: Vec::new(),
            mostrados: Vec::new(),
            segunda: None,
            doble: false,
            por_voz: None,
            hablando_de: None,
            ultimo_oido: None,
            // Sin nada escrito, la página muestra Juan 3 (la app pone el último usado).
            capitulo: Some((JUAN, 3)),
            sesion: None,
            pantallas: Pantallas::default(),
            elegida: None,
            fondo: Fondo::Lamina,
            propio: None,
            tamano: 0,
            buscar_novedades: true,
            novedad: None,
            bajada: false,
            logo_en_esquina: false,
            apariencia: Apariencia::default(),
            ahora: 0,
            duracion: DURACION_MS,
            aviso: None,
            confirmar: None,
            iglesia: None,
            editar_iglesia: false,
            cuadro: Cuadro::Negro,
            anterior: None,
            clave_cuadro: None,
            mandados: 0,
            debajo: None,
            resto: None,
            medidor,
            destapada: false,
            ciudad_avisada: None,
        }
    }

    /// Devuelve el medidor (para reusar sus mediciones en otro estado).
    pub fn soltar_medidor(self) -> Medidor {
        self.medidor
    }

    pub fn medidor(&mut self) -> &mut Medidor {
        &mut self.medidor
    }

    pub fn presentando(&self) -> bool {
        self.sesion.is_some()
    }

    pub fn sesion(&self) -> Option<&Sesion> {
        self.sesion.as_ref()
    }

    /// La versión nueva que se ofrece en el panel. Nunca mientras se presenta
    /// ni si el operador lo apagó.
    pub fn aviso_novedad(&self) -> Option<&str> {
        self.novedad.as_deref().filter(|_| self.buscar_novedades && !self.presentando())
    }

    /// Hay algo que el operador escribió en el buscador: Esc lo borra.
    pub fn escribiendo(&self) -> bool {
        !self.consulta.is_empty() && !self.puesta
    }

    /// Se quitó algo de la lista y se puede volver atrás. Dice si se vació.
    pub fn se_puede_deshacer(&self) -> Option<bool> {
        (!self.antes_de_quitar.is_empty()).then_some(self.lista.is_empty())
    }

    pub fn vivo(&self) -> Option<&Vivo> {
        self.sesion.as_ref()?.vivo.as_ref()
    }

    /// La canción que está en vivo.
    pub fn canto(&self) -> Option<&Canto> {
        self.sesion.as_ref()?.canto.as_ref()
    }

    /// El primer renglón de lo que falta de la estrofa en vivo.
    pub fn resto_de_la_estrofa(&self) -> Option<&str> {
        self.resto.as_deref()
    }

    /// Cuántas veces el operador mandó algo al aire en esta sesión.
    pub fn mandados(&self) -> u64 {
        self.mandados
    }

    pub fn negro(&self) -> bool {
        self.sesion.as_ref().is_some_and(|s| s.negro)
    }

    pub fn portada(&self) -> Option<&Iglesia> {
        self.sesion.as_ref()?.portada.as_ref()
    }

    /// Una sola pantalla: la proyección tapa el panel.
    pub fn superpuesta(&self) -> bool {
        self.sesion.as_ref().is_some_and(|s| s.superpuesta)
    }

    pub fn superpuesta_visible(&self) -> bool {
        self.sesion.as_ref().is_some_and(|s| s.superpuesta && s.superpuesta_visible)
    }

    /// Pantalla donde tiene que estar la ventana de proyección, si tiene que estar.
    pub fn destino(&self) -> Option<&Pantalla> {
        let s = self.sesion.as_ref()?;
        if s.superpuesta {
            return s.superpuesta_visible.then(|| self.pantalla_panel()).flatten();
        }
        self.pantalla_de_la_iglesia()
    }

    /// El proyector, esté abierta la proyección o no: la pantalla elegida, u
    /// otra que no sea la del panel.
    pub fn pantalla_de_la_iglesia(&self) -> Option<&Pantalla> {
        let p = &self.pantallas;
        let otras = || p.lista.iter().filter(|s| Some(s.id) != p.panel && !p.duplicadas);
        otras().find(|s| Some(s.id) == self.elegida).or_else(|| otras().next())
    }

    fn pantalla_panel(&self) -> Option<&Pantalla> {
        let p = &self.pantallas;
        p.lista.iter().find(|s| Some(s.id) == p.panel).or(p.lista.first())
    }

    /// Se está presentando, pero el proyector se fue (cable, apagado): la iglesia
    /// no ve nada y el panel tiene que decirlo.
    pub fn proyector_desconectado(&self) -> bool {
        self.presentando() && !self.superpuesta() && !self.hay_proyector()
    }

    /// Hay otra pantalla además de la del panel.
    pub fn hay_proyector(&self) -> bool {
        !self.pantallas.duplicadas && self.pantallas.lista.iter().any(|s| Some(s.id) != self.pantallas.panel)
    }

    /// Cómo se ve la ciudad en la portada de este proyector. Como en
    /// `vista`: un renglón de Source Sans de `tam_ciudad` en la columna del
    /// texto; si no entra, se acorta con «…» (y al guardar se avisa).
    fn ciudad_en_portada(&mut self, ciudad: &str) -> String {
        let (w, h) = self.resolucion();
        let (w, h) = (w as f32, h as f32);
        let (izq, der, _, _) = self.medidor.estilo.caja(w, h, true);
        let tam = crate::maqueta::tam_ciudad(w, h);
        self.medidor.acortar(ciudad, tam, crate::maqueta::fuentes::PANEL, 400, der - izq)
    }

    /// Tamaño de la proyección: la pantalla de destino; sin presentar, la que
    /// lo sería (la elegida, otra que no sea la del panel o, con una sola, la
    /// del panel, que la proyección tapa); sin pantallas, 1920×1080.
    pub fn resolucion(&self) -> (u32, u32) {
        let p = self.destino().or_else(|| self.pantalla_de_la_iglesia()).or_else(|| self.pantalla_panel());
        p.map_or((1920, 1080), |s| (s.ancho.max(1), s.alto.max(1)))
    }

    /// Lo que se ve en el proyector ahora: el cuadro actual y, durante la
    /// transición, el anterior con su opacidad (1 → 0).
    pub fn proyeccion(&self) -> (&Cuadro, Option<(&Cuadro, f32)>) {
        let (w, h) = self.resolucion();
        let fluida = w.saturating_mul(h) <= PIXELES_CON_TRANSICION;
        let anterior = self.anterior.as_ref().filter(|_| fluida).and_then(|(c, inicio)| {
            let t = self.ahora.saturating_sub(*inicio) as f32 / self.duracion.max(1) as f32;
            (t < 1.0).then(|| (c, 1.0 - suave(t)))
        });
        (&self.cuadro, anterior)
    }

    /// En negro: lo que «Mostrar» proyectaría, armado para el proyector de ahora.
    pub fn debajo(&self) -> Option<&Cuadro> {
        self.debajo.as_ref()
    }

    /// Lo que efectivamente se proyecta (None: la ventana no está).
    pub fn visible(&self) -> Option<&Cuadro> {
        self.destino().map(|_| &self.cuadro)
    }

    /// Cómo se vería «Listo» en el proyector.
    pub fn vista_listo(&mut self) -> Option<Diapositiva> {
        if let Some((cancion, estrofa)) = self.canto_listo.clone() {
            return self.vista_canto(&cancion, estrofa);
        }
        self.vista_pasaje(self.listo?)
    }

    fn vista_canto(&mut self, c: &Cancion, estrofa: usize) -> Option<Diapositiva> {
        self.maquetar_canto(c, estrofa, self.apariencia).into_iter().next()
    }

    fn vista_pasaje(&mut self, p: Pasaje) -> Option<Diapositiva> {
        let v = Vivo {
            pasaje: p,
            versiculo: p.desde,
            parte: 0,
            texto: self.biblia.versiculo(p.libro, p.capitulo, p.desde)?.to_owned(),
            biblia: self.biblia.nombre_en(p.libro, p.capitulo, p.desde).to_owned(),
            apariencia: self.apariencia,
            idioma: self.biblia.idioma(),
            segundo: self.en_la_segunda(p.libro, p.capitulo, p.desde),
            resalte: None,
            palabra: None,
        };
        let mut d = self.maquetar_vivo(&v).into_iter().next()?;
        d.lugar = Some((p.libro, p.capitulo));
        Some(d)
    }

    /// Qué palabra del versículo al aire está en ese punto de la pantalla
    /// (de 0 a 1 en cada sentido).
    pub fn palabra_en(&mut self, x: f32, y: f32) -> Option<usize> {
        let Cuadro::Diapositiva(d) = &self.cuadro else { return None };
        self.medidor.palabra_en(d, x * d.ancho as f32, y * d.alto as f32)
    }

    pub fn actualizar(&mut self, m: Mensaje) -> Vec<Efecto> {
        let mut efectos = Vec::new();
        // Se compara el monitor entero, no su número: si otro monitor ocupa el
        // lugar del proyector, también es otra pantalla.
        let destino_antes = self.destino().cloned();
        let por_pantallas = matches!(m, Mensaje::Pantallas(_) | Mensaje::ElegirPantalla(_));
        match m {
            // Escribir nunca cambia el proyector. El control remoto («b», «.»)
            // llega como `Negro` desde la ventana de proyección.
            Mensaje::Escribir(s) => {
                // Escribir sobre la cita que puso la app empieza de nuevo. Un
                // guion la extiende: «Juan 14:1» y «-3».
                let nuevo = s
                    .strip_prefix(self.consulta.as_str())
                    .filter(|r| self.puesta && (self.canto_listo.is_some() || !r.starts_with(['-', '–'])));
                let s = nuevo.filter(|r| !r.is_empty()).unwrap_or(&s);
                self.consulta = s.chars().take(MAX_CONSULTA).collect();
                self.puesta = false;
                self.releer();
            }
            // Enter nunca confirma un aviso: quien escribe la próxima cita y da
            // Enter no puede terminar la presentación por accidente.
            // Con el formulario de la portada abierto, Enter es de ese formulario.
            Mensaje::Enter if self.editar_iglesia || self.editar_cancion => {}
            // La voz acaba de cambiar lo que estaba listo: primero se mira.
            Mensaje::Enter if self.por_voz.is_some_and(|desde| self.ahora < desde) => {
                self.aviso = Some(t("voz.recien_cambio").into());
            }
            // Lo encontrado por sus palabras se ve primero en «Sigue»; el
            // segundo Enter lo manda.
            Mensaje::Enter if self.hay_hallazgos() => self.elegir(self.marcado),
            Mensaje::Enter => self.mandar(),
            // Lo mismo con un clic: la página se acaba de mover debajo del mouse.
            Mensaje::Clic { .. } if self.por_voz.is_some_and(|desde| self.ahora < desde) => {
                self.aviso = Some(t("voz.recien_cambio").into());
            }
            // Con la portada en el proyector, las flechas no la tapan: hace falta Enter.
            Mensaje::Siguiente | Mensaje::Anterior if self.portada().is_some() && !self.negro() => {}
            Mensaje::Siguiente | Mensaje::Anterior => {
                // Con una sola pantalla y el panel a la vista, la flecha
                // pasa de versículo y lo muestra.
                self.mostrar_superpuesta();
                self.mover(matches!(m, Mensaje::Siguiente));
            }
            // La pregunta va encima del formulario: se contesta primero. La
            // proyección no vuelve a tapar: el formulario sigue abierto.
            Mensaje::Escape if (self.editar_iglesia || self.editar_cancion) && self.confirmar.is_some() => {
                self.confirmar = None;
                self.destapada = false;
            }
            Mensaje::Escape if self.editar_iglesia || self.editar_cancion => self.cerrar_formularios(),
            Mensaje::Escape => {
                // Con las pantallas duplicadas la iglesia ve lo mismo que el
                // operador: la proyección nunca se corre, Esc pone negro.
                let duplicadas = self.pantallas.duplicadas;
                // Sin presentar no hay nada que apagar: borra también lo que
                // puso la app.
                if self.confirmar.is_some() {
                    // Con algo a medio escribir el panel queda a la vista: el
                    // proyector no cambia por un Esc que era del operador.
                    self.destapada &= !self.escribiendo();
                    self.cancelar_pregunta();
                } else if self.escribiendo() || !self.consulta.is_empty() && self.sesion.is_none() {
                    self.consulta.clear();
                    self.puesta = false;
                    self.releer();
                } else if let Some(s) = self.sesion.as_mut().filter(|s| s.superpuesta && !duplicadas) {
                    // Una sola pantalla: Esc deja ver el panel y otra vez Esc vuelve.
                    s.superpuesta_visible = !s.superpuesta_visible;
                } else {
                    self.alternar_negro();
                }
            }
            Mensaje::Negro => self.alternar_negro(),
            Mensaje::Letra(d) => self.tamano = (self.tamano + d.signum()).clamp(*TAMANOS.start(), *TAMANOS.end()),
            Mensaje::Fondo => self.fondo = self.fondo.siguiente(self.propio),
            Mensaje::ElegirFondo(f) => {
                self.fondo = f;
                if let Fondo::Propio(p) = f {
                    self.propio = Some(p);
                }
            }
            Mensaje::FondoPropio(p) => {
                let cambio = self.propio != p;
                self.propio = p;
                match (p, self.fondo) {
                    _ if self.presentando() => {}
                    (Some(p), _) if cambio => self.fondo = Fondo::Propio(p),
                    (None, Fondo::Propio(_)) => self.fondo = Fondo::Lamina,
                    _ => {}
                }
            }
            Mensaje::Presentar => self.presentar(),
            Mensaje::Portada => self.mostrar_portada(),
            Mensaje::EditarIglesia => {
                // El formulario muestra el aviso: uno viejo no tiene qué hacer ahí.
                self.abrir_formulario();
                self.aviso = None;
            }
            // Una letra que las fuentes no tienen no se borra en silencio:
            // se dice cuál es y el formulario sigue abierto (como la Biblia).
            Mensaje::GuardarIglesia(i) => match revisar_iglesia(&i) {
                Err(a) => self.aviso = Some(a),
                Ok((i, acortado)) => {
                    let se_ve = self.ciudad_en_portada(&i.ciudad);
                    self.ciudad_avisada = (se_ve != i.ciudad).then(|| self.resolucion());
                    self.aviso = Some(if se_ve != i.ciudad && acortado {
                        tf("aviso.acortada_y_ciudad_no_entra", &[&se_ve])
                    } else if se_ve != i.ciudad {
                        tf("aviso.ciudad_no_entra", &[&se_ve])
                    } else if acortado {
                        t("aviso.portada_acortada").into()
                    } else {
                        t("aviso.portada_guardada").into()
                    });
                    self.iglesia = Some(i.clone());
                    self.editar_iglesia = false;
                    efectos.push(Efecto::GuardarIglesia(i));
                }
            },
            Mensaje::Clic { versiculo, extender } => self.clic(versiculo, extender),
            Mensaje::ElegirOpcion(i) => self.elegir(i),
            Mensaje::Marcar(d) => {
                if self.hay_hallazgos() {
                    let n = self.hallazgos().len().max(1);
                    self.marcado = (self.marcado + n).saturating_add_signed(d.signum().into()) % n;
                }
            }
            Mensaje::Anotar => match self.item_listo() {
                Some(p) => self.sumar_a_la_lista(&[p]),
                None => self.aviso = Some(t("lista.nada_listo").into()),
            },
            Mensaje::PegarLista(texto) => {
                let hay = cancion::items_en(&texto, &self.canciones, &self.biblia);
                if hay.is_empty() {
                    self.aviso = Some(t("lista.sin_citas").into());
                } else {
                    self.sumar_a_la_lista(&hay);
                }
            }
            Mensaje::QuitarDeLista(i) => {
                if i < self.lista.len() {
                    self.recordar_lista();
                    self.lista.remove(i);
                    self.en_lista = match self.en_lista {
                        Some(k) if k > i => Some(k - 1),
                        // El que sigue ocupa su lugar: Ctrl ↓ no lo saltea.
                        Some(k) if k == i => k.checked_sub(1),
                        k => k,
                    };
                }
            }
            Mensaje::VaciarLista if self.lista.is_empty() => {}
            Mensaje::VaciarLista => {
                self.recordar_lista();
                self.lista.clear();
                self.en_lista = None;
            }
            Mensaje::DeshacerLista => {
                if let Some((lista, en)) = self.antes_de_quitar.pop() {
                    (self.lista, self.en_lista) = (lista, en);
                }
            }
            Mensaje::Preparar(p) => {
                if let Some(i) = self.lista.iter().position(|x| *x == p) {
                    self.en_lista = Some(i);
                }
                self.preparar(p);
            }
            Mensaje::TocarLista(i) => {
                if let Some(x) = self.lista.get(i).cloned() {
                    self.en_lista = Some(i);
                    self.preparar_item(x);
                }
            }
            Mensaje::DeLaLista(d) => {
                let i = match self.en_lista {
                    None => Some(0),
                    Some(i) => i.checked_add_signed(d.signum().into()),
                };
                match i.and_then(|i| Some((i, self.lista.get(i)?.clone()))) {
                    Some((i, p)) => {
                        self.en_lista = Some(i);
                        self.preparar_item(p);
                    }
                    None if self.lista.is_empty() => self.aviso = Some(t("lista.vacia").into()),
                    None => self.aviso = Some(t("lista.no_hay_mas").into()),
                }
            }
            Mensaje::Volver => {
                // Lo último es lo que está al aire: se vuelve al de antes. Otra
                // vez, uno más atrás.
                let ya = self.item_listo().and_then(|l| self.mostrados.iter().rposition(|p| p.es_lo_mismo(&l)));
                // Una canción borrada sigue al aire, pero ya no está entre lo mostrado.
                let ultimo = || self.mostrados.last().is_some_and(|i| self.es_lo_de_vivo(i));
                let al_aire = self.vivo().is_some() || self.canto().is_some() && ultimo();
                let hasta = ya.unwrap_or(self.mostrados.len().saturating_sub(al_aire.into()));
                match hasta.checked_sub(1).and_then(|i| self.mostrados.get(i).cloned()) {
                    Some(p) => self.preparar_item(p),
                    None => self.aviso = Some(t("lista.nada_antes").into()),
                }
            }
            Mensaje::Resaltar(r) => {
                let palabras = self.vivo().map_or(0, |v| v.texto.split_whitespace().count());
                let r = r.map(|(a, b)| (a.min(b), a.max(b))).filter(|&(_, b)| b < palabras);
                if let Some(v) = self.sesion.as_mut().and_then(|s| s.vivo.as_mut()) {
                    // Marcar lo que ya estaba marcado lo saca.
                    v.resalte = r.filter(|_| v.resalte != r);
                }
            }
            Mensaje::MarcarFrase => self.marcar_frase(),
            Mensaje::Canciones(nuevas) => {
                let afuera = cancion::sumar(&mut self.canciones, nuevas);
                if afuera > 0 {
                    self.aviso = Some(tf("cancion.llena", &[&cancion::MAX_CANCIONES]));
                }
                self.releer_canciones();
            }
            Mensaje::VerCanciones => self.abrir_hoja(match (self.hoja, &self.abierta) {
                (Hoja::Biblia, Some(_)) => Hoja::Cancion,
                (Hoja::Biblia, None) => Hoja::Canciones,
                _ => Hoja::Biblia,
            }),
            Mensaje::AbrirHoja(h) => self.abrir_hoja(h),
            Mensaje::PrepararCancion { titulo, estrofa } => {
                let clave = cancion::clave(&titulo);
                // La misma canción puede estar dos veces: si ya se está en una,
                // tocar sus estrofas no vuelve a la primera.
                let ya = self.en_lista.and_then(|i| self.lista.get(i)).is_some_and(|x| x.es_canto(&clave));
                if let Some(i) = self.lista.iter().position(|x| x.es_canto(&clave)).filter(|_| !ya) {
                    self.en_lista = Some(i);
                }
                self.preparar_canto(&titulo, estrofa);
            }
            Mensaje::EditarCancion(true) => {
                self.cerrar_formularios();
                self.editar_cancion = true;
                self.confirmar = None;
                self.destapada = false;
                self.aviso = None;
            }
            Mensaje::EditarCancion(false) => self.editar_cancion = false,
            Mensaje::GuardarCancion { antes, cancion } => self.guardar_cancion(antes.as_deref(), cancion),
            Mensaje::BorrarCancion(titulo) => self.borrar_cancion(&titulo),
            Mensaje::AbrirSegunda => efectos.push(Efecto::ElegirSegunda),
            Mensaje::SegundaLeida(Ok(b)) => {
                self.aviso = Some(tf("segunda.lista", &[&b.nombre]));
                self.segunda = Some(b);
                self.doble = true;
            }
            Mensaje::SegundaLeida(Err(e)) => {
                self.aviso = Some(tf("aviso.biblia_mala", &[&e, &self.biblia.nombre]));
            }
            Mensaje::QuitarSegunda => {
                self.segunda = None;
                self.doble = false;
            }
            Mensaje::Intercambiar => match self.segunda.take() {
                Some(b) => {
                    self.segunda = Some(std::mem::replace(&mut self.biblia, b));
                    self.releer_sin_aviso();
                    self.aviso = Some(tf("segunda.ahora", &[&self.biblia.nombre]));
                }
                None => self.aviso = Some(t("segunda.falta").into()),
            },
            Mensaje::Doble => match self.segunda {
                Some(_) => self.doble = !self.doble,
                None => self.aviso = Some(t("segunda.falta").into()),
            },
            Mensaje::Oido(texto) => self.oir(&texto),
            Mensaje::Capitulo(d) => self.mover_pagina(d),
            Mensaje::CambiarBiblia => efectos.push(Efecto::ElegirArchivo),
            // Nunca mientras se presenta.
            Mensaje::BuscarNovedades if self.buscar_novedades && !self.presentando() => {
                efectos.push(Efecto::BuscarNovedades);
            }
            Mensaje::BuscarNovedades => {}
            Mensaje::Novedad(v) => self.novedad = v,
            // Ya bajada, el botón la instala.
            Mensaje::Actualizar if self.bajada && self.se_puede_instalar() => efectos.push(Efecto::Instalar),
            Mensaje::Actualizar => {
                if let Some(v) = self.aviso_novedad() {
                    efectos.push(Efecto::Actualizar(v.to_owned()));
                }
            }
            // Instalar cierra la app. La descarga tarda: mientras tanto el
            // operador pudo empezar a presentar, y entonces espera otro clic.
            Mensaje::NovedadBajada => {
                self.bajada = true;
                if self.se_puede_instalar() {
                    efectos.push(Efecto::Instalar);
                }
            }
            Mensaje::BibliaLeida(Ok(b)) => {
                let clave = if b.total_versiculos() == 1 { "aviso.biblia_nueva_uno" } else { "aviso.biblia_nueva" };
                self.aviso = Some(tf(clave, &[&b.nombre, &b.total_versiculos()]));
                self.biblia = b;
                // Si no tiene el capítulo abierto, el panel lo dice
                // (`capitulo_que_falta`) en vez de quedarse en «Cargando».
                self.releer_sin_aviso();
            }
            Mensaje::BibliaLeida(Err(e)) => {
                self.aviso = Some(tf("aviso.biblia_mala", &[&e, &self.biblia.nombre]));
            }
            Mensaje::Pantallas(p) => {
                self.pantallas = p;
                // La pregunta de las duplicadas ya no es cierta si Windows
                // las extendió: se cierra, y F5 presenta en el proyector.
                if self.confirmar == Some(Confirmacion::Duplicadas) && !self.pantallas.duplicadas {
                    self.confirmar = None;
                }
                // Windows duplicó las pantallas en medio del culto: la iglesia
                // vería el panel (también con una sola pantalla y el panel a la
                // vista). La proyección lo tapa (en negro, como todo cambio de
                // pantalla), como con «Proyectar igual»; una pregunta o el
                // formulario quedarían escondidos detrás: se cierran.
                let duplicadas = self.pantallas.duplicadas;
                if let Some(s) =
                    self.sesion.as_mut().filter(|s| duplicadas && !(s.superpuesta && s.superpuesta_visible))
                {
                    s.superpuesta = true;
                    s.superpuesta_visible = true;
                    self.confirmar = None;
                    self.destapada = false;
                    self.cerrar_formularios();
                }
                // Apareció un proyector: la proyección deja de tapar el panel.
                let hay = self.hay_proyector();
                if let Some(s) = self.sesion.as_mut().filter(|s| s.superpuesta && hay) {
                    s.superpuesta = false;
                    s.superpuesta_visible = false;
                }
            }
            Mensaje::ElegirPantalla(id) => self.elegida = Some(id),
            Mensaje::Extender => {
                self.confirmar = None;
                efectos.push(Efecto::ExtenderPantallas);
            }
            Mensaje::Confirmar => match self.confirmar.take() {
                Some(Confirmacion::Terminar) => {
                    self.destapada = false;
                    self.terminar();
                }
                Some(Confirmacion::Cerrar) => efectos.push(Efecto::Salir),
                // `empezar` mira las pantallas de ahora: con las duplicadas,
                // la proyección va encima del panel.
                Some(Confirmacion::Duplicadas) => self.empezar(),
                None => {}
            },
            Mensaje::Cancelar => {
                // El botón no cambia lo que se ve (ADR 0002): el panel queda a
                // la vista y Esc vuelve a tapar.
                self.destapada = false;
                if self.confirmar.take().is_none() {
                    self.cerrar_formularios();
                }
            }
            Mensaje::Cerrar => {
                if self.en_vivo_visible() {
                    // Cerrar no cambia lo que se ve (ADR 0002). Una pregunta
                    // tapada por la proyección trabaría el teclado sin que se
                    // vea por qué: no se hace, y al terminar se lee el aviso.
                    if self.superpuesta_visible() {
                        self.aviso = Some(t("aviso.cerrar_con_f5").into());
                    } else {
                        self.confirmar = Some(Confirmacion::Cerrar);
                    }
                } else {
                    efectos.push(Efecto::Salir);
                }
            }
            Mensaje::Tic(t) => {
                self.ahora = self.ahora.max(t);
                if let Some((_, inicio)) = self.anterior
                    && self.ahora >= inicio + self.duracion
                {
                    self.anterior = None;
                }
            }
        }
        // Si conectar, desconectar o elegir pantalla mueve, muestra o esconde la
        // proyección, vuelve en negro: nunca reaparece contenido sin que el
        // operador lo pida.
        let otra_pantalla = por_pantallas && self.destino() != destino_antes.as_ref();
        let otra_pantalla = match self.sesion.as_mut() {
            Some(s) if otra_pantalla => {
                s.negro = true;
                true
            }
            _ => false,
        };
        self.refrescar();
        if otra_pantalla {
            // La pantalla nueva arranca en negro desde el primer cuadro: el
            // fundido de lo que se veía antes no viaja a otro monitor.
            self.anterior = None;
        }
        efectos
    }

    /// La iglesia está viendo algo: un versículo, una canción o la portada.
    fn en_vivo_visible(&self) -> bool {
        (self.vivo().is_some() || self.canto().is_some() || self.portada().is_some()) && !self.negro()
    }

    fn cerrar_formularios(&mut self) {
        self.editar_iglesia = false;
        self.editar_cancion = false;
    }

    fn alternar_negro(&mut self) {
        if let Some(s) = self.sesion.as_mut() {
            s.negro = !s.negro;
        }
    }

    /// Elige una de las lecturas o de los versículos encontrados: queda listo.
    fn elegir(&mut self, i: usize) {
        match self.hallazgos().into_iter().nth(i) {
            Some(Hallazgo::Pasaje(p)) => self.preparar(p),
            Some(Hallazgo::Canto(c, estrofa)) => self.preparar_canto(c.titulo(), estrofa),
            None => {}
        }
    }

    /// Deja listo un pasaje, como si se hubiera escrito su cita.
    fn preparar(&mut self, p: Pasaje) {
        self.canto_listo = None;
        self.consulta = p.titulo();
        self.puesta = true;
        self.releer();
    }

    /// Nadie presenta ni tiene Ajustes a medio llenar.
    fn se_puede_instalar(&self) -> bool {
        !self.presentando() && !self.editar_iglesia && !self.editar_cancion
    }

    /// Lo que se acaba de mandar pasa a ser lo último mostrado.
    fn recordar(&mut self, p: Item) {
        self.mostrados.retain(|x| !x.es_lo_mismo(&p));
        self.mostrados.push(p);
        if self.mostrados.len() > MAX_MOSTRADOS {
            self.mostrados.remove(0);
        }
    }

    fn releer(&mut self) {
        self.aviso = None;
        self.por_voz = None;
        self.releer_sin_aviso();
    }

    /// También al cambiar de Biblia: si lo listo lo puso la voz, la espera sigue.
    fn releer_sin_aviso(&mut self) {
        // Una canción lista no se lee como una cita: sigue lista.
        if self.puesta && self.canto_listo.is_some() {
            return;
        }
        self.canto_listo = None;
        self.lectura = cita::leer(&self.consulta, &self.biblia);
        self.marcado = 0;
        self.listo = match &self.lectura {
            Lectura::Pasaje(p) => Some(*p),
            _ => None,
        };
        // Con varias lecturas la lista no se mueve: ninguna está elegida todavía.
        let primero = match &self.lectura {
            Lectura::Pasaje(p) => Some(*p),
            _ => None,
        };
        if let Some(p) = primero {
            self.capitulo = Some((p.libro, p.capitulo));
            self.ancla = Some(p.desde);
            self.hoja = Hoja::Biblia;
        }
        self.buscar_canciones();
    }

    fn mostrar_superpuesta(&mut self) {
        if let Some(s) = self.sesion.as_mut().filter(|s| s.superpuesta) {
            s.superpuesta_visible = true;
        }
    }

    fn mandar(&mut self) {
        if self.canto_listo.is_some() {
            return self.mandar_canto();
        }
        let Some(p) = self.listo else {
            self.aviso = match &self.lectura {
                Lectura::Opciones(_) => Some(t("aviso.opciones").into()),
                Lectura::Problema(m) => Some(m.clone()),
                Lectura::Vacia | Lectura::Pasaje(_) | Lectura::Frases(_) => None,
            };
            return;
        };
        let Some(texto) = self.biblia.versiculo(p.libro, p.capitulo, p.desde) else { return };
        let (texto, biblia) = (texto.to_owned(), self.biblia.nombre_en(p.libro, p.capitulo, p.desde).to_owned());
        let segundo = self.en_la_segunda(p.libro, p.capitulo, p.desde);
        let Some(s) = self.sesion.as_mut() else {
            self.aviso = Some(t("aviso.presionar_f5").into());
            return;
        };
        s.canto = None;
        s.vivo = Some(Vivo {
            pasaje: p,
            versiculo: p.desde,
            parte: 0,
            texto,
            biblia,
            apariencia: self.apariencia,
            idioma: self.biblia.idioma(),
            segundo,
            resalte: None,
            palabra: None,
        });
        s.negro = false;
        self.mandados += 1;
        s.portada = None;
        if s.superpuesta {
            s.superpuesta_visible = true;
        }
        self.recordar(p.into());
        self.hablando_de = Some((p.libro, p.capitulo));
        self.por_voz = None;
        self.capitulo = Some((p.libro, p.capitulo));
        self.consulta.clear();
        self.puesta = false;
        // Ya se siguió de largo: «Deshacer» deja de ofrecerse.
        self.antes_de_quitar.clear();
        self.lectura = Lectura::Vacia;
        self.listo = None;
        self.aviso = None;
    }

    fn partes(&mut self, v: &Vivo) -> usize {
        self.maquetar_vivo(v).len()
    }

    /// Las diapositivas de un versículo, en una versión o en las dos.
    fn maquetar_vivo(&mut self, v: &Vivo) -> Vec<Diapositiva> {
        let (w, h) = self.resolucion();
        let (cita, tam) = (v.pasaje.cita_en(v.versiculo, v.idioma), self.tamano);
        self.medidor.apariencia = v.apariencia;
        self.medidor.turno = v.pasaje.turno(v.versiculo);
        let d = match &v.segundo {
            Some((texto, biblia, idioma)) => {
                let otra = v.pasaje.cita_en(v.versiculo, *idioma);
                let versiones = [(&*v.texto, &*cita, &*v.biblia), (texto, &otra, biblia)];
                self.medidor.maquetar_doble(versiones, w, h, tam)
            }
            None => self.medidor.maquetar(&v.texto, &cita, &v.biblia, w, h, tam, self.fondo.lamina()),
        };
        self.medidor.turno = None;
        d
    }

    /// En una Biblia parcial faltan versículos y capítulos: se salta al
    /// próximo que hay, en este capítulo o en los que siguen.
    fn versiculo_que_sigue(&self, v: &Vivo, adelante: bool) -> Option<(u16, u16)> {
        let b = &self.biblia;
        let (l, c) = (v.pasaje.libro, v.pasaje.capitulo);
        let hay = |c: u16, n: u16| b.versiculo(l, c, n).is_some();
        let largo = |c: u16| b.capitulo(l, c).map_or(0, |vs| vs.len() as u16);
        if adelante {
            (v.versiculo + 1..=largo(c)).find(|&n| hay(c, n)).map(|n| (c, n)).or_else(|| {
                (c + 1..=b.capitulos(l)).find_map(|nc| (1..=largo(nc)).find(|&n| hay(nc, n)).map(|n| (nc, n)))
            })
        } else {
            (1..v.versiculo)
                .rev()
                .find(|&n| hay(c, n))
                .map(|n| (c, n))
                .or_else(|| (1..c).rev().find_map(|pc| (1..=largo(pc)).rev().find(|&n| hay(pc, n)).map(|n| (pc, n))))
        }
    }

    fn mover(&mut self, adelante: bool) {
        if self.canto().is_some() {
            return self.mover_canto(adelante);
        }
        let Some(s) = self.sesion.as_mut() else { return };
        let Some(mut v) = s.vivo.clone() else { return };
        if s.negro {
            // Como en una presentación: la primera tecla solo vuelve del negro.
            s.negro = false;
            return;
        }
        let partes = self.partes(&v);
        if adelante && v.parte + 1 < partes {
            v.parte += 1;
        } else if !adelante && v.parte > 0 {
            v.parte -= 1;
        } else {
            let b = &self.biblia;
            let (l, c) = (v.pasaje.libro, v.pasaje.capitulo);
            let Some((nc, nv)) = self.versiculo_que_sigue(&v, adelante) else { return };
            let Some(texto) = b.versiculo(l, nc, nv) else { return };
            v.pasaje = if nc == c { v.pasaje } else { Pasaje::versiculo(l, nc, nv) };
            v.versiculo = nv;
            v.texto = texto.to_owned();
            v.biblia = b.nombre_en(l, nc, nv).to_owned();
            v.idioma = b.idioma();
            v.segundo = self.en_la_segunda(l, nc, nv);
            v.apariencia = self.apariencia;
            v.resalte = None;
            v.parte = 0;
            if !adelante {
                v.parte = self.partes(&v).saturating_sub(1);
            }
            self.capitulo = Some((l, nc));
            // «Volver» lleva a donde se llegó con las flechas.
            if nc != c || !(v.pasaje.desde..=v.pasaje.hasta).contains(&nv) {
                self.mostrados.pop();
                self.recordar(Pasaje::versiculo(l, nc, nv).into());
            }
        }
        // La parte la eligió el operador: manda sobre la palabra guardada.
        v.palabra = None;
        if let Some(s) = self.sesion.as_mut() {
            s.vivo = Some(v);
            self.mandados += 1;
        }
    }

    /// Abrir el formulario deja sin efecto la pregunta que hubiera: si no,
    /// volvería a aparecer sola al cerrarlo.
    fn abrir_formulario(&mut self) {
        self.editar_cancion = false;
        self.editar_iglesia = true;
        self.confirmar = None;
        self.destapada = false;
    }

    /// F6: la portada sale solo presentando y solo con datos guardados.
    fn mostrar_portada(&mut self) {
        if self.sesion.is_none() {
            self.aviso = Some(t("aviso.portada_sin_presentar").into());
            return;
        }
        let Some(i) = self.iglesia.clone() else {
            // Con las pantallas duplicadas y la proyección encima, el
            // formulario quedaría escondido y recibiría lo que se escriba a
            // ciegas: no se abre, se dice qué hacer.
            if self.superpuesta() && self.pantallas.duplicadas {
                self.aviso = Some(t("aviso.portada_duplicadas").into());
                return;
            }
            self.abrir_formulario();
            // Con una sola pantalla el formulario estaría detrás de la
            // proyección; con las pantallas duplicadas, correrla le mostraría
            // el panel a la iglesia.
            let duplicadas = self.pantallas.duplicadas;
            if let Some(s) = self.sesion.as_mut().filter(|_| !duplicadas) {
                s.superpuesta_visible = false;
            }
            self.aviso = Some(t("aviso.portada_sin_datos").into());
            return;
        };
        if let Some(s) = self.sesion.as_mut() {
            // Con la portada ya a la vista, F6 vuelve al versículo o a la canción.
            let volver = (s.vivo.is_some() || s.canto.is_some()) && !s.negro && s.portada.as_ref() == Some(&i);
            s.portada = (!volver).then_some(i);
            s.negro = false;
            self.mandados += 1;
            if s.superpuesta {
                s.superpuesta_visible = true;
            }
        }
        self.aviso = None;
    }

    fn empezar(&mut self) {
        // Una presentación nueva no arrastra el fundido de la anterior.
        self.anterior = None;
        self.confirmar = None;
        let superpuesta = !self.hay_proyector();
        self.sesion = Some(Sesion { superpuesta, superpuesta_visible: superpuesta, ..Sesion::default() });
        self.aviso = None;
    }

    /// F5 con algo al aire pregunta antes de terminar. Con una sola pantalla
    /// la proyección se corre para que la pregunta se vea (Esc la cancela y
    /// vuelve a tapar); con las pantallas duplicadas la pregunta nunca se
    /// vería sin mostrarle el panel a la iglesia: primero negro, otra vez
    /// termina.
    fn preguntar(&mut self, c: Confirmacion) {
        let duplicadas = self.pantallas.duplicadas;
        let Some(s) = self.sesion.as_mut().filter(|s| s.superpuesta && s.superpuesta_visible) else {
            self.confirmar = Some(c);
            return;
        };
        if duplicadas {
            s.negro = true;
        } else {
            s.superpuesta_visible = false;
            self.destapada = true;
            self.confirmar = Some(c);
        }
    }

    /// Saca la proyección que tapa el panel, para que se vea lo que hay que
    /// decir. Con algo al aire no: cerrar no cambia lo que ve la iglesia.
    /// Devuelve si el panel queda a la vista.
    pub fn destapar_panel(&mut self) -> bool {
        if self.superpuesta_visible() {
            if self.en_vivo_visible() {
                return false;
            }
            self.terminar();
        }
        true
    }

    fn cancelar_pregunta(&mut self) {
        self.confirmar = None;
        if std::mem::take(&mut self.destapada)
            && let Some(s) = self.sesion.as_mut()
        {
            s.superpuesta_visible = true;
        }
    }

    fn presentar(&mut self) {
        if self.sesion.is_some() {
            if self.en_vivo_visible() {
                self.preguntar(Confirmacion::Terminar);
            } else {
                self.terminar();
            }
        } else if self.pantallas.duplicadas {
            self.confirmar = Some(Confirmacion::Duplicadas);
        } else {
            self.empezar();
        }
    }

    fn terminar(&mut self) {
        self.sesion = None;
        self.confirmar = None;
        self.destapada = false;
    }

    fn clic(&mut self, versiculo: u16, extender: bool) {
        let Some((l, c)) = self.capitulo else { return };
        if self.biblia.versiculo(l, c, versiculo).is_none() {
            return;
        }
        let mut p = Pasaje::versiculo(l, c, versiculo);
        match self.ancla {
            Some(a) if extender && self.biblia.versiculo(l, c, a).is_some() => {
                p.desde = a.min(versiculo);
                p.hasta = a.max(versiculo);
            }
            _ => self.ancla = Some(versiculo),
        }
        // El buscador dice lo que quedó listo, no lo que se había escrito.
        self.consulta = p.titulo();
        self.puesta = true;
        self.lectura = Lectura::Pasaje(p);
        self.listo = Some(p);
        self.canto_listo = None;
        self.halladas = Default::default();
        self.por_voz = None;
        self.aviso = None;
    }

    /// Recalcula el cuadro del proyector; si cambió, arranca la transición.
    fn refrescar(&mut self) {
        let vivo = self.vivo().cloned();
        let canto = self.canto().cloned();
        let portada = self.portada().cloned();
        let negro = self.negro();
        let clave = (
            vivo.as_ref().map(|v| {
                (
                    v.pasaje,
                    v.versiculo,
                    v.parte,
                    v.texto.clone() + &v.biblia,
                    v.segundo.clone(),
                    v.resalte,
                    v.apariencia,
                )
            }),
            canto.as_ref().map(|c| (c.cancion.clone(), c.estrofa, c.parte, c.apariencia)),
            portada.clone(),
            negro,
            self.resolucion(),
            self.tamano,
            self.fondo,
        );
        if self.clave_cuadro.as_ref() == Some(&clave) {
            return;
        }
        self.clave_cuadro = Some(clave);
        // En negro se arma igual lo que «Mostrar» proyectaría: el panel lo
        // muestra tenue, del tamaño del proyector de ahora.
        let arriba = self.armar(vivo, canto, portada);
        let (nuevo, debajo) = if negro { (Cuadro::Negro, Some(arriba)) } else { (arriba, None) };
        self.debajo = debajo.filter(|c| *c != Cuadro::Negro);
        if nuevo != self.cuadro {
            let antes = std::mem::replace(&mut self.cuadro, nuevo);
            let cambia_contenido = antes.contenido() != self.cuadro.contenido();
            // Cambiar letra o fondo no se anima; cambiar de texto, sí.
            self.anterior = cambia_contenido.then_some((antes, self.ahora));
        }
    }

    /// El cuadro de lo que está en vivo (o de la portada), sin el negro.
    fn armar(&mut self, vivo: Option<Vivo>, canto: Option<Canto>, portada: Option<Iglesia>) -> Cuadro {
        self.resto = None;
        match vivo {
            _ if portada.is_some() => {
                let mut i = portada.unwrap_or_default();
                let se_ve = self.ciudad_en_portada(&i.ciudad);
                // Guardada en otro proyector, la ciudad puede no entrar en
                // este: se avisa una vez por pantalla.
                let aqui = self.resolucion();
                if se_ve != i.ciudad && self.ciudad_avisada != Some(aqui) {
                    self.aviso = Some(tf("aviso.ciudad_cortada", &[&se_ve]));
                    self.ciudad_avisada = Some(aqui);
                }
                i.ciudad = se_ve;
                Cuadro::Portada(i)
            }
            Some(v) => {
                let mut d = self.maquetar_vivo(&v);
                let (inicios, parte) = donde_sigue(&d, v.parte, v.palabra);
                if let Some(vivo) = self.sesion.as_mut().and_then(|s| s.vivo.as_mut()) {
                    vivo.parte = parte;
                    // El lugar se guarda una vez, cuando el operador elige la
                    // parte; cambiar la letra lo busca pero no lo corre (si no,
                    // cada cambio lo llevaba al comienzo de la parte nueva).
                    vivo.palabra = v.palabra.or_else(|| inicios.get(parte).copied());
                }
                if d.is_empty() {
                    Cuadro::Negro
                } else {
                    let mut d = d.swap_remove(parte);
                    d.lugar = Some((v.pasaje.libro, v.pasaje.capitulo));
                    // Si la segunda versión ocupa más pantallas, la primera
                    // repite su última parte: las palabras son las mismas.
                    let total = v.texto.split_whitespace().count();
                    let propias = inicios.iter().take(parte + 1).rev();
                    d.primera = propias.copied().find(|&i| i < total).unwrap_or_default();
                    if let Some((a, b)) = v.resalte {
                        self.medidor.resaltar(&mut d, a, b);
                    }
                    Cuadro::Diapositiva(d)
                }
            }
            None => canto.map_or(Cuadro::Negro, |c| self.armar_canto(&c)),
        }
    }

    /// La página pasa al capítulo anterior o al siguiente, cruzando de libro.
    fn mover_pagina(&mut self, d: i8) {
        let Some((l, c)) = self.capitulo else { return };
        let b = &self.biblia;
        let destino = if d > 0 {
            if c < b.capitulos(l) {
                Some((l, c + 1))
            } else {
                (l + 1..LIBROS.len()).find(|&x| b.capitulos(x) > 0).map(|x| (x, 1))
            }
        } else if c > 1 {
            Some((l, c - 1))
        } else {
            (0..l).rev().find(|&x| b.capitulos(x) > 0).map(|x| (x, b.capitulos(x)))
        };
        if let Some(p) = destino {
            self.capitulo = Some(p);
            self.hoja = Hoja::Biblia;
        }
    }

    /// Nombre del capítulo visible y sus versículos.
    pub fn capitulo_visible(&self) -> Option<(String, &[Box<str>])> {
        let (l, c) = self.capitulo?;
        let vs = self.biblia.capitulo(l, c)?;
        Some((self.titulo_capitulo(), vs))
    }

    /// El capítulo abierto, si la Biblia (ya cargada) no lo tiene: pasa al
    /// abrir una Biblia parcial con otro libro a la vista.
    pub fn capitulo_que_falta(&self) -> Option<String> {
        let (l, c) = self.capitulo?;
        (self.biblia.total_versiculos() > 0 && self.biblia.capitulo(l, c).is_none()).then(|| self.titulo_capitulo())
    }

    fn titulo_capitulo(&self) -> String {
        let (l, c) = self.capitulo.unwrap_or_default();
        let nombre = libros::nombre(l, self.biblia.idioma());
        if libros::un_capitulo(l) { nombre.to_owned() } else { format!("{nombre} {c}") }
    }
}

/// Dónde empieza cada parte, contando palabras, y cuál se ve: la que tiene
/// `palabra` o, si no se sabe, `parte`.
fn donde_sigue(d: &[Diapositiva], parte: usize, palabra: Option<usize>) -> (Vec<usize>, usize) {
    let mut inicios = Vec::with_capacity(d.len());
    let mut n = 0;
    for x in d {
        inicios.push(n);
        n += x.texto().split_whitespace().count();
    }
    let parte = match palabra {
        Some(p) => inicios.iter().rposition(|&i| i <= p).unwrap_or(0),
        None => parte.min(d.len().saturating_sub(1)),
    };
    (inicios, parte)
}

/// Índice de Juan en el canon.
pub const JUAN: usize = 42;

/// La lámina detrás de un cuadro (con el fondo Lámina). Dentro de un capítulo
/// es siempre la misma, así no parpadea al pasar de versículo.
pub fn lamina_de(c: &Cuadro, fondo: Fondo) -> Option<&'static crate::laminas::Lamina> {
    if !fondo.lamina() {
        return None;
    }
    match c {
        // Con dos versiones el texto ocupa todo el ancho: no hay lugar.
        Cuadro::Diapositiva(d) if d.otra.is_some() => None,
        Cuadro::Diapositiva(d) => d.lugar.and_then(|(l, c)| crate::laminas::de(l, c)),
        Cuadro::Portada(_) => crate::laminas::portada(),
        Cuadro::Negro => None,
    }
}

/// Curva suave de la transición (ease-in-out).
fn suave(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

mod cantos;
mod directo;
mod preparar;

pub use cantos::Hallazgo;

#[cfg(test)]
mod explorar;

#[cfg(test)]
mod pruebas;
