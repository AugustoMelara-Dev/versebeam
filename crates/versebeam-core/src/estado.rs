//! El estado de Versebeam y los mensajes que lo cambian.
//!
//! La promesa: al proyector solo llega lo que el operador mandó. Lo que se
//! proyecta sale de `vivo`, y `vivo` solo cambia con Enter, avanzar y
//! retroceder. Negro, letra, tema y F5 cambian cómo se ve. Nada más lo toca.

use crate::textos::{t, tf};
use crate::{
    Biblia,
    cita::{self, Lectura, Pasaje},
    color::Rgb,
    libros::LIBROS,
    maqueta::{Diapositiva, Medidor, TAMANOS},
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
    /// Ctrl L: lo que está listo se suma a la lista del sermón.
    Anotar,
    /// Las citas que haya en un texto pegado van al final de la lista.
    PegarLista(String),
    QuitarDeLista(usize),
    VaciarLista,
    /// Vuelve la lista a como estaba antes de quitar o vaciar.
    DeshacerLista,
    /// Clic en la lista o en lo ya mostrado: queda listo, no se manda.
    Preparar(Pasaje),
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
    /// El mismo versículo en la segunda versión, y cómo se llama.
    segundo: Option<(String, String)>,
    /// Las palabras marcadas, de la primera a la última.
    pub resalte: Option<(usize, usize)>,
    /// Primera palabra de la parte que se ve. Al cambiar la letra o la pantalla
    /// se busca la parte que la contiene, así la iglesia no salta de lugar.
    palabra: Option<usize>,
}

/// La transición del texto dura 250 ms en total (la columna no se mueve).
pub const DURACION_MS: u64 = 250;

/// Qué está en vivo, si hay negro, la resolución y el tamaño de letra.
/// Lo que define el cuadro: el texto entra también, porque el mismo pasaje en
/// otra Biblia es otro cuadro.
type ClaveCuadro = (Option<ClaveVivo>, Option<Iglesia>, bool, (u32, u32), i8, Fondo);
type ClaveVivo = (Pasaje, u16, usize, String, Option<(String, String)>, Option<(usize, usize)>);
/// Cuántos versículos ya mostrados se recuerdan.
const MAX_MOSTRADOS: usize = 40;
/// Cuántos entran en la lista del sermón.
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
    ancla: Option<u16>,
    /// Cuál de los versículos encontrados está marcado (Tab).
    pub marcado: usize,
    /// Los versículos del sermón, en orden.
    pub lista: Vec<Pasaje>,
    /// El último de la lista que se preparó.
    pub en_lista: Option<usize>,
    /// La lista antes de cada cosa que se quitó, lo último al final.
    antes_de_quitar: Vec<(Vec<Pasaje>, Option<usize>)>,
    /// Lo ya mostrado, lo último al final. Dura hasta cerrar la app.
    pub mostrados: Vec<Pasaje>,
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
        let p = &self.pantallas;
        if s.superpuesta {
            return s.superpuesta_visible.then(|| self.pantalla_panel()).flatten();
        }
        if p.duplicadas {
            return None;
        }
        let otras = || p.lista.iter().filter(|s| Some(s.id) != p.panel);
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
        let p = self.destino().or_else(|| {
            let p = &self.pantallas;
            let otras = || p.lista.iter().filter(|s| Some(s.id) != p.panel && !p.duplicadas);
            otras().find(|s| Some(s.id) == self.elegida).or_else(|| otras().next()).or_else(|| self.pantalla_panel())
        });
        p.map_or((1920, 1080), |s| (s.ancho.max(1), s.alto.max(1)))
    }

    /// Lo que se ve en el proyector ahora: el cuadro actual y, durante la
    /// transición, el anterior con su opacidad (1 → 0).
    pub fn proyeccion(&self) -> (&Cuadro, Option<(&Cuadro, f32)>) {
        let anterior = self.anterior.as_ref().and_then(|(c, inicio)| {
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
        let p = self.listo?;
        let v = Vivo {
            pasaje: p,
            versiculo: p.desde,
            parte: 0,
            texto: self.biblia.versiculo(p.libro, p.capitulo, p.desde)?.to_owned(),
            biblia: self.biblia.nombre.clone(),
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
                let nuevo =
                    s.strip_prefix(self.consulta.as_str()).filter(|r| self.puesta && !r.starts_with(['-', '–']));
                let s = nuevo.filter(|r| !r.is_empty()).unwrap_or(&s);
                self.consulta = s.chars().take(MAX_CONSULTA).collect();
                self.puesta = false;
                self.releer();
            }
            // Enter nunca confirma un aviso: quien escribe la próxima cita y da
            // Enter no puede terminar la presentación por accidente.
            // Con el formulario de la portada abierto, Enter es de ese formulario.
            Mensaje::Enter if self.editar_iglesia => {}
            // La voz acaba de cambiar lo que estaba listo: primero se mira.
            Mensaje::Enter if self.por_voz.is_some_and(|desde| self.ahora < desde) => {
                self.aviso = Some(t("voz.recien_cambio").into());
            }
            // Lo encontrado por sus palabras se ve primero en «Sigue»; el
            // segundo Enter lo manda.
            Mensaje::Enter if matches!(self.lectura, Lectura::Frases(_)) => self.elegir(self.marcado),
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
            Mensaje::Escape if self.editar_iglesia && self.confirmar.is_some() => {
                self.confirmar = None;
                self.destapada = false;
            }
            Mensaje::Escape if self.editar_iglesia => self.editar_iglesia = false,
            Mensaje::Escape => {
                // Con las pantallas duplicadas la iglesia ve lo mismo que el
                // operador: la proyección nunca se corre, Esc pone negro.
                let duplicadas = self.pantallas.duplicadas;
                // Sin presentar no hay nada que apagar: borra también lo que
                // puso la app.
                if self.escribiendo() || !self.consulta.is_empty() && self.sesion.is_none() {
                    self.consulta.clear();
                    self.puesta = false;
                    self.releer();
                } else if self.confirmar.is_some() {
                    self.cancelar_pregunta();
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
                if let Lectura::Frases(v) = &self.lectura {
                    let n = v.len().max(1);
                    self.marcado = (self.marcado + n).saturating_add_signed(d.signum().into()) % n;
                }
            }
            Mensaje::Anotar => match self.listo {
                Some(p) => self.sumar_a_la_lista(&[p]),
                None => self.aviso = Some(t("lista.nada_listo").into()),
            },
            Mensaje::PegarLista(texto) => {
                let hay = cita::citas_en(&texto, &self.biblia);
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
            Mensaje::DeLaLista(d) => {
                let i = match self.en_lista {
                    None => Some(0),
                    Some(i) => i.checked_add_signed(d.signum().into()),
                };
                match i.and_then(|i| Some((i, *self.lista.get(i)?))) {
                    Some((i, p)) => {
                        self.en_lista = Some(i);
                        self.preparar(p);
                    }
                    None if self.lista.is_empty() => self.aviso = Some(t("lista.vacia").into()),
                    None => self.aviso = Some(t("lista.no_hay_mas").into()),
                }
            }
            Mensaje::Volver => {
                // Lo último es lo que está al aire: se vuelve al de antes. Otra
                // vez, uno más atrás.
                let ya = self.listo.and_then(|l| self.mostrados.iter().rposition(|p| *p == l));
                let hasta = ya.unwrap_or(match self.vivo() {
                    Some(_) => self.mostrados.len().saturating_sub(1),
                    None => self.mostrados.len(),
                });
                match hasta.checked_sub(1).and_then(|i| self.mostrados.get(i).copied()) {
                    Some(p) => self.preparar(p),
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
                    self.editar_iglesia = false;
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
                    self.editar_iglesia = false;
                }
            }
            Mensaje::Cerrar => {
                if self.en_vivo_visible() {
                    // Cerrar no cambia lo que se ve (ADR 0002): pregunta sin
                    // correr la proyección.
                    self.confirmar = Some(Confirmacion::Cerrar);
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

    /// La iglesia está viendo algo: un versículo o la portada.
    fn en_vivo_visible(&self) -> bool {
        (self.vivo().is_some() || self.portada().is_some()) && !self.negro()
    }

    fn alternar_negro(&mut self) {
        if let Some(s) = self.sesion.as_mut() {
            s.negro = !s.negro;
        }
    }

    /// Elige una de las lecturas o de los versículos encontrados: queda listo.
    fn elegir(&mut self, i: usize) {
        if let Lectura::Opciones(o) | Lectura::Frases(o) = &self.lectura
            && let Some(p) = o.get(i).copied()
        {
            self.preparar(p);
        }
    }

    /// Deja listo un pasaje, como si se hubiera escrito su cita.
    fn preparar(&mut self, p: Pasaje) {
        self.consulta = p.titulo();
        self.puesta = true;
        self.releer();
    }

    fn sumar_a_la_lista(&mut self, pasajes: &[Pasaje]) {
        let entran = pasajes.len().min(MAX_LISTA.saturating_sub(self.lista.len()));
        self.lista.extend(&pasajes[..entran]);
        self.antes_de_quitar.clear();
        self.aviso = Some(match (entran, pasajes) {
            (n, _) if n < pasajes.len() => tf("lista.llena", &[&MAX_LISTA]),
            (1, [p]) => tf("lista.sumado", &[&p.titulo()]),
            (n, _) => tf("lista.sumados", &[&n]),
        });
    }

    fn recordar_lista(&mut self) {
        // «Deshacer» sale donde van los avisos: uno viejo lo taparía.
        self.aviso = None;
        self.antes_de_quitar.push((self.lista.clone(), self.en_lista));
        if self.antes_de_quitar.len() > MAX_DESHACER {
            self.antes_de_quitar.remove(0);
        }
    }

    /// Nadie presenta ni tiene Ajustes a medio llenar.
    fn se_puede_instalar(&self) -> bool {
        !self.presentando() && !self.editar_iglesia
    }

    /// Lo que se acaba de mandar pasa a ser lo último mostrado.
    fn recordar(&mut self, p: Pasaje) {
        self.mostrados.retain(|x| *x != p);
        self.mostrados.push(p);
        if self.mostrados.len() > MAX_MOSTRADOS {
            self.mostrados.remove(0);
        }
    }

    /// El versículo en la segunda versión, si se muestran las dos y lo tiene.
    fn en_la_segunda(&self, libro: usize, cap: u16, vers: u16) -> Option<(String, String)> {
        let b = self.segunda.as_ref().filter(|_| self.doble)?;
        Some((b.versiculo(libro, cap, vers)?.to_owned(), b.nombre.clone()))
    }

    /// Busca la frase escrita en el versículo al aire y la marca.
    fn marcar_frase(&mut self) {
        let buscada = crate::buscar::palabras(&self.consulta);
        let Some(v) = self.sesion.as_mut().and_then(|s| s.vivo.as_mut()) else {
            self.aviso = Some(t("resaltar.sin_vivo").into());
            return;
        };
        if buscada.is_empty() {
            v.resalte = None;
            return;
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
                self.consulta.clear();
                self.releer();
            }
            None => self.aviso = Some(t("resaltar.no_esta").into()),
        }
    }

    /// Lo oído deja un versículo listo; nunca lo manda. Lo que el operador
    /// escribió o preparó no se toca.
    fn oir(&mut self, texto: &str) {
        let Some(p) = crate::voz::entender(texto, &mut self.hablando_de, &self.biblia) else { return };
        let libre = self.consulta.is_empty() && self.listo.is_none();
        if self.editar_iglesia || self.listo == Some(p) || !(libre || self.por_voz.is_some()) {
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

    fn releer(&mut self) {
        self.aviso = None;
        self.por_voz = None;
        self.releer_sin_aviso();
    }

    /// También al cambiar de Biblia: si lo listo lo puso la voz, la espera sigue.
    fn releer_sin_aviso(&mut self) {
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
        }
    }

    fn mostrar_superpuesta(&mut self) {
        if let Some(s) = self.sesion.as_mut().filter(|s| s.superpuesta) {
            s.superpuesta_visible = true;
        }
    }

    fn mandar(&mut self) {
        let Some(p) = self.listo else {
            self.aviso = match &self.lectura {
                Lectura::Opciones(_) => Some(t("aviso.opciones").into()),
                Lectura::Problema(m) => Some(m.clone()),
                Lectura::Vacia | Lectura::Pasaje(_) | Lectura::Frases(_) => None,
            };
            return;
        };
        let Some(texto) = self.biblia.versiculo(p.libro, p.capitulo, p.desde) else { return };
        let (texto, biblia) = (texto.to_owned(), self.biblia.nombre.clone());
        let segundo = self.en_la_segunda(p.libro, p.capitulo, p.desde);
        let Some(s) = self.sesion.as_mut() else {
            self.aviso = Some(t("aviso.presionar_f5").into());
            return;
        };
        s.vivo = Some(Vivo {
            pasaje: p,
            versiculo: p.desde,
            parte: 0,
            texto,
            biblia,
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
        self.recordar(p);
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
        let (cita, tam) = (v.pasaje.cita(v.versiculo), self.tamano);
        match &v.segundo {
            Some((texto, biblia)) => {
                self.medidor.maquetar_doble([(&v.texto, &v.biblia), (texto, biblia)], &cita, w, h, tam)
            }
            None => self.medidor.maquetar(&v.texto, &cita, &v.biblia, w, h, tam, self.fondo.lamina()),
        }
    }

    fn mover(&mut self, adelante: bool) {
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
            // En una Biblia parcial faltan versículos y capítulos: se salta
            // al próximo que hay, en este capítulo o en los que siguen.
            let hay = |c: u16, n: u16| b.versiculo(l, c, n).is_some();
            let largo = |c: u16| b.capitulo(l, c).map_or(0, |vs| vs.len() as u16);
            let capitulos = b.capitulos(l);
            let destino = if adelante {
                (v.versiculo + 1..=largo(c)).find(|&n| hay(c, n)).map(|n| (c, n)).or_else(|| {
                    (c + 1..=capitulos).find_map(|nc| (1..=largo(nc)).find(|&n| hay(nc, n)).map(|n| (nc, n)))
                })
            } else {
                (1..v.versiculo).rev().find(|&n| hay(c, n)).map(|n| (c, n)).or_else(|| {
                    (1..c).rev().find_map(|pc| (1..=largo(pc)).rev().find(|&n| hay(pc, n)).map(|n| (pc, n)))
                })
            };
            let Some((nc, nv)) = destino else { return };
            let Some(texto) = b.versiculo(l, nc, nv) else { return };
            v.pasaje = if nc == c { v.pasaje } else { Pasaje::versiculo(l, nc, nv) };
            v.versiculo = nv;
            v.texto = texto.to_owned();
            v.biblia = self.biblia.nombre.clone();
            v.segundo = self.en_la_segunda(l, nc, nv);
            v.resalte = None;
            v.parte = 0;
            if !adelante {
                v.parte = self.partes(&v).saturating_sub(1);
            }
            self.capitulo = Some((l, nc));
            // «Volver» lleva a donde se llegó con las flechas.
            if nc != c || !(v.pasaje.desde..=v.pasaje.hasta).contains(&nv) {
                self.mostrados.pop();
                self.recordar(Pasaje::versiculo(l, nc, nv));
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
            s.portada = Some(i);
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
        self.listo = Some(p);
        self.por_voz = None;
        self.aviso = None;
    }

    /// Recalcula el cuadro del proyector; si cambió, arranca la transición.
    fn refrescar(&mut self) {
        let vivo = self.vivo().cloned();
        let portada = self.portada().cloned();
        let negro = self.negro();
        let clave = (
            vivo.as_ref()
                .map(|v| (v.pasaje, v.versiculo, v.parte, v.texto.clone() + &v.biblia, v.segundo.clone(), v.resalte)),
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
        let arriba = self.armar(vivo, portada);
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
    fn armar(&mut self, vivo: Option<Vivo>, portada: Option<Iglesia>) -> Cuadro {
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
                // Dónde empieza cada parte, contando palabras.
                let mut inicios = Vec::with_capacity(d.len());
                let mut n = 0;
                for x in &d {
                    inicios.push(n);
                    n += x.texto().split_whitespace().count();
                }
                let parte = match v.palabra {
                    Some(p) => inicios.iter().rposition(|&i| i <= p).unwrap_or(0),
                    None => v.parte.min(d.len().saturating_sub(1)),
                };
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
                    d.primera = inicios.get(parte).copied().unwrap_or_default();
                    if let Some((a, b)) = v.resalte {
                        self.medidor.resaltar(&mut d, a, b);
                    }
                    Cuadro::Diapositiva(d)
                }
            }
            None => Cuadro::Negro,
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
        if crate::libros::un_capitulo(l) { LIBROS[l].nombre.to_owned() } else { format!("{} {c}", LIBROS[l].nombre) }
    }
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

#[cfg(test)]
mod explorar;

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::sync::LazyLock;

    static B: LazyLock<Arc<Biblia>> = LazyLock::new(|| Arc::new(Biblia::rv1909()));

    fn dos_pantallas() -> Pantallas {
        Pantallas {
            lista: vec![
                Pantalla { id: 1, x: 0, y: 0, ancho: 1366, alto: 768, escala: 1.0 },
                Pantalla { id: 2, x: 1366, y: 0, ancho: 1024, alto: 768, escala: 1.0 },
            ],
            duplicadas: false,
            panel: Some(1),
        }
    }

    fn texto(e: &Estado) -> Option<String> {
        e.visible().and_then(|c| c.contenido()).map(|(t, _)| t)
    }

    fn nuevo() -> Estado {
        let mut e = Estado::new(B.clone());
        e.actualizar(Mensaje::Pantallas(dos_pantallas()));
        e
    }

    #[test]
    fn estado_seis_teclas_juan_3_16() {
        let mut e = nuevo();
        assert_eq!(e.destino(), None, "al abrir no se proyecta nada");
        e.actualizar(Mensaje::Presentar);
        assert_eq!(e.destino().map(|p| p.id), Some(2));
        assert_eq!(e.visible(), Some(&Cuadro::Negro));
        e.actualizar(Mensaje::Escribir("jn316".into()));
        assert_eq!(e.visible(), Some(&Cuadro::Negro), "escribir no cambia el proyector");
        assert!(e.vista_listo().is_some());
        e.actualizar(Mensaje::Enter);
        assert!(texto(&e).unwrap().starts_with("Porque de tal manera amó Dios"));
        assert_eq!(e.consulta, "");
    }

    #[test]
    fn estado_enter_sin_presentar_avisa() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        assert_eq!(e.aviso.as_deref(), Some("Presioná F5 para empezar."));
        assert_eq!(e.consulta, "jn316", "la cita queda escrita");
        assert_eq!(e.visible(), None);
    }

    #[test]
    fn estado_cita_mala_no_manda_y_dice_por_que() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        let antes = texto(&e);
        for q in ["juan 22", "sal23", "xyz"] {
            e.actualizar(Mensaje::Escribir(q.into()));
            e.actualizar(Mensaje::Enter);
            assert!(e.aviso.is_some(), "{q}");
            assert_eq!(texto(&e), antes, "{q}");
        }
    }

    #[test]
    fn estado_avanzar_sigue_despues_del_pasaje_y_negro_vuelve() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn 3:16-17".into()));
        e.actualizar(Mensaje::Enter);
        e.actualizar(Mensaje::Siguiente);
        assert!(texto(&e).unwrap().starts_with("Porque no envió Dios"));
        e.actualizar(Mensaje::Siguiente);
        assert!(texto(&e).unwrap().starts_with("El que en él cree"), "sigue con 3:18");
        e.actualizar(Mensaje::Negro);
        assert_eq!(texto(&e), None);
        e.actualizar(Mensaje::Escape);
        assert!(texto(&e).unwrap().starts_with("El que en él cree"), "vuelve al mismo");
        e.actualizar(Mensaje::Anterior);
        assert!(texto(&e).unwrap().starts_with("Porque no envió Dios"));
    }

    #[test]
    fn estado_el_clicker_pone_negro_y_vuelve() {
        // El control remoto manda «b» o «.» a la ventana de proyección: la app
        // lo traduce a `Negro` (prueba `teclado`).
        let mut e = nuevo();
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        e.actualizar(Mensaje::Negro);
        assert_eq!(texto(&e), None);
        e.actualizar(Mensaje::Negro);
        assert!(texto(&e).is_some());
    }

    #[test]
    fn estado_escribir_b_o_punto_en_el_buscador_solo_escribe() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        e.actualizar(Mensaje::Escape);
        e.actualizar(Mensaje::Escape);
        let antes = e.visible().cloned();
        assert!(antes.is_some());
        for s in ["b", "B", "."] {
            e.actualizar(Mensaje::Escribir(s.into()));
            assert_eq!(e.visible().cloned(), antes, "escribir «{s}» cambió el proyector");
            assert_eq!(e.consulta, s);
            e.actualizar(Mensaje::Escribir(String::new()));
        }
    }

    #[test]
    fn estado_desconectar_esconde_y_reconectar_vuelve_en_negro() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        let mut una = dos_pantallas();
        una.lista.pop();
        e.actualizar(Mensaje::Pantallas(una));
        assert_eq!(e.destino(), None, "no tapa el panel");
        e.actualizar(Mensaje::Pantallas(dos_pantallas()));
        assert_eq!(e.visible(), Some(&Cuadro::Negro));
        e.actualizar(Mensaje::Escape);
        assert!(texto(&e).is_some(), "Esc reanuda");
    }

    #[test]
    fn estado_enter_no_confirma_avisos() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn317".into()));
        e.actualizar(Mensaje::Enter);
        assert!(e.presentando(), "Enter no terminó la presentación");
        assert!(texto(&e).unwrap().starts_with("Porque no envió Dios"));
        assert_eq!(e.confirmar, Some(Confirmacion::Terminar), "el aviso sigue esperando su botón");
    }

    #[test]
    fn estado_terminar_con_algo_en_vivo_pide_confirmacion() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        e.actualizar(Mensaje::Presentar);
        assert_eq!(e.confirmar, Some(Confirmacion::Terminar));
        assert!(texto(&e).is_some());
        e.actualizar(Mensaje::Escape);
        assert!(e.presentando());
        assert_eq!(e.actualizar(Mensaje::Cerrar), vec![]);
        assert_eq!(e.actualizar(Mensaje::Confirmar), vec![Efecto::Salir]);
    }

    #[test]
    fn estado_conectar_proyector_con_la_proyeccion_escondida_vuelve_en_negro() {
        let mut e = Estado::new(B.clone());
        let mut una = dos_pantallas();
        una.lista.pop();
        e.actualizar(Mensaje::Pantallas(una));
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        e.actualizar(Mensaje::Escape);
        assert_eq!(e.visible(), None);
        e.actualizar(Mensaje::Pantallas(dos_pantallas()));
        assert_eq!(e.destino().map(|p| p.id), Some(2), "pasa al proyector");
        assert_eq!(e.visible(), Some(&Cuadro::Negro));
    }

    #[test]
    fn estado_una_sola_pantalla_y_duplicadas() {
        let mut e = Estado::new(B.clone());
        let mut una = dos_pantallas();
        una.lista.pop();
        e.actualizar(Mensaje::Pantallas(una.clone()));
        e.actualizar(Mensaje::Presentar);
        assert_eq!(e.destino().map(|p| p.id), Some(1), "encima del panel");
        e.actualizar(Mensaje::Escape);
        assert_eq!(e.destino(), None, "Esc vuelve al panel");
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        assert!(texto(&e).is_some());

        let mut d = Estado::new(B.clone());
        d.actualizar(Mensaje::Pantallas(Pantallas { duplicadas: true, ..una }));
        d.actualizar(Mensaje::Presentar);
        assert!(!d.presentando());
        assert_eq!(d.confirmar, Some(Confirmacion::Duplicadas));
        assert_eq!(d.actualizar(Mensaje::Extender), vec![Efecto::ExtenderPantallas]);
    }

    #[test]
    fn estado_transicion_con_reloj_manual() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        let (_, anterior) = e.proyeccion();
        assert_eq!(anterior.map(|(c, a)| (c.clone(), a)), Some((Cuadro::Negro, 1.0)));
        e.actualizar(Mensaje::Tic(DURACION_MS / 2));
        let a = e.proyeccion().1.unwrap().1;
        assert!(a > 0.3 && a < 0.7, "{a}");
        e.actualizar(Mensaje::Tic(DURACION_MS));
        assert!(e.proyeccion().1.is_none());
    }

    #[test]
    fn estado_cambiar_biblia_no_toca_el_proyector() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        let antes = texto(&e);
        let otra = Arc::new(Biblia::leer_texto("#nombre: Otra\nJuan 3:16\tOtro texto.").unwrap());
        e.actualizar(Mensaje::BibliaLeida(Ok(otra)));
        assert_eq!(texto(&e), antes);
        e.actualizar(Mensaje::BibliaLeida(Err("Línea 3: roto.".into())));
        assert_eq!(texto(&e), antes);
        assert!(e.aviso.as_deref().unwrap().contains("Se sigue usando Otra"));
    }

    #[test]
    fn estado_clic_y_shift_clic() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Escribir("sal 23".into()));
        e.actualizar(Mensaje::Clic { versiculo: 2, extender: false });
        e.actualizar(Mensaje::Clic { versiculo: 4, extender: true });
        assert_eq!(e.listo.map(|p| p.titulo()), Some("Salmos 23:2-4".into()));
        assert_eq!(e.visible(), None, "un clic no proyecta");
    }

    fn con_iglesia() -> Estado {
        let mut e = Estado::new(B.clone());
        e.actualizar(Mensaje::Pantallas(Pantallas {
            lista: vec![
                Pantalla { id: 1, x: 0, y: 0, ancho: 1366, alto: 768, escala: 1.0 },
                Pantalla { id: 2, x: 1366, y: 0, ancho: 1920, alto: 1080, escala: 1.0 },
            ],
            duplicadas: false,
            panel: Some(1),
        }));
        e
    }

    fn guardar(e: &mut Estado) -> Vec<Efecto> {
        e.actualizar(Mensaje::GuardarIglesia(Iglesia {
            nombre: " Iglesia Central ".into(),
            ciudad: "Tegucigalpa".into(),
        }))
    }

    #[test]
    fn portada_sin_presentar_no_proyecta_y_avisa() {
        let mut e = con_iglesia();
        guardar(&mut e);
        e.actualizar(Mensaje::Portada);
        assert!(e.visible().is_none());
        assert!(e.aviso.as_deref().is_some_and(|a| a.contains("F5")));
    }

    #[test]
    fn portada_la_primera_vez_pide_los_datos_y_no_proyecta() {
        let mut e = con_iglesia();
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Portada);
        assert!(e.editar_iglesia);
        assert_eq!(e.visible(), Some(&Cuadro::Negro));
        // Enter en el formulario no manda nada; sin nombre no se guarda.
        e.actualizar(Mensaje::Enter);
        assert!(e.actualizar(Mensaje::GuardarIglesia(Iglesia::default())).is_empty());
        let ef = guardar(&mut e);
        assert_eq!(
            ef,
            vec![Efecto::GuardarIglesia(Iglesia { nombre: "Iglesia Central".into(), ciudad: "Tegucigalpa".into() })]
        );
        // Guardar no proyecta: hace falta F6.
        assert_eq!(e.visible(), Some(&Cuadro::Negro));
        e.actualizar(Mensaje::Portada);
        assert!(matches!(e.visible(), Some(Cuadro::Portada(i)) if i.nombre == "Iglesia Central"));
    }

    #[test]
    fn portada_enter_manda_el_versiculo_encima_y_esc_pone_negro() {
        let mut e = con_iglesia();
        guardar(&mut e);
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Portada);
        e.actualizar(Mensaje::Siguiente);
        assert!(matches!(e.visible(), Some(Cuadro::Portada(_))), "las flechas no tapan la portada");
        e.actualizar(Mensaje::Escape);
        assert_eq!(e.visible(), Some(&Cuadro::Negro));
        e.actualizar(Mensaje::Escape);
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        assert!(matches!(e.visible(), Some(Cuadro::Diapositiva(_))));
        assert!(e.portada().is_none());
    }

    #[test]
    fn portada_editar_con_la_portada_al_aire_no_cambia_lo_proyectado() {
        let mut e = con_iglesia();
        guardar(&mut e);
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Portada);
        let antes = e.visible().cloned();
        e.actualizar(Mensaje::EditarIglesia);
        e.actualizar(Mensaje::GuardarIglesia(Iglesia { nombre: "Otra".into(), ciudad: String::new() }));
        assert_eq!(e.visible().cloned(), antes);
    }

    #[test]
    fn opciones_no_mueven_la_lista_a_una_lectura_que_no_se_eligio() {
        let mut e = con_iglesia();
        e.actualizar(Mensaje::Escribir("jn316".into()));
        let antes = e.capitulo;
        e.actualizar(Mensaje::Escribir("sal23".into()));
        assert!(matches!(e.lectura, Lectura::Opciones(_)));
        assert_eq!(e.capitulo, antes, "la lista sigue en lo anterior hasta que se elija");
        // La segunda opción es Salmos 2:3: el capítulo completo va primero.
        e.actualizar(Mensaje::ElegirOpcion(1));
        assert_eq!(e.capitulo.map(|c| c.1), Some(2));
    }

    /// Una portada de miles de letras tapaba la séptima columna.
    #[test]
    fn portada_textos_largos_se_acortan_al_guardar() {
        let mut e = nuevo();
        let largo = "Iglesia ".repeat(400);
        e.actualizar(Mensaje::GuardarIglesia(Iglesia { nombre: largo.clone(), ciudad: largo }));
        let i = e.iglesia.expect("guardada");
        assert!(i.nombre.chars().count() <= MAX_IGLESIA && i.ciudad.chars().count() <= MAX_IGLESIA);
        assert!(!i.nombre.ends_with(' '));
    }

    /// Un nombre de más de 80 letras (un guion, una configuración importada)
    /// se acorta entre palabras, nunca en medio de una, y la app lo dice.
    #[test]
    fn portada_larga_se_acorta_entre_palabras_y_avisa() {
        let mut e = nuevo();
        let largo = "Iglesia de Dios en Cristo Jesús la Roca de la Eternidad y el Monte de Sion de Gloria Eterna";
        assert!(largo.chars().count() > MAX_IGLESIA);
        e.actualizar(Mensaje::GuardarIglesia(Iglesia { nombre: largo.into(), ciudad: "Lima".into() }));
        let i = e.iglesia.clone().expect("guardada");
        assert!(i.nombre.chars().count() <= MAX_IGLESIA);
        assert!(largo.starts_with(&i.nombre));
        assert_eq!(largo[i.nombre.len()..].chars().next(), Some(' '), "cortó en medio de una palabra: «{}»", i.nombre);
        assert_eq!(e.aviso.as_deref(), Some(t("aviso.portada_acortada")));
    }

    /// La ciudad de todos los días entra entera en la portada, también en un
    /// proyector vertical; una que no entra se acorta con «…», pero la app lo
    /// dice al guardar.
    #[test]
    fn portada_lo_que_avisa_al_guardar_es_lo_que_se_ve() {
        let ciudades = [
            "San Pedro Sula, Cortés, Honduras",
            "Villa Carlos Paz, Departamento Punilla, Provincia de Córdoba, Argentina",
            "Santiago de los Caballeros, Santiago, República Dominicana",
            "Ciudad de Guatemala, Guatemala",
        ];
        let pantalla = |id, ancho, alto| Pantalla { id, x: 0, y: 0, ancho, alto, escala: 1.0 };
        let casos = [
            (vec![pantalla(1, 1080, 1920)], None),
            (vec![pantalla(1, 1024, 768)], None),
            (vec![pantalla(1, 768, 1366)], None),
            (vec![pantalla(1, 1366, 768), pantalla(2, 1920, 1080), pantalla(3, 768, 1366)], Some(3)),
        ];
        for (lista, elegida) in casos {
            for ciudad in ciudades {
                let mut e = nuevo();
                e.actualizar(Mensaje::Pantallas(Pantallas { lista: lista.clone(), duplicadas: false, panel: Some(1) }));
                if let Some(id) = elegida {
                    e.actualizar(Mensaje::ElegirPantalla(id));
                }
                // Se guarda sin presentar, como la primera vez en una laptop sola.
                e.actualizar(Mensaje::GuardarIglesia(Iglesia {
                    nombre: "Iglesia Central".into(),
                    ciudad: ciudad.into(),
                }));
                let aviso = e.aviso.clone().unwrap_or_default();
                e.actualizar(Mensaje::Presentar);
                e.actualizar(Mensaje::Portada);
                let Some(Cuadro::Portada(i)) = e.visible() else { panic!("sin portada") };
                if i.ciudad != ciudad {
                    assert!(
                        aviso.contains(&i.ciudad),
                        "{lista:?}: se ve «{}» y al guardar se avisó «{aviso}»",
                        i.ciudad
                    );
                }
            }
        }
    }

    #[test]
    fn portada_nombre_acortado_y_ciudad_que_no_entra_avisan_las_dos_cosas() {
        let mut e = nuevo();
        let nombre = "Iglesia Evangélica Bautista de la Gracia Soberana del Señor Jesucristo Rey de Reyes";
        let ciudad = "Barrio Guamilito, Avenida Circunvalación, San Pedro Sula, Cortés, Honduras";
        e.actualizar(Mensaje::GuardarIglesia(Iglesia { nombre: nombre.into(), ciudad: ciudad.into() }));
        let aviso = e.aviso.clone().unwrap_or_default();
        assert!(aviso.contains("80 letras"), "el nombre se acortó sin avisar: «{aviso}»");
        assert!(aviso.contains('…'), "la ciudad no entra y no se avisa: «{aviso}»");
    }

    /// La portada no borra en silencio lo que no puede dibujar: lo dice, como
    /// la Biblia, y no guarda.
    #[test]
    fn portada_con_letras_que_no_se_pueden_dibujar_avisa_y_no_guarda() {
        let mut e = nuevo();
        for (nombre, ciudad, letra) in [
            ("Iglesia ✝ Central", "Tegucigalpa", '✝'),
            ("Iglesia Central", "Tegucigalpa 🙏", '🙏'),
            ("教会", "Lima", '教'),
        ] {
            e.actualizar(Mensaje::EditarIglesia);
            e.actualizar(Mensaje::GuardarIglesia(Iglesia { nombre: nombre.into(), ciudad: ciudad.into() }));
            let aviso = e.aviso.clone().unwrap_or_default();
            assert!(aviso.contains(letra), "«{nombre}|{ciudad}»: «{aviso}»");
            assert!(e.iglesia.is_none(), "se guardó «{nombre}|{ciudad}»");
            assert!(e.editar_iglesia, "el formulario sigue abierto para corregir");
        }
        e.actualizar(Mensaje::GuardarIglesia(Iglesia {
            nombre: "Iglesia «Ñandú» — Über & Café".into(),
            ciudad: "Asunción".into(),
        }));
        assert_eq!(e.iglesia.as_ref().map(|i| i.nombre.as_str()), Some("Iglesia «Ñandú» — Über & Café"));
    }

    #[test]
    fn biblia_de_un_versiculo_dice_versiculo_en_singular() {
        let mut e = nuevo();
        let una = Biblia::leer_texto("#nombre: Una\nJuan 3:16\tTexto.\n").unwrap();
        e.actualizar(Mensaje::BibliaLeida(Ok(Arc::new(una))));
        let aviso = e.aviso.clone().unwrap_or_default();
        assert!(aviso.contains("(1 versículo)"), "{aviso}");
    }

    /// La ciudad se mide con la misma letra con que se dibuja (sin redondear):
    /// la acortada entra en la columna en cualquier pantalla.
    #[test]
    fn portada_la_ciudad_acortada_entra_con_la_letra_que_se_dibuja() {
        let ciudad = "Barrio Guamilito, Avenida Circunvalación, San Pedro Sula, Cortés, Honduras, Centroamérica";
        for (w, h) in
            [(1366, 768), (1280, 800), (1024, 768), (1080, 1920), (1200, 1200), (800, 600), (2560, 1080), (1919, 1079)]
        {
            let mut e = nuevo();
            let mut p = dos_pantallas();
            p.lista[1].ancho = w;
            p.lista[1].alto = h;
            e.actualizar(Mensaje::Pantallas(p));
            let se_ve = e.ciudad_en_portada(ciudad);
            let (w, h) = (w as f32, h as f32);
            let (izq, der, _, _) = e.medidor.estilo.caja(w, h, true);
            let ancho = e.medidor.ancho(&se_ve, crate::maqueta::tam_ciudad(w, h), crate::maqueta::fuentes::PANEL, 400);
            assert!(ancho <= der - izq, "{w}x{h}: «{se_ve}» mide {ancho} y la columna {}", der - izq);
        }
    }

    /// Un nombre con las tildes sueltas (texto descompuesto, NFD) se cuenta
    /// por letras: 71 letras entran enteras aunque sean 83 caracteres.
    #[test]
    fn portada_nombre_con_tildes_sueltas_se_cuenta_por_letras() {
        let mut e = nuevo();
        let nfd = "Iglesia de Jesu\u{301}s Mari\u{301}a Jose\u{301} Rámon Ángel I\u{301}n\u{303}igo O\u{301}scar U\u{301}rsula E\u{301}l Ine\u{301}s Rau\u{301}l";
        assert!(nfd.chars().count() > MAX_IGLESIA);
        e.actualizar(Mensaje::GuardarIglesia(Iglesia { nombre: nfd.into(), ciudad: "Lima".into() }));
        assert_eq!(
            e.iglesia.as_ref().map(|i| i.nombre.as_str()),
            Some(nfd),
            "se acortó un nombre de menos de 80 letras"
        );
        assert_eq!(e.aviso.as_deref(), Some(t("aviso.portada_guardada")));
    }

    /// La portada también es algo que la iglesia está viendo: F5 pregunta
    /// antes de apagar la pantalla.
    #[test]
    fn portada_al_aire_f5_pide_confirmar() {
        let mut e = con_iglesia();
        guardar(&mut e);
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Portada);
        assert!(matches!(e.visible(), Some(Cuadro::Portada(_))));
        e.actualizar(Mensaje::Presentar);
        assert_eq!(e.confirmar, Some(Confirmacion::Terminar));
        assert!(e.presentando());
    }

    /// Un tabulador o un salto de renglón (pegados de una planilla) son un
    /// espacio, no se borran pegando las palabras.
    #[test]
    fn portada_tabulador_es_un_espacio() {
        let mut e = nuevo();
        e.actualizar(Mensaje::GuardarIglesia(Iglesia {
            nombre: "Iglesia\tCentral".into(),
            ciudad: "San\t\tSalvador\r\nEl Salvador".into(),
        }));
        let i = e.iglesia.clone().expect("guardada");
        assert_eq!((i.nombre.as_str(), i.ciudad.as_str()), ("Iglesia Central", "San Salvador El Salvador"));
    }

    /// Marcas apiladas sobre una letra suben hasta pisar otro renglón: la
    /// portada las rechaza como la Biblia.
    #[test]
    fn portada_con_marcas_apiladas_avisa_y_no_guarda() {
        let mut e = nuevo();
        e.actualizar(Mensaje::EditarIglesia);
        let zalgo = format!("Ig{}lesia", "\u{301}".repeat(8));
        e.actualizar(Mensaje::GuardarIglesia(Iglesia { nombre: zalgo, ciudad: "Lima".into() }));
        assert!(e.iglesia.is_none(), "se guardó con marcas apiladas");
        assert!(e.aviso.is_some() && e.editar_iglesia);
        // Con una sola tilde o diéresis por letra, sí.
        e.actualizar(Mensaje::GuardarIglesia(Iglesia {
            nombre: "Iglesia Pingüino Ñandú".into(),
            ciudad: "Lima".into(),
        }));
        assert!(e.iglesia.is_some());
    }

    /// Un lugar sin letra asignada (U+0378) en la portada se rechaza con aviso,
    /// como las letras que las fuentes no tienen; antes se borraba al dibujar.
    #[test]
    fn portada_con_letra_sin_asignar_avisa_y_no_guarda() {
        let mut e = nuevo();
        e.actualizar(Mensaje::EditarIglesia);
        e.actualizar(Mensaje::GuardarIglesia(Iglesia { nombre: "Iglesia".into(), ciudad: "Ciudad \u{378}".into() }));
        assert!(e.iglesia.is_none(), "se guardó con un carácter sin asignar");
        assert!(e.aviso.as_deref().is_some_and(|a| a.contains('\u{378}')), "{:?}", e.aviso);
    }

    /// Ronda 13: las comillas de un texto cp1252 mal leído (U+0093, U+0094)
    /// son caracteres de control: la portada no las cambia por espacios en
    /// silencio, las rechaza nombrándolas. El tabulador sigue siendo un espacio.
    #[test]
    fn portada_con_caracteres_de_control_avisa_y_no_guarda() {
        let mut e = nuevo();
        e.actualizar(Mensaje::EditarIglesia);
        e.actualizar(Mensaje::GuardarIglesia(Iglesia {
            nombre: "Iglesia \u{93}Central\u{94}".into(),
            ciudad: "Tegucigalpa".into(),
        }));
        assert!(e.iglesia.is_none(), "se guardó {:?}", e.iglesia);
        let aviso = e.aviso.clone().unwrap_or_default();
        assert!(aviso.contains("U+0093") && !aviso.contains('\u{93}'), "{aviso:?}");
        e.actualizar(Mensaje::GuardarIglesia(Iglesia {
            nombre: "Iglesia\tCentral".into(),
            ciudad: "Tegucigalpa".into(),
        }));
        assert_eq!(e.iglesia.as_ref().map(|i| i.nombre.as_str()), Some("Iglesia Central"));
    }

    /// Ronda 14: un capítulo entero de una Biblia parcial sin el versículo 1
    /// sale desde el primero que hay (antes Enter no hacía nada).
    #[test]
    fn biblia_parcial_el_capitulo_entero_sale() {
        let b = Biblia::leer_texto("#nombre: Parcial\nJuan 3:16\tUno.\nJuan 3:17\tDos.\n").expect("parcial");
        let mut e = Estado::new(Arc::new(b));
        e.actualizar(Mensaje::Pantallas(dos_pantallas()));
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn 3".into()));
        e.actualizar(Mensaje::Enter);
        assert_eq!(e.vivo().map(|v| v.versiculo), Some(16));
    }

    /// Ronda 14: un nombre sin ninguna letra que se vea (una tilde suelta, un
    /// guion invisible) es como un nombre vacío.
    #[test]
    fn portada_sin_letras_visibles_es_un_nombre_vacio() {
        for nombre in ["\u{301}", "\u{ad}\u{ad}", "\u{34f}", " \u{301} "] {
            let mut e = nuevo();
            e.actualizar(Mensaje::EditarIglesia);
            e.actualizar(Mensaje::GuardarIglesia(Iglesia { nombre: nombre.into(), ciudad: "Lima".into() }));
            assert!(e.iglesia.is_none(), "{nombre:?} se guardó");
            assert!(e.aviso.is_some());
        }
    }

    /// Ronda 14: la ciudad se guardó entera en un proyector ancho; si después
    /// se proyecta en uno más angosto y se corta, la app lo avisa.
    #[test]
    fn portada_la_ciudad_que_se_corta_en_otro_proyector_se_avisa() {
        let ciudad = "Tegucigalpa, Francisco Morazán, Honduras, Centroamérica";
        let mut e = nuevo();
        let pantallas = |ancho, alto| {
            Mensaje::Pantallas(Pantallas {
                lista: vec![
                    Pantalla { id: 1, x: 0, y: 0, ancho: 1366, alto: 768, escala: 1.0 },
                    Pantalla { id: 2, x: 1366, y: 0, ancho, alto, escala: 1.0 },
                ],
                duplicadas: false,
                panel: Some(1),
            })
        };
        e.actualizar(pantallas(2560, 1080));
        e.actualizar(Mensaje::EditarIglesia);
        e.actualizar(Mensaje::GuardarIglesia(Iglesia { nombre: "Iglesia Central".into(), ciudad: ciudad.into() }));
        assert!(e.aviso.as_deref().is_some_and(|a| !a.contains('…')), "{:?}", e.aviso);
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Portada);
        e.actualizar(pantallas(1024, 768));
        e.actualizar(Mensaje::Negro);
        let Some(Cuadro::Portada(i)) = e.visible().cloned() else { panic!("{:?}", e.visible()) };
        assert_ne!(i.ciudad, ciudad, "en 1024x768 tendría que cortarse");
        assert!(e.aviso.as_deref().is_some_and(|a| a.contains(&i.ciudad)), "se cortó sin avisar: {:?}", e.aviso);
    }

    /// Con una sola pantalla, F6 sin datos abre el formulario: tiene que verse.
    #[test]
    fn portada_sin_datos_con_una_sola_pantalla_deja_ver_el_formulario() {
        let mut e = nuevo();
        let mut una = dos_pantallas();
        una.lista.truncate(1);
        e.actualizar(Mensaje::Pantallas(una));
        e.actualizar(Mensaje::Presentar);
        assert!(e.superpuesta_visible());
        e.actualizar(Mensaje::Portada);
        assert!(e.editar_iglesia);
        assert!(!e.superpuesta_visible(), "el formulario quedó detrás de la proyección");
    }

    #[test]
    fn portada_la_ciudad_no_se_corta_sin_avisar() {
        let mut e = nuevo();
        let mut vertical = dos_pantallas();
        vertical.lista[1] = Pantalla { id: 2, x: 1366, y: 0, ancho: 768, alto: 1366, escala: 1.0 };
        e.actualizar(Mensaje::Pantallas(vertical));
        for ciudad in ["San Pedro Sula, Cortés, Honduras", "Ciudad de Guatemala, Guatemala"] {
            e.actualizar(Mensaje::GuardarIglesia(Iglesia {
                nombre: "Iglesia Bautista Central".into(),
                ciudad: ciudad.into(),
            }));
            assert_eq!(e.aviso.as_deref(), Some(t("aviso.portada_guardada")), "{ciudad}");
            e.actualizar(Mensaje::Presentar);
            e.actualizar(Mensaje::Portada);
            let Some(Cuadro::Portada(i)) = e.visible() else { panic!("sin portada") };
            assert_eq!(i.ciudad, ciudad);
            e.actualizar(Mensaje::Presentar);
            e.actualizar(Mensaje::Confirmar);
        }
        let larga = "Barrio Guamilito, Avenida Circunvalación, San Pedro Sula, Cortés, Honduras";
        e.actualizar(Mensaje::GuardarIglesia(Iglesia { nombre: "Iglesia".into(), ciudad: larga.into() }));
        let aviso = e.aviso.clone().unwrap_or_default();
        assert!(aviso.contains('…'), "una ciudad que no entra se guarda sin avisar: «{aviso}»");
    }

    fn diapositiva(e: &Estado) -> crate::maqueta::Diapositiva {
        match e.visible() {
            Some(Cuadro::Diapositiva(d)) => d.clone(),
            otro => panic!("se esperaba un versículo: {otro:?}"),
        }
    }

    /// Lo que está en vivo conserva el nombre de la Biblia
    /// de la que salió, aunque después se cambie de Biblia y se toque la letra.
    #[test]
    fn cambiar_biblia_no_cambia_el_nombre_de_lo_que_esta_en_vivo() {
        let otra = Arc::new(Biblia::leer_texto("#nombre: Otra\nJuan 3:16\tOtro texto.").expect("otra"));
        for teclas in [[Mensaje::Letra(1), Mensaje::Letra(-1)], [Mensaje::Escape, Mensaje::Escape]] {
            let mut e = nuevo();
            e.actualizar(Mensaje::Presentar);
            e.actualizar(Mensaje::Escribir("jn316".into()));
            e.actualizar(Mensaje::Enter);
            e.actualizar(Mensaje::Escribir(String::new()));
            e.actualizar(Mensaje::BibliaLeida(Ok(otra.clone())));
            for t in teclas {
                e.actualizar(t);
            }
            let d = diapositiva(&e);
            assert_eq!(d.biblia[0].texto, "Reina-Valera 1909");
            assert!(d.texto().starts_with("Porque de tal manera"));
        }
    }

    /// Ronda 3: cambiar la letra en un versículo de varias pantallas sigue en
    /// el mismo lugar del texto, no salta a otras palabras.
    #[test]
    fn letra_en_un_versiculo_partido_sigue_en_el_mismo_lugar() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Pantallas(Pantallas {
            lista: vec![
                Pantalla { id: 1, x: 0, y: 0, ancho: 1366, alto: 768, escala: 1.0 },
                Pantalla { id: 2, x: 1366, y: 0, ancho: 1024, alto: 768, escala: 1.0 },
            ],
            duplicadas: false,
            panel: Some(1),
        }));
        e.actualizar(Mensaje::Presentar);
        for _ in 0..8 {
            e.actualizar(Mensaje::Letra(1));
        }
        e.actualizar(Mensaje::Escribir("est 8 9".into()));
        e.actualizar(Mensaje::Enter);
        e.actualizar(Mensaje::Siguiente);
        e.actualizar(Mensaje::Siguiente);
        let antes = diapositiva(&e).texto();
        let comienzo: Vec<&str> = antes.split_whitespace().take(3).collect();
        e.actualizar(Mensaje::Letra(-1));
        let despues = diapositiva(&e).texto();
        assert!(despues.contains(&comienzo.join(" ")), "antes: «{antes}»\ndespués: «{despues}»");
    }

    /// Ronda 12: en una Biblia parcial con huecos, siguiente y anterior saltan
    /// al versículo que hay (antes se quedaban quietos sin decir nada).
    #[test]
    fn biblia_parcial_siguiente_y_anterior_saltan_los_huecos() {
        let b = Biblia::leer_texto(
            "#nombre: Parcial\nJuan 3:16\tUno.\nJuan 3:17\tDos.\nJuan 3:19\tTres.\nJuan 5:2\tCuatro.\nJuan 5:3\tCinco.\n",
        )
        .expect("parcial");
        let mut e = Estado::new(Arc::new(b));
        e.actualizar(Mensaje::Pantallas(dos_pantallas()));
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn 3:17".into()));
        e.actualizar(Mensaje::Enter);
        let lugar = |e: &Estado| e.vivo().map(|v| (v.pasaje.capitulo, v.versiculo));
        assert_eq!(lugar(&e), Some((3, 17)));
        e.actualizar(Mensaje::Siguiente);
        assert_eq!(lugar(&e), Some((3, 19)));
        e.actualizar(Mensaje::Siguiente);
        assert_eq!(lugar(&e), Some((5, 2)), "el capítulo 4 no está y el 5 empieza en el 2");
        e.actualizar(Mensaje::Anterior);
        assert_eq!(lugar(&e), Some((3, 19)));
        e.actualizar(Mensaje::Anterior);
        assert_eq!(lugar(&e), Some((3, 17)));
    }

    /// Ronda 12: bajar y subir la letra varias veces vuelve exactamente a lo
    /// que se veía; el lugar no se corre hacia atrás con cada cambio.
    #[test]
    fn letra_sube_y_baja_y_vuelve_al_mismo_texto() {
        let armar = |siguientes: usize| {
            let mut e = nuevo();
            e.actualizar(Mensaje::Pantallas(Pantallas {
                lista: vec![
                    Pantalla { id: 1, x: 0, y: 0, ancho: 1366, alto: 768, escala: 1.0 },
                    Pantalla { id: 2, x: 1366, y: 0, ancho: 1024, alto: 768, escala: 1.0 },
                ],
                duplicadas: false,
                panel: Some(1),
            }));
            e.actualizar(Mensaje::Presentar);
            for _ in 0..8 {
                e.actualizar(Mensaje::Letra(1));
            }
            e.actualizar(Mensaje::Escribir("est 8 9".into()));
            e.actualizar(Mensaje::Enter);
            for _ in 0..siguientes {
                e.actualizar(Mensaje::Siguiente);
            }
            e
        };
        // La última parte de Ester 8:9, tenga las que tenga.
        let ultima = (0..10).take_while(|&n| armar(n).vivo().is_some_and(|v| v.versiculo == 9)).last().unwrap_or(0);
        assert!(ultima >= 2, "Ester 8:9 tiene que ocupar tres pantallas o más");
        let mut e = armar(ultima);
        let antes = diapositiva(&e).texto();
        for pasos in [1, 2, 3] {
            for _ in 0..pasos {
                e.actualizar(Mensaje::Letra(-1));
            }
            for _ in 0..pasos {
                e.actualizar(Mensaje::Letra(1));
            }
            assert_eq!(diapositiva(&e).texto(), antes, "después de bajar y subir {pasos} pasos");
        }
    }

    /// Ronda 3: la ciudad de la portada se acorta para que entre en una línea
    /// sin llegar a la séptima columna, y solo con letras que la fuente tiene
    /// (desde la ronda 8 las otras se rechazan al guardar, con un aviso).
    #[test]
    fn portada_ciudad_larga_entra_en_la_pantalla() {
        let mut e = con_iglesia();
        e.actualizar(Mensaje::Pantallas(Pantallas {
            lista: vec![
                Pantalla { id: 1, x: 0, y: 0, ancho: 1366, alto: 768, escala: 1.0 },
                Pantalla { id: 2, x: 1366, y: 0, ancho: 800, alto: 600, escala: 1.0 },
            ],
            duplicadas: false,
            panel: Some(1),
        }));
        // Las letras que la fuente no tiene no llegan al proyector: se rechazan
        // con un aviso que las nombra (ronda 8), y se guarda sin ellas.
        e.actualizar(Mensaje::GuardarIglesia(Iglesia {
            nombre: "Iglesia Central 聖經".into(),
            ciudad: "Ciudad Autónoma de Buenos Aires, República Argentina, Sudamérica 😀".into(),
        }));
        assert!(e.aviso.as_deref().is_some_and(|a| a.contains('聖')), "{:?}", e.aviso);
        e.actualizar(Mensaje::GuardarIglesia(Iglesia {
            nombre: "Iglesia Central".into(),
            ciudad: "Ciudad Autónoma de Buenos Aires, República Argentina, Sudamérica".into(),
        }));
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Portada);
        let Some(Cuadro::Portada(i)) = e.visible() else { panic!("sin portada") };
        let i = i.clone();
        assert!(!i.nombre.contains('聖') && !i.ciudad.contains('😀'), "{i:?}");
        let ancho =
            crate::maqueta::Medidor::default().ancho(&i.ciudad, 600.0 * 0.04, crate::maqueta::fuentes::PANEL, 400);
        assert!(ancho <= 800.0 * 5.2 / 7.0, "la ciudad mide {ancho} px: «{}»", i.ciudad);
        assert!(i.ciudad.ends_with('…'));
    }

    #[test]
    fn la_pagina_arranca_en_juan_3() {
        let e = nuevo();
        assert_eq!(e.capitulo, Some((42, 3)));
        assert_eq!(e.capitulo_visible().map(|(t, _)| t), Some("Juan 3".to_owned()));
    }

    #[test]
    fn las_flechas_cambian_de_capitulo_y_de_libro() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Capitulo(1));
        assert_eq!(e.capitulo, Some((42, 4)));
        e.capitulo = Some((42, 21));
        e.actualizar(Mensaje::Capitulo(1));
        assert_eq!(e.capitulo, Some((43, 1)), "después de Juan 21 viene Hechos 1");
        e.actualizar(Mensaje::Capitulo(-1));
        assert_eq!(e.capitulo, Some((42, 21)));
        e.capitulo = Some((0, 1));
        e.actualizar(Mensaje::Capitulo(-1));
        assert_eq!(e.capitulo, Some((0, 1)), "antes de Génesis 1 no hay nada");
        e.capitulo = Some((65, 22));
        e.actualizar(Mensaje::Capitulo(1));
        assert_eq!(e.capitulo, Some((65, 22)));
    }

    #[test]
    fn la_lamina_sigue_igual_dentro_del_capitulo() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Presentar);
        e.actualizar(Mensaje::Escribir("jn316".into()));
        e.actualizar(Mensaje::Enter);
        let antes = e.visible().and_then(|c| lamina_de(c, e.fondo)).map(|l| l.id);
        e.actualizar(Mensaje::Siguiente);
        let despues = e.visible().and_then(|c| lamina_de(c, e.fondo)).map(|l| l.id);
        assert_eq!(antes, Some("cruz"));
        assert_eq!(antes, despues);
        e.actualizar(Mensaje::Escribir("mt1427".into()));
        e.actualizar(Mensaje::Enter);
        assert_eq!(e.visible().and_then(|c| lamina_de(c, e.fondo)).map(|l| l.id), Some("sobre-el-mar"));
        assert_eq!(e.visible().and_then(|c| lamina_de(c, Fondo::Oscuro)), None);
    }

    #[test]
    fn recuerda_el_capitulo_el_fondo_y_la_letra() {
        let mut e = nuevo();
        e.actualizar(Mensaje::Escribir("sal 23 1".into()));
        e.actualizar(Mensaje::Fondo);
        e.actualizar(Mensaje::Letra(1));
        let p = e.preferencias();
        assert_eq!((p.capitulo, p.fondo, p.tamano), ((18, 23), Fondo::Oscuro, 1));
        let mut otro = nuevo();
        otro.aplicar(&p);
        assert_eq!((otro.capitulo, otro.fondo, otro.tamano), (Some((18, 23)), Fondo::Oscuro, 1));
    }

    #[test]
    fn un_capitulo_que_no_existe_no_se_aplica() {
        let mut e = nuevo();
        e.aplicar(&crate::preferencias::Preferencias { capitulo: (42, 99), ..Default::default() });
        assert_eq!(e.capitulo, Some((JUAN, 3)));
        e.aplicar(&crate::preferencias::Preferencias { capitulo: (70, 1), ..Default::default() });
        assert_eq!(e.capitulo, Some((JUAN, 3)));
    }

    #[test]
    fn novedades_solo_sin_presentar_y_si_el_operador_quiere() {
        let mut e = nuevo();
        assert_eq!(e.actualizar(Mensaje::BuscarNovedades), vec![Efecto::BuscarNovedades]);
        e.actualizar(Mensaje::Novedad(Some("0.3.0".into())));
        assert_eq!(e.aviso_novedad(), Some("0.3.0"));
        // Presentando no se ve, no se busca y no se instala.
        e.actualizar(Mensaje::Presentar);
        assert_eq!(e.aviso_novedad(), None);
        assert!(e.actualizar(Mensaje::BuscarNovedades).is_empty());
        assert!(e.actualizar(Mensaje::Actualizar).is_empty());
        e.actualizar(Mensaje::Presentar);
        assert_eq!(e.aviso_novedad(), Some("0.3.0"));
        assert_eq!(e.actualizar(Mensaje::Actualizar), vec![Efecto::Actualizar("0.3.0".into())]);
        // Apagado en Ajustes: nada.
        e.buscar_novedades = false;
        assert_eq!(e.aviso_novedad(), None);
        assert!(e.actualizar(Mensaje::BuscarNovedades).is_empty());
        assert!(e.actualizar(Mensaje::Actualizar).is_empty());
        // Sin internet (o sin versión nueva) no aparece nada.
        let mut e = nuevo();
        e.actualizar(Mensaje::Novedad(None));
        assert_eq!(e.aviso_novedad(), None);
        assert!(e.actualizar(Mensaje::Actualizar).is_empty());
    }
}
