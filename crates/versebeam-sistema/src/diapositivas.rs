//! Las letras que ya están en PowerPoint: cada diapositiva es una estrofa. Es
//! como las tiene casi toda iglesia, y nadie las va a escribir de nuevo.
//!
//! Se lee solo el texto de los `.pptx`. Los `.ppt` de antes de 2007 tienen otro
//! formato: hay que guardarlos otra vez desde PowerPoint.

use std::io::{BufReader, Read, Seek};
use std::path::Path;
use versebeam_core::buscar::palabras;
use versebeam_core::cancion::MAX_LETRA;
use versebeam_core::textos::{t, tf};

/// Lo que puede pesar el texto de una parte: más es otra cosa.
const MAX_PARTE: u64 = 4 << 20;
const MAX_DIAPOSITIVAS: usize = 400;
/// Todas las partes juntas, ya descomprimidas: un archivo de pocos KB puede
/// nombrar muchas veces la misma y pedir gigas.
const MAX_TODO: usize = 64 << 20;
/// El nombre de una parte, adentro del archivo.
const MAX_NOMBRE: usize = 1000;

type Zip<D> = zip::ZipArchive<D>;

pub fn es(r: &Path) -> bool {
    r.extension().is_some_and(|x| x.eq_ignore_ascii_case("pptx"))
}

fn parte(z: &mut Zip<impl Read + Seek>, nombre: &str) -> Option<String> {
    let mut s = String::new();
    z.by_name(nombre).ok()?.take(MAX_PARTE).read_to_string(&mut s).ok()?;
    Some(s)
}

/// Lo que dice `nombre="…"` en una etiqueta.
fn atributo<'a>(etiqueta: &'a str, nombre: &str) -> Option<&'a str> {
    let desde = etiqueta.find(&format!(" {nombre}=\""))? + nombre.len() + 3;
    etiqueta.get(desde..)?.split('"').next()
}

/// Las etiquetas de un XML, cada una con el texto que la sigue.
fn etiquetas(xml: &str) -> impl Iterator<Item = (&str, &str)> {
    xml.split('<').skip(1).filter_map(|x| x.split_once('>'))
}

fn limpio(s: &str) -> String {
    let s = s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'");
    s.replace("&amp;", "&").replace(['\u{b}', '\u{a0}'], " ")
}

/// Las diapositivas en el orden en que se pasan, no en el de los archivos.
fn en_orden(z: &mut Zip<impl Read + Seek>) -> Option<Vec<String>> {
    let presentacion = parte(z, "ppt/presentation.xml")?;
    let relaciones = parte(z, "ppt/_rels/presentation.xml.rels")?;
    let destino = |id: &str| {
        let r =
            etiquetas(&relaciones).find(|(e, _)| e.starts_with("Relationship ") && atributo(e, "Id") == Some(id))?;
        let t = atributo(r.0, "Target").filter(|t| t.len() <= MAX_NOMBRE)?;
        Some(t.strip_prefix('/').map_or_else(|| format!("ppt/{t}"), str::to_owned))
    };
    let ids =
        etiquetas(&presentacion).filter(|(e, _)| e.starts_with("p:sldId ")).filter_map(|(e, _)| atributo(e, "r:id"));
    Some(ids.take(MAX_DIAPOSITIVAS).filter_map(destino).collect())
}

/// Los renglones de una diapositiva. Vacío: está oculta o no tiene texto.
fn renglones(xml: &str) -> Vec<String> {
    let mut hay: Vec<String> = Vec::new();
    let (mut este, mut salta) = (String::new(), false);
    for (e, texto) in etiquetas(xml) {
        let nombre = e.split([' ', '/']).find(|x| !x.is_empty()).unwrap_or_default();
        match (nombre, e.starts_with('/')) {
            ("p:sld", false) if matches!(atributo(e, "show"), Some("0" | "false")) => return Vec::new(),
            ("p:sp", false) => salta = false,
            // El número de la diapositiva, la fecha y el pie no son letra.
            ("p:ph", false) => salta |= matches!(atributo(e, "type"), Some("sldNum" | "dt" | "ftr")),
            ("a:t", false) if !salta && !e.ends_with('/') => este += &limpio(texto),
            ("a:br", _) if !e.starts_with('/') => hay.push(std::mem::take(&mut este)),
            ("a:p", true) => hay.push(std::mem::take(&mut este)),
            _ => {}
        }
    }
    hay.iter().map(|r| r.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|r| !r.is_empty()).collect()
}

/// La diapositiva del comienzo que solo dice cómo se llama: «Himno 331».
fn es_portada(renglones: &[String], nombre: &str) -> bool {
    let (dice, archivo) = (palabras(&renglones.join(" ")), palabras(nombre));
    let suelta =
        |p: &String| matches!(p.as_str(), "himno" | "hymn" | "n" | "no" | "num" | "numero" | "himnario" | "adventista");
    renglones.len() <= 3
        && dice.iter().all(|p| suelta(p) || p.chars().all(|c| c.is_ascii_digit()) || archivo.contains(p))
}

/// La letra, con una estrofa por diapositiva, sin leer entero el archivo: puede traer adentro la música o un video.
pub fn letra_de(ruta: &Path) -> Result<String, String> {
    let archivo = std::fs::File::open(ruta).map_err(|_| t("error.leer").to_owned())?;
    letra_en(&ruta.file_stem().unwrap_or_default().to_string_lossy(), BufReader::new(archivo))
}

fn letra_en(nombre: &str, datos: impl Read + Seek) -> Result<String, String> {
    let mal = || t("diapositivas.no_se_lee").to_owned();
    let mut z = Zip::new(datos).map_err(|_| mal())?;
    let orden = en_orden(&mut z).ok_or_else(mal)?;
    let mut hojas: Vec<Vec<String>> = Vec::new();
    let (mut leido, mut largo) = (0, 0);
    for n in &orden {
        let Some(x) = parte(&mut z, n) else { continue };
        let h = renglones(&x);
        leido += x.len();
        largo += h.iter().map(String::len).sum::<usize>();
        // Cada letra ocupa hasta cuatro bytes: lo que entra no se corta acá.
        if largo > MAX_LETRA * 4 {
            return Err(tf("cancion.letra_larga", &[&MAX_LETRA]));
        }
        if leido > MAX_TODO {
            return Err(mal());
        }
        if !h.is_empty() {
            hojas.push(h);
        }
    }
    if hojas.len() > 1 && hojas.first().is_some_and(|h| es_portada(h, nombre)) {
        hojas.remove(0);
    }
    if hojas.is_empty() {
        return Err(t("diapositivas.sin_texto").to_owned());
    }
    Ok(hojas.iter().map(|h| h.join("\n")).collect::<Vec<_>>().join("\n\n"))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::io::{Cursor, Write as _};

    fn letra(nombre: &str, datos: &[u8]) -> Result<String, String> {
        letra_en(nombre, Cursor::new(datos))
    }

    /// Una presentación de verdad por dentro, con el texto inventado.
    fn pptx(hojas: &[&str]) -> Vec<u8> {
        let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let o = zip::write::SimpleFileOptions::default();
        let mut poner = |n: &str, s: String| {
            z.start_file(n, o).unwrap();
            z.write_all(s.as_bytes()).unwrap();
        };
        // La primera es el archivo de número más alto: el orden lo dice la lista.
        let n = hojas.len();
        let ids: String = (0..n).map(|i| format!(r#"<p:sldId id="{}" r:id="rId{i}"/>"#, 256 + i)).collect();
        poner("ppt/presentation.xml", format!("<p:presentation><p:sldIdLst>{ids}</p:sldIdLst></p:presentation>"));
        let rels: String = (0..n)
            .map(|i| format!(r#"<Relationship Id="rId{i}" Type="x" Target="slides/slide{}.xml"/>"#, n - i))
            .collect();
        poner("ppt/_rels/presentation.xml.rels", format!("<Relationships>{rels}</Relationships>"));
        for (i, h) in hojas.iter().enumerate() {
            poner(&format!("ppt/slides/slide{}.xml", n - i), (*h).to_owned());
        }
        z.finish().unwrap().into_inner()
    }

    const NUMERO: &str =
        r#"<p:sp><p:nvPr><p:ph type="sldNum" idx="4"/></p:nvPr><a:p><a:r><a:t>7</a:t></a:r></a:p></p:sp>"#;

    #[test]
    fn cada_diapositiva_es_una_estrofa() {
        let sp = |s: &str| format!("<p:sld><p:sp>{s}</p:sp>{NUMERO}</p:sld>");
        let uno = sp("<a:p><a:r><a:t>Himno 31</a:t></a:r></a:p><a:p><a:r><a:t>Canto inventado</a:t></a:r></a:p>");
        let dos = sp(
            "<a:p><a:r><a:t>Canto &amp; </a:t></a:r><a:r><a:rPr/><a:t>sigo</a:t></a:r><a:br/><a:r><a:t>¿así?</a:t></a:r></a:p>",
        );
        let coro = sp(
            "<a:p><a:r><a:t>CORO</a:t></a:r></a:p><a:p><a:r><a:t>Gloria</a:t></a:r></a:p><a:p><a:endParaRPr/></a:p>",
        );
        let oculta = r#"<p:sld show="0"><p:sp><a:p><a:r><a:t>No va</a:t></a:r></a:p></p:sp></p:sld>"#;
        let datos = pptx(&[&uno, &dos, oculta, &coro]);
        let letra = letra("031 - Canto inventado", &datos).unwrap();
        assert_eq!(letra, "Canto & sigo\n¿así?\n\nCORO\nGloria");
        let c = versebeam_core::cancion::Cancion::de_archivo("Canto inventado", &letra).unwrap();
        assert_eq!((c.titulo(), c.estrofas().len()), ("Canto inventado", 2));
        assert_eq!(c.estrofas()[1].rotulo, "CORO");
    }

    /// Pesa 6 KB y pedía gigas: la misma diapositiva, 400 veces.
    #[test]
    fn una_presentacion_que_pide_gigas_da_error_enseguida() {
        let repetida = |hoja: String, destino: &str| {
            let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
            let ids: String = (0..400).map(|i| format!(r#"<p:sldId id="{i}" r:id="rId1"/>"#)).collect();
            for (n, s) in [
                ("ppt/presentation.xml", ids),
                ("ppt/_rels/presentation.xml.rels", format!(r#"<Relationship Id="rId1" Target="{destino}"/>"#)),
                ("ppt/slides/slide1.xml", hoja),
            ] {
                z.start_file(n, zip::write::SimpleFileOptions::default()).unwrap();
                z.write_all(s.as_bytes()).unwrap();
            }
            z.finish().unwrap().into_inner()
        };
        let mucho = "canto ".repeat(600_000);
        let con_letra = repetida(format!("<p:sld><a:p><a:t>{mucho}</a:t></a:p></p:sld>"), "slides/slide1.xml");
        assert!(con_letra.len() < 20_000, "{}", con_letra.len());
        assert_eq!(letra("x", &con_letra), Err(tf("cancion.letra_larga", &[&MAX_LETRA])));
        // Sin letra, lo que se cuenta es lo descomprimido.
        let sin_letra = repetida(format!("<p:sld>{mucho}</p:sld>"), "slides/slide1.xml");
        assert_eq!(letra("x", &sin_letra), Err(t("diapositivas.no_se_lee").to_owned()));
        // Ni el nombre de la parte puede pesar.
        let z = repetida(String::new(), &mucho);
        assert_eq!(en_orden(&mut Zip::new(Cursor::new(&z)).unwrap()), Some(Vec::new()));
    }

    /// Con un video adentro pesa más de lo que conviene tener en la memoria.
    #[test]
    fn de_una_presentacion_enorme_se_lee_la_letra() {
        let dir = std::env::temp_dir().join(format!("versebeam-enorme-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut f = std::fs::File::create(dir.join("9 Canto.pptx")).unwrap();
        // Lo de adelante no es del zip: pesa sin tener que escribirlo.
        f.seek(std::io::SeekFrom::Start(300 << 20)).unwrap();
        f.write_all(&pptx(&["<p:sld><a:p><a:t>Uno</a:t></a:p></p:sld>"])).unwrap();
        drop(f);
        let r = crate::himnario::leer(&dir);
        let t = crate::archivos::traer_canciones(&[dir.join("9 Canto.pptx")]);
        std::fs::remove_dir_all(&dir).unwrap();
        let (h, i) = r.unwrap();
        assert_eq!(i.rotas, []);
        assert_eq!(h.himno(9).unwrap().letra.as_ref().unwrap().letra(), "Uno");
        assert_eq!(t.fallidas, []);
        assert_eq!(t.canciones[0].letra(), "Uno");
    }

    #[test]
    fn lo_que_no_es_una_presentacion_se_dice() {
        assert!(letra("x", b"nada").is_err());
        assert_eq!(letra("x", &pptx(&["<p:sld/>"])), Err(t("diapositivas.sin_texto").to_owned()));
    }
}
