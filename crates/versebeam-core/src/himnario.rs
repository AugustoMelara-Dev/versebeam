//! El himnario de la iglesia, armado con los archivos de su carpeta: las
//! letras en `.txt` y los audios numerados. Versebeam no trae ninguno.

use crate::cancion::{self, Cancion, limpiar};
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
}

impl Himno {
    pub fn cosa(&self) -> Cosa {
        Cosa::Himno { numero: self.numero, nombre: self.nombre.clone() }
    }

    /// Su música, para que suene mientras se pasan las estrofas.
    pub fn musica(&self) -> Option<Medio> {
        let ruta = self.audio.clone()?;
        Some(Medio { clase: Clase::Audio, titulo: self.cosa().titulo(), ruta, segundos: None })
    }
}

/// Un archivo de la carpeta: su nombre sin extensión, su ruta y, si es una
/// letra, lo que dice.
#[derive(Clone, Debug)]
pub struct Archivo {
    pub nombre: String,
    pub ruta: String,
    pub letra: Option<Vec<u8>>,
}

/// Qué se encontró y qué no.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Informe {
    pub letras: usize,
    pub audios: usize,
    pub sin_letra: Vec<u16>,
    pub sin_audio: Vec<u16>,
    /// Las letras que no se pudieron leer, y por qué.
    pub rotas: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Himnario {
    /// Por número.
    himnos: Vec<Himno>,
    letras: Vec<Arc<Cancion>>,
}

impl Himnario {
    pub fn himno(&self, numero: u16) -> Option<&Himno> {
        self.himnos.binary_search_by_key(&numero, |h| h.numero).ok().and_then(|i| self.himnos.get(i))
    }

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
            let h = hay.entry(n).or_insert(Himno { numero: n, nombre: String::new(), letra: None, audio: None });
            match a.letra {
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
        hay.retain(|_, h| h.letra.is_some() || h.audio.is_some());
        informe.letras = hay.values().filter(|h| h.letra.is_some()).count();
        informe.audios = hay.values().filter(|h| h.audio.is_some()).count();
        let falta = |f: fn(&Himno) -> bool| (1..=TOTAL).filter(|n| !hay.get(n).is_some_and(f)).collect();
        informe.sin_letra = falta(|h| h.letra.is_some());
        informe.sin_audio = falta(|h| h.audio.is_some());
        let himnos: Vec<Himno> = hay.into_values().collect();
        let letras = himnos.iter().filter_map(|h| h.letra.clone()).collect();
        (Self { himnos, letras }, informe)
    }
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
        Archivo { nombre: nombre.into(), ruta: format!("{nombre}.txt"), letra: Some(letra.to_vec()) }
    }

    fn mp3(nombre: &str) -> Archivo {
        Archivo { nombre: nombre.into(), ruta: format!("{nombre}.mp3"), letra: None }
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
        assert_eq!((i.sin_letra.len(), i.sin_audio.len()), (612, 611));
        assert!(!i.sin_letra.contains(&331) && i.sin_letra.contains(&2));
        assert_eq!(h.himno(331).unwrap().musica().unwrap().ruta, "331.mp3");
        assert_eq!(h.himno(331).unwrap().letra.as_ref().unwrap().estrofas().len(), 2);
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
