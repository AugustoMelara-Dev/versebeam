//! Las canciones de la iglesia (y los anuncios): el texto que escribe el
//! operador, partido en estrofas. Una estrofa es una pantalla.
//!
//! La letra se escribe como en una hoja: un renglón en blanco separa las
//! estrofas y un rótulo («Coro», «Estrofa 2:», «[Puente]») le pone nombre a la
//! que sigue. Un rótulo solo, sin letra abajo, repite la estrofa que ya se
//! llamó así: el coro se escribe una sola vez.

use crate::biblia::{es_marca, letras, marcas_apiladas, se_puede_dibujar};
use crate::buscar::palabras;
use crate::cita::Pasaje;
use crate::textos::{t, tf};
use std::sync::Arc;

/// Letras como máximo del título y del autor: entran en un renglón.
pub const MAX_TITULO: usize = 80;
/// Letras como máximo de la letra entera. Un himno largo tiene unas 3000.
pub const MAX_LETRA: usize = 20_000;
/// Cuántas canciones entran en la lista de la iglesia.
pub const MAX_CANCIONES: usize = 5000;
/// Cuántas canciones se ofrecen al buscar.
const MAX_HALLADAS: usize = 6;

/// Una pantalla de la canción.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Estrofa {
    /// Como lo escribió el operador («Coro»), o nada.
    pub rotulo: String,
    pub renglones: Vec<String>,
}

/// Una canción ya revisada: todo lo que tiene se puede dibujar. Solo se arma
/// con `new`, así nada que llegue de un archivo se saltea las reglas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cancion {
    titulo: String,
    autor: String,
    letra: String,
    pie: bool,
    estrofas: Vec<Estrofa>,
    sueltos: Vec<String>,
    clave: String,
    /// Las palabras de cada estrofa, como se comparan al buscar: con un espacio
    /// adelante de cada una.
    buscable: Vec<String>,
}

/// Con qué se comparan dos títulos: sin mayúsculas, tildes ni signos.
pub fn clave(titulo: &str) -> String {
    let c = palabras(titulo).join(" ");
    // Un título de puros signos («¡!») también tiene que poder encontrarse.
    if c.is_empty() { titulo.trim().to_lowercase() } else { c }
}

/// Los espacios raros pasan a espacio, los finales de renglón a `\n` y lo que
/// no ocupa lugar (la marca del comienzo de un archivo, un corte invisible) se va.
pub(crate) fn limpiar(texto: &str) -> String {
    texto
        .replace("\r\n", "\n")
        .chars()
        .filter(|c| !matches!(c, '\u{FEFF}' | '\u{200B}'..='\u{200F}' | '\u{2060}' | '\u{AD}'))
        .map(|c| match c {
            '\r' | '\u{B}' | '\u{C}' | '\u{85}' | '\u{2028}' | '\u{2029}' => '\n',
            '\t' | '\u{A0}' | '\u{202F}' | '\u{3000}' | '\u{2000}'..='\u{200A}' => ' ',
            c => c,
        })
        .collect()
}

fn un_renglon(texto: &str) -> String {
    limpiar(texto).split_whitespace().collect::<Vec<_>>().join(" ")
}

/// El nombre de la estrofa, si el renglón es un rótulo y no letra.
pub(crate) fn rotulo(renglon: &str) -> Option<String> {
    if let Some(r) = renglon.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
        let r = r.trim();
        return (!r.is_empty() && !r.contains(['[', ']'])).then(|| r.to_owned());
    }
    // «Coro», «CORO 2:», «Pre-coro», «Coro (x2)», «Estrofa I»: una palabra y, si
    // acaso, un número o cuántas veces va. «2.ª estrofa» no.
    let mut sin = renglon.trim_end_matches([':', '.', '-', ' ']);
    // «1)» y «1.-» son números.
    let pelado = sin.trim_end_matches(')').trim_end();
    if !pelado.is_empty() && es_numero(pelado) {
        sin = pelado;
    }
    let mut ps = palabras(&sin.replace('-', " "));
    juntar(&mut ps);
    let numero = |p: &str| p.len() <= 2 && p.chars().all(|c| c.is_ascii_digit());
    let es = match &ps[..] {
        [n] => NOMBRES.contains(&n.as_str()) || numero(n) && sin.chars().all(|c| c.is_ascii_digit()),
        [n, k @ ..] => {
            let romano = |p: &str| ["i", "ii", "iii", "iv", "v", "vi"].contains(&p);
            NOMBRES.contains(&n.as_str()) && k.len() < 3 && k.iter().all(|p| numero(p) || veces(p) || romano(p))
        }
        [] => false,
    };
    // «Coro final», «(Repetir puente)», «Coro 1 x 2»: el nombre y nada más.
    let es = es || {
        let quedan = sin_pedido(sin);
        let nombre = quedan.first().is_some_and(|p| NOMBRES.contains(&p.as_str()));
        nombre && quedan.len() < ps.len() && quedan[1..].iter().all(|p| numero(p)) && quedan.len() < 3
    };
    // «Coro y Puente» y «Coro (Todos)».
    let es = es || {
        let v = partes(sin);
        v.len() > 1 && v.iter().all(|p| rotulo(p).is_some())
    };
    let es = es || {
        let antes = sin.split_once('(').filter(|_| sin.ends_with(')')).map_or("", |(a, _)| a.trim());
        antes.starts_with(char::is_alphabetic) && rotulo(antes).is_some()
    };
    es.then(|| sin.to_owned())
}

/// «x2», «2x», «x» o «bis»: cuántas veces se canta, no cómo se llama.
fn veces(p: &str) -> bool {
    p == "bis" || p.contains('x') && p.chars().all(|c| c == 'x' || c.is_ascii_digit())
}

const NOMBRES: [&str; 15] = [
    "coro",
    "estribillo",
    "chorus",
    "estrofa",
    "verso",
    "verse",
    "puente",
    "bridge",
    "precoro",
    "prechorus",
    "postcoro",
    "postchorus",
    "stanza",
    "refran",
    "refrain",
];

const COROS: [&str; 5] = ["coro", "chorus", "estribillo", "refran", "refrain"];

/// «Pre-coro» y «Post-chorus» son un nombre: no son el coro.
fn juntar(ps: &mut Vec<String>) {
    if let Some(i) = ps.iter().position(|p| p == "pre" || p == "post").filter(|i| i + 1 < ps.len()) {
        let resto = ps.remove(i + 1);
        ps[i].push_str(&resto);
    }
}

/// Las palabras de un rótulo sin las que piden repetir: «Repetir coro 1»,
/// «Coro 1 x2», «Coro 1 dos veces» y «Coro 1 final» son «coro 1».
fn sin_pedido(texto: &str) -> Vec<String> {
    const OTRA_VEZ: [&str; 16] = [
        "repetir", "repite", "repiten", "repeat", "final", "last", "ultimo", "ultima", "otra", "again", "doble",
        "double", "vez", "veces", "times", "bis",
    ];
    const CUANTAS: [&str; 6] = ["dos", "tres", "cuatro", "two", "three", "four"];
    let mut ps = palabras(texto);
    juntar(&mut ps);
    // «Al coro».
    if ps.len() == 2 && ps[0] == "al" && COROS.contains(&ps[1].as_str()) {
        return ps.split_off(1);
    }
    let pide = |p: &String| veces(p) || OTRA_VEZ.contains(&p.as_str());
    if !ps.iter().any(pide) {
        return ps;
    }
    let cuenta = |p: &String| es_numero(p) || CUANTAS.contains(&p.as_str());
    // «2 veces» y «x 2».
    let de_veces = |i: usize| {
        cuenta(&ps[i])
            && (ps.get(i + 1).is_some_and(|p| ["vez", "veces", "times"].contains(&p.as_str()))
                || i > 0 && ps[i - 1] == "x")
    };
    let queda = |i: usize| !pide(&ps[i]) && !de_veces(i) && !["se", "el", "la", "the"].contains(&ps[i].as_str());
    (0..ps.len()).filter(|&i| queda(i)).map(|i| ps[i].clone()).collect()
}

/// Cómo se llama una estrofa, de lo más justo a lo más suelto.
struct Llamada {
    /// «coro 1 todos».
    entero: String,
    /// «coro 1», si lleva número.
    numerado: Option<String>,
    /// «coro».
    nombre: String,
}

/// Lee un rótulo: «[Chorus x2]», «(Coro)», «[Coro: todos]» y «Coro final» son el
/// coro. Una estrofa no: «Verso: Ana» y «Estrofa (2)» son solo esas.
fn llamada(rotulo: &str) -> Llamada {
    let entera = sin_pedido(rotulo);
    if entera.is_empty() {
        return Llamada { entero: clave(rotulo), numerado: None, nombre: clave(rotulo) };
    }
    let con_numero = |ps: &[String]| {
        let i = ps.iter().position(|p| NOMBRES.contains(&p.as_str())).unwrap_or(0);
        ps.get(i + 1).filter(|p| es_numero(p)).map(|n| format!("{} {n}", ps[i]))
    };
    if nombra_a_cualquiera(&entera[0]) {
        let (numerado, entero) = (con_numero(&entera), entera.join(" "));
        let nombre = numerado.clone().unwrap_or(entero.clone());
        return Llamada { entero, numerado, nombre };
    }
    // «Coro: todos», «Coro (Ana)» y «Coro - todos»: el nombre es lo primero.
    let partes = rotulo.replace(" - ", ":").replace(" – ", ":");
    let mut ps = partes.split([':', '(', ')']).map(sin_pedido).find(|ps| !ps.is_empty()).unwrap_or(entera);
    let (entero, numerado) = (ps.join(" "), con_numero(&ps));
    if let Some(coro) = ps.iter().find(|p| COROS.contains(&p.as_str())) {
        return Llamada { entero, numerado, nombre: coro.clone() };
    }
    while ps.len() > 1 && ps.last().is_some_and(|p| es_numero(p)) {
        ps.pop();
    }
    Llamada { entero, numerado, nombre: ps.join(" ") }
}

/// Las dos se llaman igual, para saber si un rótulo repite. A «Coro» también
/// lo contesta «Coro 1», pero no «Coro de niños».
fn se_llama(e: &Estrofa, rotulo: &str) -> bool {
    let (a, b) = (llamada(&e.rotulo), llamada(rotulo));
    !e.rotulo.is_empty()
        && (a.entero == b.entero || b.entero == b.nombre && a.nombre == b.nombre && a.numerado == Some(a.entero))
}

/// Cuál de las estrofas con letra (de la más cercana a la más lejana) repite un
/// rótulo. Si puede ser más de una, ninguna: es mejor decirlo que mostrar otra.
fn cual(rotulo: &str, hay: &[Estrofa], cerca: &[usize]) -> Option<usize> {
    let (pide, k) = (llamada(rotulo), clave(rotulo));
    let suyas: Vec<(usize, Llamada)> = cerca.iter().map(|&j| (j, llamada(&hay[j].rotulo))).collect();
    let primera = |vale: &dyn Fn(usize, &Llamada) -> bool| suyas.iter().find(|(j, l)| vale(*j, l)).map(|(j, _)| *j);
    primera(&|j, _| clave(&hay[j].rotulo) == k)
        .or_else(|| primera(&|_, l| l.entero == pide.entero))
        .or_else(|| primera(&|_, l| pide.numerado.as_ref() == Some(&l.entero)))
        .or_else(|| primera(&|_, l| l.entero == pide.nombre))
        .or_else(|| {
            let sin_numero = pide.numerado.is_none() && !nombra_a_cualquiera(&pide.nombre);
            primera(&|_, l| sin_numero && l.nombre == pide.nombre && l.numerado.as_ref() == Some(&l.entero))
        })
        .or_else(|| {
            let mut parecidas = suyas.iter().filter(|(_, l)| l.nombre == pide.nombre).map(|(j, _)| *j);
            let una = parecidas.next()?;
            parecidas.all(|j| misma_letra(&hay[una], &hay[j])).then_some(una)
        })
        .or_else(|| {
            // «Estribillo» arriba y «Coro» después, si no hay ningún otro coro.
            let coro = |n: &str| COROS.contains(&n);
            let mut coros = suyas.iter().filter(|(_, l)| coro(&l.nombre)).map(|(j, _)| *j);
            let uno = coros.next().filter(|_| coro(&pide.nombre) && pide.numerado.is_none())?;
            coros.next().is_none().then_some(uno)
        })
}

/// «Coro y Puente», «VERSO 1 / CORO», «Chorus 1 & 2»: cada parte repite lo suyo.
fn partes(rotulo: &str) -> Vec<String> {
    let parejo = rotulo.replace([',', '&', '+', '/'], " / ");
    let mut v: Vec<String> = vec![String::new()];
    for p in parejo.split_whitespace() {
        if p == "/" || p.eq_ignore_ascii_case("y") || p.eq_ignore_ascii_case("and") {
            v.push(String::new());
        } else if let Some(u) = v.last_mut() {
            u.push_str(if u.is_empty() { "" } else { " " });
            u.push_str(p);
        }
    }
    v.retain(|p| !p.is_empty());
    // En «Coro 1 y 2», el 2 también es un coro.
    let mut nombre = String::new();
    for p in &mut v {
        if es_numero(p) {
            *p = format!("{nombre} {p}");
        } else {
            nombre = p.split_whitespace().next().unwrap_or_default().to_owned();
        }
    }
    let con_nombre = |p: &&String| sin_pedido(p).first().is_some_and(|n| NOMBRES.contains(&n.as_str()));
    if v.iter().filter(con_nombre).count() > 1 { v } else { vec![rotulo.to_owned()] }
}

/// «1. letra», «2) letra», «3.- letra», «4 letra»: el número de la estrofa va
/// pegado a la letra, y si lleva signo o es solo un número. También «II. letra».
fn numero_escrito(r: &str) -> Option<(u32, bool)> {
    const ROMANOS: [&str; 10] = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"];
    if let Some((n, letra)) = r.split_once(['.', ')'])
        && !letra.trim().is_empty()
        && let Some(i) = ROMANOS.iter().position(|x| *x == n)
    {
        return Some((u32::try_from(i + 1).ok()?, true));
    }
    let resto = r.trim_start_matches(|c: char| c.is_ascii_digit());
    let n = &r[..r.len() - resto.len()];
    let letra = resto.trim_start_matches(['.', ')', '-', '–', ' ']);
    let va = n.len() < 3 && letra.len() < resto.len() && letra.starts_with(|c: char| !c.is_ascii_digit());
    Some((n.parse().ok().filter(|_| va)?, !resto.starts_with(' ')))
}

fn numero_pegado(r: &str) -> Option<u32> {
    numero_escrito(r).map(|(n, _)| n)
}

/// «CORO: Canta», «(Coro) Canta»: el rótulo y el primer renglón de su letra.
/// «Coro: Todos» es solo el rótulo: dice quién canta.
fn rotulo_con_letra(r: &str) -> Option<(String, Vec<String>)> {
    const QUIENES: [&str; 18] = [
        "todos",
        "todas",
        "juntos",
        "solo",
        "solista",
        "hombres",
        "varones",
        "mujeres",
        "damas",
        "ninos",
        "jovenes",
        "congregacion",
        "lider",
        "director",
        "all",
        "men",
        "women",
        "leader",
    ];
    let (nombre, letra) = match r.strip_prefix(['(', '[']) {
        Some(adentro) => adentro.split_once([')', ']'])?,
        None => r.split_once(':')?,
    };
    let (nombre, letra) = (nombre.trim(), letra.trim_start_matches([':', '-', ' ']).trim());
    if letra.is_empty() || !nombre.starts_with(char::is_alphabetic) {
        return None;
    }
    let nombre = rotulo(nombre)?;
    if palabras(letra).iter().all(|p| p == "y" || QUIENES.contains(&p.as_str())) {
        return Some((format!("{nombre}: {letra}"), Vec::new()));
    }
    Some((nombre, vec![letra.to_owned()]))
}

/// Las estrofas van pegadas al coro de arriba: ninguna, desde la segunda, tiene
/// un renglón en blanco antes. `cual` da el número con que empieza un renglón.
fn van_pegadas(renglones: &[&str], cual: impl Fn(&str) -> Option<u32>) -> bool {
    // Con «Verso 1», «Verso 2», los números no son de estrofas.
    let nombrada = |r: &str| rotulo(r).is_some_and(|x| palabras(&x).first().is_some_and(|p| nombra_a_cualquiera(p)));
    let suelta = |v: &[&str]| v[0].is_empty() && matches!(cual(v[1]), Some(2 | 3));
    !renglones.windows(2).any(suelta) && !renglones.iter().any(|r| nombrada(r))
}

/// Si entre dos renglones hay un rótulo («Coro»): entre la estrofa 1 y la 2, sí;
/// entre «1 Dios» y «2 veces», en la letra del coro, no.
fn hay_rotulo(renglones: &[&str]) -> bool {
    renglones.iter().any(|r| rotulo(r).is_some() && numero_suelto(r).is_none())
}

/// Si la canción tiene, además del coro donde está el renglón `i`, estrofas sin
/// rótulo ni número: entonces los números del coro son letra. Lo primero, hasta
/// `titulo` renglones, puede ser el título y el autor; lo que va después del último
/// «Coro», un «Amén».
fn hay_sin_numero(renglones: &[&str], i: usize, titulo: usize) -> bool {
    let sin_numero = |j: usize| {
        let r = renglones[j];
        let empieza = !r.is_empty() && (j == 0 || renglones[j - 1].is_empty());
        empieza && rotulo(r).is_none() && rotulo_con_letra(r).is_none() && numero_escrito(r).is_none()
    };
    let dos = |j: usize| renglones.get(j + 1).is_some_and(|r| !r.is_empty() && rotulo(r).is_none());
    let primero = renglones.iter().position(|r| !r.is_empty()).unwrap_or(0);
    let largo = renglones[primero..].iter().take_while(|r| !r.is_empty()).count();
    // «Letra: Heber», «Música: Dykes».
    let con_autor = renglones[primero..primero + largo].iter().any(|r| r.contains(": "));
    (primero + usize::from(largo <= titulo || con_autor)..i).any(|j| sin_numero(j) && dos(j))
        || (i + 1..renglones.len()).any(|j| sin_numero(j) && hay_rotulo(&renglones[j..]))
}

/// Si el renglón sigue a la letra de un rótulo, sin un renglón en blanco.
fn bajo_rotulo(renglones: &[&str], i: usize) -> bool {
    let desde = renglones[..i].iter().rposition(|r| r.is_empty()).unwrap_or(0);
    hay_rotulo(&renglones[desde..i])
}

/// Qué renglones empiezan una estrofa numerada: «1. …», «2. …», desde la 1 y
/// en orden, aunque falte alguna. Otra «1.» empieza de nuevo (el himno en otro
/// idioma). Un número sin signo puede ser letra («10 mil razones», «2 manos en
/// alto»): solo vale si es el que toca y va después de un renglón en blanco o,
/// si todo va pegado, con «Coro» de por medio.
fn en_serie(renglones: &[&str]) -> Vec<bool> {
    let numeros: Vec<_> = renglones.iter().map(|r| numero_escrito(r)).collect();
    let escrito = |n: u32| numeros.iter().flatten().any(|x| *x == (n, true));
    let con_signo = escrito(1);
    // Con el número de las estrofas solo en su renglón, los demás son letra.
    let pegada = van_pegadas(renglones, |r| numero_escrito(r).map(|(n, _)| n)) && !numeradas(renglones).contains(&true);
    let mut si = vec![false; renglones.len()];
    let (mut ultimo, mut donde, mut hay_otra) = (0, 0, false);
    // Entre «2 dos» y «3. tres» vuelve a ir «Coro»; entre «2 manos» y «3.», no.
    let con_rotulo_abajo = |i: usize, n: u32| {
        let hasta = numeros[i + 1..].iter().position(|x| *x == Some((n + 1, true)));
        hasta.is_some_and(|j| hay_rotulo(&renglones[i + 1..=i + j]))
    };
    // Hasta la 2 hay letra: en «1 Dios», «2 veces», la cuenta de un coro, no. Si
    // lo que sigue es un 3, dos renglones arriba son una estrofa y no un título.
    let sigue_lejos = |i: usize| {
        let hasta = numeros[i + 1..].iter().position(|x| matches!(x, Some((2 | 3, _))));
        hasta.is_some_and(|j| {
            hay_rotulo(&renglones[i + 1..=i + j]) && !hay_sin_numero(renglones, i, usize::MAX)
                || j > 0
                    && !hay_sin_numero(renglones, i, if matches!(numeros[i + 1 + j], Some((2, _))) { 2 } else { 0 })
        })
    };
    for (i, numero) in numeros.iter().enumerate() {
        let Some((n, signo)) = *numero else { continue };
        let despegada = i == 0 || renglones[i - 1].is_empty();
        let sigue = ultimo > 0 && (n == ultimo + 1 || n == ultimo + 2 && !con_signo);
        let toca = if signo {
            n == 1 || ultimo > 0 && n > ultimo
        } else if con_signo {
            // «2 dos» entre «1. uno» y «3. tres».
            sigue && (despegada || pegada && !escrito(n) && con_rotulo_abajo(i, n))
        } else if despegada {
            n == 1 || sigue
        } else if !bajo_rotulo(renglones, i) {
            pegada && (n == 1 && !hay_sin_numero(renglones, i, usize::MAX) || sigue)
        } else {
            pegada && (n == 1 && ultimo != 1 && sigue_lejos(i) || sigue && i > donde + 1)
        };
        if toca {
            si[i] = true;
            hay_otra |= n > 1;
            (ultimo, donde) = (n, i);
        }
    }
    if !hay_otra {
        si.fill(false);
    }
    si
}

/// «[Instrumental]», «[x2]»: no nombran una letra.
fn sin_canto(rotulo: &str) -> bool {
    const NADA: [&str; 6] = ["instrumental", "interludio", "interlude", "solo", "musica", "music"];
    let ps = palabras(rotulo);
    let vez =
        |p: &String| veces(p) || es_numero(p) || ["vez", "veces", "times", "repetir", "repeat"].contains(&p.as_str());
    ps.iter().all(vez) && !es_numero(rotulo) || ps.first().is_some_and(|p| NADA.contains(&p.as_str()))
}

fn es_numero(rotulo: &str) -> bool {
    rotulo.chars().all(|c| c.is_ascii_digit())
}

/// Un número solo en su renglón: puede ser el de una estrofa o letra
/// («Cantamos el himno» y abajo «45»).
fn numero_suelto(r: &str) -> Option<u32> {
    rotulo(r).filter(|x| es_numero(x) && !r.starts_with('['))?.parse().ok()
}

/// Qué renglones son números que nombran una estrofa: los que van en orden
/// (1, 2, 3…, aunque falte alguno) y los que repiten una ya nombrada. Los
/// demás son letra: es mejor que se vean a que falten.
fn numeradas(renglones: &[&str]) -> Vec<bool> {
    let mut si = vec![false; renglones.len()];
    let mut usados: Vec<u32> = Vec::new();
    let mut ultimo = 0;
    // Pegado al coro, el «1» de la serie no tiene un renglón en blanco arriba:
    // hace falta que abajo tenga letra y después venga el «2» (o el «3»).
    let pegada = hay_rotulo(renglones) && van_pegadas(renglones, numero_suelto);
    for (i, r) in renglones.iter().enumerate() {
        let Some(n) = numero_suelto(r) else { continue };
        let sigue_otra = || {
            let hasta = renglones[i + 1..].iter().position(|r| matches!(numero_suelto(r), Some(2 | 3)));
            hasta.is_some_and(|j| hay_rotulo(&renglones[i + 1..=i + j]) || !hay_sin_numero(renglones, i, usize::MAX))
        };
        let empieza = i == 0 || renglones[i - 1].is_empty() || pegada && n == 1 && sigue_otra();
        let letra_abajo = renglones[i + 1..].iter().find(|r| !r.is_empty()).is_some_and(|r| numero_suelto(r).is_none());
        let mayor = usados.iter().copied().max().unwrap_or(0);
        // La primera puede no llevar número: la serie empieza en 1 o en 2.
        let toca = match mayor {
            0 => empieza && (n == 1 || n == 2 && i > 0),
            // Después de otra «1» (el himno en otro idioma) sigue otra «2».
            m => n == m + 1 || n == ultimo + 1 || pegada && n == ultimo + 2 || empieza && n > m,
        };
        si[i] = letra_abajo && toca || empieza && usados.contains(&n);
        if si[i] {
            usados.push(n);
            ultimo = n;
        }
    }
    si
}

/// El número del himno («345»), arriba de todo y antes de la estrofa 1: no es
/// letra. Entre los dos puede estar el título.
fn numero_del_himno(renglones: &[&str]) -> bool {
    let primero = renglones.first().map_or("", |r| r.trim_end_matches('.'));
    if primero.is_empty() || primero.len() > 4 || !es_numero(primero) {
        return false;
    }
    let hay: Vec<&str> = renglones.iter().skip(1).filter(|r| !r.is_empty()).copied().collect();
    let uno =
        |i: usize| hay.get(i).is_some_and(|r| numero_suelto(r) == Some(1) || *r == "I" || numero_pegado(r) == Some(1));
    let letra = |i: usize| hay.get(i).is_some_and(|r| numero_suelto(r).is_none());
    let despegado = renglones.get(1).is_some_and(|r| r.is_empty());
    // Entre el número y el himno van el título y el autor, hasta tres renglones.
    let de_coro = |i: usize| hay.get(i).is_some_and(|r| rotulo(r).is_some() && numero_suelto(r).is_none());
    let Some(desde) = (0..hay.len().min(4)).find(|i| uno(*i) || de_coro(*i)) else { return false };
    // «1» con su letra pegada es la estrofa 1, aunque adentro diga «1 solo Dios».
    let bloque = renglones[1..].iter().take_while(|r| !r.is_empty()).count();
    if !(0..desde).all(letra) || primero == "1" && desde > 0 && bloque > desde {
        return false;
    }
    if de_coro(desde) {
        // El himno puede empezar por el coro: la estrofa 1 viene después. (Un
        // «1» con letra abajo es la estrofa 1.)
        return despegado && (primero != "1" || desde == 0) && (desde + 1..hay.len()).any(uno);
    }
    let empieza = letra(desde + 1) || numero_pegado(hay[desde]) == Some(1);
    // «2», «1», «Ya» pegados son una cuenta, no un himno.
    empieza && (despegado || hay.iter().any(|r| numero_suelto(r) == Some(2) || numero_pegado(r) == Some(2)))
}

/// Estos nombres solos no repiten nada si abajo hay letra: «Verso», otra letra
/// y otra vez «Verso» son dos estrofas distintas.
fn nombra_a_cualquiera(rotulo: &str) -> bool {
    matches!(clave(rotulo).as_str(), "verso" | "estrofa" | "verse" | "stanza")
}

fn misma_letra(a: &Estrofa, b: &Estrofa) -> bool {
    palabras(&a.renglones.join(" ")) == palabras(&b.renglones.join(" "))
}

/// Las estrofas, y los rótulos solos que no encontraron qué repetir.
fn partir(letra: &str) -> (Vec<Estrofa>, Vec<String>) {
    let mut hay: Vec<Estrofa> = Vec::new();
    // Si la estrofa que se está leyendo ya terminó (hubo un renglón en blanco).
    let mut cerrada = true;
    let renglones: Vec<&str> = letra.lines().collect();
    let renglones = &renglones[usize::from(numero_del_himno(&renglones))..];
    let nombra = numeradas(renglones);
    let seguidos = en_serie(renglones);
    for (i, r) in renglones.iter().copied().enumerate() {
        if r.is_empty() {
            cerrada = true;
        } else if let Some(rotulo) = rotulo(r).filter(|_| nombra[i] || numero_suelto(r).is_none()) {
            hay.push(Estrofa { rotulo, renglones: Vec::new() });
            cerrada = false;
        } else if let Some((rotulo, letra)) = rotulo_con_letra(r) {
            hay.push(Estrofa { rotulo, renglones: letra });
            cerrada = false;
        } else {
            // Un himno pegado sin renglones en blanco: «2. …» no es del coro.
            cerrada |= seguidos[i] && hay.last().is_some_and(|e| !e.rotulo.is_empty());
            match hay.last_mut().filter(|_| !cerrada) {
                Some(e) => e.renglones.push(r.to_owned()),
                None => hay.push(Estrofa { rotulo: String::new(), renglones: vec![r.to_owned()] }),
            }
            cerrada = false;
        }
    }
    // «Coro», un renglón en blanco y la letra: si ninguna otra se llama así, o
    // si es la misma letra escrita de nuevo, el rótulo es de esa letra.
    let es_estrofa = |e: &Estrofa| {
        let primera = palabras(&e.rotulo).into_iter().next();
        primera.is_some_and(|n| es_numero(&e.rotulo) || nombra_a_cualquiera(&n))
    };
    // Si las estrofas llevan el rótulo despegado, «Coro (2)» también, aunque se
    // parezca a otro. Uno que ya tiene letra repite.
    let despegados = hay.windows(2).any(|v| es_estrofa(&v[0]) && v[0].renglones.is_empty() && v[1].rotulo.is_empty())
        && !hay.iter().any(|e| es_estrofa(e) && !e.renglones.is_empty());
    // «1. …», «2. …»: las estrofas llevan el número pegado (puede faltar alguna).
    let numeros: Vec<&str> = renglones.iter().zip(&seguidos).filter(|(_, si)| **si).map(|(r, _)| *r).collect();
    let numerada =
        |e: &Estrofa| e.rotulo.is_empty() && e.renglones.first().is_some_and(|r| numeros.contains(&r.as_str()));
    // Algún rótulo va pegado a su letra: el que no, no tiene.
    let pegan = hay.iter().any(|e| !e.rotulo.is_empty() && !e.renglones.is_empty());
    let es_coro = |rotulo: &str| {
        let l = llamada(rotulo);
        COROS.contains(&l.nombre.as_str()) && l.entero == l.nombre
    };
    let mut i = 0;
    while i + 1 < hay.len() {
        // Con un solo coro escrito, «Estribillo» y «Coro» son el mismo.
        let con_letra = || hay.iter().filter(|e| !e.renglones.is_empty());
        let mismo = es_coro(&hay[i].rotulo) && con_letra().filter(|e| es_coro(&e.rotulo)).count() == 1;
        let suya_es = |e: &&Estrofa| se_llama(e, &hay[i].rotulo) || mismo && es_coro(&e.rotulo);
        let mut suyas = con_letra().filter(suya_es).peekable();
        let k = clave(&hay[i].rotulo);
        let nueva = !hay.iter().any(|e| !e.renglones.is_empty() && clave(&e.rotulo) == k);
        let suya = despegados && nueva && sin_pedido(&hay[i].rotulo).join(" ") == k
            || suyas.peek().is_none()
            || nombra_a_cualquiera(&llamada(&hay[i].rotulo).entero)
            || suyas.any(|e| misma_letra(e, &hay[i + 1]));
        if hay[i].renglones.is_empty()
            && hay[i + 1].rotulo.is_empty()
            && !numerada(&hay[i + 1])
            && !sin_canto(&hay[i].rotulo)
            // La introducción se toca, salvo que los demás rótulos también vayan
            // despegados de su letra.
            && (despegados || !pegan || !k.starts_with("intro"))
            && suya
        {
            // Se va el rótulo suelto: si quedara, repetiría otra estrofa.
            let r = hay.remove(i).rotulo;
            hay[i].rotulo = r;
        }
        i += 1;
    }
    // Con las estrofas nombradas, lo que sigue a un coro sin nombre es del coro:
    // un coro de dos pantallas se repite entero. Con una sola nombrada, lo que
    // está entre dos coros puede ser otra estrofa.
    let nombradas = hay.iter().filter(|e| !e.renglones.is_empty() && (es_estrofa(e) || numerada(e))).count();
    let bloque = |i: usize| {
        let sigue = hay[i + 1..].iter().take_while(|e| e.rotulo.is_empty() && !numerada(e)).count();
        let otra = hay.get(i + sigue + 1).is_none_or(|e| !se_llama(&hay[i], &e.rotulo));
        let enteras = nombradas > 1 || nombradas == 1 && otra;
        &hay[i..=i + if enteras { sigue } else { 0 }]
    };
    // Un rótulo solo repite: la que ya se llamó así o, si no, la que vendrá.
    let (mut todas, mut sueltos) = (Vec::new(), Vec::new());
    for (i, e) in hay.iter().enumerate() {
        if !e.renglones.is_empty() {
            todas.push(e.clone());
            continue;
        }
        let con_letra = |j: &usize| !hay[*j].renglones.is_empty() && !hay[*j].rotulo.is_empty();
        let cerca: Vec<usize> = (0..i).rev().chain(i + 1..hay.len()).filter(con_letra).collect();
        for r in partes(&e.rotulo) {
            if let Some(j) = cual(&r, &hay, &cerca) {
                todas.push(Estrofa { rotulo: r, renglones: hay[j].renglones.clone() });
                todas.extend_from_slice(&bloque(j)[1..]);
            } else {
                sueltos.push(r);
            }
        }
    }
    (todas, sueltos)
}

/// Dónde se encontró lo buscado.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Donde {
    TituloEmpieza,
    Titulo,
    Letra(usize),
}

/// Por qué no se puede armar. Cada formulario lo dice con sus palabras.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Falla {
    Titulo,
    TituloLargo,
    Letra,
    LetraLarga,
    /// Las fuentes no lo tienen.
    Signo(char),
    Marcas,
}

impl Cancion {
    /// En qué orden salen las estrofas: «uno… · Coro (Canta…) · dos…». El
    /// formulario lo muestra: así se ve si un rótulo repitió otra cosa.
    pub fn orden(&self) -> String {
        let una = |e: &Estrofa| {
            let ps: Vec<&str> = e.renglones.iter().flat_map(|r| r.split_whitespace()).collect();
            let corto: String = ps.iter().take(3).copied().collect::<Vec<_>>().join(" ").chars().take(24).collect();
            let corto =
                if ps.len() > 3 { format!("{}…", corto.trim_end_matches([',', ';', ':', '.'])) } else { corto };
            if e.rotulo.is_empty() { corto } else { format!("{} ({corto})", e.rotulo) }
        };
        self.estrofas.iter().map(una).collect::<Vec<_>>().join(" · ")
    }

    /// Los rótulos sin letra que tampoco repiten otra: no salen en ninguna
    /// pantalla, y el formulario lo dice.
    pub fn sueltos(&self) -> &[String] {
        &self.sueltos
    }

    /// Revisa y arma. El error dice qué cambiar.
    pub fn new(titulo: &str, autor: &str, letra: &str, pie: bool) -> Result<Self, String> {
        Self::revisar(titulo, autor, letra, pie).map_err(|f| match f {
            Falla::Titulo => t("cancion.falta_titulo").into(),
            Falla::TituloLargo => tf("cancion.titulo_largo", &[&MAX_TITULO]),
            Falla::Letra => t("cancion.falta_letra").into(),
            Falla::LetraLarga => tf("cancion.letra_larga", &[&MAX_LETRA]),
            Falla::Signo(c) => tf("cancion.letra_rara", &[&c.to_string()]),
            Falla::Marcas => t("cancion.marcas").into(),
        })
    }

    pub(crate) fn revisar(titulo: &str, autor: &str, letra: &str, pie: bool) -> Result<Self, Falla> {
        let (titulo, autor) = (un_renglon(titulo), un_renglon(autor));
        let letra = limpiar(letra)
            .lines()
            .map(|r| r.split_whitespace().collect::<Vec<_>>().join(" "))
            .collect::<Vec<_>>()
            .join("\n")
            .trim_matches('\n')
            .to_owned();
        if titulo.is_empty() {
            return Err(Falla::Titulo);
        }
        if letras(&titulo) > MAX_TITULO || letras(&autor) > MAX_TITULO {
            return Err(Falla::TituloLargo);
        }
        if letra.chars().count() > MAX_LETRA {
            return Err(Falla::LetraLarga);
        }
        for x in [&titulo, &autor, &letra] {
            if let Some(c) = x.chars().find(|&c| c != '\n' && !se_puede_dibujar(c)) {
                return Err(Falla::Signo(c));
            }
            if marcas_apiladas(x) {
                return Err(Falla::Marcas);
            }
        }
        let se_ve = |x: &str| x.chars().any(|c| !c.is_whitespace() && !es_marca(c));
        if !se_ve(&titulo) {
            return Err(Falla::Titulo);
        }
        let (estrofas, sueltos) = partir(&letra);
        if !estrofas.iter().flat_map(|e| &e.renglones).any(|r| se_ve(r)) {
            return Err(Falla::Letra);
        }
        let clave = clave(&titulo);
        let buscable = estrofas.iter().map(|e| format!(" {}", palabras(&e.renglones.join(" ")).join(" "))).collect();
        Ok(Self { titulo, autor, letra, pie, estrofas, sueltos, clave, buscable })
    }

    /// Los himnarios escriben el coro una vez y se canta después de cada
    /// estrofa: acá se lo repite. Si la letra ya dice dónde va, o trae partes
    /// con otro nombre, queda como está.
    pub(crate) fn con_el_coro(self) -> Self {
        let coro = |e: &Estrofa| COROS.contains(&llamada(&e.rotulo).nombre.as_str());
        let estrofa = |e: &Estrofa| {
            e.rotulo.is_empty()
                || es_numero(&e.rotulo)
                || palabras(&e.rotulo).first().is_some_and(|p| nombra_a_cualquiera(p))
        };
        let Some(k) = self.estrofas.iter().position(coro) else { return self };
        let resto = self.estrofas.get(k + 1..).unwrap_or_default();
        if resto.is_empty() || !self.estrofas.iter().enumerate().all(|(i, e)| i == k || estrofa(e)) {
            return self;
        }
        let (mut letra, mut espero) = (Vec::new(), Vec::new());
        for (i, e) in self.estrofas.iter().enumerate() {
            let rotulo = if e.rotulo.is_empty() { String::new() } else { format!("[{}]\n", e.rotulo) };
            letra.push(rotulo + &e.renglones.join("\n"));
            espero.push(&e.renglones);
            // Un «Amén» suelto cierra el himno.
            if i > k && !(i + 1 == self.estrofas.len() && palabras(&e.renglones.join(" ")) == ["amen"]) {
                letra.push("[Coro]".into());
                espero.push(&self.estrofas[k].renglones);
            }
        }
        match Self::new(&self.titulo, &self.autor, &letra.join("\n\n"), self.pie) {
            Ok(c) if c.estrofas.iter().map(|e| &e.renglones).eq(espero) => c,
            _ => self,
        }
    }

    /// La canción de un archivo de texto suelto: el nombre del archivo es el
    /// título, salvo que adentro diga «Título:» y «Autor:» al comienzo. El
    /// «Artista:» de Holyrics vale si no hay autor.
    pub fn de_archivo(nombre: &str, texto: &str) -> Result<Self, String> {
        let texto = limpiar(texto);
        let (mut titulo, mut autor) = (nombre.to_owned(), String::new());
        let mut resto = texto.as_str();
        let mut encabezada = false;
        while let Some((r, sigue)) = resto.split_once('\n').or((!resto.is_empty()).then_some((resto, ""))) {
            let dato = r.split_once(':').map(|(k, v)| (clave(k), v.trim().to_owned()));
            match dato {
                Some((k, v)) if matches!(k.as_str(), "titulo" | "title") && !v.is_empty() => {
                    titulo = v;
                    encabezada = true;
                }
                Some((k, v)) if matches!(k.as_str(), "autor" | "author") => {
                    autor = if v.is_empty() { autor } else { v };
                }
                Some((k, v)) if matches!(k.as_str(), "artista" | "artist") => {
                    autor = if autor.is_empty() { v } else { autor };
                }
                _ if r.trim().is_empty() => {}
                // El título arriba de todo, separado de la letra. Pegado a
                // ella no es el título: muchos himnos se llaman como empiezan.
                _ if !encabezada && clave(r) == clave(&titulo) && !sigue.trim().is_empty() && {
                    let abajo = sigue.lines().next().unwrap_or_default();
                    let k = abajo.split_once(':').map(|(k, _)| clave(k));
                    abajo.trim().is_empty()
                        || rotulo(abajo.trim()).is_some()
                        || matches!(k.as_deref(), Some("autor" | "author" | "artista" | "artist"))
                } =>
                {
                    encabezada = true;
                }
                _ => break,
            }
            resto = sigue;
        }
        // Un título de más no es motivo para dejar la canción afuera.
        let titulo: String = titulo.chars().take(MAX_TITULO).collect();
        let autor: String = autor.chars().take(MAX_TITULO).collect();
        Self::new(&titulo, &autor, resto, true)
    }

    pub fn titulo(&self) -> &str {
        &self.titulo
    }

    /// Dónde está en `otra` (la misma canción, corregida) la estrofa `i` de
    /// esta: la que dice lo mismo. De un coro repetido, la misma vuelta.
    pub fn donde_quedo(&self, i: usize, otra: &Cancion) -> Option<usize> {
        let dice = &self.estrofas.get(i)?.renglones;
        let lugares = |c: &Cancion| -> Vec<usize> {
            c.estrofas.iter().enumerate().filter(|(_, e)| e.renglones == *dice).map(|(i, _)| i).collect()
        };
        let (antes, ahora) = (lugares(self), lugares(otra));
        if antes.len() == ahora.len() {
            return antes.iter().position(|x| *x == i).and_then(|n| ahora.get(n).copied());
        }
        ahora.into_iter().min_by_key(|x| x.abs_diff(i))
    }

    pub fn autor(&self) -> &str {
        &self.autor
    }

    /// La letra como se escribe en el formulario.
    pub fn letra(&self) -> &str {
        &self.letra
    }

    /// Si debajo de la letra van el título y el autor. Un anuncio no los lleva.
    pub fn pie(&self) -> bool {
        self.pie
    }

    /// Nunca está vacía.
    pub fn estrofas(&self) -> &[Estrofa] {
        &self.estrofas
    }

    pub fn clave(&self) -> &str {
        &self.clave
    }

    /// Dónde está lo buscado: todas las palabras en el título, o seguidas en
    /// la letra. La última puede estar a medio escribir.
    fn donde(&self, buscado: &[String]) -> Option<Donde> {
        let (ultima, antes) = buscado.split_last()?;
        let titulo: Vec<&str> = self.clave.split(' ').collect();
        let esta =
            |ps: &[&str], p: &str, entera: bool| ps.iter().any(|x| if entera { *x == p } else { x.starts_with(p) });
        if antes.iter().all(|p| esta(&titulo, p, true)) && esta(&titulo, ultima, false) {
            let empieza = self.clave.starts_with(&buscado.join(" "));
            return Some(if empieza { Donde::TituloEmpieza } else { Donde::Titulo });
        }
        // En la letra, una palabra sola encontraría casi todo.
        if buscado.len() < 2 {
            return None;
        }
        let seguidas = format!(" {}", buscado.join(" "));
        self.buscable.iter().position(|e| e.contains(&seguidas)).map(Donde::Letra)
    }
}

/// Una canción encontrada y la estrofa que dice lo buscado.
pub type Hallada = (Arc<Cancion>, usize);

/// Las canciones que se llaman o dicen algo así: primero por el título y,
/// aparte, por la letra.
pub fn buscar(canciones: &[Arc<Cancion>], texto: &str) -> (Vec<Hallada>, Vec<Hallada>) {
    let buscado = palabras(texto);
    // Con una letra suelta saldría cualquiera.
    if buscado.iter().map(|p| p.chars().count()).sum::<usize>() < 2 {
        return Default::default();
    }
    let mut hay: Vec<(Donde, &Arc<Cancion>)> = canciones.iter().filter_map(|c| Some((c.donde(&buscado)?, c))).collect();
    hay.sort_by(|(a, x), (b, y)| {
        let orden = |d: &Donde| if let Donde::Letra(_) = d { Donde::Letra(0) } else { *d };
        orden(a).cmp(&orden(b)).then_with(|| x.clave.cmp(&y.clave))
    });
    hay.truncate(MAX_HALLADAS);
    let (mut titulo, mut letra) = (Vec::new(), Vec::new());
    for (d, c) in hay {
        match d {
            Donde::Letra(i) => letra.push((c.clone(), i)),
            _ => titulo.push((c.clone(), 0)),
        }
    }
    (titulo, letra)
}

/// Suma `nuevas` a `canciones` (ordenadas por título): la que ya estaba con el
/// mismo título queda como la nueva. Devuelve cuántas no entraron.
pub fn sumar(canciones: &mut Vec<Arc<Cancion>>, nuevas: Vec<Arc<Cancion>>) -> usize {
    let mut afuera = 0;
    for n in nuevas {
        match canciones.binary_search_by(|c| c.clave.as_str().cmp(&n.clave)) {
            Ok(i) => canciones[i] = n,
            Err(_) if canciones.len() >= MAX_CANCIONES => afuera += 1,
            Err(i) => canciones.insert(i, n),
        }
    }
    afuera
}

/// Dos canciones distintas con el mismo título, en el mismo archivo o traídas
/// juntas: la segunda pasa a llamarse «Santo (2)», así no se pierde ninguna.
pub fn sin_repetir(canciones: Vec<Arc<Cancion>>) -> Vec<Arc<Cancion>> {
    let mut hay: std::collections::HashMap<String, Arc<Cancion>> = Default::default();
    // Los títulos que ya son de otra no se usan para la renombrada.
    let de_antes: std::collections::HashSet<String> = canciones.iter().map(|c| c.clave.clone()).collect();
    // Por dónde va la cuenta de cada título: desde (2) cada vez, miles de
    // iguales no terminaban más.
    let mut van: std::collections::HashMap<String, usize> = Default::default();
    let mut quedan = Vec::new();
    for c in canciones {
        let mut c = c;
        if let Some(x) = hay.get(&c.clave) {
            if x.letra == c.letra {
                continue;
            }
            let va = van.entry(c.clave.clone()).or_insert(2);
            let otra = (*va..).find_map(|i| {
                *va = i + 1;
                let n = format!(" ({i})");
                let corto: String = c.titulo.chars().take(MAX_TITULO - n.len()).collect();
                let titulo = corto + &n;
                let k = clave(&titulo);
                (!hay.contains_key(&k) && !de_antes.contains(&k)).then_some((titulo, k))
            });
            let Some((titulo, clave)) = otra else { continue };
            c = Arc::new(Cancion { titulo, clave, ..(*c).clone() });
        }
        hay.insert(c.clave.clone(), c.clone());
        quedan.push(c);
    }
    quedan
}

const ENCABEZADO: &str = "versebeam-canciones 1";

/// El archivo de las canciones, para leerlo y escribirlo también a mano:
/// `clave<TAB>valor`, y la letra con un tabulador adelante de cada renglón.
pub fn a_texto(canciones: &[Arc<Cancion>]) -> String {
    let mut s = format!("{ENCABEZADO}\n");
    for c in canciones {
        s += &format!("\ntitulo\t{}\n", c.titulo);
        if !c.autor.is_empty() {
            s += &format!("autor\t{}\n", c.autor);
        }
        if !c.pie {
            s += "pie\tno\n";
        }
        for r in c.letra.lines() {
            s += &format!("\t{r}\n");
        }
    }
    s
}

/// Las canciones del archivo, y cuántas no se pudieron leer. `None`: no es un
/// archivo de canciones.
pub fn de_texto(texto: &str) -> Option<(Vec<Arc<Cancion>>, usize)> {
    let texto = limpiar_sin_tabuladores(texto);
    let mut renglones = texto.lines();
    if renglones.next()?.trim() != ENCABEZADO {
        return None;
    }
    let mut hay = Vec::new();
    let mut malas = 0;
    let mut actual: Option<(String, String, String, bool)> = None;
    let mut cerrar = |actual: Option<(String, String, String, bool)>| {
        if let Some((titulo, autor, letra, pie)) = actual {
            match Cancion::new(&titulo, &autor, &letra, pie) {
                Ok(c) => hay.push(Arc::new(c)),
                Err(_) => malas += 1,
            }
        }
    };
    for r in renglones {
        let Some((clave, valor)) = r.split_once('\t') else { continue };
        if clave == "titulo" {
            cerrar(actual.take());
            actual = Some((valor.to_owned(), String::new(), String::new(), true));
        } else if let Some((_, autor, letra, pie)) = &mut actual {
            match clave {
                "autor" => valor.clone_into(autor),
                "pie" => *pie = valor.trim() != "no",
                "" => {
                    letra.push_str(valor);
                    letra.push('\n');
                }
                _ => {}
            }
        }
    }
    cerrar(actual);
    let mut ordenadas = Vec::new();
    malas += sumar(&mut ordenadas, sin_repetir(hay));
    Some((ordenadas, malas))
}

fn limpiar_sin_tabuladores(texto: &str) -> String {
    texto.trim_start_matches('\u{FEFF}').replace("\r\n", "\n")
}

/// El texto de un archivo cualquiera: UTF-8, UTF-16 con su marca, o el de los
/// Bloc de notas viejos (Windows-1252), que es como están muchas letras.
pub fn texto_de_archivo(bytes: &[u8]) -> String {
    let de_a_dos = |b: &[u8], f: fn([u8; 2]) -> u16| {
        let (pares, _) = b.as_chunks::<2>();
        String::from_utf16_lossy(&pares.iter().map(|p| f(*p)).collect::<Vec<_>>())
    };
    match bytes {
        [0xFF, 0xFE, resto @ ..] => de_a_dos(resto, u16::from_le_bytes),
        [0xFE, 0xFF, resto @ ..] => de_a_dos(resto, u16::from_be_bytes),
        _ => std::str::from_utf8(bytes).map_or_else(
            |_| bytes.iter().map(|b| de_1252(*b)).collect(),
            |t| t.trim_start_matches('\u{FEFF}').to_owned(),
        ),
    }
}

const ALTOS_1252: [char; 32] = [
    '€', ' ', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', ' ', 'Ž', ' ', ' ', '‘', '’', '“', '”', '•', '–',
    '—', '˜', '™', 'š', '›', 'œ', ' ', 'ž', 'Ÿ',
];

fn de_1252(b: u8) -> char {
    match b {
        0x80..=0x9F => ALTOS_1252[usize::from(b - 0x80)],
        b => char::from(b),
    }
}

/// El camino de vuelta. `None`: esa letra no está en ese alfabeto.
pub(crate) fn a_1252(c: char) -> Option<u8> {
    if c != ' '
        && let Some(i) = ALTOS_1252.iter().position(|x| *x == c)
    {
        return u8::try_from(0x80 + i).ok();
    }
    u8::try_from(u32::from(c)).ok()
}

/// Una cosa de la lista del culto: un pasaje o una canción (por su título: la
/// letra se puede corregir después de anotarla).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    Pasaje(Pasaje),
    Canto(String),
}

/// Cómo empieza el renglón de una canción en la lista guardada.
pub(crate) const CANTO: &str = "canción: ";

impl Item {
    pub fn titulo(&self) -> String {
        match self {
            Item::Pasaje(p) => p.titulo(),
            Item::Canto(c) => c.clone(),
        }
    }

    /// Es esta canción.
    pub fn es_canto(&self, clave_buscada: &str) -> bool {
        matches!(self, Item::Canto(x) if clave(x) == clave_buscada)
    }

    /// La misma cosa, aunque el título de la canción se haya vuelto a escribir
    /// con otras mayúsculas o tildes.
    pub fn es_lo_mismo(&self, otro: &Item) -> bool {
        match otro {
            Item::Canto(c) => self.es_canto(&clave(c)),
            Item::Pasaje(_) => self == otro,
        }
    }

    /// Un renglón de la lista guardada.
    pub fn renglon(&self) -> String {
        match self {
            Item::Pasaje(p) => p.renglon(),
            Item::Canto(c) => format!("{CANTO}{c}"),
        }
    }

    pub fn de_renglon(r: &str) -> Option<Self> {
        match r.strip_prefix(CANTO).map(un_renglon) {
            Some(x) if x.is_empty() => None,
            Some(x) => Some(Item::Canto(x)),
            None => Pasaje::de_renglon(r).map(Item::Pasaje),
        }
    }
}

impl From<Pasaje> for Item {
    fn from(p: Pasaje) -> Self {
        Item::Pasaje(p)
    }
}

impl PartialEq<Pasaje> for Item {
    fn eq(&self, p: &Pasaje) -> bool {
        matches!(self, Item::Pasaje(x) if x == p)
    }
}

/// Las canciones y las citas de un texto pegado, en orden. Un renglón que es
/// el título de una canción de la iglesia es esa canción.
pub fn items_en(texto: &str, canciones: &[Arc<Cancion>], biblia: &crate::Biblia) -> Vec<Item> {
    let mut hay = Vec::new();
    let mut citas = String::new();
    let soltar = |citas: &mut String, hay: &mut Vec<Item>| {
        hay.extend(crate::cita::citas_en(&std::mem::take(citas), biblia).into_iter().map(Item::Pasaje));
    };
    for r in limpiar(texto).lines() {
        let r = r.trim().trim_start_matches(['-', '*', '•', '–']).trim();
        // «3. Sublime gracia» y «canción: Sublime gracia» también.
        let sin_numero = r.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start_matches(['.', ')']).trim();
        let sin_rotulo = r.strip_prefix(CANTO).unwrap_or(r);
        let canto = [r, sin_numero, sin_rotulo].iter().filter(|x| !x.is_empty()).find_map(|x| {
            let k = clave(x);
            canciones.binary_search_by(|c| c.clave.as_str().cmp(&k)).ok().and_then(|i| canciones.get(i))
        });
        match canto {
            Some(c) => {
                soltar(&mut citas, &mut hay);
                hay.push(Item::Canto(c.titulo.clone()));
            }
            None => {
                citas.push_str(r);
                citas.push('\n');
            }
        }
    }
    soltar(&mut citas, &mut hay);
    hay
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn se_leen_los_archivos_viejos() {
        for bytes in [
            "¡Señor, “canción”!".as_bytes().to_vec(),
            "\u{FEFF}¡Señor, “canción”!".as_bytes().to_vec(),
            b"\xA1Se\xF1or, \x93canci\xF3n\x94!".to_vec(),
            [vec![0xFF, 0xFE], "¡Señor, “canción”!".encode_utf16().flat_map(u16::to_le_bytes).collect()].concat(),
            [vec![0xFE, 0xFF], "¡Señor, “canción”!".encode_utf16().flat_map(u16::to_be_bytes).collect()].concat(),
        ] {
            assert_eq!(texto_de_archivo(&bytes), "¡Señor, “canción”!");
        }
        assert_eq!(texto_de_archivo(&[]), "");
    }

    const HIMNO: &str = "Estrofa 1:\nUno, dos\ntres, cuatro\n\nCoro\nCanta, canta\n\n2\nCinco, seis\n\nCORO:\n";

    fn himno() -> Cancion {
        Cancion::new(" Himno  de prueba ", "Anónimo", HIMNO, true).unwrap()
    }

    #[test]
    fn se_parte_en_estrofas_y_el_coro_se_repite() {
        let c = himno();
        assert_eq!(c.titulo(), "Himno de prueba");
        let ver: Vec<(&str, String)> = c.estrofas().iter().map(|e| (&*e.rotulo, e.renglones.join("/"))).collect();
        assert_eq!(
            ver,
            [
                ("Estrofa 1", "Uno, dos/tres, cuatro".into()),
                ("Coro", "Canta, canta".into()),
                ("2", "Cinco, seis".into()),
                ("CORO", "Canta, canta".into())
            ]
        );
        // Volver a armarla con su propia letra da lo mismo.
        assert_eq!(Cancion::new(c.titulo(), c.autor(), c.letra(), c.pie()).unwrap(), c);
    }

    /// Los himnos como se encuentran por ahí, en todas las combinaciones: cada
    /// estrofa sale una vez y el coro, entero, después de cada una.
    #[test]
    fn el_coro_vuelve_entero_se_escriba_como_se_escriba() {
        let numeros: [fn(usize) -> String; 10] = [
            |n| format!("{n}. "),
            |n| format!("{n}.- "),
            |n| format!("{n}) "),
            |n| format!("{n} "),
            |n| if n == 2 { "2.".into() } else { format!("{n}. ") },
            |n| if n == 2 { "2 ".into() } else { format!("{n}. ") },
            |n| ["I. ", "II. ", "III. "][n - 1].into(),
            |n| format!("{n}\n"),
            |n| format!("[Verso {n}]\n"),
            |_| String::new(),
        ];
        let coros = [
            "Canta",
            "Canta\n10 mil razones\nsin fin",
            "Son\n2 manos\nen alto",
            "Somos\n3 en uno",
            "Solo hay\n1 Dios\n2 veces",
            "7 veces\ncanta",
            "Lo dice\n1 vez y otra\nsin cesar\n3 veces santo",
            "1 es Dios\nque da la vida\n2 son los libros\nque enseñan",
        ];
        let letras = [["uno", "dos", "tres"], ["one", "two", "three"]];
        let (mut probadas, mut mal) = (0, Vec::new());
        for (forma, numero) in numeros.iter().enumerate() {
            for (coro, con_numero) in coros.iter().enumerate().map(|(i, c)| (*c, i > 0)) {
                for caso in 0..256_usize {
                    let bit = |b: usize| caso >> b & 1 == 1;
                    // Renglones en blanco: entre todo, en ningún lado, solo entre los
                    // idiomas y bajo el título, o solo antes de «Coro».
                    let (blancos, cuantas, titulo) = (caso >> 5 & 3, 2 + usize::from(bit(0)), bit(2));
                    let blanco = blancos == 0;
                    let (coro_antes, idiomas, falta) = (bit(3), 1 + usize::from(bit(4)), bit(1));
                    // El coro arriba y al final, y las estrofas seguidas.
                    let seguidas = bit(7);
                    // Sin renglones en blanco, «2 manos» puede ser una estrofa; un
                    // número en su propio renglón, también.
                    let dudosa = !blanco
                        && (con_numero && matches!(forma, 3 | 5 | 7) || forma == 5 && cuantas == 2 || forma == 9)
                        || !blanco && titulo && seguidas && falta && forma == 3;
                    if dudosa || falta && cuantas < 3 || titulo && blancos == 1 || seguidas && !coro_antes {
                        continue;
                    }
                    let (mut partes, mut sale) = (Vec::new(), Vec::new());
                    for (i, estrofas) in letras[..idiomas].iter().enumerate() {
                        let rotulo = ["Coro", "Chorus"][i];
                        let coro = if i == 0 { coro.to_owned() } else { coro.replace("Canta", "Sing") };
                        let mut escrito = false;
                        let mut pedir = |partes: &mut Vec<String>, sale: &mut Vec<String>| {
                            let con_letra = !std::mem::replace(&mut escrito, true);
                            partes.push(if con_letra { format!("{rotulo}\n{coro}") } else { rotulo.to_owned() });
                            sale.push(coro.replace('\n', "/"));
                        };
                        if coro_antes {
                            pedir(&mut partes, &mut sale);
                        }
                        for (n, letra) in estrofas[..cuantas].iter().enumerate() {
                            if falta && n == 1 {
                                continue;
                            }
                            let n = numero(n + 1);
                            partes.push(format!("{n}{letra}\nsigue"));
                            sale.push(format!("{}{letra}/sigue", if n.ends_with('\n') { "" } else { &n }));
                            if !seguidas {
                                pedir(&mut partes, &mut sale);
                            }
                        }
                        if seguidas {
                            pedir(&mut partes, &mut sale);
                        }
                    }
                    if titulo {
                        // Solo, o con el autor abajo.
                        let encabezado = ["Himno de gozo", "Himno de gozo\nHeber"][coro.len() % 2];
                        partes.insert(0, encabezado.into());
                        sale.insert(0, encabezado.replace('\n', "/"));
                    }
                    let por_idioma = (partes.len() - usize::from(titulo)) / idiomas;
                    let mut texto = String::new();
                    for (i, parte) in partes.iter().enumerate() {
                        let en_idioma = (i + por_idioma - usize::from(titulo)) % por_idioma == 0;
                        let separa = match blancos {
                            0 => true,
                            1 => false,
                            2 => en_idioma,
                            _ => en_idioma || parte.starts_with('C'),
                        };
                        texto += if i == 0 {
                            ""
                        } else if separa {
                            "\n\n"
                        } else {
                            "\n"
                        };
                        texto += parte;
                        // Pegadas entre sí, con el número en la letra, van juntas.
                        let estrofa = |p: &str| p.ends_with("sigue");
                        if i > 0 && !separa && forma < 7 && estrofa(parte) && estrofa(&partes[i - 1]) {
                            let esta = std::mem::take(&mut sale[i]);
                            let hasta = (0..i).rfind(|j| !sale[*j].is_empty()).unwrap_or(0);
                            sale[hasta] += &format!("/{esta}");
                        }
                    }
                    sale.retain(|x| !x.is_empty());
                    // El número del himno, arriba, no sale.
                    if titulo && con_numero && forma < 8 {
                        texto.insert_str(0, "345\n\n");
                    }
                    let c = Cancion::new("T", "", &texto, true).expect("vale");
                    let da: Vec<_> = c.estrofas().iter().map(|e| e.renglones.join("/")).collect();
                    probadas += 1;
                    if da != sale || !c.sueltos().is_empty() {
                        mal.push(format!("{texto:?}\n   da {da:?}\n  era {sale:?}"));
                    }
                }
            }
        }
        assert!(mal.is_empty(), "{} de {probadas} mal:\n{}", mal.len(), mal[..mal.len().min(12)].join("\n"));
        assert!(probadas > 5000, "{probadas}");
    }

    #[test]
    fn un_rotulo_no_se_come_la_letra() {
        for (r, es) in [
            ("Coro", true),
            ("[Final x2]", true),
            ("Pre-coro:", true),
            ("ESTROFA 12.", true),
            ("3", true),
            ("Coro de ángeles", false),
            ("Final", false),
            ("Verso a verso", false),
            ("100 ovejas", false),
            ("[]", false),
        ] {
            assert_eq!(rotulo(r).is_some(), es, "{r}");
        }
        // Sin renglón en blanco, el rótulo también empieza otra.
        assert_eq!(Cancion::new("x", "", "a\nCoro\nb", true).unwrap().estrofas().len(), 2);
        // Con el coro escrito al final, el rótulo solo de antes lo encuentra.
        let c = Cancion::new("x", "", "Coro\n\na\n\nCoro\nb", true).unwrap();
        assert_eq!(c.estrofas()[0].renglones, ["b"]);
        // Un rótulo que no repite nada no deja una pantalla vacía.
        assert_eq!(Cancion::new("x", "", "Puente\n\nCoro\na", true).unwrap().estrofas().len(), 1);
        // Con un renglón en blanco entre el rótulo y su letra, también.
        let c = Cancion::new("x", "", "CORO\n\na\n\nEstrofa 1\n\nb\n\nCORO", true).unwrap();
        let ver: Vec<_> = c.estrofas().iter().map(|e| (e.rotulo.as_str(), e.renglones.join("/"))).collect();
        assert_eq!(ver, [("CORO", "a".into()), ("Estrofa 1", "b".into()), ("CORO", "a".into())]);
    }

    #[test]
    fn lo_que_no_se_puede_proyectar_se_dice() {
        let mal = |ti: &str, au: &str, le: &str| Cancion::new(ti, au, le, true).unwrap_err();
        assert!(mal("  ", "", "a").contains(t("cancion.falta_titulo")));
        assert!(mal("a", "", " \n\n").contains(t("cancion.falta_letra")));
        assert!(mal("a", "", "Coro\n").contains(t("cancion.falta_letra")));
        assert!(mal("a", "", "canta 🎵").contains('🎵'));
        assert!(mal("你", "", "a").contains('你'));
        assert!(mal(&"a".repeat(81), "", "a").contains("80"));
        assert!(mal("a", "", &"a ".repeat(MAX_LETRA)).contains("20000"));
        assert!(!mal("a", "", "a\u{301}\u{301}\u{301}\u{301}").is_empty());
        // Lo que pega Word o una página web entra igual.
        let c = Cancion::new("a", "", "\u{FEFF}Uno\u{A0}dos\t“tres”…\r\n\u{200B}cuatro\r\rcinco", true).unwrap();
        assert_eq!(c.letra(), "Uno dos “tres”…\ncuatro\n\ncinco");
    }

    #[test]
    fn el_archivo_va_y_vuelve() {
        let hay = [himno(), Cancion::new("Anuncio", "", "titulo\nReunión, 19 h", false).unwrap()].map(Arc::new);
        let texto = a_texto(&hay);
        let (leidas, malas) = de_texto(&texto).unwrap();
        assert_eq!((leidas.len(), malas), (2, 0));
        assert_eq!((leidas[0].titulo(), leidas[0].pie()), ("Anuncio", false));
        assert_eq!(*leidas[1], *hay[0]);
        // Guardado con el Bloc de notas (BOM y \r\n) se lee igual.
        let bloc = format!("\u{FEFF}{}", texto.replace('\n', "\r\n"));
        assert_eq!(de_texto(&bloc).unwrap().0, leidas);
        // Lo roto se cuenta y no se lleva a las demás.
        let roto = format!("{texto}\ntitulo\tSin letra\nbasura\n\ntitulo\tOtra\n\ta\n");
        assert_eq!(de_texto(&roto).map(|(v, m)| (v.len(), m)), Some((3, 1)));
        assert_eq!(de_texto("cualquier cosa"), None);
        assert_eq!(de_texto(""), None);
    }

    #[test]
    fn un_archivo_suelto_es_una_cancion() {
        let c = Cancion::de_archivo("Sublime gracia", "Sublime gracia\n\nUno\ndos").unwrap();
        assert_eq!((c.titulo(), c.estrofas().len()), ("Sublime gracia", 1));
        let c = Cancion::de_archivo("track01", "Título: Castillo fuerte\nAutor: Lutero\n\nUno").unwrap();
        assert_eq!((c.titulo(), c.autor(), c.letra()), ("Castillo fuerte", "Lutero", "Uno"));
        // Una letra que es solo su título no queda vacía.
        assert_eq!(Cancion::de_archivo("Santo", "Santo").unwrap().letra(), "Santo");
        assert!(Cancion::de_archivo("x", "").is_err());
    }

    /// Un himno que se llama como empieza no pierde su primer verso.
    #[test]
    fn el_titulo_no_se_lleva_el_primer_verso() {
        let letra = |n: &str, x: &str| Cancion::de_archivo(n, x).unwrap().letra().to_owned();
        let castillo = "Castillo fuerte es nuestro Dios,\ndefensa y buen escudo.";
        assert_eq!(letra("Castillo fuerte es nuestro Dios", castillo), castillo);
        assert_eq!(letra("Santo", "Santo\nSanto\nSanto\nes el Señor"), "Santo\nSanto\nSanto\nes el Señor");
        assert_eq!(letra("Santo", "SANTO\n\nSanto\n\nSanto"), "Santo\n\nSanto");
        assert_eq!(letra("Santo", "Santo\nAutor: Heber\n\nUno"), "Uno");
        assert_eq!(letra("Santo", "Santo\n1\nUno\n2\nDos"), "1\nUno\n2\nDos");
        assert_eq!(letra("Santo", "Santo\n[Estrofa 1]\nUno"), "[Estrofa 1]\nUno");
        // Con «Título:» ya está dicho: lo de abajo es letra.
        assert_eq!(letra("x", "Título: Santo\nAutor: H\n\nSanto\n\nSanto es"), "Santo\n\nSanto es");
    }

    #[test]
    fn el_rotulo_separado_de_su_letra_no_inventa_pantallas() {
        let ver = |x: &str| {
            let c = Cancion::new("x", "", x, true).unwrap();
            c.estrofas().iter().map(|e| format!("{}:{}", e.rotulo, e.renglones.join("/"))).collect::<Vec<_>>()
        };
        assert_eq!(ver("Coro\n\nCanta\n\nuno\n\ndos"), ["Coro:Canta", ":uno", ":dos"]);
        assert_eq!(ver("uno\n\nCoro\n\nCanta\n\ndos"), [":uno", "Coro:Canta", ":dos"]);
        // El coro escrito entero cada vez no sale dos veces seguidas.
        assert_eq!(
            ver("Coro\n\nCanta\n\nEstrofa 1\n\nuno\n\nCoro\n\n¡Canta!"),
            ["Coro:Canta", "Estrofa 1:uno", "Coro:¡Canta!"]
        );
        // Con otra letra abajo, el rótulo repite y la letra es otra estrofa.
        assert_eq!(ver("Coro\nCanta\n\nuno\n\nCoro\n\ndos"), ["Coro:Canta", ":uno", "Coro:Canta", ":dos"]);
        // «Coro x2» y parecidos también repiten el coro.
        for (con_letra, solo) in [
            ("[Chorus]", "[Chorus x2]"),
            ("Coro", "Coro (2)"),
            ("Coro", "CORO (x2):"),
            ("Coro:", "Coro bis"),
            ("Coro 1", "Coro"),
            ("[Chorus: Ana]", "[Chorus]"),
            ("Refrain", "REFRAIN"),
            ("(Coro)", "(Coro x2)"),
            ("(Coro)", "(Coro) x2"),
            ("Coro", "(Coro x2)"),
            ("[Chorus]", "[Repeat Chorus]"),
            ("[Chorus]", "[Final Chorus]"),
            ("[Coro]", "[Coro final]"),
            ("[Coro]", "[Coro 2 veces]"),
            ("[Coro]", "[Coro - Todos]"),
            ("[Coro]", "[Coro doble]"),
            ("[Chorus]", "[Double Chorus]"),
            ("[Coro]", "[Repetir: Coro]"),
            ("Coro", "Coro final"),
            ("Coro", "Coro 2 veces"),
            ("Coro", "(Se repite el coro)"),
        ] {
            let v = ver(&format!("[Verse 1]\nuno\n\n{con_letra}\ncanta\n\n[Verse 2]\ndos\n\n{solo}\n\n[Bridge]\np"));
            let letra: Vec<_> = v.iter().filter_map(|x| x.rsplit(':').next()).collect();
            assert_eq!(letra, ["uno", "canta", "dos", "canta", "p"], "{solo}");
        }
        // Con número, gana el que se pide; el pre-coro no es el coro.
        for pide in ["[Repetir Coro 1]", "[Coro 1 final]", "[Coro 1 x2]", "Repetir coro 1"] {
            let v = ver(&format!("[Coro 1]\nA\n\n[Verso 2]\ndos\n\n[Coro 2]\nB\n\n{pide}"));
            assert!(v.len() == 4 && v[3].ends_with(":A"), "{pide}: {v:?}");
        }
        for pide in ["[Repetir Pre-Coro]", "[Pre-Coro final]"] {
            let v = ver(&format!("[Pre-Coro]\npre\n\n[Coro]\ncanta\n\n{pide}"));
            assert!(v.len() == 3 && v[2].ends_with(":pre"), "{pide}: {v:?}");
        }
        let v = ver("[Verso 1]\nuno\n\n[Verso 2]\ndos\n\n[Repetir Verso 1]");
        assert!(v.len() == 3 && v[2].ends_with(":uno"), "{v:?}");
        // El último rótulo de cada una pide «=» lo que tiene que salir, o nada
        // si no se sabe cuál es: entonces se dice.
        for (letra, sale) in [
            ("[Chorus]\nA\n\n[Post-Chorus]\nP\n\n[Verse 2]\ndos\n\n[Chorus 2]", "A"),
            ("[Coro]\nA\n\n[Coro de niños]\nN\n\n[Coro 2]", "A"),
            ("[Coro 1]\nA\n\n[Coro 2]\nB\n\n[Coro 1 todos]", "A"),
            ("[Coro 1]\nA\n\n[Coro 2]\nB\n\n[Coro 1 x 2]", "A"),
            ("[Coro]\nA\n\n[Coro 2]\nB\n\n[Coro x 2]", "A"),
            ("[Coro 1]\nA\n\n[Coro 2]\nB\n\n[Coro 3]", ""),
            ("[Coro]\nA\n\n[Puente]\nP\n\n[Coro y Puente]", "A P"),
            ("[Verso 1]\nuno\n\n[Coro]\nA\n\n[Repetir Verso 1 y Coro]", "uno A"),
            ("Coro 1\nA\n\nCoro 2\nB\n\nCoro 1 (x 2)", "A"),
            ("Puente\nP\n\nCoro\nA\n\n(Repetir puente)", "P"),
            ("[CORO]\nA\n\n[PUENTE]\nP\n\n[CORO Y PUENTE]", "A P"),
            ("[Chorus 1]\nA\n\n[Chorus 2]\nB\n\n[Chorus 1 & 2]", "A B"),
            ("Coro\nA\n\nPuente\nP\n\nCoro y Puente", "A P"),
            ("Verso 1\nuno\n\nCoro\nA\n\nVerso 1 / Coro", "uno A"),
            ("[Coro]\nA\n\n[Coro: Ana y Juan]", "A"),
            ("Coro\nA\n\nCoro (Todos)", "A"),
            ("1. uno\n\nCoro\nA\n\nB\n\n2. dos\n\nCoro", "A B"),
            ("1.- uno\n\nCoro\nA\n\nB\n\n2.- dos\n\nCoro", "A B"),
            ("1 uno\n\nCoro\nA\n\nB\n\n2 dos\n\nCoro", "A B"),
            ("1.uno\n\nCoro\nA\n\nB\n\n2.dos\n\nCoro", "A B"),
            ("1. uno\n\nCoro\nA\n\nB\n\n2. dos\n\n4. cuatro\n\nCoro", "A B"),
            ("Estribillo\nA\n\nVerso 1\nuno\n\nCoro", "A"),
        ] {
            let c = Cancion::new("T", "", letra, true).expect("vale");
            let escritas = letra.split("\n\n").count() - 1;
            let ultimas: Vec<_> = c.estrofas()[escritas..].iter().map(|e| e.renglones.join(" ")).collect();
            assert_eq!(ultimas.join(" "), sale, "{letra}");
            assert_eq!(c.sueltos().is_empty(), !sale.is_empty(), "{letra}");
        }
        // Un «Coro» suelto no se queda con la estrofa que sigue.
        for coro in ["CORO: Canta", "Coro\nCanta", "Estribillo\nCanta"] {
            let v = ver(&format!("1. uno\n\n{coro}\n\n2. dos\n\nCoro\n\n3. tres\n\nCoro"));
            let letra: Vec<_> = v.iter().filter_map(|x| x.rsplit(':').next()).collect();
            assert_eq!(letra, ["1. uno", "Canta", "2. dos", "Canta", "3. tres", "Canta"], "{coro}");
        }
        assert_eq!(ver("uno\n\nCoro: Canta\nmás\n\ndos\n\nCoro"), [":uno", "Coro:Canta/más", ":dos", "Coro:Canta/más"]);
        let c = Cancion::new("T", "", "1. uno\n\nCanta\n\n2. dos\n\n(Coro)\n\n3. tres\n\n(Coro)", true).expect("vale");
        assert_eq!((c.estrofas().len(), c.sueltos().len()), (4, 2));
        for (letra, sale) in [
            ("1. uno\nCoro\nCanta\n2. dos\nCoro\n3. tres\nCoro", "1. uno|Canta|2. dos|Canta|3. tres|Canta"),
            ("uno\n\n[Coro]\nA\n\n[Instrumental]\n\ndos\n\n[Coro]\n\n[Instrumental]\n\ntres", "uno|A|dos|A|tres"),
            ("uno\n[x2]\n\ndos\n\ntres\n[x2]\n\ncuatro", "uno|dos|tres|cuatro"),
            ("uno\n\nCoro\nA\n\ndos\n\nEstribillo\n\ntres\n\nEstribillo", "uno|A|dos|A|tres|A"),
            ("Verso 1\nuno\n\nCoro\nA\n\nVerso 2\ndos\n\nCoro: Todos\n\nVerso 3\ntres\n\nCoro", "uno|A|dos|A|tres|A"),
            ("45. Himno\n\n1. uno\n\nCoro\nA\n\nB\n\n2. dos\n\nCoro", "45. Himno|1. uno|A|B|2. dos|A|B"),
            ("I. uno\n\nCoro\nA\n\nB\n\nII. dos\n\nCoro", "I. uno|A|B|II. dos|A|B"),
            ("uno\n\n(Coro) Canta\n\ndos\n\n(Coro)\n\ntres\n\n(Coro)", "uno|Canta|dos|Canta|tres|Canta"),
            ("uno\n\n[Coro] Canta\n\ndos\n\n[Coro]", "uno|Canta|dos|Canta"),
            // Un número en la letra del coro no es una estrofa.
            (
                "1. uno\n\n2. dos\n\n3. tres\n\nCoro\nBendice\n10 mil razones\npara alabar\n\nCoro",
                "1. uno|2. dos|3. tres|Bendice/10 mil razones/para alabar|Bendice/10 mil razones/para alabar",
            ),
            ("1 uno\n\n2 dos\n\nPuente\nYa son\n7 días\n\nPuente", "1 uno|2 dos|Ya son/7 días|Ya son/7 días"),
            (
                "Coro\nBendice\n10 mil razones\n\n1. uno\n\nCoro\n\n2. dos\n\nCoro",
                "Bendice/10 mil razones|1. uno|Bendice/10 mil razones|2. dos|Bendice/10 mil razones",
            ),
            ("[Verse 1]\n\nuno\n\n[Chorus]\n\nA\n\n[Outro]\n\nO\n\n[Chorus]\n\n[Outro]", "uno|A|O|A|O"),
            // Pegado, con el título arriba, y con números apenas distintos.
            (
                "Himno de gozo\n1. uno\nCoro\nCanta\n2. dos\nCoro\n3. tres\nCoro",
                "Himno de gozo/1. uno|Canta|2. dos|Canta|3. tres|Canta",
            ),
            ("1. uno\n2. dos\nCoro\nCanta\n3. tres\nCoro", "1. uno/2. dos|Canta|3. tres|Canta"),
            ("1. uno\nCoro\nCanta\n3. tres\nCoro\n4. cuatro\nCoro", "1. uno|Canta|3. tres|Canta|4. cuatro|Canta"),
            ("1. uno\n\nCoro\nCanta\n\n2.dos\n\nCoro\n\n3. tres\n\nCoro", "1. uno|Canta|2.dos|Canta|3. tres|Canta"),
            ("1. uno\n\nCoro\nCanta\n\n2 dos\n\nCoro\n\n3. tres\n\nCoro", "1. uno|Canta|2 dos|Canta|3. tres|Canta"),
            ("[Intro]\n\nuno\n\n[Coro]\nA\n\n[Intro]\n\ndos\n\n[Coro]", "uno|A|dos|A"),
            // En dos idiomas, y letra del coro que empieza con el número que toca.
            (
                "1. uno\n\nCoro\nA\n\n2. dos\n\nCoro\n\n1. one\n\nChorus\nB\n\n2. two\n\nChorus",
                "1. uno|A|2. dos|A|1. one|B|2. two|B",
            ),
            (
                "1. uno\n\nCoro\nSon\n2 manos\nen alto\n\n2. dos\n\nCoro\n\n3. tres\n\nCoro",
                "1. uno|Son/2 manos/en alto|2. dos|Son/2 manos/en alto|3. tres|Son/2 manos/en alto",
            ),
            (
                "Coro\nSolo hay\n1 Dios\n2 veces\n\n[Verso 1]\nuno\n\nCoro",
                "Solo hay/1 Dios/2 veces|uno|Solo hay/1 Dios/2 veces",
            ),
            ("[Intro]\n\nOh\n\n[Coro]\n\nA\n\n[Puente]\n\nP\n\n[Intro]\n\n[Coro]", "Oh|A|P|Oh|A"),
            (
                "Firmes\n\n1 uno\nCoro\nCanta\n2 dos\nCoro\n3 tres\nCoro\n\nAmén",
                "Firmes|1 uno|Canta|2 dos|Canta|3 tres|Canta|Amén",
            ),
            (
                "Himno\n\n1. uno\nCoro\nCanta\n2 dos\nCoro\n3. tres\nCoro",
                "Himno|1. uno|Canta|2 dos|Canta|3. tres|Canta",
            ),
            ("345\n\n1 uno\nCoro\nCanta\n2 dos\nCoro", "1 uno|Canta|2 dos|Canta"),
            ("Coro\nSolo hay\n1 Dios\n2 veces\n\nuno\n\nCoro", "Solo hay/1 Dios/2 veces|uno|Solo hay/1 Dios/2 veces"),
            // El coro arriba y las estrofas seguidas, todo pegado.
            ("CORO\nFirmes\nade\n1\nuno\nsi\n2\ndos\nsi\n3\ntres\nsi", "Firmes/ade|uno/si|dos/si|tres/si"),
            ("Coro\nA\n1 uno\nsi\n2 dos\nsi\nCoro", "A|1 uno/si/2 dos/si|A"),
            ("345\n\nCoro\nA\n\n1. uno\n\nCoro\n\n2. dos\n\nCoro", "A|1. uno|A|2. dos|A"),
            ("1\n\nAlabaré\n\nCoro\nA\n\n2\n\nTodos\n\nCoro\n\n1\n\nCoro", "Alabaré|A|Todos|A|Alabaré|A"),
            (
                "Me ama\n\nCoro\nLo dice\n1 vez\nsin cesar\n3 veces\n\nAsí\n\nCoro",
                "Me ama|Lo dice/1 vez/sin cesar/3 veces|Así|Lo dice/1 vez/sin cesar/3 veces",
            ),
            ("Firmes\nGould\n\nCORO\nA\nB\n1\nuno\nsi\n2\ndos\nsi\nCORO", "Firmes/Gould|A/B|uno/si|dos/si|A/B"),
            ("345\n\nSanto\nHeber\n\n1\nuno\n\nCoro\nA\n\n2\ndos\n\nCoro", "Santo/Heber|uno|A|dos|A"),
            (
                "Me ama\na mí\nasí\nvoy\n\nCoro\nSolo hay\n1 Dios\nque vive\n3 veces\n\nCoro",
                "Me ama/a mí/así/voy|Solo hay/1 Dios/que vive/3 veces|Solo hay/1 Dios/que vive/3 veces",
            ),
            (
                "Me ama\na mí\nasí\n\nCoro\n1 Señor\n1 fe\n2 manos\n\nCoro",
                "Me ama/a mí/así|1 Señor/1 fe/2 manos|1 Señor/1 fe/2 manos",
            ),
            (
                "Me ama\na mí\n\nCoro\nSolo hay\n1 Dios\nque vive\n3 veces\n\nCoro",
                "Me ama/a mí|Solo hay/1 Dios/que vive/3 veces|Solo hay/1 Dios/que vive/3 veces",
            ),
            ("1.\nEs amor\nes uno\n1 solo Dios\nCoro\nca\n2.\ndos\nCoro", "Es amor/es uno/1 solo Dios|ca|dos|ca"),
            ("1.\nuno\n\n(Coro)\nca\n\n2.\ndos\n\nAl Coro", "uno|ca|dos|ca"),
            (
                "1 uno\nsi\nCoro\nSolo hay\n1 Dios\nfiel\n2 dos\nsi\nCoro",
                "1 uno/si|Solo hay/1 Dios/fiel|2 dos/si|Solo hay/1 Dios/fiel",
            ),
            (
                "Himno 3\nGozo\nLetra: X\nMúsica: Y\n\nCoro\nca\n1\nuno\n2\ndos\nCoro",
                "Himno 3/Gozo/Letra: X/Música: Y|ca|uno|dos|ca",
            ),
            (
                "Himno 3\nGozo\nLetra: X\nMúsica: Y\n\nCoro\nca\nce\n1 uno\nsi\n2 dos\nsi\nCoro",
                "Himno 3/Gozo/Letra: X/Música: Y|ca/ce|1 uno/si/2 dos/si|ca/ce",
            ),
            (
                "Un camino\n1 Señor\n\nCoro\nAlzamos\n2 manos\nal cielo\n\nTe alabo\nsiempre\n\nCoro",
                "Un camino/1 Señor|Alzamos/2 manos/al cielo|Te alabo/siempre|Alzamos/2 manos/al cielo",
            ),
            (
                "Me ama\nsu voz\n\nCoro\nSolo hay\n1 Dios\n\nTe alabo\nsiempre\n\nCoro\n\nPuente\nAlzamos\n2 manos\n\nCoro",
                "Me ama/su voz|Solo hay/1 Dios|Te alabo/siempre|Solo hay/1 Dios|Alzamos/2 manos|Solo hay/1 Dios",
            ),
            // Una lista numerada en un anuncio sigue en una sola pantalla.
            ("Programa\n1. Canto\n2. Oración", "Programa/1. Canto/2. Oración"),
        ] {
            let c = Cancion::new("T", "", letra, true).expect("vale");
            let v: Vec<_> = c.estrofas().iter().map(|e| e.renglones.join("/")).collect();
            assert_eq!(v.join("|"), sale, "{letra}");
        }
        let c = Cancion::new("T", "", "uno dos tres cuatro\n\nCoro\nCanta\n\nCoro", true).expect("vale");
        assert_eq!(c.orden(), "uno dos tres… · Coro (Canta) · Coro (Canta)");
        let c = Cancion::new("T", "", "[Verso 1]\n\nuno\n\n[Coro]\n\nA\n\n[Final]\n\nF", true).expect("vale");
        assert!(c.sueltos().is_empty() && c.orden().ends_with("Final (F)"), "{}", c.orden());
        // Con los rótulos despegados, «Coro» repite aunque abajo haya otra cosa.
        for resto in ["Amén", "Instrumental"] {
            let v = ver(&format!("1\n\nuno\n\nCoro\n\nA\n\n2\n\ndos\n\nCoro\n\n{resto}"));
            assert_eq!(v[..4], ["1:uno", "Coro:A", "2:dos", "Coro:A"], "{resto}");
            assert_eq!(v[4], format!(":{resto}"));
        }
        // Lo que no se encuentra se dice, y la letra que habla del coro es letra.
        let c = Cancion::new("T", "", "[Coro]\nA\n\n[Solo]\n\n[Verso 1]\nuno", true).expect("vale");
        assert_eq!(c.sueltos(), ["Solo"]);
        assert_eq!(ver("Coro de ángeles\ncanta"), [":Coro de ángeles/canta"]);
        // Con una sola estrofa nombrada, el coro de dos pantallas va entero.
        assert_eq!(
            ver("[Verse]\nuno\n\n[Chorus]\nA\n\nB\n\n[Bridge]\np\n\n[Chorus]"),
            ["Verse:uno", "Chorus:A", ":B", "Bridge:p", "Chorus:A", ":B"]
        );
        assert_eq!(ver("1\nuno\n\nCoro\nA\n\ndos\n\nCoro"), ["1:uno", "Coro:A", ":dos", "Coro:A"]);
        let v =
            ver("Verso 1\n\nuno\n\nCoro (1)\n\nA\n\nVerso 2\n\ndos\n\nCoro (2)\n\nB\n\nVerso 3\n\ntres\n\nCoro (2)");
        let letra: Vec<_> = v.iter().filter_map(|x| x.rsplit(':').next()).collect();
        assert_eq!(letra, ["uno", "A", "dos", "B", "tres", "B"]);
        // Cada estrofa con su letra, con un renglón en blanco abajo del rótulo.
        for (r1, r2) in [
            ("(Verso 1)", "(Verso 2)"),
            ("[Verso: Ana]", "[Verso: Juan]"),
            ("Estrofa (1)", "Estrofa (2)"),
            ("Verso x2", "Verso x2"),
        ] {
            let v = ver(&format!("{r1}\n\nuno\n\n(Coro)\n\ncanta\n\n{r2}\n\ndos\n\n(Coro)"));
            let letra: Vec<_> = v.iter().filter_map(|x| x.rsplit(':').next()).collect();
            assert_eq!(letra, ["uno", "canta", "dos", "canta"], "{r1}");
        }
        assert_eq!(ver("[Verse 1: Ana]\nuno\n\n[Verse 1]"), ["Verse 1: Ana:uno", "Verse 1:uno"]);
        assert_eq!(ver("Coro 1\nA\n\nuno\n\nCoro 2\n\nB"), ["Coro 1:A", ":uno", "Coro 2:B"]);
        assert_eq!(ver("Estrofa 1\nuno\n\nEstrofa 2"), ["Estrofa 1:uno"]);
        assert_eq!(ver("Estrofa I\nuno\n\nEstrofa II\ndos"), ["Estrofa I:uno", "Estrofa II:dos"]);
        // Un coro de dos pantallas se repite entero, si las estrofas tienen nombre.
        assert_eq!(
            ver("1\nuno\n\nCoro\nA\n\nB\n\n2\ndos\n\nCoro\n\nPuente\np"),
            ["1:uno", "Coro:A", ":B", "2:dos", "Coro:A", ":B", "Puente:p"]
        );
        assert_eq!(ver("uno\n\nCoro\nA\n\ndos\n\nCoro"), [":uno", "Coro:A", ":dos", "Coro:A"]);
        // «Verso» no se repite como el coro: abajo hay otra estrofa.
        assert_eq!(
            ver("Verso\n\nuno\n\nCoro\n\nCanta\n\nVerso\n\ndos\n\nCoro"),
            ["Verso:uno", "Coro:Canta", "Verso:dos", "Coro:Canta"]
        );
        for r in ["PRE-CORO", "Pre-Coro", "Pre coro", "Pre-chorus 2:"] {
            assert_eq!(ver(&format!("{r}\nx")), [format!("{}:x", r.trim_end_matches(':'))]);
        }
    }

    #[test]
    fn un_numero_solo_se_ve_si_no_nombra_una_estrofa() {
        let ver = |x: &str| {
            let c = Cancion::new("x", "", x, true).unwrap();
            c.estrofas().iter().map(|e| format!("{}:{}", e.rotulo, e.renglones.join("/"))).collect::<Vec<_>>()
        };
        assert_eq!(ver("Cantamos el himno\n45"), [":Cantamos el himno/45"]);
        assert_eq!(ver("Cantamos el himno\n\n45"), [":Cantamos el himno", ":45"]);
        assert_eq!(ver("Cantamos el himno\n45\nde pie"), [":Cantamos el himno/45/de pie"]);
        assert_eq!(ver("3\n2\n1\nEmpezamos"), [":3/2/1/Empezamos"]);
        // Pegadas, salteadas, repetidas y con el número del himno arriba.
        assert_eq!(ver("1\nuno\n2\ndos\n3\ntres"), ["1:uno", "2:dos", "3:tres"]);
        assert_eq!(ver("1\n\nuno\n\n2\n\ndos\n\n1\n\n3\n\ntres"), ["1:uno", "2:dos", "1:uno", "3:tres"]);
        assert_eq!(ver("1\n\nuno\n\n3\n\ntres"), ["1:uno", "3:tres"]);
        assert_eq!(ver("45\n\n1\nuno\n\n2\ndos"), ["1:uno", "2:dos"]);
        assert_eq!(ver("uno\n\n2\ndos"), [":uno", "2:dos"]);
        for n in ["345", "2", "345."] {
            assert_eq!(ver(&format!("{n}\n\n1\nuno\n\nCoro\nA")), ["1:uno", "Coro:A"], "{n}");
        }
        let v = ver("345\n\nSanto, Santo\n\n1\nuno\n\n2\ndos");
        assert_eq!(v, [":Santo, Santo", "1:uno", "2:dos"]);
        assert_eq!(ver("345\n\n1. uno\n\n2. dos"), [":1. uno", ":2. dos"]);
        assert_eq!(ver("345\n1\nuno\n\n2\ndos"), ["1:uno", "2:dos"]);
        assert_eq!(ver("2\n1\nYa"), [":2/1/Ya"]);
        assert_eq!(ver("1)\nuno\n\n2.-\ndos"), ["1:uno", "2:dos"]);
        assert_eq!(ver("45"), [":45"]);
        assert_eq!(ver("1\nuno\n\n2\ndos\n\n1"), ["1:uno", "2:dos", "1:uno"]);
        assert_eq!(ver("1\n\nuno\n\n2\n\ndos"), ["1:uno", "2:dos"]);
    }

    /// Dos con el mismo título en el archivo: ninguna desaparece al guardar.
    #[test]
    fn dos_con_el_mismo_titulo_quedan_las_dos() {
        let texto = "versebeam-canciones 1\ntitulo\tSanto\n\tA\ntitulo\tSANTO\n\tB\ntitulo\tSanto (2)\n\tC\ntitulo\tSanto\n\tA\n";
        let (v, malas) = de_texto(texto).unwrap();
        let v: Vec<_> = v.iter().map(|c| (c.titulo(), c.letra())).collect();
        assert_eq!((v, malas), (vec![("Santo", "A"), ("Santo (2)", "C"), ("SANTO (3)", "B")], 0));
        let largo = "a".repeat(MAX_TITULO);
        let v = sin_repetir(["A", "B"].map(|x| Arc::new(Cancion::new(&largo, "", x, true).unwrap())).to_vec());
        assert_eq!((v.len(), v[1].titulo().chars().count()), (2, MAX_TITULO));
    }

    /// Corre en el hilo que atiende a Esc.
    #[test]
    fn miles_con_el_mismo_titulo_no_frenan_el_culto() {
        let nueva = |i: usize| Arc::new(Cancion::new("Santo", "", &format!("letra {i}"), true).unwrap());
        let todas: Vec<_> = (0..MAX_CANCIONES).map(nueva).collect();
        let desde = std::time::Instant::now();
        let v = sin_repetir(todas);
        assert!(desde.elapsed().as_secs_f32() < 2.0, "{:?}", desde.elapsed());
        let claves: std::collections::HashSet<_> = v.iter().map(|c| c.clave()).collect();
        assert_eq!((v.len(), claves.len(), v[4999].titulo()), (MAX_CANCIONES, MAX_CANCIONES, "Santo (5000)"));
    }

    /// Una Mac guarda la tilde aparte de su letra: es la misma canción.
    #[test]
    fn la_tilde_suelta_de_una_mac_es_la_misma() {
        let (mac, windows) = ("Corazo\u{301}n de nin\u{303}o", "Corazón de niño");
        assert_eq!(clave(mac), clave(windows));
        assert_eq!(palabras(mac), ["corazon", "de", "nino"]);
        let hay = [Arc::new(Cancion::new(mac, "", "tengo un corazo\u{301}n", true).unwrap())];
        for q in ["corazon de nino", "corazón", "corazo\u{301}n"] {
            assert_eq!(buscar(&hay, q).0.len(), 1, "{q}");
        }
        assert_eq!(buscar(&hay, "tengo un corazón").1.len(), 1);
    }

    #[test]
    fn se_busca_por_titulo_y_por_letra() {
        let mut hay = Vec::new();
        let nueva = |ti: &str, le: &str| Arc::new(Cancion::new(ti, "", le, true).unwrap());
        sumar(&mut hay, vec![nueva("Cuán grande es", "a\n\nMi corazón entona"), nueva("Grande gozo", "b")]);
        let titulos = |q: &str| {
            let (a, b) = buscar(&hay, q);
            let t = |v: Vec<Hallada>| v.into_iter().map(|(c, i)| (c.titulo().to_owned(), i)).collect::<Vec<_>>();
            (t(a), t(b))
        };
        let cuan = || ("Cuán grande es".to_owned(), 0);
        assert_eq!(titulos("gran"), (vec![("Grande gozo".into(), 0), cuan()], vec![]));
        assert_eq!(titulos("cuan gr"), (vec![cuan()], vec![]));
        assert_eq!(titulos("corazon ent"), (vec![], vec![("Cuán grande es".into(), 1)]));
        assert_eq!(titulos("corazon"), (vec![], vec![]));
        assert_eq!(titulos("g"), (vec![], vec![]));
        assert_eq!(titulos(""), (vec![], vec![]));
        // El mismo título, con otra letra, reemplaza.
        assert_eq!(sumar(&mut hay, vec![nueva("CUAN GRANDE ES", "c")]), 0);
        assert_eq!((hay.len(), hay[0].letra()), (2, "c"));
    }

    #[test]
    fn el_bosquejo_mezcla_citas_y_canciones() {
        let b = crate::Biblia::rv1909();
        let hay = [Arc::new(himno())];
        let v = items_en("1. Himno de prueba\n- Juan 3:16; Salmos 23\nHIMNO DE PRUEBA\nJudas 24", &hay, &b);
        let v: Vec<String> = v.iter().map(Item::titulo).collect();
        assert_eq!(v, ["Himno de prueba", "Juan 3:16", "Salmos 23", "Himno de prueba", "Judas 24"]);
    }

    #[test]
    fn un_renglon_de_la_lista_va_y_vuelve() {
        for i in [Item::Canto("Juan 3:16".into()), Item::Pasaje(Pasaje::versiculo(42, 3, 16))] {
            assert_eq!(Item::de_renglon(&i.renglon()), Some(i));
        }
        assert_eq!(Item::de_renglon("canción: "), None);
        assert_eq!(Item::de_renglon("Juan 3:16"), None);
    }
}
