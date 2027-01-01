//! La mesa del operador: qué está listo, qué dice el programa y qué se manda.
//!
//! La promesa (`docs/adr/0002-nada-sale-por-error.md`): lo que ve la iglesia
//! cambia solo con [`Accion::Enter`], [`Accion::Mandar`], avanzar, retroceder,
//! negro y volver. Buscar, hacer clic, armar el programa y elegir el fondo
//! preparan. El [`Estado`] mide y arma lo que se proyecta; acá se decide cuándo.
//!
//! Con proyector, la proyección está abierta desde el principio y en negro.
//! El negro se saca solo a propósito: con «Volver» o mandando algo.

use crate::cancion::{self, Cancion, Falla};
use crate::cita::{self, Lectura, Pasaje};
use crate::estado::{Cuadro, Estado, Fondo, Iglesia, Mensaje, Pantallas, Propio};
use crate::himnario::Himnario;
use crate::maqueta::{Apariencia, Diapositiva};
use crate::plantilla::Plantilla;
use crate::programa::{Clase, Cosa, Hasta, MAX_AVISO, Medio, Programa};
use crate::textos::{t, tf};
use crate::{Biblia, preferencias::Preferencias};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::sync::Arc;

mod buscador;
mod cantar;
mod lejos;
mod medios;
mod pegar;

pub use buscador::Hallado;
pub use medios::{Musica, Rodando};

/// Un segundo Enter que llega antes de esto después de elegir algo, o de guardar
/// un cuadro, no manda: son los nervios, no una decisión.
pub const MS_ENTER_REPETIDO: u64 = 500;
/// Lo que se espera antes de aceptar un Enter cuando la voz cambió lo listo.
const MS_PARA_MIRAR: u64 = 600;
/// Lo que puede durar una frase dicha de corrido.
const MS_MISMA_FRASE: u64 = 15_000;
/// Un aviso de que algo salió bien se va solo. Un problema se queda hasta que
/// se haga otra cosa.
const MS_AVISO: u64 = 9_000;
const MAX_CONSULTA: usize = 120;
const MAX_HISTORIA: usize = 50;
const MAX_MOSTRADOS: usize = 40;

/// Algo de la lista de encontrados: cuál lista se veía (`Mesa::lista`) y en qué
/// lugar. El lugar solo no alcanza: la lista cambia con cada letra.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
pub struct Tocado(pub u64, pub usize);

/// Lo que hizo el operador. Es lo único que una página puede pedir.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(tag = "tipo", rename_all = "camelCase", rename_all_fields = "camelCase")
)]
pub enum Accion {
    Escribir {
        texto: String,
    },
    /// Elige otro de los encontrados.
    Marcar {
        paso: i8,
    },
    /// Con algo encontrado lo deja listo; con algo listo lo manda.
    Enter,
    /// El botón blanco: manda lo que está listo.
    Mandar,
    ElegirHallado {
        cual: Tocado,
    },
    /// Ahora: lo escrito, lo marcado o ese encontrado sale sin mirarlo antes.
    Ya {
        cual: Option<Tocado>,
    },

    /// Lo que sigue (+1) o lo de antes (-1) de lo que está en vivo.
    Paso {
        paso: i8,
    },
    /// Negro. Repetido, sigue en negro.
    Apagar,
    /// Muestra otra vez lo que había antes del negro.
    Volver,
    Escape,
    /// F5: abre o cierra la proyección.
    Presentar,
    Confirmar,
    Cancelar,
    Cerrar,
    Extender,
    ElegirPantalla {
        id: u32,
    },

    TocarFila {
        id: u32,
    },
    /// Enter sobre una fila la deja listo; el segundo del doble Enter no la manda.
    EnterEnFila {
        id: u32,
    },
    /// Deja listo lo que sigue del programa.
    DelPrograma {
        paso: i8,
    },
    /// Lo listo empieza en otra estrofa o versículo.
    Empezar {
        paso: i8,
    },
    Clic {
        versiculo: u16,
        extender: bool,
    },
    TocarEstrofa {
        estrofa: usize,
    },
    PrepararPortada,
    PrepararCancion {
        titulo: String,
        estrofa: usize,
    },
    PrepararHimno {
        numero: u16,
    },
    PrepararMostrado {
        cual: usize,
    },
    /// Deja listo lo que se mostró antes; otra vez, uno más atrás.
    LoDeAntes,

    /// «Versículo, himno o canción» del menú de una sección: se busca, y lo
    /// próximo que se agregue va ahí.
    ComoAgregar {
        seccion: usize,
    },
    /// Lo listo (o lo marcado) va al programa.
    Agregar {
        seccion: Option<usize>,
    },
    AgregarHallado {
        cual: Tocado,
        seccion: Option<usize>,
    },
    AgregarAviso {
        seccion: usize,
        titulo: String,
        texto: String,
    },
    AgregarCuenta {
        seccion: usize,
        titulo: String,
        minutos: Option<u16>,
        hora: Option<u16>,
    },
    AgregarPortada {
        seccion: usize,
    },
    /// Oración, sermón, ofrenda: se anota y se marca al pasar, nunca se manda.
    AgregarMomento {
        seccion: usize,
        nombre: String,
        quien: String,
        minutos: Option<u16>,
    },
    /// Una fila del programa (o lo que está listo) se lee por turnos, o deja de.
    PorTurnos {
        id: Option<u32>,
    },
    /// Lo próximo que se agregue va en lugar de ese momento («Himno por elegir»).
    LlenarMomento {
        id: u32,
    },
    /// Cambia el texto de una bienvenida, un anuncio o una cuenta del programa.
    Corregir {
        id: u32,
        titulo: String,
        texto: String,
        minutos: Option<u16>,
        hora: Option<u16>,
    },
    PegarCitas {
        texto: String,
        seccion: Option<usize>,
    },
    Quitar {
        id: u32,
    },
    Mover {
        id: u32,
        seccion: usize,
        antes_de: Option<u32>,
    },
    Correr {
        id: u32,
        paso: i8,
    },
    Deshacer,
    /// Vuelve a hacer lo que se deshizo, si no hubo otro cambio.
    Rehacer,
    VaciarPrograma,
    /// Un programa ya armado para empezar. Si el que hay tiene algo, pregunta.
    UsarPlantilla {
        cual: Plantilla,
    },
    NombrarSeccion {
        seccion: usize,
        nombre: String,
        hora: String,
    },
    AgregarSeccion {
        nombre: String,
    },
    QuitarSeccion {
        seccion: usize,
    },
    MoverSeccion {
        seccion: usize,
        paso: i8,
    },

    Capitulo {
        paso: i8,
    },
    /// F7: de la Biblia a las canciones y al revés.
    VerCanciones,
    /// Las pestañas de arriba. No tocan lo que está listo ni lo que se ve.
    Ver {
        que: Hoja,
    },
    /// Un capítulo elegido con el mouse, para leerlo.
    AbrirCapitulo {
        libro: usize,
        capitulo: u16,
    },
    AbrirCancion {
        titulo: String,
    },
    GuardarCancion {
        antes: Option<String>,
        titulo: String,
        autor: String,
        letra: String,
        pie: bool,
    },
    BorrarCancion {
        titulo: String,
    },
    /// Qué formulario está abierto: Enter y Esc son suyos. El 0 es ninguno.
    Formulario {
        cual: u32,
    },

    /// Ctrl T: el fondo siguiente para lo próximo que se mande.
    OtroFondo,
    ElegirFondo {
        fondo: String,
    },
    Letra {
        paso: i8,
    },
    Doble,
    Intercambiar,
    QuitarSegunda,
    /// Marca en vivo la frase escrita. Sin nada escrito, saca la marca.
    MarcarFrase,
    Resaltar {
        desde: usize,
        hasta: usize,
    },
    QuitarMarca,

    Pausa,
    Ir {
        segundos: f64,
    },
    Volumen {
        volumen: u8,
    },
    PausaMusica,
    IrMusica {
        segundos: f64,
    },
    PararMusica,
    VolumenMusica {
        volumen: u8,
    },
    /// La música de un himno, para cantarlo mientras se pasan las estrofas.
    MusicaDeHimno {
        numero: u16,
    },
    /// Su video, si la iglesia lo tiene.
    VideoDeHimno {
        numero: u16,
    },
    /// Los himnos salen con su música, o solo la letra.
    ConMusica {
        si: bool,
    },
    /// La letra pasa de estrofa con la música.
    SeguirMusica {
        si: bool,
    },
}

/// Lo que la app tiene que hacer afuera de la mesa.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pedido {
    Salir,
    ExtenderPantallas,
    /// Falta el nombre de la iglesia: hay que abrir Ajustes.
    AbrirAjustes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(rename_all = "camelCase"))]
pub enum Pregunta {
    Terminar,
    Cerrar,
    Duplicadas,
    /// El programa que hay se cambia por una plantilla.
    Plantilla,
}

/// Lo que saldría con Enter, o lo último que salió.
#[derive(Clone, Debug, PartialEq)]
pub struct Listo {
    pub cosa: Cosa,
    /// La estrofa o la página en que empieza.
    pub i: usize,
    /// Su lugar en el programa, si salió de ahí.
    pub fila: Option<u32>,
}

impl Listo {
    fn de(cosa: Cosa) -> Self {
        Self { cosa, i: 0, fila: None }
    }
}

/// Las pestañas del panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "camelCase"))]
pub enum Hoja {
    Inicio,
    /// El capítulo por donde iba.
    Biblia,
    /// Todos los libros, para elegir uno.
    Libros,
    Himnos,
    Canciones,
}

/// Qué se lee en el medio del panel.
#[derive(Clone, Debug, PartialEq)]
pub enum Pagina {
    /// Nadie buscó nada todavía.
    Inicio,
    Capitulo(usize, u16),
    Libros,
    Himnos,
    Canciones,
    /// La letra de una canción o de un himno, o lo que haya que mirar.
    Cosa(Cosa),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Aviso {
    pub texto: String,
    /// El botón «Deshacer» vuelve atrás esto mismo.
    pub deshace: bool,
    /// Algo no se pudo: va en ámbar.
    pub problema: bool,
}

/// Cómo estaba el programa antes de un cambio.
struct Previo {
    programa: Programa,
    /// Cuál era ([`Mesa::cual_programa`]).
    cual: u64,
    /// Por dónde iba, y por dónde quedó yendo con el cambio.
    ultimo: Option<u32>,
    quedo: Option<u32>,
}

/// Lo que ve la iglesia en este momento.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Visible<'a> {
    /// No hay ventana de proyección.
    Nada,
    Negro,
    Texto(&'a Cuadro),
    /// Un video, una imagen, un PDF o la cuenta regresiva.
    Medio(&'a Rodando),
}

/// Cuántas veces cambió cada cosa que se guarda: la app compara y escribe.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cambios {
    pub programa: u64,
    pub canciones: u64,
    /// Los tiempos de las estrofas de la música de la iglesia.
    pub aprendidos: u64,
}

pub struct Mesa {
    /// Mide, arma y sabe qué pantalla hay. No se busca ni se prepara con él.
    e: Estado,
    pub programa: Programa,
    /// Cuál es: abrir otro, una plantilla o vaciarlo es empezar otro, y
    /// deshacer eso es volver al de antes.
    cual: u64,
    /// El último número que se dio.
    programas: u64,
    historia: Vec<Previo>,
    /// Lo que se deshizo. Un cambio nuevo lo olvida.
    deshecho: Vec<Previo>,
    pub himnario: Himnario,
    /// Los videos, audios e imágenes que se encuentran al buscar.
    pub biblioteca: Vec<Medio>,

    consulta: String,
    lectura: Lectura,
    hallados: Vec<Hallado>,
    /// Cuál de todas las listas de encontrados es esa.
    lista: u64,
    /// Las últimas: la pantalla puede estar mostrando una de ellas.
    anteriores: VecDeque<(u64, Vec<Hallado>)>,
    marcado: usize,
    /// Lo escrito nombra una sola cosa: `jn316`, `h331`. Queda lista sola.
    exacta: bool,
    listo: Option<Listo>,
    /// Lo listo y la página antes de empezar a escribir: borrar los trae de vuelta.
    antes: Option<(Option<Listo>, Pagina)>,
    pagina: Pagina,
    /// El último capítulo mirado, para volver de las canciones y para guardarlo.
    capitulo: (usize, u16),
    ancla: Option<u16>,

    vivo: Option<Listo>,
    rodando: Option<Rodando>,
    pub musica: Option<Musica>,
    pub volumen: u8,
    pub volumen_musica: u8,
    /// Mandar un himno hace sonar su música.
    pub con_musica: bool,
    aprendidos: BTreeMap<String, Vec<f64>>,
    envios: u64,
    /// Cuántas páginas tiene cada PDF ya abierto.
    paginas_de: HashMap<String, usize>,
    /// Los archivos que hoy no están donde estaban.
    faltan: HashSet<String>,
    /// La sección elegida para lo próximo que se agregue.
    agregar_en: Option<usize>,
    /// El momento que deja su lugar a lo próximo que se agregue.
    en_lugar_de: Option<u32>,
    /// La última fila agregada: lo mismo otra vez, enseguida, no se repite.
    agregada: Option<u32>,
    /// Los que el motor de video no pudo abrir.
    rotos: HashSet<String>,
    /// Por dónde va el programa: lo último suyo que salió.
    ultimo: Option<u32>,
    mostrados: Vec<Listo>,

    /// El fondo de lo próximo que se mande.
    fondo: Fondo,
    aviso: Option<Aviso>,
    /// El que está a la vista, y desde cuándo.
    aviso_visto: Option<(Aviso, u64)>,
    pregunta: Option<Pregunta>,
    /// La plantilla por la que se pregunta.
    plantilla: Option<Plantilla>,
    /// El número que le puso el panel, o 0. Con el número, una respuesta vieja
    /// no se confunde con la del que se abrió después.
    formulario: u32,
    /// Cuándo se guardó el último cuadro o se contestó la última pregunta.
    cerrado_en: Option<u64>,
    /// El operador cerró la proyección: no se abre sola.
    suelta: bool,
    novedad: Option<String>,

    ahora: u64,
    /// Cuándo fue la última medianoche, en el reloj de `ahora`.
    medianoche: i64,
    elegido_en: Option<u64>,
    por_voz: Option<u64>,
    hablando_de: Option<(usize, u16)>,
    ultimo_oido: Option<(Pasaje, u64)>,
    cambios: Cambios,
}

impl Mesa {
    pub fn new(estado: Estado) -> Self {
        let capitulo = estado.capitulo.unwrap_or((crate::estado::JUAN, 3));
        Self {
            fondo: estado.fondo,
            e: estado,
            programa: Programa::default(),
            cual: 0,
            programas: 0,
            historia: Vec::new(),
            deshecho: Vec::new(),
            himnario: Himnario::default(),
            biblioteca: Vec::new(),
            consulta: String::new(),
            lectura: Lectura::Vacia,
            hallados: Vec::new(),
            lista: 0,
            anteriores: VecDeque::new(),
            marcado: 0,
            exacta: false,
            listo: None,
            antes: None,
            pagina: Pagina::Inicio,
            capitulo,
            ancla: None,
            vivo: None,
            rodando: None,
            musica: None,
            volumen: 100,
            volumen_musica: 60,
            con_musica: true,
            aprendidos: BTreeMap::new(),
            envios: 0,
            paginas_de: HashMap::new(),
            faltan: HashSet::new(),
            agregar_en: None,
            en_lugar_de: None,
            agregada: None,
            rotos: HashSet::new(),
            ultimo: None,
            mostrados: Vec::new(),
            aviso: None,
            aviso_visto: None,
            pregunta: None,
            plantilla: None,
            formulario: 0,
            cerrado_en: None,
            suelta: false,
            novedad: None,
            ahora: 0,
            medianoche: 0,
            elegido_en: None,
            por_voz: None,
            hablando_de: None,
            ultimo_oido: None,
            cambios: Cambios::default(),
        }
    }

    // ---- Lo que se puede mirar ----

    pub fn estado(&self) -> &Estado {
        &self.e
    }

    pub fn consulta(&self) -> &str {
        &self.consulta
    }

    pub fn hallados(&self) -> &[Hallado] {
        &self.hallados
    }

    /// El número de la lista de encontrados, para decir cuál se tocó.
    pub fn lista(&self) -> u64 {
        self.lista
    }

    pub fn marcado(&self) -> usize {
        self.marcado
    }

    pub fn exacta(&self) -> bool {
        self.exacta
    }

    /// Por qué no se entiende lo escrito, si no hay nada que ofrecer.
    pub fn problema(&self) -> Option<&str> {
        match &self.lectura {
            // Recién abierta, todavía se está leyendo: no le falta ningún libro.
            Lectura::Problema(_) if self.e.biblia.esta_vacia() => Some(t("biblia.cargando")),
            Lectura::Problema(p) if self.hallados.is_empty() && !self.exacta => Some(p),
            _ => None,
        }
    }

    pub fn listo(&self) -> Option<&Listo> {
        self.listo.as_ref()
    }

    /// Lo último que se mandó, si sigue puesto (aunque esté en negro).
    pub fn vivo(&self) -> Option<&Listo> {
        self.vivo.as_ref().filter(|_| self.e.presentando())
    }

    pub fn rodando(&self) -> Option<&Rodando> {
        self.rodando.as_ref()
    }

    pub fn pagina(&self) -> &Pagina {
        &self.pagina
    }

    pub fn capitulo(&self) -> (usize, u16) {
        self.capitulo
    }

    /// Si «Siguiente» (o «Anterior») tiene a dónde ir.
    pub fn hay_mas(&self, adelante: bool) -> bool {
        if self.e.negro() || self.vivo().is_none() {
            return false;
        }
        match &self.rodando {
            Some(r) if adelante => r.pagina + 1 < self.paginas_de(r.ruta()).unwrap_or(1),
            Some(r) => r.pagina > 0,
            None => self.e.hay_mas(adelante),
        }
    }

    /// Los archivos del programa que hoy no están. Dice si cambió algo.
    pub fn poner_faltan(&mut self, faltan: HashSet<String>) -> bool {
        let otros = self.faltan != faltan;
        self.faltan = faltan;
        // «Listo» quiere decir que se puede mandar.
        if let Some(f) = self.listo.as_ref().and_then(|l| self.falta(&l.cosa)) {
            self.listo = None;
            self.avisar_problema(f);
        }
        otros
    }

    pub fn no_esta(&self, c: &Cosa) -> bool {
        matches!(c, Cosa::Medio(m) if self.faltan.contains(&m.ruta))
    }

    /// Un archivo que está, pero no se puede abrir. Se dice al elegirlo, y no
    /// recién cuando la iglesia ve el negro.
    pub fn no_abre(&mut self, ruta: &str) {
        let antes = self.no_abren();
        if !self.rotos.insert(ruta.to_owned()) {
            return;
        }
        self.cambios.programa += 1;
        let listo = self.listo.as_ref().and_then(|l| self.dudoso(&l.cosa));
        if let Some(d) = listo {
            return self.avisar_problema(d);
        }
        // Con un formulario abierto se leería como un error de lo que se escribe.
        if let Some(todos) = self.no_abren().filter(|t| self.formulario == 0 && antes.as_ref() != Some(t)) {
            match (&mut self.aviso, antes) {
                (Some(a), Some(antes)) if a.texto.contains(&antes) => a.texto = a.texto.replace(&antes, &todos),
                _ => self.sumar_problema(&todos),
            }
        }
    }

    /// Los del programa que no abren, y qué hacer.
    fn no_abren(&self) -> Option<String> {
        let m = self.programa.filas().filter_map(|f| match &f.cosa {
            Cosa::Medio(m) if self.rotos.contains(&m.ruta) => Some(m),
            _ => None,
        });
        no_se_abre(&m.collect::<Vec<_>>())
    }

    /// Parecía dañado y es que se sacó: cuando vuelva, se puede.
    pub fn no_estaba(&mut self, m: &Medio) {
        self.cambios.programa += u64::from(self.rotos.remove(&m.ruta));
        // Solo si todavía dice lo otro: no tapa un aviso más nuevo.
        if self.aviso.as_ref().is_some_and(|a| Some(&a.texto) == no_se_abre(&[m]).as_ref()) {
            self.avisar_problema(tf("medio.no_esta", &[&m.titulo, &m.ruta]));
        }
    }

    pub fn esta_roto(&self, c: &Cosa) -> bool {
        matches!(c, Cosa::Medio(m) if self.rotos.contains(&m.ruta))
    }

    /// Cómo se nombra en el panel: los libros, en el idioma de la Biblia.
    fn titulo(&self, c: &Cosa) -> String {
        c.titulo_en(self.e.biblia.idioma())
    }

    fn dudoso(&self, c: &Cosa) -> Option<String> {
        let Cosa::Medio(m) = c else { return None };
        no_se_abre(&[m]).filter(|_| self.esta_roto(c))
    }

    pub fn ultimo(&self) -> Option<u32> {
        self.ultimo
    }

    /// Por qué lugar del programa va, contando todas las filas.
    pub fn lugar_del_ultimo(&self) -> Option<usize> {
        self.ultimo.and_then(|u| self.programa.filas().position(|f| f.id == u))
    }

    /// Qué programa es el que está abierto. Los cambios al mismo no lo cambian.
    pub fn cual_programa(&self) -> u64 {
        self.cual
    }

    /// El momento por el que va el culto, si el programa va por uno.
    pub fn momento(&self) -> Option<&crate::programa::Fila> {
        self.programa.fila(self.ultimo?).filter(|f| f.cosa.es_momento())
    }

    pub fn mostrados(&self) -> &[Listo] {
        &self.mostrados
    }

    pub fn aviso(&self) -> Option<&Aviso> {
        self.aviso.as_ref()
    }

    pub fn pregunta(&self) -> Option<Pregunta> {
        self.pregunta
    }

    pub fn fondo(&self) -> Fondo {
        self.fondo
    }

    pub fn ahora(&self) -> u64 {
        self.ahora
    }

    pub fn por_voz(&self) -> bool {
        self.por_voz.is_some()
    }

    pub fn cambios(&self) -> Cambios {
        self.cambios
    }

    pub fn se_puede_deshacer(&self) -> bool {
        !self.historia.is_empty()
    }

    pub fn negro(&self) -> bool {
        self.e.negro()
    }

    /// La iglesia está viendo algo que se mandó.
    pub fn al_aire(&self) -> bool {
        matches!(self.visible(), Visible::Texto(_) | Visible::Medio(_))
    }

    /// Lo que ve la iglesia. Ante la duda, negro.
    pub fn visible(&self) -> Visible<'_> {
        if self.e.destino().is_none() {
            return Visible::Nada;
        }
        if self.e.negro() {
            return Visible::Negro;
        }
        match (&self.rodando, self.e.visible()) {
            (Some(r), _) => Visible::Medio(r),
            (None, Some(c)) if *c != Cuadro::Negro => Visible::Texto(c),
            _ => Visible::Negro,
        }
    }

    /// La versión nueva que se ofrece. Nunca con algo puesto en el proyector.
    pub fn novedad(&self) -> Option<&str> {
        self.novedad.as_deref().filter(|_| self.e.buscar_novedades && self.se_puede_instalar())
    }

    pub fn se_puede_instalar(&self) -> bool {
        self.vivo().is_none() && self.musica.is_none() && self.formulario == 0
    }

    /// Cómo se vería lo listo, con el fondo elegido.
    pub fn vista_de(&mut self, l: &Listo) -> Option<Diapositiva> {
        match &l.cosa {
            Cosa::Pasaje(p) => self.e.como_pasaje(*p, self.fondo),
            c => {
                let c = self.letra_de(c)?;
                self.e.como_canto(&c, l.i, self.fondo)
            }
        }
    }

    /// El nombre de la iglesia medido para la portada de este proyector.
    pub fn portada(&mut self, nombre: &str, fondo: Fondo, con_logo: bool) -> crate::maqueta::Portada {
        let (w, h) = self.e.resolucion();
        self.e.medidor().portada(nombre, w, h, fondo.lamina(), con_logo)
    }

    /// Marca en vivo de la palabra que está en un punto a la que está en otro
    /// (de 0 a 1 en cada sentido). Fuera del texto no marca nada.
    pub fn resaltar_en(&mut self, desde: (f32, f32), hasta: (f32, f32)) {
        if self.e.negro() {
            return;
        }
        let palabras = [desde, hasta].map(|(x, y)| self.e.palabra_en(x, y));
        if let [Some(a), Some(b)] = palabras {
            self.hacer(Accion::Resaltar { desde: a.min(b), hasta: a.max(b) });
        }
    }

    /// Juan 3:16 con el fondo y la letra elegidos: la muestra de Ajustes.
    pub fn muestra(&mut self) -> Option<Diapositiva> {
        self.e.como_pasaje(Pasaje::versiculo(crate::estado::JUAN, 3, 16), self.fondo)
    }

    /// La letra de una canción, un himno o un anuncio.
    pub fn letra_de(&self, c: &Cosa) -> Option<Arc<Cancion>> {
        match c {
            Cosa::Canto(t) => self.e.cancion(t).cloned(),
            Cosa::Himno { numero, .. } => self.himnario.himno(*numero)?.letra.clone(),
            Cosa::Aviso { titulo, texto } => Cancion::new(titulo, "", texto, false).ok().map(Arc::new),
            _ => None,
        }
    }

    /// Qué estrofa se ve de esta letra, si es la que está en vivo.
    pub fn estrofa_en_vivo(&self, c: &Cancion) -> Option<usize> {
        self.e.estrofa_en_vivo(c)
    }

    /// Devuelve el medidor, para reusar sus mediciones en otra mesa.
    pub fn soltar_medidor(self) -> crate::maqueta::Medidor {
        self.e.soltar_medidor()
    }

    pub fn preferencias(&self) -> Preferencias {
        Preferencias { capitulo: self.capitulo, fondo: self.fondo, ..self.e.preferencias() }
    }

    // ---- Lo que llega solo: nada de esto muestra algo ----

    pub fn tic(&mut self, ahora: u64) {
        self.ahora = self.ahora.max(ahora);
        self.e.actualizar(Mensaje::Tic(self.ahora));
        match (&self.aviso, &mut self.aviso_visto) {
            (Some(a), Some((visto, desde))) if visto == a => {
                if !a.problema && self.ahora > *desde + MS_AVISO {
                    self.aviso = None;
                }
            }
            (a, visto) => *visto = a.clone().map(|a| (a, self.ahora)),
        }
    }

    pub fn poner_medianoche(&mut self, medianoche: i64) {
        let antes = std::mem::replace(&mut self.medianoche, medianoche);
        self.se_corrigio_la_hora(medianoche - antes);
    }

    /// Se conectó, se sacó o cambió una pantalla. Lo que había queda en negro.
    pub fn pantallas(&mut self, p: Pantallas) {
        // Nadie mandó nada todavía: con las pantallas duplicadas no hace falta
        // tapar el panel, y sin proyector no hay nada que cuidar.
        let hay_otra = !p.duplicadas && p.lista.iter().any(|x| Some(x.id) != p.panel);
        if self.vivo().is_none() && !self.e.superpuesta() && !hay_otra {
            self.e.cerrar_sesion();
        }
        let antes = self.e.destino().cloned();
        self.e.actualizar(Mensaje::Pantallas(p));
        if self.pregunta == Some(Pregunta::Duplicadas) && !self.e.pantallas.duplicadas {
            self.pregunta = None;
        }
        self.si_cambio_la_pantalla(antes);
        self.abrir_si_corresponde();
    }

    /// La proyección cambió de lugar o se fue: el video no sigue solo.
    fn si_cambio_la_pantalla(&mut self, antes: Option<crate::estado::Pantalla>) {
        if self.e.destino() != antes.as_ref() {
            self.pausar_por_negro();
        }
    }

    fn abrir_si_corresponde(&mut self) {
        if !self.e.presentando() && !self.suelta && self.e.hay_proyector() {
            self.abrir();
        }
    }

    fn abrir(&mut self) {
        (self.vivo, self.rodando) = (None, None);
        // «Conectá el cable» y «F5 la abre» ya no son ciertos.
        let estorbaba = [t("mandar.cerrada"), t("mandar.sin_proyector")];
        if self.aviso.as_ref().is_some_and(|a| estorbaba.contains(&a.texto.as_str())) {
            self.aviso = None;
        }
        self.suelta = false;
        self.e.abrir_sesion();
    }

    fn terminar(&mut self) {
        (self.vivo, self.rodando, self.pregunta) = (None, None, None);
        self.suelta = true;
        self.e.cerrar_sesion();
    }

    pub fn biblia_leida(&mut self, r: Result<Arc<Biblia>, String>) {
        self.al_estado(Mensaje::BibliaLeida(r));
        self.releer();
    }

    /// Lo que la iglesia pegó de otra versión, ya puesto en la de siempre.
    pub fn renovar_biblia(&mut self, b: Arc<Biblia>) {
        self.e.renovar(b);
        self.releer();
    }

    pub fn segunda_leida(&mut self, r: Result<Arc<Biblia>, String>) {
        self.al_estado(Mensaje::SegundaLeida(r));
    }

    /// La que trae el programa vuelve a ser la primera, si no lo era.
    pub fn volver_a_la_base(&mut self, nombre: &str) {
        if self.e.biblia.nombre != nombre && self.e.segunda.as_ref().is_some_and(|b| b.nombre == nombre) {
            self.al_estado(Mensaje::Intercambiar);
            self.releer();
        }
    }

    /// Con qué Biblias se lee desde ahora, las dos a la vez o solo la primera.
    /// Lo que está en vivo no cambia.
    pub fn leer_con(&mut self, primera: Arc<Biblia>, segunda: Option<Arc<Biblia>>, doble: bool) {
        self.e.doble = doble && segunda.is_some();
        self.e.segunda = segunda;
        self.e.biblia = primera.clone();
        self.e.renovar(primera);
        self.releer();
    }

    /// Canciones leídas del disco o traídas de archivos.
    pub fn sumar_canciones(&mut self, nuevas: Vec<Arc<Cancion>>) {
        self.al_estado(Mensaje::Canciones(nuevas));
        self.cambios.canciones += 1;
        self.releer();
    }

    pub fn poner_himnario(&mut self, h: Himnario) {
        self.himnario = h;
        // Lo listo y lo abierto siguen, con la letra nueva; si ya no está, se sueltan.
        let falta = |c: &Cosa| matches!(c, Cosa::Himno { numero, .. } if self.himnario.himno(*numero).is_none());
        if self.listo.as_ref().is_some_and(|l| falta(&l.cosa)) {
            self.listo = None;
        }
        self.cuidar_pagina();
        self.releer();
    }

    /// Un programa abierto del disco. El que estaba se puede traer de vuelta.
    pub fn abrir_programa(&mut self, p: Programa, aviso: Option<String>) {
        let antes = std::mem::replace(&mut self.programa, p);
        let (cual, ultimo) = (self.cual, self.ultimo.take());
        self.es_otro_programa();
        self.anotar_cambio(Previo { programa: antes, cual, ultimo, quedo: None });
        match aviso {
            Some(a) => self.avisar_que_se_deshace(a),
            None => self.aviso = None,
        }
    }

    fn poner_plantilla(&mut self, x: Plantilla) {
        self.abrir_programa(x.programa(), Some(tf("plantilla.puesta", &[&x.nombre()])));
    }

    /// El programa con que se abre la app. Lo que se agregó mientras se leía
    /// queda después, y deshacerlo no saca lo leído. `iba`: por qué lugar.
    pub fn poner_programa(&mut self, p: Programa, iba: Option<usize>) {
        let todos = || self.historia.iter().chain(&self.deshecho).map(|h| &h.programa).chain([&self.programa]);
        let desde = todos().map(Programa::proximo).max().unwrap_or(1);
        for h in self.historia.iter_mut().chain(&mut self.deshecho) {
            h.programa.poner_antes(&p, desde);
            // Con lo leído adentro, todos son el mismo.
            h.cual = self.cual;
        }
        self.programa.poner_antes(&p, desde);
        let fila = iba.filter(|i| *i < p.len()).and_then(|i| Some(desde + u32::try_from(i).ok()?));
        self.ultimo = self.ultimo.or(fila);
    }

    /// El capítulo de la última vez, que se entiende recién con la Biblia
    /// leída. Nada más cambia: ya puede haber algo en vivo.
    pub fn volver_al_capitulo(&mut self, capitulo: (usize, u16)) {
        self.e.aplicar(&Preferencias { capitulo, ..self.e.preferencias() });
        self.capitulo = self.e.capitulo.unwrap_or(self.capitulo);
    }

    pub fn aplicar(&mut self, p: &Preferencias) {
        self.e.aplicar(p);
        self.fondo = self.e.fondo;
        self.capitulo = self.e.capitulo.unwrap_or(self.capitulo);
    }

    pub fn poner_iglesia(&mut self, i: Option<Iglesia>) {
        self.e.iglesia = i;
    }

    /// Revisa y guarda el nombre y la ciudad. El error queda como aviso.
    pub fn guardar_iglesia(&mut self, i: Iglesia) -> Option<Iglesia> {
        let hay = self.e.actualizar(Mensaje::GuardarIglesia(i));
        self.recoger_aviso(hay.is_empty());
        hay.into_iter().find_map(|x| match x {
            crate::estado::Efecto::GuardarIglesia(i) => Some(i),
            _ => None,
        })
    }

    /// El color o la foto de la iglesia. Lo que está en vivo no cambia.
    pub fn fondo_propio(&mut self, p: Option<Propio>) {
        let cambio = self.e.propio != p;
        self.e.propio = p;
        match (p, self.fondo) {
            (Some(p), _) if cambio => self.fondo = Fondo::Propio(p),
            (None, Fondo::Propio(_)) => self.fondo = Fondo::Lamina,
            _ => {}
        }
    }

    pub fn apariencia(&mut self, a: Apariencia) {
        self.e.apariencia = a;
    }

    pub fn logo_en_esquina(&mut self, si: bool) {
        self.e.logo_en_esquina = si;
    }

    pub fn buscar_novedades(&mut self, si: bool) {
        self.e.buscar_novedades = si;
    }

    pub fn poner_novedad(&mut self, v: Option<String>) {
        self.novedad = v;
    }

    pub fn avisar(&mut self, texto: impl Into<String>) {
        self.aviso = Some(Aviso { texto: texto.into(), deshace: false, problema: false });
    }

    pub fn avisar_problema(&mut self, texto: impl Into<String>) {
        self.aviso = Some(Aviso { texto: texto.into(), deshace: false, problema: true });
    }

    /// Un problema de lo que se acaba de hacer: lo demás que se dijo sigue.
    pub fn sumar_problema(&mut self, texto: &str) {
        let antes = self.aviso.take();
        self.avisar_despues_de(antes, texto, true);
    }

    /// Lo que ya se había dicho, y esto.
    pub fn avisar_despues_de(&mut self, antes: Option<Aviso>, texto: &str, problema: bool) {
        self.aviso = Some(match antes {
            Some(a) => {
                Aviso { texto: format!("{} {texto}", a.texto), deshace: a.deshace, problema: a.problema || problema }
            }
            None => Aviso { texto: texto.into(), deshace: false, problema },
        });
    }

    /// Lo que se estaba escribiendo en un formulario ya se guardó: se cierra.
    /// Un Enter de más, que era del cuadro, llega cuando ya no está.
    pub fn listo_el_formulario(&mut self) {
        if std::mem::take(&mut self.formulario) != 0 {
            self.cerrado_en = Some(self.ahora);
        }
    }

    /// La pregunta se contestó: también era dueña de Enter.
    fn contestar(&mut self) -> Option<Pregunta> {
        self.pregunta.take().inspect(|_| self.cerrado_en = Some(self.ahora))
    }

    fn recien_cerrado(&self) -> bool {
        self.cerrado_en.is_some_and(|t| self.ahora < t + MS_ENTER_REPETIDO)
    }

    pub fn formulario(&self) -> u32 {
        self.formulario
    }

    pub fn callar(&mut self) {
        self.aviso = None;
    }

    fn avisar_que_se_deshace(&mut self, texto: String) {
        self.aviso = Some(Aviso { texto, deshace: true, problema: false });
    }

    /// Le pasa un mensaje al estado y se queda con lo que avisa.
    fn al_estado(&mut self, m: Mensaje) {
        self.e.actualizar(m);
        self.recoger_aviso(false);
    }

    fn recoger_aviso(&mut self, problema: bool) {
        if let Some(texto) = self.e.aviso.take() {
            // En la app de antes F6 la muestra; acá la deja lista.
            let texto = texto.replace(t("portada.f6_antes"), t("portada.f6_ahora"));
            self.aviso = Some(Aviso { texto, deshace: false, problema });
        }
    }

    /// Lo que se oyó. Deja algo listo y nunca lo manda; lo que el operador
    /// escribió o preparó no se toca.
    pub fn oido(&mut self, texto: &str) {
        let Some(p) = crate::voz::entender(texto, &mut self.hablando_de, &self.e.biblia) else { return };
        let libre = self.consulta.is_empty() && self.listo.is_none();
        let ya = |l: &Option<Listo>| l.as_ref().is_some_and(|l| l.cosa == Cosa::Pasaje(p));
        if self.formulario != 0 || ya(&self.listo) || !(libre || self.por_voz.is_some()) {
            return;
        }
        // La misma frase llega varias veces mientras se dice.
        let repetido = self.ultimo_oido.is_some_and(|(q, t)| q == p && self.ahora < t + MS_MISMA_FRASE);
        if repetido || ya(&self.vivo) {
            return;
        }
        self.ultimo_oido = Some((p, self.ahora));
        self.preparar(Listo::de(Cosa::Pasaje(p)));
        self.por_voz = Some(self.ahora + MS_PARA_MIRAR);
    }

    // ---- Lo que hace el operador ----

    pub fn hacer(&mut self, a: Accion) -> Vec<Pedido> {
        let mut pedidos = Vec::new();
        match a {
            Accion::Escribir { texto } => {
                self.cerrado_en = None;
                self.escribir(&texto);
            }
            Accion::Marcar { paso } => {
                let n = self.hallados.len();
                if n > 0 && !self.exacta {
                    self.marcado = (self.marcado + n).saturating_add_signed(paso.signum().into()) % n;
                }
            }
            Accion::Enter => self.enter(&mut pedidos),
            Accion::Mandar => self.mandar(&mut pedidos),
            Accion::ElegirHallado { cual } => self.elegir(self.tocado(cual)),
            Accion::Ya { cual } => self.ya(cual, &mut pedidos),

            Accion::Paso { paso } => self.paso(paso),
            Accion::Apagar => self.apagar(),
            Accion::Volver => self.volver(),
            Accion::Escape => self.escape(),
            Accion::Presentar => self.presentar(),
            Accion::Confirmar => match self.contestar() {
                Some(Pregunta::Terminar) => self.terminar(),
                Some(Pregunta::Cerrar) => pedidos.push(Pedido::Salir),
                Some(Pregunta::Duplicadas) => self.abrir(),
                Some(Pregunta::Plantilla) => {
                    if let Some(x) = self.plantilla.take() {
                        self.poner_plantilla(x);
                    }
                }
                None => {}
            },
            Accion::Cancelar => _ = self.contestar(),
            // Tapada por la proyección, la pregunta no se vería.
            Accion::Cerrar if self.al_aire() && self.e.superpuesta() => self.avisar(t("aviso.cerrar_con_f5")),
            Accion::Cerrar if self.al_aire() => self.pregunta = Some(Pregunta::Cerrar),
            Accion::Cerrar => pedidos.push(Pedido::Salir),
            Accion::Extender => {
                self.pregunta = None;
                pedidos.push(Pedido::ExtenderPantallas);
            }
            Accion::ElegirPantalla { id } => {
                let antes = self.e.destino().cloned();
                self.e.actualizar(Mensaje::ElegirPantalla(id));
                self.si_cambio_la_pantalla(antes);
            }

            Accion::TocarFila { id } => self.preparar_fila(id),
            Accion::EnterEnFila { id } => {
                self.preparar_fila(id);
                self.elegido_en = Some(self.ahora);
            }
            Accion::DelPrograma { paso } => {
                // Lo que suena no se ve en vivo, pero ya pasó.
                let desde = self.listo.as_ref().and_then(|l| l.fila).or(self.ultimo);
                match self.programa.sigue(desde, paso.signum()).map(|f| f.id) {
                    Some(id) => self.preparar_fila(id),
                    None if self.programa.is_empty() => self.avisar(t("programa.vacio")),
                    None => self.avisar(t("programa.no_hay_mas")),
                }
            }
            Accion::Empezar { paso } => self.empezar_en(paso),
            Accion::Clic { versiculo, extender } => self.clic(versiculo, extender),
            Accion::TocarEstrofa { estrofa } => {
                if let Pagina::Cosa(c) = &self.pagina {
                    let c = c.clone();
                    let fila =
                        self.listo.iter().chain(&self.vivo).find(|l| l.cosa.es_lo_mismo(&c)).and_then(|l| l.fila);
                    self.preparar(Listo { cosa: c, i: estrofa, fila });
                }
            }
            Accion::PrepararPortada => self.preparar(Listo::de(Cosa::Portada)),
            Accion::PrepararCancion { titulo, estrofa } => {
                self.preparar(Listo { cosa: Cosa::Canto(titulo), i: estrofa, fila: None });
            }
            Accion::PrepararHimno { numero } => {
                let l = self.himnario.himno(numero).map(|h| Listo::de(h.cosa()));
                self.preparar_si_esta(l);
            }
            Accion::PrepararMostrado { cual } => {
                self.preparar_si_esta(self.mostrados.get(cual).cloned());
            }
            Accion::LoDeAntes => self.lo_de_antes(),

            Accion::ComoAgregar { seccion } => {
                if let Some(s) = self.programa.secciones.get(seccion) {
                    let texto = tf("agregar.como", &[&s.nombre]);
                    (self.agregar_en, self.en_lugar_de) = (Some(seccion), None);
                    self.avisar(texto);
                }
            }
            Accion::Agregar { seccion } => {
                let seccion = seccion.or(self.agregar_en.take());
                let marcado = self.hallados.get(self.marcado).filter(|_| !self.consulta.is_empty() && !self.exacta);
                match marcado.map(|h| h.cosa.clone()).or_else(|| self.listo.as_ref().map(|l| l.cosa.clone())) {
                    Some(c) => self.agregar(vec![c], seccion),
                    None => self.avisar(t("programa.nada_listo")),
                }
            }
            Accion::AgregarHallado { cual, seccion } => {
                if let Some(h) = self.tocado(cual) {
                    self.agregar(vec![h.cosa], seccion);
                }
            }
            Accion::AgregarAviso { seccion, titulo, texto } => {
                if let Some(c) = self.armar_aviso(&titulo, &texto) {
                    self.listo_el_formulario();
                    self.agregar(vec![c], Some(seccion));
                }
            }
            Accion::AgregarCuenta { seccion, titulo, minutos, hora } => {
                if let Some(c) = armar_cuenta(&titulo, minutos, hora) {
                    self.listo_el_formulario();
                    self.agregar(vec![c], Some(seccion));
                }
            }
            Accion::AgregarMomento { seccion, nombre, quien, minutos } => {
                if let Some(c) = Cosa::momento(&nombre, &quien, minutos) {
                    self.listo_el_formulario();
                    self.agregar(vec![c], Some(seccion));
                }
            }
            Accion::PorTurnos { id } => self.por_turnos(id),
            Accion::LlenarMomento { id } => {
                if let Some(f) = self.programa.fila(id).filter(|f| f.cosa.es_momento()) {
                    let texto = tf("momento.llenar_como", &[&f.cosa.titulo()]);
                    (self.agregar_en, self.en_lugar_de) = (None, Some(id));
                    self.avisar(texto);
                }
            }
            Accion::AgregarPortada { seccion } => self.agregar(vec![Cosa::Portada], Some(seccion)),
            Accion::Corregir { id, titulo, texto, minutos, hora } => self.corregir(id, &titulo, &texto, minutos, hora),
            Accion::PegarCitas { texto, seccion } => {
                self.pegar(&texto, seccion);
            }
            Accion::Quitar { id } => {
                if let Some(f) = self.programa.fila(id) {
                    let n = self.titulo(&f.cosa);
                    self.cambiar_programa(tf("programa.quitado", &[&n]), |p| p.quitar(id).is_some());
                }
            }
            Accion::Mover { id, seccion, antes_de } => {
                if let Some(f) = self.programa.fila(id) {
                    let n = self.titulo(&f.cosa);
                    self.cambiar_programa(tf("programa.movido", &[&n]), |p| p.mover(id, seccion, antes_de));
                }
            }
            Accion::Correr { id, paso } => {
                if let Some(f) = self.programa.fila(id) {
                    let n = self.titulo(&f.cosa);
                    self.cambiar_programa(tf("programa.movido", &[&n]), |p| p.correr(id, paso));
                }
            }
            Accion::Deshacer => self.deshacer(),
            Accion::Rehacer => self.rehacer(),
            Accion::VaciarPrograma => self.cambiar_programa(t("programa.vaciado").into(), |p| {
                let habia = !p.is_empty();
                *p = Programa::con_secciones(&p.nombres());
                habia
            }),
            Accion::UsarPlantilla { cual } => {
                self.listo_el_formulario();
                if self.programa.is_empty() {
                    self.poner_plantilla(cual);
                } else {
                    (self.plantilla, self.pregunta) = (Some(cual), Some(Pregunta::Plantilla));
                }
            }
            Accion::NombrarSeccion { seccion, nombre, hora } => {
                self.listo_el_formulario();
                self.cambiar_programa(t("programa.seccion_cambiada").into(), |p| p.nombrar(seccion, &nombre, &hora));
            }
            Accion::AgregarSeccion { nombre } => {
                self.listo_el_formulario();
                self.cambiar_programa(tf("programa.seccion_nueva", &[&nombre.trim()]), |p| p.agregar_seccion(&nombre));
            }
            Accion::QuitarSeccion { seccion } => {
                if let Some(s) = self.programa.secciones.get(seccion) {
                    let n = s.nombre.clone();
                    self.cambiar_programa(tf("programa.quitado", &[&n]), |p| p.quitar_seccion(seccion));
                }
            }
            Accion::MoverSeccion { seccion, paso } => {
                if let Some(s) = self.programa.secciones.get(seccion) {
                    let n = s.nombre.clone();
                    self.cambiar_programa(tf("programa.movido", &[&n]), |p| p.mover_seccion(seccion, paso));
                }
            }

            Accion::Capitulo { paso } => self.otro_capitulo(paso),
            Accion::VerCanciones => {
                self.pagina = match self.pagina {
                    Pagina::Canciones => Pagina::Capitulo(self.capitulo.0, self.capitulo.1),
                    _ => Pagina::Canciones,
                };
            }
            Accion::Ver { que } => {
                self.limpiar_busqueda();
                self.pagina = match que {
                    Hoja::Inicio => Pagina::Inicio,
                    Hoja::Biblia => Pagina::Capitulo(self.capitulo.0, self.capitulo.1),
                    Hoja::Libros => Pagina::Libros,
                    Hoja::Himnos => Pagina::Himnos,
                    Hoja::Canciones => Pagina::Canciones,
                };
            }
            Accion::AbrirCapitulo { libro, capitulo } => {
                if self.e.biblia.capitulo(libro, capitulo).is_some() {
                    self.limpiar_busqueda();
                    self.capitulo = (libro, capitulo);
                    self.pagina = Pagina::Capitulo(libro, capitulo);
                    self.ancla = None;
                }
            }
            Accion::AbrirCancion { titulo } => {
                if self.e.cancion(&titulo).is_some() {
                    self.pagina = Pagina::Cosa(Cosa::Canto(titulo));
                }
            }
            Accion::GuardarCancion { antes, titulo, autor, letra, pie } => {
                self.guardar_cancion(antes, &titulo, &autor, &letra, pie);
            }
            Accion::BorrarCancion { titulo } => self.borrar_cancion(&titulo),
            Accion::Formulario { cual } => {
                // Cerrarlo con Esc no es guardar: el Enter que sigue ya es otro.
                self.formulario = cual;
                // Un problema viejo no se muestra como si fuera de lo que se escribe.
                self.aviso = None;
            }

            Accion::OtroFondo => self.fondo = self.fondo.siguiente(self.e.propio),
            Accion::ElegirFondo { fondo } => {
                let propio = self.e.propio.map(Fondo::Propio).filter(|_| fondo == "propio");
                if let Some(f) = Fondo::TODOS.into_iter().find(|f| f.clave() == fondo).or(propio) {
                    self.fondo = f;
                }
            }
            Accion::Letra { paso } => self.al_estado(Mensaje::Letra(paso)),
            Accion::Doble => self.al_estado(Mensaje::Doble),
            Accion::Intercambiar => {
                self.al_estado(Mensaje::Intercambiar);
                self.releer();
            }
            Accion::QuitarSegunda => self.al_estado(Mensaje::QuitarSegunda),
            Accion::MarcarFrase => {
                let frase = std::mem::take(&mut self.consulta);
                if self.e.resaltar_frase(&frase) {
                    self.escribir("");
                } else {
                    self.consulta = frase;
                }
                self.recoger_aviso(true);
            }
            Accion::Resaltar { desde, hasta } => self.al_estado(Mensaje::Resaltar(Some((desde, hasta)))),
            Accion::QuitarMarca => self.al_estado(Mensaje::Resaltar(None)),

            Accion::Pausa => self.pausa(),
            Accion::Ir { segundos } => {
                if let Some(r) = &mut self.rodando {
                    r.ir(segundos);
                }
            }
            Accion::Volumen { volumen } => self.volumen = volumen.min(100),
            Accion::PausaMusica => {
                if let Some(m) = &mut self.musica {
                    m.corre = !m.corre;
                }
            }
            Accion::IrMusica { segundos } => {
                if let Some(m) = &mut self.musica {
                    m.ir(segundos);
                }
            }
            Accion::PararMusica => self.musica = None,
            Accion::VolumenMusica { volumen } => self.volumen_musica = volumen.min(100),
            Accion::MusicaDeHimno { numero } => {
                let en_vivo = |v: &&Listo| matches!(v.cosa, Cosa::Himno { numero: n, .. } if n == numero);
                let estrofa = self.vivo().filter(en_vivo).map_or(0, |v| v.i);
                if self.himnario.himno(numero).is_some_and(|h| h.audio.is_some()) {
                    self.cantar(numero, estrofa, false);
                }
            }
            Accion::VideoDeHimno { numero } => {
                if let Some(v) = self.himnario.himno(numero).and_then(|h| h.pelicula()) {
                    self.preparar(Listo::de(Cosa::Medio(v)));
                }
            }
            Accion::ConMusica { si } => self.con_musica = si,
            Accion::SeguirMusica { si } => self.poner_a_seguir(si),
        }
        pedidos
    }

    fn enter(&mut self, pedidos: &mut Vec<Pedido>) {
        let apuro = self.elegido_en.is_some_and(|t| self.ahora < t + MS_ENTER_REPETIDO);
        if self.formulario != 0 || apuro || self.recien_cerrado() {
            return;
        }
        if self.consulta.is_empty() || self.exacta {
            return self.mandar(pedidos);
        }
        if self.hallados.is_empty() {
            if let Some(p) = self.problema().map(str::to_owned) {
                self.avisar_problema(p);
            }
            return;
        }
        self.elegir(self.hallados.get(self.marcado).cloned());
        self.elegido_en = Some(self.ahora);
    }

    /// Un solo gesto: lo deja listo y lo manda. Si no hay nada escrito, manda
    /// lo que esté listo.
    fn ya(&mut self, cual: Option<Tocado>, pedidos: &mut Vec<Pedido>) {
        // El botón de lo encontrado dice cuál: ese no es un Enter de más.
        if self.formulario != 0 || (cual.is_none() && self.recien_cerrado()) {
            return;
        }
        if let Some(t) = cual {
            self.listo = None;
            self.elegir(self.tocado(t));
        } else if !self.consulta.is_empty() && !self.exacta {
            if self.hallados.is_empty() {
                return self.enter(pedidos);
            }
            self.listo = None;
            self.elegir(self.hallados.get(self.marcado).cloned());
        }
        self.mandar(pedidos);
    }

    fn elegir(&mut self, h: Option<Hallado>) {
        self.preparar_si_esta(h.map(|h| Listo { cosa: h.cosa, i: h.i, fila: h.fila }));
    }

    /// Lo que se tocó, en la lista que se veía: con una letra todavía viajando,
    /// la de ahora es otra.
    fn tocado(&self, Tocado(lista, lugar): Tocado) -> Option<Hallado> {
        let l = if lista == self.lista { &self.hallados } else { &self.anteriores.iter().find(|a| a.0 == lista)?.1 };
        l.get(lugar).cloned()
    }

    /// Lo que se tocó puede haberse ido mientras tanto. Entonces no queda nada
    /// listo: el Enter o el segundo clic que viene no manda lo de antes.
    fn preparar_si_esta(&mut self, l: Option<Listo>) {
        match l {
            Some(l) => self.preparar(l),
            None => self.listo = None,
        }
    }

    /// Deja algo listo. Es lo que hacen los clics, el programa y lo encontrado.
    fn preparar(&mut self, mut l: Listo) {
        self.por_voz = None;
        self.aviso = None;
        // Lo eligió después de cerrar el cuadro: el Enter que sigue es de esto.
        (self.agregada, self.cerrado_en) = (None, None);
        if l.cosa.es_momento() {
            return self.pasar_por(&l);
        }
        let falta = self.falta(&l.cosa);
        self.limpiar_busqueda();
        if let Some(f) = falta {
            // Lo que estaba listo ya no es lo que se eligió: Enter no lo manda.
            self.listo = None;
            self.avisar_problema(f);
            return;
        }
        if let Some(c) = self.letra_de(&l.cosa) {
            l.i = l.i.min(c.estrofas().len().saturating_sub(1));
        }
        self.abrir_pagina_de(&l.cosa);
        if let Some(d) = self.dudoso(&l.cosa) {
            self.avisar_problema(d);
        }
        self.listo = Some(l);
    }

    /// Un momento del programa: se marca que va por ahí y no queda nada listo.
    /// Así Enter no manda otra cosa creyendo que es esta.
    fn pasar_por(&mut self, l: &Listo) {
        self.limpiar_busqueda();
        self.listo = None;
        self.ultimo = l.fila.or(self.ultimo);
        self.avisar(tf("momento.paso", &[&l.cosa.titulo()]));
    }

    /// Por qué no se puede usar, si ya no está.
    fn falta(&self, c: &Cosa) -> Option<String> {
        match c {
            Cosa::Medio(m) if self.faltan.contains(&m.ruta) => Some(tf("medio.no_esta", &[&m.titulo, &m.ruta])),
            Cosa::Canto(c) => self.e.cancion(c).is_none().then(|| tf("cancion.no_esta", &[c])),
            Cosa::Himno { numero, .. } => self.himnario.falta(*numero),
            Cosa::Pasaje(p) => self
                .e
                .biblia
                .versiculo(p.libro, p.capitulo, p.desde)
                .is_none()
                .then(|| tf("biblia.sin_capitulo", &[&self.titulo(c)])),
            _ => None,
        }
    }

    fn abrir_pagina_de(&mut self, c: &Cosa) {
        self.pagina = match c {
            Cosa::Pasaje(p) => {
                self.capitulo = (p.libro, p.capitulo);
                self.ancla = Some(p.desde);
                Pagina::Capitulo(p.libro, p.capitulo)
            }
            c => Pagina::Cosa(c.clone()),
        };
    }

    fn preparar_fila(&mut self, id: u32) {
        self.en_lugar_de = None;
        let l = self.programa.fila(id).map(|f| Listo { cosa: f.cosa.clone(), i: 0, fila: Some(id) });
        self.preparar_si_esta(l);
    }

    fn mandar(&mut self, pedidos: &mut Vec<Pedido>) {
        if self.formulario != 0 {
            return;
        }
        // La voz acaba de cambiar lo que estaba listo: primero se mira.
        if self.por_voz.is_some_and(|t| self.ahora < t) {
            return self.avisar(t("voz.recien_cambio"));
        }
        let Some(l) = self.listo.clone() else { return };
        // Se borró o se sacó la memoria USB después de dejarlo listo: lo que
        // está en vivo se queda.
        if let Some(f) = self.falta(&l.cosa) {
            return self.avisar_problema(f);
        }
        if self.poner(&l, pedidos) {
            self.despues_de_mandar(l);
        }
    }

    /// Lo único que cambia lo que ve la iglesia por otra cosa. Dice si salió;
    /// si no, el aviso dice por qué.
    fn poner(&mut self, l: &Listo, pedidos: &mut Vec<Pedido>) -> bool {
        if l.cosa.es_momento() {
            self.avisar(t("momento.no_se_manda"));
            return false;
        }
        // Lo que solo suena no toca la pantalla.
        let suena = match &l.cosa {
            Cosa::Medio(m) if m.clase == Clase::Audio => Some(m.clone()),
            Cosa::Himno { numero, .. } if self.letra_de(&l.cosa).is_none() => {
                self.himnario.himno(*numero).and_then(|h| h.musica())
            }
            _ => None,
        };
        if let Some(m) = suena {
            self.poner_musica(m);
            return true;
        }
        if !self.e.presentando() {
            let con_f5 = self.e.hay_proyector() || self.e.pantallas.duplicadas;
            self.avisar_problema(t(if con_f5 { "mandar.cerrada" } else { "mandar.sin_proyector" }));
            return false;
        }
        let salio = match &l.cosa {
            Cosa::Pasaje(p) => self.e.poner_pasaje(*p, self.fondo),
            Cosa::Canto(_) | Cosa::Himno { .. } | Cosa::Aviso { .. } => match self.letra_de(&l.cosa) {
                Some(c) => self.e.poner_canto(c, l.i, self.fondo),
                None => false,
            },
            Cosa::Portada => {
                if self.e.iglesia.is_none() {
                    pedidos.push(Pedido::AbrirAjustes);
                    self.avisar(t("portada.falta"));
                    return false;
                }
                self.e.poner_portada(self.fondo)
            }
            Cosa::Momento { .. } => return false,
            Cosa::Cuenta { .. } | Cosa::Medio(_) => match self.preparar_rodando(l) {
                Ok(r) => {
                    let hay_donde = self.e.despejar();
                    self.rodando = hay_donde.then_some(r);
                    self.recoger_aviso(true);
                    if hay_donde {
                        self.vivo = Some(l.clone());
                        self.musica_de_lo_mandado(l);
                        self.callar_la_musica();
                    }
                    return hay_donde;
                }
                Err(a) => {
                    self.avisar_problema(a);
                    return false;
                }
            },
        };
        self.recoger_aviso(true);
        if salio {
            self.rodando = None;
            self.vivo = Some(l.clone());
            self.musica_de_lo_mandado(l);
        }
        salio
    }

    fn despues_de_mandar(&mut self, l: Listo) {
        self.abrir_pagina_de(&l.cosa);
        self.anotar_por_donde_va(&l);
        self.recordar(l);
        self.limpiar_busqueda();
        self.soltar_destino();
        self.listo = None;
        self.por_voz = None;
        // La ciudad que no entra en la portada se avisa al mandarla: ese queda.
        if self.aviso.as_ref().is_some_and(|a| !a.problema) {
            self.aviso = None;
        }
    }

    /// Lo mandado a mano que era justo lo que seguía en el proyector también
    /// avanza el programa.
    fn anotar_por_donde_va(&mut self, l: &Listo) {
        let era_lo_que_seguia =
            || self.programa.sigue_en_el_proyector(self.ultimo).filter(|f| f.cosa.es_lo_mismo(&l.cosa)).map(|f| f.id);
        self.ultimo = l.fila.or_else(era_lo_que_seguia).or(self.ultimo);
    }

    fn recordar(&mut self, l: Listo) {
        self.mostrados.retain(|x| !x.cosa.es_lo_mismo(&l.cosa));
        self.mostrados.push(l);
        if self.mostrados.len() > MAX_MOSTRADOS {
            self.mostrados.remove(0);
        }
    }

    fn lo_de_antes(&mut self) {
        let donde = |l: &Listo| self.mostrados.iter().rposition(|x| x.cosa.es_lo_mismo(&l.cosa));
        let hasta = self.listo.as_ref().and_then(donde).unwrap_or_else(|| {
            let ultimo_al_aire =
                self.mostrados.last().zip(self.vivo()).is_some_and(|(a, b)| a.cosa.es_lo_mismo(&b.cosa));
            self.mostrados.len().saturating_sub(ultimo_al_aire.into())
        });
        match hasta.checked_sub(1).and_then(|i| self.mostrados.get(i).cloned()) {
            Some(l) => self.preparar(l),
            None => self.avisar(t("lista.nada_antes")),
        }
    }

    fn paso(&mut self, paso: i8) {
        if self.e.negro() || self.vivo().is_none() {
            return;
        }
        if let Some(r) = &mut self.rodando {
            let paginas = self.paginas_de.get(r.ruta()).copied();
            r.pasar_pagina(paso, paginas);
            let i = r.pagina;
            if let Some(v) = &mut self.vivo {
                v.i = i;
            }
            return;
        }
        self.e.avanzar(paso > 0);
        self.recoger_aviso(true);
        // El versículo pudo pasar a otro capítulo: la página y lo mostrado lo siguen.
        let Some(v) = self.e.vivo() else {
            if let (Some(c), Some(v)) = (self.e.canto(), &mut self.vivo) {
                let antes = std::mem::replace(&mut v.i, c.estrofa);
                self.aprender(antes);
            }
            return;
        };
        let (p, n) = (v.pasaje, v.versiculo);
        if let Some(vivo) = &mut self.vivo
            && let Cosa::Pasaje(antes) = vivo.cosa
        {
            let afuera =
                (antes.libro, antes.capitulo) != (p.libro, p.capitulo) || !(antes.desde..=antes.hasta).contains(&n);
            if afuera {
                let ahora = Cosa::Pasaje(Pasaje::versiculo(p.libro, p.capitulo, n));
                if let Some(m) = self.mostrados.iter_mut().rfind(|m| m.cosa == vivo.cosa) {
                    m.cosa = ahora.clone();
                }
                vivo.cosa = ahora;
            }
            if self.pagina == Pagina::Capitulo(antes.libro, antes.capitulo) && antes.capitulo != p.capitulo {
                self.pagina = Pagina::Capitulo(p.libro, p.capitulo);
                self.capitulo = (p.libro, p.capitulo);
            }
        }
    }

    fn apagar(&mut self) {
        if self.vivo().is_some() && !self.e.negro() {
            self.pausar_por_negro();
            self.e.poner_negro(true);
        }
    }

    fn volver(&mut self) {
        if self.e.superpuesta() && !self.e.superpuesta_visible() {
            return self.tapar();
        }
        if self.e.negro() && self.vivo().is_some() {
            self.e.poner_negro(false);
            self.seguir_el_video();
            // La música siguió en negro: sale la estrofa que se está cantando.
            self.seguir_la_musica();
        }
    }

    /// Con una sola pantalla: la proyección tapa otra vez el panel.
    fn tapar(&mut self) {
        let estaba = self.e.superpuesta_visible();
        self.e.tapar_panel(true);
        if self.e.superpuesta_visible() && !estaba && !self.e.negro() {
            self.seguir_el_video();
        }
    }

    fn escape(&mut self) {
        if let Some(p) = self.pregunta.take() {
            // Con una sola pantalla la proyección se había corrido para preguntar.
            if p != Pregunta::Plantilla {
                self.tapar();
            }
            return;
        }
        if self.formulario != 0 {
            return;
        }
        if !self.consulta.is_empty() {
            return self.escribir("");
        }
        self.en_lugar_de = None;
        // Una sola pantalla: Esc deja ver el panel y otra vez Esc lo tapa. Con
        // las pantallas duplicadas la iglesia vería el panel: solo negro.
        if self.e.superpuesta() && !self.e.pantallas.duplicadas {
            if self.e.superpuesta_visible() {
                self.pausar_por_negro();
                self.e.tapar_panel(false);
            } else {
                self.tapar();
            }
        } else {
            self.apagar();
        }
    }

    fn presentar(&mut self) {
        if self.e.presentando() {
            if self.al_aire() {
                // Con una sola pantalla la pregunta quedaría detrás de la proyección.
                if self.e.superpuesta() && self.e.pantallas.duplicadas {
                    return self.apagar();
                }
                if self.e.superpuesta() {
                    self.pausar_por_negro();
                    self.e.tapar_panel(false);
                }
                self.pregunta = Some(Pregunta::Terminar);
            } else {
                self.terminar();
            }
        } else if self.e.pantallas.duplicadas {
            self.pregunta = Some(Pregunta::Duplicadas);
        } else {
            self.abrir();
        }
    }

    /// Lo listo empieza en el versículo, la estrofa o la página de al lado.
    fn empezar_en(&mut self, paso: i8) {
        let Some(l) = self.listo.clone() else { return };
        let tope = |n: usize| l.i.checked_add_signed(paso.signum().into()).filter(|i| *i < n);
        let nuevo = match &l.cosa {
            Cosa::Pasaje(p) => {
                let v = p.desde.saturating_add_signed(paso.signum().into());
                if self.e.biblia.versiculo(p.libro, p.capitulo, v).is_none() {
                    return;
                }
                let mut q = Pasaje::versiculo(p.libro, p.capitulo, v);
                q.hasta = if p.entero { v } else { p.hasta.max(v) };
                q.turnos = p.turnos;
                self.ancla = Some(v);
                Some(Listo { cosa: Cosa::Pasaje(q), ..l })
            }
            Cosa::Medio(m) if m.clase == Clase::Pdf => {
                tope(self.paginas_de.get(&m.ruta).copied().unwrap_or(1)).map(|i| Listo { i, ..l })
            }
            c => {
                let n = self.letra_de(c).map_or(0, |c| c.estrofas().len());
                tope(n).map(|i| Listo { i, ..l })
            }
        };
        if nuevo.is_some() {
            self.listo = nuevo;
            self.por_voz = None;
        }
    }

    fn clic(&mut self, versiculo: u16, extender: bool) {
        let Pagina::Capitulo(l, c) = self.pagina else { return };
        if self.e.biblia.versiculo(l, c, versiculo).is_none() {
            return;
        }
        // La voz acaba de mover la página debajo del mouse: primero se mira.
        if self.por_voz.is_some_and(|t| self.ahora < t) {
            return self.avisar(t("voz.recien_cambio"));
        }
        let mut p = Pasaje::versiculo(l, c, versiculo);
        let ancla = self.ancla.filter(|a| extender && self.e.biblia.versiculo(l, c, *a).is_some());
        if let Some(a) = ancla {
            (p.desde, p.hasta) = (a.min(versiculo), a.max(versiculo));
            // Estirar o acortar lo elegido no le saca los turnos.
            p.turnos = matches!(&self.listo, Some(Listo { cosa: Cosa::Pasaje(q), .. }) if q.turnos);
        }
        self.preparar(Listo::de(Cosa::Pasaje(p)));
        self.ancla = Some(ancla.unwrap_or(versiculo));
    }

    fn otro_capitulo(&mut self, paso: i8) {
        self.e.capitulo = Some(self.capitulo);
        self.e.actualizar(Mensaje::Capitulo(paso));
        if let Some((l, c)) = self.e.capitulo {
            self.capitulo = (l, c);
            self.pagina = Pagina::Capitulo(l, c);
            self.ancla = None;
        }
    }

    // ---- El programa ----

    /// El programa que hay ahora no es el de antes.
    fn es_otro_programa(&mut self) {
        self.programas += 1;
        self.cual = self.programas;
        self.soltar_destino();
    }

    /// A dónde iba lo próximo que se agregue. Vale para eso y nada más: en otro
    /// programa los mismos números son otras filas.
    fn soltar_destino(&mut self) {
        (self.agregar_en, self.en_lugar_de, self.agregada) = (None, None, None);
    }

    fn anotar_cambio(&mut self, p: Previo) {
        self.historia.push(p);
        if self.historia.len() > MAX_HISTORIA {
            self.historia.remove(0);
        }
        self.deshecho.clear();
        self.soltar_filas();
        // Con otro cambio en el medio, lo mismo otra vez es a propósito.
        self.agregada = None;
        self.cambios.programa += 1;
    }

    /// Todo cambio del programa pasa por acá: se puede deshacer, y no se
    /// pierde por dónde iba.
    fn cambiar_programa(&mut self, aviso: String, f: impl FnOnce(&mut Programa) -> bool) {
        let antes = self.programa.clone();
        // Si se quita lo último que salió, sigue lo de después.
        let previo = self.ultimo.and_then(|u| antes.sigue(Some(u), -1)).map(|x| x.id);
        if !f(&mut self.programa) {
            self.programa = antes;
            return;
        }
        let (cual, ultimo) = (self.cual, self.ultimo);
        if ultimo.is_some_and(|u| self.programa.fila(u).is_none()) {
            self.ultimo = previo.filter(|p| self.programa.fila(*p).is_some());
        }
        // Vaciado, de a una o entero: lo que venga es otro.
        if self.programa.is_empty() && !antes.is_empty() {
            self.es_otro_programa();
        }
        self.anotar_cambio(Previo { programa: antes, cual, ultimo, quedo: self.ultimo });
        self.avisar_que_se_deshace(aviso);
    }

    /// Lo listo y lo vivo siguen siendo lo mismo aunque su fila ya no esté.
    fn soltar_filas(&mut self) {
        let programa = &self.programa;
        for l in [&mut self.listo, &mut self.vivo].into_iter().flatten().chain(&mut self.mostrados) {
            l.fila = l.fila.filter(|id| programa.fila(*id).is_some_and(|f| f.cosa.es_lo_mismo(&l.cosa)));
        }
    }

    fn deshacer(&mut self) {
        if let Some(p) = self.historia.pop() {
            let habia = self.cambiar_por_el_previo(p);
            self.deshecho.push(habia);
        }
    }

    fn rehacer(&mut self) {
        if let Some(p) = self.deshecho.pop() {
            let habia = self.cambiar_por_el_previo(p);
            self.historia.push(habia);
        }
    }

    /// Devuelve el que había, para poder volver.
    fn cambiar_por_el_previo(&mut self, p: Previo) -> Previo {
        let (cual, ultimo) = (self.cual, self.ultimo);
        let programa = std::mem::replace(&mut self.programa, p.programa);
        // En el mismo programa, lo que se usó desde aquel cambio cuenta.
        let sigue = ultimo.filter(|_| p.cual == cual && ultimo != p.quedo);
        self.ultimo = sigue.and_then(|u| self.programa.lugar_de_otro(&programa, u)).or(p.ultimo);
        self.cual = p.cual;
        self.soltar_destino();
        self.soltar_filas();
        // Si volvió la fila de lo que está en vivo, es esa.
        let va = self.ultimo.and_then(|u| self.programa.fila(u));
        if let (Some(v), Some(f)) = (self.vivo.as_mut().filter(|v| v.fila.is_none()), va)
            && f.cosa.es_lo_mismo(&v.cosa)
        {
            v.fila = Some(f.id);
        }
        self.cambios.programa += 1;
        self.aviso = None;
        Previo { programa, cual, ultimo, quedo: self.ultimo }
    }

    /// Dónde va lo que se agrega sin decir dónde: donde está lo listo, lo vivo
    /// o lo último que salió; si no, a la última sección con algo.
    pub fn seccion_actual(&self) -> usize {
        let fila = [&self.listo, &self.vivo].into_iter().flatten().find_map(|l| l.fila).or(self.ultimo);
        let s = fila.and_then(|id| self.programa.lugar(id)).map(|(s, _)| s);
        s.or_else(|| self.programa.secciones.iter().rposition(|s| !s.filas.is_empty()))
            .unwrap_or(self.programa.secciones.len().saturating_sub(1))
    }

    fn agregar(&mut self, cosas: Vec<Cosa>, seccion: Option<usize>) {
        // Dicha su sección, también: «Video» se elige en el menú de ella.
        let va_ahi = |id: &u32| {
            self.programa.fila(*id).is_some_and(|f| f.cosa.es_momento())
                && seccion.is_none_or(|s| self.programa.lugar(*id).is_some_and(|(x, _)| x == s))
        };
        let hueco = self.en_lugar_de.filter(va_ahi);
        // Si va en otra parte, aquello ya no es lo próximo.
        (self.agregar_en, self.en_lugar_de) = (None, None);
        if let Some(id) = hueco {
            return self.llenar(id, cosas);
        }
        // Agregar dos veces seguidas lo mismo no lo repite, tampoco en un hueco.
        let recien = self.agregada.and_then(|id| Some((self.programa.fila(id)?, self.programa.lugar(id)?.0)));
        if let ([c], Some((f, s))) = (&cosas[..], recien)
            && f.cosa.es_lo_mismo(c)
            && seccion.is_none_or(|x| x == s)
        {
            return self.avisar(tf("programa.ya_esta", &[&self.titulo(c), &self.programa.secciones[s].nombre]));
        }
        let s = seccion.unwrap_or_else(|| self.seccion_actual()).min(self.programa.secciones.len().saturating_sub(1));
        let Some(destino) = self.programa.secciones.get(s) else { return };
        if let [c] = &cosas[..]
            && destino.filas.last().is_some_and(|f| f.cosa.es_lo_mismo(c))
        {
            return self.avisar(tf("programa.ya_estaba", &[&self.titulo(c), &destino.nombre]));
        }
        let aviso = match &cosas[..] {
            [c] => tf("programa.agregado", &[&self.titulo(c), &destino.nombre]),
            _ => tf("programa.agregados", &[&cosas.len(), &destino.nombre]),
        };
        let mut afuera = false;
        self.cambiar_programa(aviso, |p| {
            let entran = cosas.into_iter().map(|c| p.agregar(s, c)).filter(|x| x.is_some()).count();
            afuera = p.len() >= crate::programa::MAX_FILAS;
            entran > 0
        });
        self.agregada = Some(self.programa.proximo() - 1);
        if afuera {
            self.avisar_problema(tf("programa.lleno", &[&crate::programa::MAX_FILAS]));
        }
    }

    /// Lo que salió del programa cambia ahí también: queda guardado. Lo que ve
    /// la iglesia sigue como se mandó.
    fn por_turnos(&mut self, id: Option<u32>) {
        let id = id.or(self.listo.as_ref().and_then(|l| l.fila));
        let cosa = match id {
            Some(id) => self.programa.fila(id).map(|f| &f.cosa),
            None => self.listo.as_ref().map(|l| &l.cosa),
        };
        let Some(Cosa::Pasaje(p)) = cosa else { return };
        if !p.de_varios() {
            return;
        }
        let nuevo = Cosa::Pasaje(Pasaje { turnos: !p.turnos, ..*p });
        let aviso = tf(if p.turnos { "turnos.no" } else { "turnos.si" }, &[&self.titulo(&nuevo)]);
        if let Some(l) = self.listo.as_mut().filter(|l| l.fila == id) {
            l.cosa = nuevo.clone();
        }
        // Lo que vuelve al borrar lo escrito, también. Sin fila, puede ser otra cosa.
        let guardado = self.antes.as_mut().and_then(|(l, _)| l.as_mut());
        if let Some(l) = guardado.filter(|l| l.fila == id && (id.is_some() || l.cosa.es_lo_mismo(&nuevo))) {
            l.cosa = nuevo.clone();
        }
        let Some(id) = id else { return self.avisar(aviso) };
        self.cambiar_programa(aviso, |x| x.corregir(id, nuevo));
    }

    fn llenar(&mut self, id: u32, cosas: Vec<Cosa>) {
        let Some(destino) = self.programa.lugar(id).and_then(|(s, _)| self.programa.secciones.get(s)) else { return };
        let aviso = match &cosas[..] {
            [c] => tf("programa.agregado", &[&self.titulo(c), &destino.nombre]),
            _ => tf("programa.agregados", &[&cosas.len(), &destino.nombre]),
        };
        let cuantas = cosas.len();
        let mut entraron = 0;
        self.cambiar_programa(aviso, |p| {
            entraron = p.cambiar_por(id, cosas);
            entraron > 0
        });
        self.agregada = Some(self.programa.proximo() - 1);
        if entraron < cuantas {
            self.avisar_problema(tf("programa.lleno", &[&crate::programa::MAX_FILAS]));
        }
    }

    /// Lo elegido del material de la semana, cada cosa en su sección. Se
    /// deshace de una vez.
    pub fn agregar_en_secciones(&mut self, hay: Vec<(usize, Medio)>) {
        let aviso = match &hay[..] {
            [] => return,
            [(s, m)] => {
                let seccion = self.programa.secciones.get(*s).map(|s| s.nombre.clone()).unwrap_or_default();
                tf("programa.agregado", &[&m.titulo, &seccion])
            }
            _ => tf("semana.agregado", &[&hay.len()]),
        };
        let ultima = self.programa.secciones.len().saturating_sub(1);
        let mut afuera = 0;
        self.cambiar_programa(aviso, |p| {
            let cuantas = hay.len();
            afuera = hay
                .into_iter()
                .filter_map(|(s, m)| p.agregar(s.min(ultima), Cosa::Medio(m)).is_none().then_some(()))
                .count();
            afuera < cuantas
        });
        if afuera > 0 {
            self.avisar_problema(tf("programa.lleno", &[&crate::programa::MAX_FILAS]));
        }
    }

    /// Agrega archivos ya elegidos por el operador.
    pub fn agregar_medios(&mut self, medios: Vec<Medio>, seccion: Option<usize>) {
        if !medios.is_empty() {
            self.agregar(medios.into_iter().map(Cosa::Medio).collect(), seccion);
        }
    }

    fn armar_aviso(&mut self, titulo: &str, texto: &str) -> Option<Cosa> {
        let r = if texto.chars().count() > MAX_AVISO {
            Err(tf("programa.aviso_largo", &[&MAX_AVISO]))
        } else {
            Cancion::revisar(titulo, "", texto, false).map_err(|f| match f {
                Falla::Titulo => t("anuncio.falta_titulo").into(),
                Falla::TituloLargo => tf("anuncio.titulo_largo", &[&cancion::MAX_TITULO]),
                Falla::Letra => t("anuncio.falta_texto").into(),
                Falla::LetraLarga => tf("programa.aviso_largo", &[&MAX_AVISO]),
                Falla::Signo(c) => tf("anuncio.signo", &[&c.to_string()]),
                Falla::Marcas => t("anuncio.marcas").into(),
            })
        };
        match r {
            Ok(c) => Some(Cosa::Aviso { titulo: c.titulo().into(), texto: c.letra().into() }),
            Err(e) => {
                self.avisar_problema(e);
                None
            }
        }
    }

    fn corregir(&mut self, id: u32, titulo: &str, texto: &str, minutos: Option<u16>, hora: Option<u16>) {
        let nueva = match self.programa.fila(id).map(|f| &f.cosa) {
            Some(Cosa::Aviso { .. }) => self.armar_aviso(titulo, texto),
            Some(Cosa::Cuenta { .. }) => armar_cuenta(titulo, minutos, hora),
            // En un momento, el texto es quién lo hace.
            Some(Cosa::Momento { .. }) => Cosa::momento(titulo, texto, minutos),
            _ => None,
        };
        let Some(nueva) = nueva else { return };
        self.listo_el_formulario();
        // Lo listo de esa fila cambia con ella, también lo que vuelve al borrar
        // lo escrito; lo que está en vivo, no.
        let (listo, pagina) = self.antes.as_mut().map(|(l, p)| (l, p)).unzip();
        for l in [Some(&mut self.listo), listo].into_iter().flatten().flatten().filter(|l| l.fila == Some(id)) {
            l.cosa = nueva.clone();
        }
        let vieja = self.programa.fila(id).map(|f| Pagina::Cosa(f.cosa.clone()));
        for p in [Some(&mut self.pagina), pagina].into_iter().flatten().filter(|p| Some(&**p) == vieja.as_ref()) {
            *p = Pagina::Cosa(nueva.clone());
        }
        // Lo que esa fila fue alguna vez puede ser lo que ve la iglesia.
        let fue = |v: &Listo| {
            let antes = self.historia.iter().chain(&self.deshecho).filter(|h| h.cual == self.cual).map(|h| &h.programa);
            antes.chain([&self.programa]).filter_map(|p| p.fila(id)).any(|f| f.cosa.es_lo_mismo(&v.cosa))
        };
        let sigue_el_de_antes = self.vivo().is_some_and(|v| !v.cosa.es_lo_mismo(&nueva) && fue(v));
        let clave = if sigue_el_de_antes { "programa.corregido_en_vivo" } else { "programa.corregido" };
        let aviso = tf(clave, &[&nueva.titulo()]);
        self.cambiar_programa(aviso, |p| p.corregir(id, nueva));
        self.cuidar_pagina();
        // Lo encontrado también era el viejo.
        self.releer();
    }

    // ---- Las canciones de la iglesia ----

    fn guardar_cancion(&mut self, antes: Option<String>, titulo: &str, autor: &str, letra: &str, pie: bool) {
        let nueva = match Cancion::new(titulo, autor, letra, pie) {
            Ok(c) => Arc::new(c),
            Err(e) => return self.avisar_problema(e),
        };
        let mandada = Mensaje::GuardarCancion { antes: antes.clone(), cancion: nueva.clone() };
        self.e.actualizar(mandada);
        let guardada = self.e.cancion(nueva.titulo()).is_some_and(|c| Arc::ptr_eq(c, &nueva));
        self.recoger_aviso(!guardada);
        if !guardada {
            return;
        }
        self.listo_el_formulario();
        self.cambios.canciones += 1;
        if let Some(k) = antes.map(|a| cancion::clave(&a)) {
            let nombre = nueva.titulo();
            let programas =
                self.historia.iter_mut().chain(&mut self.deshecho).map(|h| &mut h.programa).chain([&mut self.programa]);
            let mut cambio = false;
            programas.for_each(|p| cambio |= p.renombrar_canto(&k, nombre));
            self.cambios.programa += u64::from(cambio);
            let previo = self.antes.as_mut().and_then(|(l, _)| l.as_mut());
            for l in [&mut self.listo, &mut self.vivo].into_iter().flatten().chain(&mut self.mostrados).chain(previo) {
                if l.cosa.es_canto(&k) {
                    l.cosa = Cosa::Canto(nombre.into());
                    l.i = l.i.min(nueva.estrofas().len().saturating_sub(1));
                }
            }
        }
        self.pagina = Pagina::Cosa(Cosa::Canto(nueva.titulo().into()));
        self.releer();
    }

    fn borrar_cancion(&mut self, titulo: &str) {
        let Some(k) = self.e.cancion(titulo).map(|c| c.clave().to_owned()) else { return };
        self.al_estado(Mensaje::BorrarCancion(titulo.into()));
        self.listo_el_formulario();
        self.cambios.canciones += 1;
        // «Deshacer» la traería de vuelta sin letra.
        let habia = !self.programa.is_empty();
        let mut cambio = false;
        for p in self.historia.iter_mut().chain(&mut self.deshecho).map(|h| &mut h.programa).chain([&mut self.programa])
        {
            cambio |= p.quitar_canto(&k);
        }
        self.cambios.programa += u64::from(cambio);
        if habia && self.programa.is_empty() {
            self.ultimo = None;
            self.es_otro_programa();
        }
        self.mostrados.retain(|l| !l.cosa.es_canto(&k));
        for l in [Some(&mut self.listo), self.antes.as_mut().map(|(l, _)| l)].into_iter().flatten() {
            l.take_if(|l| l.cosa.es_canto(&k));
        }
        self.soltar_filas();
        self.cuidar_pagina();
        self.releer();
    }

    /// Lo abierto ya no existe: la página pasa a la lista.
    fn cuidar_pagina(&mut self) {
        if let Pagina::Cosa(c @ (Cosa::Canto(_) | Cosa::Himno { .. })) = &self.pagina
            && self.letra_de(c).is_none()
        {
            self.pagina = Pagina::Canciones;
        }
    }
}

/// Cuáles no abren, y qué hacer con cada clase.
fn no_se_abre(medios: &[&Medio]) -> Option<String> {
    if medios.is_empty() {
        return None;
    }
    let mut titulos: Vec<&str> = medios.iter().map(|m| &*m.titulo).collect();
    titulos.dedup();
    let que = if titulos.len() == 1 { "medio.no_abre" } else { "medio.no_abren" };
    let mut dice = tf(que, &[&crate::programa::nombrar(&titulos)]);
    for (clase, que) in [
        (Clase::Video, "medio.no_abre.video"),
        (Clase::Audio, "medio.no_abre.audio"),
        (Clase::Imagen, "medio.no_abre.imagen"),
        (Clase::Pdf, "medio.no_abre.pdf"),
    ] {
        if medios.iter().any(|m| m.clase == clase) {
            dice = format!("{dice} {}", t(que));
        }
    }
    Some(dice)
}

fn armar_cuenta(titulo: &str, minutos: Option<u16>, hora: Option<u16>) -> Option<Cosa> {
    let hasta = match (minutos, hora) {
        (Some(m), _) => Hasta::Minutos(m.clamp(1, 600)),
        (None, Some(h)) if h < 24 * 60 => Hasta::Hora(h),
        _ => return None,
    };
    let titulo = titulo.trim();
    Some(Cosa::Cuenta { titulo: if titulo.is_empty() { t("cuenta.titulo").into() } else { titulo.into() }, hasta })
}

#[cfg(test)]
mod pruebas;
