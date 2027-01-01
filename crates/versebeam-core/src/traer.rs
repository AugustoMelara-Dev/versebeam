//! Las canciones que vienen de otro programa: Holyrics, OpenLyrics (OpenLP),
//! OpenSong y ChordPro. Quedan como si alguien las hubiera escrito acá: se van
//! los acordes y las notas; quedan las estrofas, el coro y el orden.
//!
//! De dónde sale cada formato:
//! - Holyrics, JSON: `lyrics.paragraphs`, como lo lee FreeShow
//!   (`src/frontend/converters/holyrics.ts` en github.com/ChurchApps/FreeShow), y
//!   `slides` con `order`, como lo documenta github.com/holyrics/API-Server.
//! - Holyrics, TXT: «Título:», «Artista:» y «[Coro]», según
//!   reunapresenter.com/en/vs/holyrics. No hubo un archivo real para comparar.
//! - OpenLyrics: docs.openlyrics.org/en/latest/dataformat.html
//! - OpenSong: lo que anota OpenLP en `songs/lib/importers/opensong.py`.
//! - ChordPro: chordpro.org/chordpro/chordpro-directives

use crate::biblia::entidades;
use crate::cancion::{Cancion, Estrofa, MAX_CANCIONES, MAX_LETRA, MAX_TITULO, clave, limpiar, rotulo};
use crate::textos::{t, tf};
use serde_json::Value;

/// Las extensiones de estas canciones, para el diálogo. Las de OpenSong pueden
/// no tener ninguna.
pub const EXTENSIONES: [&str; 8] = ["txt", "json", "xml", "cho", "crd", "pro", "chopro", "chordpro"];

/// Una más de las que entran: con esa se avisa que no entraron todas.
const MAX: usize = MAX_CANCIONES + 1;
/// Más pantallas que estas no son una canción. Los que leen paran ahí: cada una
/// se compara con las de antes, y miles no terminaban.
const MAX_PARTES: usize = 500;

/// Cada canción del archivo, o cómo se llama la que no entra y por qué.
pub type Leidas = Vec<Result<Cancion, (String, String)>>;

/// Lee un archivo con una o muchas canciones. `nombre` y `extension` son los
/// del archivo. El error dice por qué no se entiende entero.
pub fn leer(nombre: &str, extension: &str, texto: &str) -> Result<Leidas, String> {
    let no = || t("canciones.no_se_entiende").to_owned();
    let ext = extension.to_lowercase();
    let es_xml = texto.trim_start().starts_with('<');
    let acordes = ["cho", "crd", "pro", "chopro", "chordpro"].contains(&ext.as_str());
    // Un `.pro` de ProPresenter no es texto.
    let raro = |c: char| c.is_control() && !c.is_whitespace();
    if (es_xml || acordes || ext == "json") && texto.contains(raro) {
        return Err(no());
    }
    let hay = match ext.as_str() {
        "json" => holyrics(nombre, texto).ok_or_else(no)?,
        _ if es_xml => vec![xml(nombre, texto).ok_or_else(no)?],
        "xml" => return Err(no()),
        _ if acordes => chordpro(nombre, texto),
        _ => sueltas(texto)
            .into_iter()
            .take(MAX)
            .map(|x| Cancion::de_archivo(nombre, x).map_err(|e| (titulo_de(nombre, x), e)))
            .collect(),
    };
    if hay.is_empty() { Err(no()) } else { Ok(hay) }
}

// ---- Un texto con varias ----

/// «Título: …» dice título, y el valor.
fn dato(renglon: &str) -> Option<(String, &str)> {
    let (k, v) = renglon.split_once(':')?;
    let k = clave(k);
    ["titulo", "title", "artista", "artist", "autor", "author"].contains(&k.as_str()).then(|| (k, v.trim()))
}

fn titulo_de(nombre: &str, texto: &str) -> String {
    let t = texto.lines().filter_map(dato).find(|(k, _)| k.starts_with("tit")).map(|(_, v)| v).unwrap_or_default();
    if t.is_empty() { nombre.to_owned() } else { t.to_owned() }
}

/// El texto de cada canción: empiezan donde se juntan «Título:» y «Artista:».
/// Si la primera no está arriba de todo, es una sola.
fn sueltas(texto: &str) -> Vec<&str> {
    let mut cortes = Vec::new();
    let (mut lugar, mut bloque, mut con_titulo) = (0, None, false);
    for r in texto.split_inclusive('\n') {
        match dato(r.trim_start_matches('\u{FEFF}')) {
            Some((k, _)) => {
                let desde = *bloque.get_or_insert(lugar);
                if k.starts_with("tit") && !con_titulo {
                    con_titulo = true;
                    cortes.push(desde);
                }
            }
            None => (bloque, con_titulo) = (None, false),
        }
        lugar += r.len();
    }
    if cortes.len() < 2 || cortes.first().and_then(|c| texto.get(..*c)).is_none_or(|x| !x.trim().is_empty()) {
        return vec![texto];
    }
    let finales = cortes.iter().skip(1).copied().chain([texto.len()]);
    let sin_raya = |x: &str| x.trim_end_matches(|c: char| c.is_whitespace() || "-=_*".contains(c)).len();
    cortes.iter().zip(finales).filter_map(|(a, b)| texto.get(*a..b)).filter_map(|x| x.get(..sin_raya(x))).collect()
}

// ---- Una canción por partes ----

/// Una pantalla, y con qué la nombra el orden.
struct Parte {
    codigo: String,
    estrofa: Estrofa,
}

impl Parte {
    fn new(codigo: impl ToString, rotulo: &str, texto: &str) -> Self {
        let uno = |r: &str| r.split_whitespace().collect::<Vec<_>>().join(" ");
        let renglones = limpiar(texto).lines().map(uno).filter(|r| !r.is_empty()).collect();
        let rotulo = uno(&limpiar(rotulo).replace(['[', ']'], " "));
        Self { codigo: codigo.to_string(), estrofa: Estrofa { rotulo, renglones } }
    }
}

/// La canción escrita como acá: cada parte una vez y, al repetirse, solo su
/// rótulo. Si leída así no sale lo que tiene que salir, va toda escrita.
fn armar(
    nombre: &str,
    titulo: &str,
    autor: &str,
    partes: &[Parte],
    orden: &[String],
) -> Result<Cancion, (String, String)> {
    let titulo = Some(titulo.trim()).filter(|x| !x.is_empty()).unwrap_or(nombre);
    let corto = |x: &str| x.trim().chars().take(MAX_TITULO).collect::<String>();
    let largo: usize = partes.iter().flat_map(|p| &p.estrofa.renglones).map(String::len).sum();
    if partes.len().max(orden.len()) > MAX_PARTES || largo > MAX_LETRA * 4 {
        return Err((corto(titulo), tf("cancion.letra_larga", &[&MAX_LETRA])));
    }
    let de = |codigo: &String| -> Vec<&Estrofa> {
        partes.iter().filter(|p| p.codigo == *codigo && !p.estrofa.renglones.is_empty()).map(|p| &p.estrofa).collect()
    };
    let mut grupos: Vec<Vec<&Estrofa>> = orden.iter().map(de).filter(|g| !g.is_empty()).collect();
    if grupos.is_empty() {
        grupos = partes.iter().filter(|p| !p.estrofa.renglones.is_empty()).map(|p| vec![&p.estrofa]).collect();
    }
    let letra = |abreviar: bool| {
        let mut bloques = Vec::new();
        for (i, g) in grupos.iter().enumerate() {
            let ya = abreviar && grupos.iter().take(i).any(|x| x == g);
            for (j, e) in g.iter().enumerate() {
                let rotulo = if e.rotulo.is_empty() { String::new() } else { format!("[{}]", e.rotulo) };
                match ya && g.first().is_some_and(|e| !e.rotulo.is_empty()) {
                    true if j > 0 => {}
                    true => bloques.push(rotulo),
                    false if rotulo.is_empty() => bloques.push(e.renglones.join("\n")),
                    false => bloques.push(format!("{rotulo}\n{}", e.renglones.join("\n"))),
                }
            }
        }
        bloques.join("\n\n")
    };
    let espero = || grupos.iter().flatten().map(|e| &e.renglones);
    let hacer = |abreviar| Cancion::new(&corto(titulo), &corto(autor), &letra(abreviar), true);
    match hacer(true) {
        Ok(c) if c.estrofas().iter().map(|e| &e.renglones).eq(espero()) => Ok(c),
        _ => hacer(false).map_err(|e| (corto(titulo), e)),
    }
}

// ---- Holyrics ----

fn holyrics(nombre: &str, texto: &str) -> Option<Leidas> {
    let hay = match serde_json::from_str(texto).ok()? {
        Value::Array(v) => v,
        v => vec![v],
    };
    // Otro JSON cualquiera no es de canciones.
    if !hay.iter().any(|c| c.get("lyrics").is_some() || c.get("slides").is_some()) {
        return None;
    }
    Some(hay.iter().take(MAX).map(|c| una_de_holyrics(nombre, c)).collect())
}

fn una_de_holyrics(nombre: &str, c: &Value) -> Result<Cancion, (String, String)> {
    let dice = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
    let vacio = Value::Null;
    let letra = c.get("lyrics").unwrap_or(&vacio);
    let parrafos = letra.get("paragraphs").or(c.get("slides")).and_then(Value::as_array);
    let mut partes: Vec<Parte> = parrafos
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(i, p)| {
            let n = p.get("number").and_then(Value::as_u64).unwrap_or(i as u64 + 1);
            let como = Some(dice(p, "description")).filter(|d| !d.is_empty());
            Parte::new(n, &como.unwrap_or_else(|| dice(p, "slide_description")), &dice(p, "text"))
        })
        .collect();
    if partes.is_empty() {
        let entera = limpiar(letra.as_str().unwrap_or(&dice(letra, "full_text")));
        partes = por_renglon_vacio(&entera).iter().enumerate().map(|(i, x)| Parte::new(i + 1, "", x)).collect();
    }
    let orden: Vec<String> =
        dice(c, "order").split(',').map(|n| n.trim().to_owned()).filter(|n| !n.is_empty()).collect();
    // Un orden que nombra lo que no hay no se entiende: van todas.
    let codigos: std::collections::HashSet<&str> = partes.iter().map(|p| p.codigo.as_str()).collect();
    let vale = orden.iter().all(|n| codigos.contains(n.as_str()));
    let autor = Some(dice(c, "author")).filter(|a| !a.trim().is_empty()).unwrap_or_else(|| dice(c, "artist"));
    armar(nombre, &dice(c, "title"), &autor, &partes, if vale { &orden } else { &[] })
}

fn por_renglon_vacio(texto: &str) -> Vec<String> {
    let mut hay = vec![String::new()];
    for r in texto.lines() {
        match hay.last_mut() {
            Some(u) if !r.trim().is_empty() => *u += &format!("{r}\n"),
            Some(u) if !u.is_empty() => hay.push(String::new()),
            _ => {}
        }
    }
    hay
}

// ---- XML: OpenLyrics y OpenSong ----

/// Lo que hay en un XML, en orden.
enum Trozo<'a> {
    /// La etiqueta entera y si se cierra sola.
    Abre(&'a str, bool),
    Cierra(&'a str),
    Texto(String),
}

/// «ol:verse name="v1"» es «verse».
fn nombre_de(etiqueta: &str) -> &str {
    let n = etiqueta.split(|c: char| c.is_whitespace() || c == '/').next().unwrap_or_default();
    n.rsplit(':').next().unwrap_or_default()
}

fn atributo<'a>(etiqueta: &'a str, nombre: &str) -> &'a str {
    let mut resto = etiqueta;
    while let Some((antes, sigue)) = resto.split_once('=') {
        let sigue = sigue.trim_start();
        let Some(comilla) = sigue.chars().next().filter(|c| matches!(c, '"' | '\'')) else { break };
        let Some((valor, otros)) = sigue[1..].split_once(comilla) else { break };
        if antes.split_whitespace().last() == Some(nombre) {
            return valor;
        }
        resto = otros;
    }
    ""
}

/// `None`: está cortado o define entidades propias, que pueden traer otros
/// archivos o no terminar nunca. Las de siempre (`&amp;`) se leen.
fn trozos(xml: &str) -> Option<Vec<Trozo<'_>>> {
    let (mut hay, mut resto) = (Vec::new(), xml);
    while let Some(i) = resto.find('<') {
        hay.push(Trozo::Texto(entidades(&resto[..i])));
        resto = &resto[i..];
        if let Some(r) = resto.strip_prefix("<!--") {
            resto = r.split_once("-->")?.1;
        } else if let Some(r) = resto.strip_prefix("<![CDATA[") {
            let (texto, r) = r.split_once("]]>")?;
            hay.push(Trozo::Texto(texto.to_owned()));
            resto = r;
        } else {
            let mut comilla = None;
            let fin = resto.find(|c| {
                match (comilla, c) {
                    (None, '"' | '\'') => comilla = Some(c),
                    (Some(x), _) if x == c => comilla = None,
                    _ => {}
                }
                c == '>' && comilla.is_none()
            })?;
            let e = &resto[1..fin];
            resto = &resto[fin + 1..];
            if e.starts_with('!') {
                if e.contains('[') {
                    return None;
                }
            } else if let Some(e) = e.strip_prefix('/') {
                hay.push(Trozo::Cierra(nombre_de(e)));
            } else if !e.starts_with('?') {
                hay.push(Trozo::Abre(e, e.ends_with('/')));
            }
        }
    }
    Some(hay)
}

fn xml(nombre: &str, texto: &str) -> Option<Result<Cancion, (String, String)>> {
    let hay = trozos(texto)?;
    let raiz = hay.iter().find_map(|x| if let Trozo::Abre(e, _) = x { Some(nombre_de(e)) } else { None });
    let entera = hay.iter().any(|x| matches!(x, Trozo::Cierra("song")));
    if raiz != Some("song") || !entera {
        return None;
    }
    let es_openlyrics = hay.iter().any(|x| matches!(x, Trozo::Abre(e, _) if nombre_de(e) == "verse"));
    Some(if es_openlyrics { openlyrics(nombre, &hay) } else { opensong(nombre, &hay) })
}

/// Lo que dicen las etiquetas que se llaman así, con sus atributos.
fn textos<'a>(hay: &[Trozo<'a>], cual: &str) -> Vec<(&'a str, String)> {
    let mut v: Vec<(&str, String)> = Vec::new();
    let mut adentro = false;
    for x in hay {
        match x {
            Trozo::Abre(e, sola) if nombre_de(e) == cual => {
                v.push((e, String::new()));
                adentro = !sola;
            }
            Trozo::Cierra(n) if *n == cual => adentro = false,
            Trozo::Texto(s) if adentro => v.last_mut().into_iter().for_each(|(_, t)| *t += s),
            _ => {}
        }
    }
    v
}

/// «v1» y «V» de OpenLyrics y OpenSong, dicho como acá.
fn rotulo_de(codigo: &str) -> String {
    let fin = codigo.find(|c: char| !c.is_alphabetic()).unwrap_or(codigo.len());
    let (letra, numero) = codigo.split_at(fin);
    let nombre = match letra.to_lowercase().as_str() {
        "v" | "" => "Estrofa",
        "c" => "Coro",
        "b" => "Puente",
        "p" => "Precoro",
        "i" => "Intro",
        "e" | "t" => "Final",
        "o" => "Otra",
        // Ya es un nombre: «Coro 2», «Bridge».
        _ => return codigo.to_owned(),
    };
    format!("{nombre} {}", numero.trim()).trim_end().to_owned()
}

fn openlyrics(nombre: &str, hay: &[Trozo<'_>]) -> Result<Cancion, (String, String)> {
    // Una canción en varios idiomas repite cada estrofa: queda el español o, si
    // no está, el primero.
    let versos: Vec<&str> =
        hay.iter().filter_map(|x| if let Trozo::Abre(e, _) = x { Some(*e) } else { None }).collect();
    let versos = || versos.iter().filter(|e| nombre_de(e) == "verse").map(|e| atributo(e, "lang"));
    let idioma = versos().find(|l| l.starts_with("es")).or(versos().next()).unwrap_or_default();
    let (mut partes, mut codigo, mut texto) = (Vec::new(), None, String::new());
    let (mut nota, mut veces) = (false, String::new());
    for x in hay {
        match x {
            Trozo::Abre(e, sola) => match nombre_de(e) {
                "verse" => {
                    let suyo = ["", idioma].contains(&atributo(e, "lang")) && atributo(e, "translit").is_empty();
                    codigo = suyo.then(|| atributo(e, "name").to_lowercase());
                    texto.clear();
                }
                "lines" => {
                    texto.push('\n');
                    atributo(e, "repeat").clone_into(&mut veces);
                }
                // `<line>` es de las versiones viejas.
                "br" | "line" => texto.push('\n'),
                "comment" => nota = !sola,
                _ => {}
            },
            Trozo::Cierra("comment") => nota = false,
            Trozo::Cierra("lines") if !veces.is_empty() => texto += &format!(" (x{})", std::mem::take(&mut veces)),
            Trozo::Cierra("verse") => {
                if let Some(c) = codigo.take() {
                    partes.push(Parte::new(&c, &rotulo_de(&c), &texto));
                }
            }
            // El salto de renglón lo dice `<br/>`; el del archivo es un espacio.
            Trozo::Texto(s) if !nota => texto += &s.replace(['\n', '\r'], " "),
            _ => {}
        }
    }
    let titulos = textos(hay, "title");
    let titulo = titulos.iter().find(|(e, _)| atributo(e, "lang").starts_with("es")).or(titulos.first());
    let mut autores: Vec<String> = Vec::new();
    for (_, a) in textos(hay, "author") {
        if autores.len() < MAX_PARTES && !autores.contains(&a) {
            autores.push(a);
        }
    }
    let orden = textos(hay, "verseOrder").iter().map(|(_, o)| o.to_lowercase()).collect::<String>();
    let orden: Vec<String> = orden.split_whitespace().map(str::to_owned).collect();
    armar(nombre, titulo.map_or("", |(_, t)| t), &autores.join(", "), &partes, &orden)
}

fn opensong(nombre: &str, hay: &[Trozo<'_>]) -> Result<Cancion, (String, String)> {
    let dice = |k: &str| textos(hay, k).into_iter().next().map(|(_, t)| t).unwrap_or_default();
    // «V» es «V1», y «1» también.
    let parejo = |c: &str| {
        let c = c.trim().to_lowercase();
        let c = if c.starts_with(|x: char| x.is_ascii_digit()) { format!("v{c}") } else { c };
        if c.chars().count() == 1 { c + "1" } else { c }
    };
    // Lo escrito hasta ahora: el código, el rótulo y el texto.
    let mut hojas: Vec<(String, String, String)> = Vec::new();
    let (mut seccion, mut vacio) = (String::new(), true);
    for r in limpiar(&dice("lyrics")).lines() {
        if hojas.len() > MAX_PARTES {
            break;
        }
        let (tipo, resto) = (r.chars().next().unwrap_or(' '), r.get(1..).unwrap_or_default());
        if r.trim().is_empty() {
            // Sin secciones, un renglón en blanco separa; con ellas, no.
            vacio |= seccion.is_empty();
            continue;
        }
        // Los acordes, las notas y los cortes de la hoja impresa.
        if matches!(tipo, '.' | ';') || r.starts_with("---") || r.starts_with("-!!") {
            continue;
        }
        if let Some((s, _)) = r.strip_prefix('[').and_then(|r| r.split_once(']')) {
            s.trim().clone_into(&mut seccion);
            vacio = true;
            continue;
        }
        // «1letra» y «2letra»: los mismos renglones de cada estrofa, juntos.
        let (numero, letra) = if tipo.is_ascii_digit() { (Some(tipo), resto) } else { (None, r) };
        let cual =
            numero.map_or_else(|| seccion.clone(), |n| format!("{}{n}", seccion.trim_end_matches(char::is_numeric)));
        let codigo = parejo(&cual);
        let letra = letra.replace("||", "\u{1}").replace('|', "\n").replace('_', "");
        let suya = hojas.iter().rposition(|(c, ..)| *c == codigo).filter(|_| !vacio || numero.is_some());
        for (i, hoja) in letra.split('\u{1}').enumerate() {
            match suya.filter(|_| i == 0).and_then(|j| hojas.get_mut(j)) {
                Some((.., texto)) => *texto += &format!("\n{hoja}"),
                None => {
                    let rotulo = if cual.is_empty() || i > 0 { String::new() } else { rotulo_de(&cual) };
                    hojas.push((codigo.clone(), rotulo, hoja.to_owned()));
                }
            }
        }
        vacio = false;
    }
    let partes: Vec<Parte> = hojas.iter().map(|(c, r, x)| Parte::new(c, r, x)).collect();
    let orden: Vec<String> = dice("presentation").split_whitespace().map(parejo).collect();
    armar(nombre, &dice("title"), &dice("author"), &partes, &orden)
}

// ---- ChordPro ----

/// «{title: Santo}», «{soc}», «{start_of_verse label="Estrofa 1"}»: qué dice y
/// su valor.
fn directiva(renglon: &str) -> Option<(String, String)> {
    let d = renglon.trim().strip_prefix('{')?.strip_suffix('}')?.trim();
    let fin = d.find(|c: char| c == ':' || c.is_whitespace()).unwrap_or(d.len());
    let (k, v) = d.split_at(fin);
    let v = v.trim_start_matches([':', ' ']).trim();
    let rotulo = atributo(v, "label");
    // «{meta: title Santo}» es «{title: Santo}».
    if k.eq_ignore_ascii_case("meta") {
        let (k, v) = v.split_once(' ').unwrap_or((v, ""));
        return Some((k.to_lowercase(), v.trim().to_owned()));
    }
    Some((k.to_lowercase(), if rotulo.is_empty() { v } else { rotulo }.to_owned()))
}

/// «C  G/B  Am7» y «DO  SOL7  LAm», escritos arriba de la letra.
fn son_acordes(renglon: &str) -> bool {
    let uno = |p: &str, notas: &[&str]| {
        let Some(mut sigue) = notas.iter().find_map(|n| p.strip_prefix(n)).map(str::to_owned) else { return false };
        for x in ["maj", "min", "sus", "dim", "aug", "add"] {
            sigue = sigue.replace(x, "");
        }
        sigue.chars().all(|c| c.is_ascii_digit() || "#b♯♭mM+-°()".contains(c))
    };
    let es = |p: &str, notas: &[&str]| p.split('/').all(|x| uno(x, notas));
    let ps: Vec<&str> = renglon.split_whitespace().filter(|p| *p != "|").collect();
    let todos = |notas: &[&str]| ps.iter().all(|p| es(p, notas));
    // «Mi Sol» también son palabras: esas, solo si van separadas como acordes.
    let latinos = ["DO", "RE", "MI", "FA", "SOL", "LA", "SI", "Do", "Re", "Mi", "Fa", "Sol", "La", "Si"];
    !ps.is_empty() && (todos(&["A", "B", "C", "D", "E", "F", "G"]) || renglon.trim().contains("  ") && todos(&latinos))
}

fn sin_acordes(renglon: &str) -> String {
    let (mut sin, mut resto) = (String::new(), renglon);
    while let Some((antes, sigue)) = resto.split_once('[') {
        let Some((_, despues)) = sigue.split_once(']') else { break };
        sin += antes;
        resto = despues;
    }
    sin + resto
}

fn chordpro(nombre: &str, texto: &str) -> Leidas {
    let texto = limpiar(texto);
    let mut una = Vec::new();
    let mut hay = Vec::new();
    for r in texto.lines() {
        if directiva(r).is_some_and(|(k, _)| k == "new_song" || k == "ns") {
            hay.push(std::mem::take(&mut una));
        } else {
            una.push(r);
        }
    }
    hay.push(una);
    hay.retain(|c| c.iter().any(|r| !r.trim().is_empty()));
    hay.iter().take(MAX).map(|c| una_de_chordpro(nombre, c)).collect()
}

fn una_de_chordpro(nombre: &str, renglones: &[&str]) -> Result<Cancion, (String, String)> {
    let (mut titulo, mut autor, mut artista) = (String::new(), String::new(), String::new());
    // Cada hoja: de qué sección es, su rótulo y su texto.
    let mut hojas: Vec<(usize, String, String)> = Vec::new();
    let (mut orden, mut coro) = (Vec::new(), None);
    let (mut seccion, mut rotulada, mut abierta, mut salta) = (0, String::new(), false, false);
    for r in renglones {
        if hojas.len().max(orden.len()) > MAX_PARTES {
            break;
        }
        let d = directiva(r);
        // «[Coro]» no es un acorde.
        let suelto = r.trim().strip_prefix('[').and_then(|r| r.strip_suffix(']')).unwrap_or(r.trim());
        let nombra = |x: &str| x.starts_with(char::is_alphabetic).then(|| rotulo(x)).flatten();
        let empieza = match &d {
            Some((k, v)) => {
                let (k, v) = (k.as_str(), v.as_str());
                let de = k.strip_prefix("start_of_").or(match k {
                    "soc" => Some("chorus"),
                    "sov" => Some("verse"),
                    "sob" => Some("bridge"),
                    "sot" => Some("tab"),
                    "sog" => Some("grid"),
                    _ => None,
                });
                match (k, de) {
                    ("title" | "t", _) => v.clone_into(&mut titulo),
                    ("composer" | "lyricist", _) if autor.is_empty() => v.clone_into(&mut autor),
                    ("artist", _) => v.clone_into(&mut artista),
                    ("chorus", _) => {
                        orden.extend(coro);
                        (seccion, abierta) = (seccion + 1, false);
                    }
                    _ if k.starts_with("end_of_") || ["eoc", "eov", "eob", "eot", "eog"].contains(&k) => {
                        (seccion, abierta, salta) = (seccion + 1, false, false);
                        rotulada.clear();
                    }
                    // Lo que se toca: no es letra.
                    (_, Some("tab" | "grid" | "abc" | "ly" | "svg" | "textblock")) => salta = true,
                    _ => {}
                }
                match (k, de.filter(|_| !salta)) {
                    (_, Some(de)) if !v.is_empty() => Some((v.to_owned(), de == "chorus")),
                    (_, Some("chorus")) => Some(("Coro".to_owned(), true)),
                    (_, Some("bridge")) => Some(("Puente".to_owned(), false)),
                    (_, Some(_)) => Some((String::new(), false)),
                    // «{c: Coro}» le pone nombre a lo que sigue.
                    ("comment" | "c" | "comment_italic" | "ci" | "comment_box" | "cb" | "highlight", None) => {
                        nombra(v).map(|n| (n, false))
                    }
                    _ => None,
                }
            }
            None => nombra(suelto).map(|n| (n, false)),
        };
        // «{c: Coro}» sin letra abajo repite el de antes.
        let repite = |rotulo: &str| {
            let igual = |h: &&(usize, String, String)| !rotulo.is_empty() && clave(&h.1) == clave(rotulo);
            hojas.iter().rev().find(igual).map(|h| h.0)
        };
        if let Some((nombre, es_coro)) = empieza {
            orden.extend(repite(&rotulada));
            (seccion, abierta, rotulada) = (seccion + 1, false, nombre);
            if es_coro || ["coro", "chorus"].contains(&clave(&rotulada).as_str()) {
                coro = Some(seccion);
            }
            continue;
        }
        if d.is_some() || salta || r.starts_with('#') || son_acordes(r) {
            continue;
        }
        let letra = sin_acordes(r);
        if r.trim().is_empty() {
            abierta = false;
            if let Some(s) = repite(&rotulada) {
                orden.push(s);
                (seccion, rotulada) = (seccion + 1, String::new());
            }
        } else if letra.trim().is_empty() {
            // Solo acordes: una introducción.
        } else if let Some((.., texto)) = hojas.last_mut().filter(|_| abierta) {
            *texto += &format!("\n{letra}");
        } else {
            if orden.last() != Some(&seccion) {
                orden.push(seccion);
            }
            hojas.push((seccion, std::mem::take(&mut rotulada), letra));
            abierta = true;
        }
    }
    if !rotulada.is_empty() {
        orden.extend(hojas.iter().rev().find(|h| clave(&h.1) == clave(&rotulada)).map(|h| h.0));
    }
    let partes: Vec<Parte> = hojas.iter().map(|(s, r, x)| Parte::new(s, r, x)).collect();
    let orden: Vec<String> = orden.iter().map(ToString::to_string).collect();
    armar(nombre, &titulo, if autor.is_empty() { &artista } else { &autor }, &partes, &orden)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// «Estrofa 1: uno/dos | Coro: gloria», como sale en la pantalla.
    fn sale(c: &Cancion) -> String {
        let una = |e: &Estrofa| {
            let r = e.renglones.join("/");
            if e.rotulo.is_empty() { r } else { format!("{}: {r}", e.rotulo) }
        };
        c.estrofas().iter().map(una).collect::<Vec<_>>().join(" | ")
    }

    fn una(ext: &str, texto: &str) -> Cancion {
        let mut hay = leer("archivo", ext, texto).unwrap();
        assert_eq!(hay.len(), 1, "{texto}");
        hay.remove(0).unwrap()
    }

    const HOLYRICS: &str = r#"[
        {"id": 7, "title": "Canto inventado", "artist": "Coro de prueba", "author": "", "order": "1,2,3,2",
         "lyrics": {"full_text": "x", "paragraphs": [
            {"number": 1, "description": "Verso 1", "text": "Uno\r\ndos"},
            {"number": 2, "description": "Coro", "text": "Gloria", "text_with_comment": "Gloria (fuerte)"},
            {"number": 3, "description": "", "text": "Tres"}]}},
        {"title": "Otro", "author": "Ana", "artist": "Nadie", "order": "", "lyrics": {"full_text": "Uno\nsigue\n\n\nDos"}},
        {"title": "De la API", "slides": [{"text": "A", "slide_description": "Chorus"}, {"text": "B"}], "order": "2,1,9"},
        {"title": "Vacía", "lyrics": {"paragraphs": []}}]"#;

    #[test]
    fn holyrics_en_json() {
        let hay = leer("todas", "JSON", HOLYRICS).unwrap();
        let c: Vec<_> = hay.iter().flatten().collect();
        assert_eq!((c[0].titulo(), c[0].autor()), ("Canto inventado", "Coro de prueba"));
        assert_eq!(sale(c[0]), "Verso 1: Uno/dos | Coro: Gloria | Tres | Coro: Gloria");
        // El coro está escrito una sola vez, como al escribirlo acá.
        assert_eq!(c[0].letra().matches("Gloria").count(), 1);
        assert_eq!((c[1].autor(), sale(c[1]).as_str()), ("Ana", "Uno/sigue | Dos"));
        assert_eq!(sale(c[2]), "Chorus: A | B", "un orden que no se entiende no saca letra");
        assert_eq!(hay[3].as_ref().unwrap_err().0, "Vacía");
        assert!(leer("x", "json", r#"{"otra": "cosa"}"#).is_err());
    }

    #[test]
    fn holyrics_en_texto_trae_varias() {
        let uno = "Título: Canto uno\nArtista: Ana\n\nUno\ndos\n\n[Coro]\nGloria\n\nTres\n\n[Coro]";
        let dos = "Artista: Luis\nTitulo: Canto dos\n\nDos";
        for entre in ["\n\n", "\r\n\r\n---------\r\n\r\n", "\n\n\n==========\n"] {
            let hay = leer("todas", "txt", &format!("{uno}{entre}{dos}\n")).unwrap();
            let c: Vec<_> = hay.iter().flatten().collect();
            assert_eq!(
                c.iter().map(|c| (c.titulo(), c.autor())).collect::<Vec<_>>(),
                [("Canto uno", "Ana"), ("Canto dos", "Luis")]
            );
            assert_eq!(sale(c[0]), "Uno/dos | Coro: Gloria | Tres | Coro: Gloria");
            assert_eq!(sale(c[1]), "Dos");
        }
        // Un texto común sigue siendo una sola canción.
        assert_eq!(una("txt", "Título: Uno\n\nletra\n\nAutor: dicen\notra").titulo(), "Uno");
        assert_eq!(una("txt", "Letra\n\nTítulo: a\n\nTítulo: b").titulo(), "archivo");
    }

    const OPENLYRICS: &str = r##"<?xml version='1.0' encoding='UTF-8'?>
<song xmlns="http://openlyrics.info/namespace/2009/song" version="0.9">
  <properties>
    <titles><title lang="en">Made up</title><title lang="es">Canto &amp; prueba</title></titles>
    <authors><author type="words">Ana</author><author type="music">Ana</author><author>Luis</author></authors>
    <verseOrder>v1 c v2 c i</verseOrder>
  </properties>
  <lyrics>
    <instrument name="i"><lines><chord root="C"/></lines></instrument>
    <verse name="v1" lang="en"><lines>English</lines></verse>
    <verse name="v1" lang="es"><lines><comment>Suave</comment><chord root="C">Uno</chord> con
      <chord root='G' bass="F#"/>calma<br/>dos > tres</lines></verse>
    <!-- <verse name="v9"> -->
    <verse name="v2" lang="es"><lines>Tres</lines><lines repeat="2">cuatro</lines></verse>
    <verse name="c" lang="es"><lines>Gloria</lines></verse>
  </lyrics>
</song>"##;

    #[test]
    fn openlyrics() {
        let c = una("xml", OPENLYRICS);
        assert_eq!((c.titulo(), c.autor()), ("Canto & prueba", "Ana, Luis"));
        assert_eq!(
            sale(&c),
            "Estrofa 1: Uno con calma/dos > tres | Coro: Gloria | Estrofa 2: Tres/cuatro (x2) | Coro: Gloria"
        );
    }

    #[test]
    fn un_xml_no_trae_nada_de_afuera() {
        let bomba = r#"<!DOCTYPE song [<!ENTITY a SYSTEM "file:///etc/passwd">]><song><title>X</title><lyrics> &a;</lyrics></song>"#;
        assert!(leer("x", "xml", bomba).is_err());
        // Cortado, de otra cosa o vacío: se dice.
        for malo in [&OPENLYRICS[..OPENLYRICS.len() - 9], "<bible><b/></bible>", "", "nada"] {
            assert!(leer("x", "xml", malo).is_err(), "{malo}");
        }
    }

    const OPENSONG: &str = "<?xml version=\"1.0\"?>\n<song>\n<title>Canto inventado</title>\n<author>Ana</author>\n\
        <presentation>V1 C V2 C</presentation>\n<lyrics>[V1]\n.C    G\n U____no y dos\n sigue\n;una nota\n\n[V2]\n Tres||Cuatro\n\n\
        [C]\n.F\n Glo_ria|siempre\n</lyrics>\n</song>";

    #[test]
    fn opensong() {
        let c = una("", OPENSONG);
        assert_eq!((c.titulo(), c.autor()), ("Canto inventado", "Ana"));
        let coro = "Coro: Gloria/siempre";
        assert_eq!(sale(&c), format!("Estrofa 1: Uno y dos/sigue | {coro} | Estrofa 2: Tres | Cuatro | {coro}"));
        // Los renglones de cada estrofa, juntos.
        let junta =
            "<song><title>X</title><lyrics>[V]\n.C\n1Uno\n2Dos\n\n.G\n1sigue\n2va\n\n[C]\n Gloria</lyrics></song>";
        assert_eq!(sale(&una("", junta)), "Estrofa 1: Uno/sigue | Estrofa 2: Dos/va | Coro: Gloria");
        let sin = "<song><title>X</title><lyrics> Uno\n dos\n\n Tres</lyrics></song>";
        assert_eq!(sale(&una("xml", sin)), "Uno/dos | Tres");
    }

    #[test]
    fn chordpro() {
        let c = una(
            "cho",
            "# nota\n{title: Canto inventado}\n{artist: Ana}\n{key: G}\n\n[G]Uno y [D/F#]dos\n[Em]sigue\n\n{soc}\n[C]Glo[G]ria\n{eoc}\n\n\
             {start_of_tab}\ne|--3--|\n{end_of_tab}\n[G] [D]\nTres\n\n{chorus}\n\nCuatro\n",
        );
        assert_eq!((c.titulo(), c.autor()), ("Canto inventado", "Ana"));
        assert_eq!(sale(&c), "Uno y dos/sigue | Coro: Gloria | Tres | Coro: Gloria | Cuatro");
        // Los acordes arriba, y los rótulos como comentario o entre corchetes.
        let c = una(
            "crd",
            "{t:X}\n{c:Estrofa 1}\nC    G/B  Am7\nUno y dos\n\n{c:Coro}\nDO   SOL7\nGloria\n\n[Verso 2]\nTres\n\n{c:Coro}\n\nMi sol\n",
        );
        assert_eq!(sale(&c), "Estrofa 1: Uno y dos | Coro: Gloria | Verso 2: Tres | Coro: Gloria | Mi sol");
        let c = una(
            "pro",
            "{title: X}\n{start_of_verse label=\"Estrofa 1\"}\nUno\n{end_of_verse}\n{start_of_chorus: Coro 1}\nGloria\n{end_of_chorus}\n{c: Coro 1}",
        );
        assert_eq!(sale(&c), "Estrofa 1: Uno | Coro 1: Gloria | Coro 1: Gloria");
        let hay = leer("x", "chopro", "{t:Uno}\nA ti\n{new_song}\n{t:Dos}\nB").unwrap();
        assert_eq!(hay.iter().flatten().map(Cancion::titulo).collect::<Vec<_>>(), ["Uno"], "«B» solo es un acorde");
        assert_eq!(hay[1].as_ref().unwrap_err().0, "Dos");
    }

    /// Una estrofa de dos pantallas se repite entera, y dos que se llaman igual
    /// no se confunden.
    #[test]
    fn lo_repetido_sale_como_lo_dice_el_orden() {
        let p = |c: &str, r: &str, t: &str| Parte::new(c, r, t);
        let partes =
            [p("1", "Coro", "a"), p("1", "", "b"), p("2", "Coro", "c"), p("3", "", "2 manos"), p("4", "", "y 1")];
        let orden: Vec<String> = ["3", "1", "2", "4", "1", "3", "2"].map(String::from).into();
        let c = armar("x", "", "", &partes, &orden).unwrap();
        let dice: Vec<_> = c.estrofas().iter().map(|e| e.renglones.join("/")).collect();
        assert_eq!(dice, ["2 manos", "a", "b", "c", "y 1", "a", "b", "2 manos", "c"]);
    }

    #[test]
    fn lo_enorme_y_lo_roto_no_tumban_nada() {
        let muchas = format!("{{t:X}}\n{}", "a\n\n".repeat(100_000));
        assert!(leer("x", "cho", &muchas).unwrap()[0].is_err());
        let hondo = "[".repeat(200_000);
        assert!(leer("x", "json", &hondo).is_err());
        let todas = "Título: a\nb\n\n".repeat(MAX + 10);
        assert_eq!(leer("x", "txt", &todas).unwrap().len(), MAX);
        // Miles de partes distintas: cada una se comparaba con todas.
        let muchas = |x: &dyn Fn(usize) -> String| (0..80_000).map(x).collect::<String>();
        let secciones = format!("<song><lyrics>{}</lyrics></song>", muchas(&|i| format!("[S{i}]\n a\n")));
        let autores = format!(
            "<song><authors>{}</authors><verse name=\"v1\"><lines>a</lines></verse></song>",
            muchas(&|i| format!("<author>{i}</author>"))
        );
        let orden = format!(
            r#"{{"title":"X","order":"{}","slides":[{}{{"text":"a"}}]}}"#,
            muchas(&|i| format!("{},", 80_000 - i)),
            muchas(&|_| r#"{"text":"a"},"#.to_owned())
        );
        let rotulos = muchas(&|i| format!("{{c: Coro {i}}}\na\n"));
        for (ext, texto, entra) in
            [("xml", &secciones, false), ("xml", &autores, true), ("json", &orden, false), ("cho", &rotulos, false)]
        {
            let desde = std::time::Instant::now();
            let hay = leer("x", ext, texto).unwrap();
            assert_eq!(hay[0].is_ok(), entra, "{ext}");
            assert!(desde.elapsed().as_secs_f32() < 3.0, "{ext}: {:?}", desde.elapsed());
        }
        // Cortados y con letras cambiadas, siempre los mismos.
        let mut n = 7u64;
        let mut azar = |hasta: usize| {
            n = n.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (n >> 33) as usize % hasta
        };
        let muestras =
            [("json", HOLYRICS), ("xml", OPENLYRICS), ("", OPENSONG), ("cho", "{t:X}\n{soc}\n[C]Glo\n{eoc}\n{chorus}")];
        for _ in 0..3000 {
            let (ext, texto) = muestras[azar(4)];
            let mut c: Vec<char> = texto.chars().collect();
            c.truncate(azar(c.len()) + 1);
            for _ in 0..azar(6) {
                let i = azar(c.len());
                c[i] = ['<', '>', '[', ']', '{', '}', '"', 'ñ', '|', '\n', '&', '/'][azar(12)];
            }
            let _ = leer("x", ext, &c.iter().collect::<String>());
        }
    }
}
