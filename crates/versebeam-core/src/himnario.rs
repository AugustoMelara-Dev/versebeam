//! El himnario: los himnos que trae el programa (`clasicos`) y los de la
//! carpeta de la iglesia, con sus letras, audios y videos numerados. El
//! himnario entero tiene dueño y por eso no viene. Si un himno está en los
//! dos lados vale el de la iglesia, y el nuestro pone lo que le falte.

use crate::cancion::{self, Cancion, limpiar};
use crate::clasicos;
use crate::programa::{Clase, Cosa, Medio};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Los himnos del Himnario Adventista. Con esto se dice cuáles faltan.
pub const TOTAL: u16 = 613;
/// Un archivo con un número más alto no es un himno: «2024 informe.txt».
const MAX_NUMERO: u16 = 999;

#[derive(Clone, Debug, PartialEq)]
pub struct Himno {
    pub numero: u16,
    pub nombre: String,
    /// Falta si solo está el audio.
    pub letra: Option<Arc<Cancion>>,
    /// La ruta del audio.
    pub audio: Option<String>,
    /// La ruta del video, con la letra cantada.
    pub video: Option<String>,
    /// En qué segundo del audio empieza cada estrofa. Vacío: no se sabe.
    pub tiempos: Vec<f64>,
}

impl Himno {
    pub fn cosa(&self) -> Cosa {
        match self.pelicula() {
            Some(v) if self.letra.is_none() && self.audio.is_none() => Cosa::Medio(v),
            _ => Cosa::Himno { numero: self.numero, nombre: self.nombre.clone() },
        }
    }

    /// «331. Firmes y adelante».
    fn titulo(&self) -> String {
        Cosa::Himno { numero: self.numero, nombre: self.nombre.clone() }.titulo()
    }

    /// Su video, si la iglesia lo tiene.
    pub fn pelicula(&self) -> Option<Medio> {
        let ruta = self.video.clone()?;
        Some(Medio { clase: Clase::Video, titulo: self.titulo(), ruta, segundos: None })
    }

    /// Su música, para que suene mientras se pasan las estrofas.
    pub fn musica(&self) -> Option<Medio> {
        let ruta = self.audio.clone()?;
        Some(Medio { clase: Clase::Audio, titulo: self.titulo(), ruta, segundos: None })
    }
}

/// Un archivo de la carpeta: su nombre sin extensión, su ruta y, si es una
/// letra, lo que dice.
#[derive(Clone, Debug)]
pub struct Archivo {
    pub nombre: String,
    pub ruta: String,
    pub letra: Option<Vec<u8>>,
    pub video: bool,
}

/// Qué se encontró y qué no.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Informe {
    pub letras: usize,
    pub audios: usize,
    pub videos: usize,
    pub sin_letra: Vec<u16>,
    pub sin_audio: Vec<u16>,
    /// Las letras que no se pudieron leer, y por qué.
    pub rotas: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Himnario {
    /// Los de la iglesia, por número.
    himnos: Vec<Himno>,
    /// Con los que trae el programa, por número.
    todos: Vec<Himno>,
    letras: Vec<Arc<Cancion>>,
}

/// Sin la carpeta de la iglesia: los que trae el programa.
impl Default for Himnario {
    fn default() -> Self {
        Self::con(Vec::new())
    }
}

impl Himnario {
    fn con(himnos: Vec<Himno>) -> Self {
        let mut todos: BTreeMap<u16, Himno> = clasicos::todos().iter().map(|h| (h.numero, h.clone())).collect();
        for h in &himnos {
            let junto = todos.remove(&h.numero).map_or_else(|| h.clone(), |nuestro| completar(h, nuestro));
            todos.insert(h.numero, junto);
        }
        let todos: Vec<Himno> = todos.into_values().collect();
        let letras = todos.iter().filter_map(|h| h.letra.clone()).collect();
        Self { himnos, todos, letras }
    }

    /// El de ese número.
    pub fn himno(&self, numero: u16) -> Option<&Himno> {
        self.todos.binary_search_by_key(&numero, |h| h.numero).ok().and_then(|i| self.todos.get(i))
    }

    /// Los que se pueden proyectar.
    pub fn todos(&self) -> &[Himno] {
        &self.todos
    }

    /// Los de la carpeta de la iglesia.
    pub fn himnos(&self) -> &[Himno] {
        &self.himnos
    }

    pub fn letras(&self) -> &[Arc<Cancion>] {
        &self.letras
    }

    pub(crate) fn de_letra(&self, c: &Arc<Cancion>) -> Option<&Himno> {
        self.himno(numero(c.titulo())?.0)
    }

    /// Arma el himnario con lo que haya. El número manda: el nombre del archivo
    /// puede tener las tildes rotas.
    pub fn de_archivos(archivos: Vec<Archivo>) -> (Self, Informe) {
        let mut hay: BTreeMap<u16, Himno> = BTreeMap::new();
        let mut informe = Informe::default();
        for a in archivos {
            let Some((n, resto)) = numero(&a.nombre) else { continue };
            // Una tilde que ya se perdió: el título sale de la letra.
            let nombre = Some(arreglar(resto)).filter(|n| !n.contains('\u{FFFD}')).unwrap_or_default();
            let h = hay.entry(n).or_insert(Himno {
                numero: n,
                nombre: String::new(),
                letra: None,
                audio: None,
                video: None,
                tiempos: vec![],
            });
            match a.letra {
                None if a.video => {
                    h.video.get_or_insert(a.ruta);
                    if h.nombre.is_empty() {
                        h.nombre = nombre;
                    }
                }
                None => {
                    // De dos audios del mismo himno queda el primero.
                    h.audio.get_or_insert(a.ruta);
                    if h.nombre.is_empty() {
                        h.nombre = nombre;
                    }
                }
                Some(_) if h.letra.is_some() => {}
                Some(bytes) => match leer(n, &nombre, &bytes) {
                    Ok((nombre, c)) => {
                        h.nombre = nombre;
                        h.letra = Some(Arc::new(c));
                    }
                    Err(e) => informe.rotas.push((a.nombre, e)),
                },
            }
        }
        // Un número sin letra ni audio (la letra no se pudo leer) no es un himno.
        hay.retain(|_, h| h.letra.is_some() || h.audio.is_some() || h.video.is_some());
        informe.letras = hay.values().filter(|h| h.letra.is_some()).count();
        informe.audios = hay.values().filter(|h| h.audio.is_some()).count();
        informe.videos = hay.values().filter(|h| h.video.is_some()).count();
        let h = Self::con(hay.into_values().collect());
        // Lo que trae el programa no falta.
        let falta = |f: fn(&Himno) -> bool| (1..=TOTAL).filter(|n| !h.himno(*n).is_some_and(f)).collect();
        informe.sin_letra = falta(|h| h.letra.is_some());
        informe.sin_audio = falta(|h| h.audio.is_some());
        (h, informe)
    }
}

/// El himno de la iglesia, con lo que le falta tomado del nuestro. Si son dos
/// himnos distintos con el mismo número, el de la iglesia queda solo.
fn completar(suyo: &Himno, nuestro: Himno) -> Himno {
    let (a, b) = (cancion::clave(&suyo.nombre), cancion::clave(&nuestro.nombre));
    if !a.starts_with(&b) && !b.starts_with(&a) {
        return suyo.clone();
    }
    let mut h = suyo.clone();
    if h.nombre.is_empty() {
        h.nombre = nuestro.nombre;
    }
    let cuantas = |l: &Option<Arc<Cancion>>| l.as_ref().map(|l| l.estrofas().len());
    if h.letra.is_none() {
        h.letra = nuestro.letra.clone();
    }
    // Nuestra música dura lo que nuestras estrofas: con otras no serviría.
    if h.audio.is_none() && cuantas(&h.letra) == cuantas(&nuestro.letra) {
        (h.audio, h.tiempos) = (nuestro.audio, nuestro.tiempos);
    }
    h
}

/// «331 - Firmes y adelante» es el 331, y lo que sigue. Un número que no
/// empieza el nombre no cuenta, salvo «Himno 331».
fn numero(nombre: &str) -> Option<(u16, &str)> {
    let s = nombre.trim_start();
    let baja = s.to_lowercase();
    let s = ["himno", "hymn"].iter().find(|p| baja.starts_with(**p)).map_or(s, |p| s.get(p.len()..).unwrap_or(s));
    let s = s.trim_start_matches([' ', '_', '-', '#', '.']);
    let fin = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    let (n, resto) = s.split_at(fin);
    let n: u16 = n.parse().ok().filter(|n| (1..=MAX_NUMERO).contains(n))?;
    // «1ra estrofa» o «3x» no es un número de himno.
    (!resto.starts_with(char::is_alphabetic))
        .then(|| (n, resto.trim_start_matches([' ', '_', '-', '.', '–', ')', ':']).trim_end()))
}

fn leer(n: u16, nombre: &str, bytes: &[u8]) -> Result<(String, Cancion), String> {
    let texto = limpiar(&arreglar(&cancion::texto_de_archivo(bytes)));
    // El encabezado «331. Firmes y adelante» o «HIMNO 331» no es letra.
    let mut texto = texto.trim_start();
    let mut titulo = nombre.replace('_', " ").trim().to_owned();
    if let Some((r, sigue)) = texto.split_once('\n')
        && let Some((x, resto)) = numero(r)
        && x == n
    {
        if titulo.is_empty() {
            titulo = resto.to_owned();
        }
        texto = sigue.trim_start();
    }
    if titulo.is_empty() {
        texto.lines().next().unwrap_or_default().trim().trim_end_matches([',', ';', '.', ':']).clone_into(&mut titulo);
    }
    let c = Cancion::de_archivo(&titulo, texto)?;
    let nombre = c.titulo().to_owned();
    Ok((nombre.clone(), Cancion::new(&format!("{n}. {nombre}"), c.autor(), c.letra(), true)?.con_el_coro()))
}

/// Tildes rotas: «oraciÃ³n» es «oración» leída con el alfabeto equivocado.
fn arreglar(s: &str) -> String {
    if !s.contains(['Ã', 'Â']) {
        return s.to_owned();
    }
    let bytes: Option<Vec<u8>> = s.chars().map(cancion::a_1252).collect();
    bytes.and_then(|b| String::from_utf8(b).ok()).unwrap_or_else(|| s.to_owned())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn txt(nombre: &str, letra: &[u8]) -> Archivo {
        Archivo { nombre: nombre.into(), ruta: format!("{nombre}.txt"), letra: Some(letra.to_vec()), video: false }
    }

    fn mp3(nombre: &str) -> Archivo {
        Archivo { nombre: nombre.into(), ruta: format!("{nombre}.mp3"), letra: None, video: false }
    }

    #[test]
    fn se_arma_con_lo_que_haya_en_la_carpeta() {
        let (h, i) = Himnario::de_archivos(vec![
            txt("331 - Canto inventado", b"Uno de prueba\nsigue\n\nCoro\nCanta"),
            mp3("331"),
            mp3("002"),
            txt("notas del coro", b"nada"),
            txt("2024 informe", b"nada"),
            txt("7", b""),
        ]);
        let titulos: Vec<_> = h.himnos().iter().map(|h| h.cosa().titulo()).collect();
        assert_eq!(titulos, ["2", "331. Canto inventado"]);
        assert_eq!((i.letras, i.audios, i.rotas.len()), (1, 2, 1));
        // No falta el que está en la carpeta ni el que trae el programa.
        let incluidos = clasicos::todos().len();
        assert_eq!((i.sin_letra.len(), i.sin_audio.len()), (612 - incluidos, 611 - incluidos));
        assert!(!i.sin_letra.contains(&331) && i.sin_letra.contains(&2) && !i.sin_letra.contains(&61));
        assert_eq!(h.himno(331).unwrap().musica().unwrap().ruta, "331.mp3");
        assert_eq!(h.himno(331).unwrap().letra.as_ref().unwrap().estrofas().len(), 2);
    }

    #[test]
    fn el_de_la_iglesia_vale_mas_y_el_nuestro_lo_completa() {
        let nuestro = clasicos::todos().iter().find(|h| h.numero == 378).unwrap();
        assert_eq!(Himnario::default().himno(378), Some(nuestro));
        // Solo la grabación de la iglesia: la letra la ponemos nosotros.
        let (h, i) = Himnario::de_archivos(vec![mp3("378")]);
        let suyo = h.himno(378).unwrap();
        assert_eq!((&suyo.nombre, &suyo.letra), (&nuestro.nombre, &nuestro.letra));
        assert_eq!((suyo.audio.as_deref(), suyo.tiempos.len()), (Some("378.mp3"), 0));
        assert_eq!((i.letras, h.himnos().len()), (0, 1), "lo de la iglesia se cuenta aparte");
        // Su letra con las mismas estrofas: suena nuestra música. Con otras, no.
        let letra = |n: usize| (0..n).map(|i| format!("canto así {i}")).collect::<Vec<_>>().join("\n\n");
        for (n, suena) in [(3, true), (2, false)] {
            let (h, _) = Himnario::de_archivos(vec![txt("378 Oh, qué amigo nos es Cristo", letra(n).as_bytes())]);
            assert_eq!(h.himno(378).unwrap().audio.is_some(), suena);
            assert_eq!(h.himno(378).unwrap().letra.as_ref().unwrap().estrofas().len(), n);
        }
        // Otro himnario, con otro himno en ese número.
        let (h, _) = Himnario::de_archivos(vec![txt("378 Canto inventado", b"Uno")]);
        assert_eq!((h.himno(378).unwrap().nombre.as_str(), &h.himno(378).unwrap().audio), ("Canto inventado", &None));
    }

    #[test]
    fn un_himno_que_solo_tiene_video_es_ese_video() {
        let mp4 = |n: &str| Archivo { nombre: n.into(), ruta: format!("{n}.mp4"), letra: None, video: true };
        let (h, i) = Himnario::de_archivos(vec![mp4("012 - Inventado"), mp4("331"), txt("331 Otro", b"Uno")]);
        assert_eq!((i.videos, i.letras), (2, 1));
        assert!(matches!(h.himno(12).unwrap().cosa(), Cosa::Medio(m) if m.titulo == "12. Inventado"));
        // Con letra, lo que sale es la letra; el video queda para quien lo pida.
        assert!(matches!(h.himno(331).unwrap().cosa(), Cosa::Himno { .. }));
        assert_eq!(h.himno(331).unwrap().pelicula().unwrap().ruta, "331.mp4");
    }

    #[test]
    fn el_coro_vuelve_despues_de_cada_estrofa() {
        let partes = |letra: &str| {
            let (h, i) = Himnario::de_archivos(vec![txt("9 Uno", letra.as_bytes())]);
            assert!(i.rotas.is_empty(), "{:?}", i.rotas);
            let c = h.himno(9).unwrap().letra.clone().unwrap();
            c.estrofas().iter().map(|e| e.renglones.join("/")).collect::<Vec<_>>().join(" | ")
        };
        for coro in ["Coro\n", "CORO:\n", "[Estribillo]\n"] {
            assert_eq!(partes(&format!("a\nb\n\n{coro}gloria\n\nc\n\nd")), "a/b | gloria | c | gloria | d | gloria");
        }
        assert_eq!(partes("1. a\n\nCoro\ngloria\n\n2. c"), partes("1. a\n\nCoro\ngloria\n\n2. c\n\nCoro"));
        assert_eq!(partes("a\n\nCoro\ngloria\n\nc\n\nAmén."), "a | gloria | c | gloria | Amén.");
        // Ya está dicho dónde va, o no hay nada después: queda igual.
        assert_eq!(partes("a\n\nCoro\ngloria\n\nc\n\nCoro\n\nd"), "a | gloria | c | gloria | d");
        assert_eq!(partes("a\n\nc\n\nCoro\ngloria"), "a | c | gloria");
        assert_eq!(partes("a\n\nCoro\ngloria\n\nPuente\nx\n\nc"), "a | gloria | x | c");
        assert_eq!(partes("a\n\nb"), "a | b");
    }

    /// Los archivos viejos traen las tildes de mil maneras.
    #[test]
    fn las_tildes_rotas_se_arreglan() {
        let bien = "Oh, qué canción\nde corazón";
        let viejo: Vec<u8> = bien.chars().map(|c| cancion::a_1252(c).unwrap()).collect();
        // Leído como Windows-1252 y vuelto a guardar en UTF-8.
        let dos_veces: String = bien.bytes().map(char::from).collect();
        for bytes in [bien.as_bytes().to_vec(), viejo, dos_veces.into_bytes()] {
            let (h, i) = Himnario::de_archivos(vec![txt("012 Canci\u{FFFD}n", &bytes)]);
            assert!(i.rotas.is_empty(), "{:?}", i.rotas);
            assert_eq!(h.himno(12).unwrap().letra.as_ref().unwrap().letra(), bien);
        }
        assert_eq!(arreglar("oraciÃ³n"), "oración");
        assert_eq!(arreglar("Âmbar Ã"), "Âmbar Ã", "lo que no se puede arreglar queda igual");
    }

    #[test]
    fn el_titulo_sale_del_archivo_o_de_la_letra() {
        for (nombre, letra, titulo) in [
            ("331", "331. Canto inventado\n\nUno\ndos", "Canto inventado"),
            ("331", "HIMNO 331\nPrimera línea,\nsegunda", "Primera línea"),
            ("Himno_331_Canto_inventado", "Uno\ndos", "Canto inventado"),
            ("331 - Archivo", "Título: Canto inventado\nUno", "Canto inventado"),
        ] {
            let (h, _) = Himnario::de_archivos(vec![txt(nombre, letra.as_bytes())]);
            assert_eq!(h.himno(331).unwrap().nombre, titulo, "{nombre}: {letra}");
        }
    }

    #[test]
    fn de_dos_audios_queda_uno() {
        let (h, _) = Himnario::de_archivos(vec![mp3("001"), mp3("001 instrumental")]);
        assert_eq!(h.himno(1).unwrap().audio.as_deref(), Some("001.mp3"));
    }
}
