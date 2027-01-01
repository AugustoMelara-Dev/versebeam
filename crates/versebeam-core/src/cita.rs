//! El lector de citas: de «jn316» o «primera corintios 13» a un pasaje
//! que existe en la Biblia activa. Nunca adivina: si hay más de una lectura
//! válida, las devuelve todas.

use crate::buscar::como_suena;
use crate::textos::{t, tf};
use crate::{
    Biblia,
    libros::{self, Idioma, LIBROS},
};

/// Un rango de versículos dentro de un capítulo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Pasaje {
    pub libro: usize,
    pub capitulo: u16,
    pub desde: u16,
    pub hasta: u16,
    /// Se pidió el capítulo entero («Salmos 23»).
    pub entero: bool,
    /// El libro tiene un solo capítulo («Judas 5»).
    pub unico: bool,
    /// Se lee por turnos: un versículo quien dirige, otro la iglesia.
    pub turnos: bool,
}

/// A quién le toca en una lectura por turnos.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Turno {
    Lector,
    Todos,
}

impl Turno {
    pub fn nombre(self) -> &'static str {
        match self {
            Turno::Lector => t("turno.lector"),
            Turno::Todos => t("turno.todos"),
        }
    }
}

/// Cómo se guarda. Va pegada al nombre, que las versiones de antes no leen:
/// abren el pasaje igual, sin los turnos.
const MARCA_TURNOS: &str = " (por turnos)";

impl Pasaje {
    /// Cómo se lee el pasaje: «Juan 3:16-18», «Salmos 23», «Judas 5». En
    /// español, como va en los archivos.
    pub fn titulo(&self) -> String {
        self.titulo_en(Idioma::Espanol)
    }

    /// Como se muestra junto a una Biblia en ese idioma: «John 3:16-18».
    pub fn titulo_en(&self, idioma: Idioma) -> String {
        let nombre = libros::nombre(self.libro, idioma);
        let vs =
            if self.desde == self.hasta { self.desde.to_string() } else { format!("{}-{}", self.desde, self.hasta) };
        match (self.entero, self.unico) {
            (true, false) => format!("{nombre} {}", self.capitulo),
            (_, true) => format!("{nombre} {vs}"),
            (false, false) => format!("{nombre} {}:{vs}", self.capitulo),
        }
    }

    /// Un renglón de la lista guardada: la cita para leerla y los números para
    /// volver a armarla sin mirar ninguna Biblia (otra versión puede tener
    /// versículos que la Reina-Valera 1909 no).
    pub fn renglon(&self) -> String {
        let Self { libro, capitulo, desde, hasta, entero, .. } = self;
        let marca = if self.turnos { MARCA_TURNOS } else { "" };
        format!("{}{marca}\t{libro} {capitulo} {desde} {hasta} {}", self.titulo(), u8::from(*entero))
    }

    pub fn de_renglon(r: &str) -> Option<Self> {
        let (nombre, numeros) = r.split_once('\t')?;
        let n: Vec<u16> = numeros.split(' ').map(|n| n.parse().ok()).collect::<Option<_>>()?;
        let &[libro, capitulo, desde, hasta, entero] = &n[..] else { return None };
        let libro = usize::from(libro);
        let bien = libro < LIBROS.len() && capitulo > 0 && (1..=hasta).contains(&desde) && entero < 2;
        let unico = bien && crate::libros::un_capitulo(libro);
        bien.then_some(Self {
            libro,
            capitulo,
            desde,
            hasta,
            entero: entero == 1,
            unico,
            turnos: nombre.ends_with(MARCA_TURNOS),
        })
    }

    /// La cita de un versículo del pasaje: «Juan 3:17».
    pub fn cita(&self, vers: u16) -> String {
        self.cita_en(vers, Idioma::Espanol)
    }

    pub fn cita_en(&self, vers: u16, idioma: Idioma) -> String {
        let nombre = libros::nombre(self.libro, idioma);
        if self.unico { format!("{nombre} {vers}") } else { format!("{nombre} {}:{vers}", self.capitulo) }
    }

    /// A quién le toca ese versículo. Empieza quien dirige.
    pub fn turno(&self, vers: u16) -> Option<Turno> {
        let le_toca = self.turnos && self.de_varios() && (self.desde..=self.hasta).contains(&vers);
        le_toca.then(|| if (vers - self.desde).is_multiple_of(2) { Turno::Lector } else { Turno::Todos })
    }

    /// Tiene más de un versículo: se puede leer por turnos.
    pub fn de_varios(&self) -> bool {
        self.desde < self.hasta
    }

    /// Un solo versículo.
    pub fn versiculo(libro: usize, capitulo: u16, vers: u16) -> Self {
        Self {
            libro,
            capitulo,
            desde: vers,
            hasta: vers,
            entero: false,
            unico: crate::libros::un_capitulo(libro),
            turnos: false,
        }
    }
}

/// Lo que se entiende de lo escrito.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lectura {
    Vacia,
    Pasaje(Pasaje),
    /// Más de una lectura válida: el operador elige.
    Opciones(Vec<Pasaje>),
    /// No es una cita: los versículos que dicen algo así, el mejor primero.
    Frases(Vec<Pasaje>),
    /// No se puede proyectar; el texto dice por qué.
    Problema(String),
}

const MAX_OPCIONES: usize = 6;
const RELLENO: [&str; 9] = ["de", "del", "los", "las", "la", "el", "the", "of", "les"];

/// Lee lo escrito: una cita o, si no lo es, palabras del versículo.
pub fn leer(consulta: &str, biblia: &Biblia) -> Lectura {
    let derecha = con_el_numero(consulta);
    let cita = leer_cita(&derecha, biblia);
    // Entre comillas se buscan siempre las palabras: «"amor"».
    let frase = consulta.trim_start().strip_prefix(['"', '«', '“']);
    let Lectura::Problema(_) = cita else {
        return match frase {
            Some(f) => Lectura::Frases(biblia.indice().buscar(biblia, f, MAX_OPCIONES)),
            None => cita,
        };
    };
    if frase.is_none()
        && (consulta.contains(|c: char| c.is_ascii_digit()) || nombra_un_libro(&derecha, biblia.idioma()))
    {
        return cita;
    }
    let hay = biblia.indice().buscar(biblia, frase.unwrap_or(consulta), MAX_OPCIONES);
    if !hay.is_empty() {
        Lectura::Frases(hay)
    } else if consulta.split_whitespace().count() > 1 {
        Lectura::Problema(t("buscar.nada").into())
    } else {
        cita
    }
}

/// Lo escrito es un libro, o el comienzo de uno: falta el capítulo. Un libro
/// que solo se parece no cuenta («amor» no es Amós). En una Biblia en español,
/// uno en otro idioma tampoco: «nombres» es Números en francés.
fn nombra_un_libro(consulta: &str, idioma: Idioma) -> bool {
    let afuera = idioma != Idioma::Espanol;
    let norm = libros::normalizar(consulta);
    let (o, resto) = ordinal(norm.trim());
    let palabras: Vec<&str> = resto.split(|c: char| !c.is_alphanumeric()).filter(|p| !p.is_empty()).collect();
    let prefijo = o.map(|o| o.to_string()).unwrap_or_default();
    let clave = format!("{prefijo}{}", palabras.concat());
    let sin = prefijo.clone() + &palabras.iter().filter(|p| !RELLENO.contains(p)).copied().collect::<String>();
    clave.is_empty()
        || !resolver_seguro(&clave, o.is_some()).is_empty()
        || (sin.len() >= 5 && libros::exacto_en_espanol(&sin).is_some())
        || (afuera && [&clave, &sin].iter().any(|c| !resolver_de_afuera(c).is_empty()))
}

/// Las citas que hay en un texto cualquiera (el bosquejo de un sermón), en
/// orden y sin repetir las seguidas. Una cita ambigua no entra.
pub fn citas_en(texto: &str, biblia: &Biblia) -> Vec<Pasaje> {
    leer_texto(texto, biblia).0
}

/// Las citas de un texto y, aparte, lo que parecía una y no se pudo leer
/// entera: el que lo pegó tiene que saber qué falta.
pub fn leer_texto(texto: &str, biblia: &Biblia) -> (Vec<Pasaje>, Vec<String>) {
    let mut hay: Vec<Pasaje> = Vec::new();
    let mut dudas = Vec::new();
    let texto = sin_numeracion(&texto.replace(['«', '»', '"', '“', '”'], " "));
    for renglon in texto.split(['\n', '\r', '•', '(', ')', '[', ']', '|', '\t']) {
        let renglon = con_el_numero(&separar_citas(&separar_signos(renglon))).replace(';', " ; ");
        let renglon = separar_versiculos(&juntar_versiculo(&renglon));
        // «Juan 3:16; 4:24»: la segunda es del mismo libro.
        let (mut libro, mut antes) = (None, "");
        for tramo in renglon.split(';') {
            // Un renglón que es solo una cita se lee como en el buscador.
            let entero = tramo.trim().trim_start_matches(['-', '*', '–']).trim().trim_end_matches('.');
            let ps: Vec<&str> = entero.split_whitespace().collect();
            let leido = match leer_cita(entero, biblia) {
                Lectura::Pasaje(p) if numero_dudoso(&ps).is_none() => vec![Hallazgo::Cita(p)],
                // «Isaías 53;5»: no se sabe si es un versículo u otro capítulo.
                _ if libro.is_some()
                    && ps.iter().all(|p| {
                        es_y(p) || es_versiculo(&libros::normalizar(sin_punto(p))) || es_rango(sin_punto(p))
                    })
                    && !entero.is_empty() =>
                {
                    vec![Hallazgo::Duda(format!("{antes}; {entero}"))]
                }
                _ => citas_del_tramo(tramo, libro, biblia),
            };
            antes = entero;
            for x in leido {
                match x {
                    Hallazgo::Cita(p) => {
                        libro = Some(p.libro);
                        if hay.last() != Some(&p) {
                            hay.push(p);
                        }
                    }
                    Hallazgo::Duda(d) => dudas.push(d),
                }
            }
        }
    }
    (hay, dudas)
}

/// Saca los números de una lista («1. Juan 3:16», «2) Mateo 5:3», «II. Juan
/// 1:1»): si quedaran, serían 1 Juan. Es una lista cuando hay dos o más y van
/// subiendo.
pub(crate) fn sin_numeracion(texto: &str) -> String {
    let romano = |s: &str| ROMANOS.iter().position(|r| s.eq_ignore_ascii_case(r)).map(|n| n as u32 + 1);
    sin_la_lista(&sin_la_lista(texto, char::is_ascii_digit, |s| s.parse().ok()), char::is_ascii_alphabetic, romano)
}

/// Los días, y los meses de afuera que se parecen a un libro.
const DIAS: [&str; 9] = ["lunes", "martes", "miercoles", "jueves", "viernes", "sabado", "domingo", "march", "juin"];

const ROMANOS: [&str; 12] = ["i", "ii", "iii", "iv", "v", "vi", "vii", "viii", "ix", "x", "xi", "xii"];

fn sin_la_lista(texto: &str, cifra: fn(&char) -> bool, numero: impl Fn(&str) -> Option<u32>) -> String {
    let item = |r: &'_ str| -> Option<(u32, usize)> {
        let x = r.trim_start_matches(|c: char| c.is_whitespace() || matches!(c, '-' | '*' | '•' | '–'));
        let resto = x.trim_start_matches(|c: char| cifra(&c));
        let n = numero(&x[..x.len() - resto.len()])?;
        let signo = resto.trim_start_matches(' ');
        let signo = if signo.starts_with(['-', '–', ')']) { signo } else { resto };
        let sigue = signo.trim_start_matches(['.', ')', '-', '–', 'º', '°']);
        // «1.ª Juan» y «2.da Pedro»: la marca sigue después del punto.
        let marca = &sigue[..sigue.find(|c: char| !c.is_alphabetic()).unwrap_or(sigue.len())];
        let tras = sigue[marca.len()..].trim_start_matches('.');
        let es_marca =
            signo.starts_with('.') && libros::de_ordinal(&format!("{n}{}", libros::normalizar(marca))).is_some();
        let sigue = if es_marca && lleva_numero(n, tras) { tras } else { sigue };
        // «8.28» y «4555-1234» no numeran nada.
        let numera = sigue.len() < signo.len() && !sigue.starts_with(|c: char| c.is_ascii_digit());
        (numera && !sigue.trim().is_empty()).then(|| (n, r.len() - sigue.len()))
    };
    let items = || texto.split('\n').filter_map(|r| item(r).map(|(n, desde)| (n, r.split_at(desde))));
    // «1º Juan 4:8» y «2º Pedro 1:3»: los números son de los libros. Con «1.» no
    // se sabe; con «I.», hace falta uno que no sea Juan.
    let (mut del_libro, mut otro) = (true, false);
    for (n, (signo, resto)) in items() {
        let signo = signo.trim_start_matches(|c: char| !c.is_ascii_alphanumeric());
        let marca = signo.trim_start_matches(|c| cifra(&c)).contains(|c: char| c.is_alphabetic() || c == '°')
            && !signo.contains([')', '-', '–']);
        let romano = signo.ends_with('.') && !signo.contains(|c: char| c.is_ascii_digit());
        del_libro &= (marca || romano) && lleva_numero(n, resto);
        otro |= marca || !es_juan(resto.split_whitespace().next().unwrap_or_default());
    }
    if del_libro && otro {
        return texto.to_owned();
    }
    let numeros: Vec<u32> = items().map(|(n, _)| n).collect();
    // Puede haber una lista por sección.
    let es_lista = !numeros.is_empty() && numeros.chunk_by(|a, b| a < b).all(|lista| lista.len() > 1);
    let sin = |r| item(r).filter(|_| es_lista).map_or(r, |(_, desde)| r[desde..].trim_start());
    texto.split('\n').map(sin).collect::<Vec<_>>().join("\n")
}

/// Un renglón que empieza con un libro que tiene ese número.
fn lleva_numero(n: u32, renglon: &str) -> bool {
    let ps = renglon.split_whitespace().skip_while(|p| libros::va_entre(sin_punto(&libros::normalizar(p))));
    matches!(con_numero(n, ps), Some((_, true)))
}

/// El libro con ese número que se nombra primero en `ps`, y si la cita puede
/// ser: «Juan 3:16» no es de 2 Juan, que es de un capítulo.
fn con_numero<'a>(n: u32, mut ps: impl Iterator<Item = &'a str>) -> Option<(usize, bool)> {
    let p = ps.next().filter(|_| (1..=3).contains(&n))?;
    let (libro, pegado) = p.split_at(p.find(|c: char| c.is_ascii_digit()).unwrap_or(p.len()));
    let l = numerado(n as usize, libro)?;
    let cita = if pegado.is_empty() { ps.next().unwrap_or_default() } else { pegado };
    let puede = cita.split_once([':', '.']).is_none_or(|(c, v)| c == "1" || v.is_empty());
    Some((l, puede || !libros::un_capitulo(l)))
}

/// El 1, 2 o 3 de `ps[i]` es del libro que sigue: «Salmo 23, 1 Corintios 13:4»
/// o «1Juan 4:8». Lo mira todo el que toma un número suelto.
fn es_de_otro(ps: &[&str], i: usize) -> Option<(usize, bool)> {
    let p = ps.get(i)?;
    let n = p.chars().next()?.to_digit(10)?;
    let pegado = p[1..].trim_start_matches('.');
    con_numero(n, Some(pegado).filter(|p| !p.is_empty()).into_iter().chain(ps[i + 1..].iter().copied()))
}

/// Lo mismo en un texto como se escribió, con su cita: «1 San Juan 4:8». Dice
/// qué libro es y dónde termina la cita.
pub(crate) fn libro_con_su_numero(ps: &[&str], i: usize) -> Option<(usize, usize)> {
    let n = ps.get(i)?.trim_end_matches('.');
    let cerrado = |p: &&str| p.starts_with(['(', '[']);
    let entre = ps[i + 1..].iter().take_while(|p| libros::va_entre(sin_punto(&libros::normalizar(p)))).count();
    let libro = i + 1 + entre;
    let cifra = |p: &&str| p.contains(|c: char| c.is_ascii_digit());
    let fin = (libro..ps.len().min(libro + 3))
        .find(|&j| cifra(&ps[j]) || j > libro && !es_capitulo(sin_punto(&libros::normalizar(ps[j]))))
        .filter(|&j| cifra(&ps[j]))?;
    // «Himno 1 (Juan 4:8)» y «himno 1 p. 5», la página, no son de un libro.
    let pagina = libros::clave(ps[libro]).len() == 1 && es_numero(sin_punto(ps[fin]));
    if pagina || ps[i + 1..=fin].iter().any(cerrado) {
        return None;
    }
    let n = n.parse().ok().filter(|_| es_numero(n))?;
    con_numero(n, ps[libro..].iter().copied()).filter(|(_, puede)| *puede).map(|(l, _)| (l, fin + 1))
}

/// El libro con ese número que se llama así o empieza así: con 1, «Cor.» es
/// 1 Corintios y «Mateo» no es ninguno.
fn numerado(n: usize, p: &str) -> Option<usize> {
    let p = libros::clave(p);
    let clave = format!("{n}{p}");
    let hay = match resolver_seguro(&clave, true) {
        h if h.is_empty() => resolver_de_afuera(&clave),
        h => h,
    };
    hay.first().copied().filter(|_| !p.is_empty() && !p.starts_with(|c: char| c.is_ascii_digit()))
}

/// «Juan» y también «Pedro», al que le falta el número.
fn es_libro(p: &str) -> bool {
    let p = libros::clave(p);
    libros::exacto(&p).or_else(|| libros::exacto(&format!("1{p}"))).is_some()
}

/// Juan es el único libro que está con número y sin número: leído mal, es otro
/// libro y no se nota.
fn es_juan(p: &str) -> bool {
    let p = libros::normalizar(p);
    let nombre = &p[..p.find(|c: char| c.is_ascii_digit()).unwrap_or(p.len())];
    libros::exacto(&libros::clave(nombre)) == Some(JUAN)
}

/// El número del libro, escrito de cualquier forma, queda como «1»: «1.ª Juan»,
/// «1ra.Cor», «2º Libro de los Reyes», «Primera carta del apóstol San Juan».
fn con_el_numero(texto: &str) -> String {
    let ps: Vec<&str> = texto.split_whitespace().collect();
    let mut hecho: Vec<String> = Vec::new();
    let (mut i, mut hubo) = (0, false);
    while let Some(p) = ps.get(i) {
        match numero_del_libro(&ps, i) {
            Some((n, pegado, largo)) => {
                hecho.push(n.to_string());
                hecho.extend(Some(pegado).filter(|p| !p.is_empty()));
                (i, hubo) = (i + largo, true);
            }
            None => {
                hecho.push((*p).to_owned());
                i += 1;
            }
        }
    }
    if hubo { hecho.join(" ") } else { texto.to_owned() }
}

/// «1ᵃ» es «1a».
fn sin_subir(c: char) -> char {
    match c {
        'ᵃ' => 'a',
        'ᵉ' => 'e',
        'ᵒ' => 'o',
        'ʳ' => 'r',
        otra => otra,
    }
}

/// El número que empieza en `ps[i]`, el libro si va pegado, y cuántas palabras
/// se reemplazan. `None` si no es el de un libro, o si ya está como tiene que ir.
fn numero_del_libro(ps: &[&str], i: usize) -> Option<(usize, String, usize)> {
    // Después de estas, el número puede ser de ellas: «Sábado 1º Juan 3:16».
    const CUENTAN: [&str; 10] =
        ["el", "dia", "semana", "tema", "leccion", "parte", "punto", "capitulo", "cap", "salmo"];
    let plana = |p: &str| libros::normalizar(p).chars().map(sin_subir).collect::<String>();
    let p = plana(ps[i]);
    // «1ªJuan» y «1ra.Juan», pegados; en «1.ª» y «1.ra» el punto es de la marca.
    let corte = match p.find(['ª', 'º', '°']) {
        Some(c) => c + 2,
        None if libros::de_ordinal(&p.replace('.', "")).is_some() => p.len(),
        None => p.rfind('.').map_or(p.len(), |c| c + 1),
    };
    let (marca, pegado) = p.split_at(corte);
    let pegado = pegado.trim_start_matches('.');
    let (marca, pegado) = if pegado.starts_with(char::is_alphabetic) { (marca, pegado) } else { (&*p, "") };
    let junta = marca.replace('.', "");
    let solo = matches!(&*p, "1" | "2" | "3");
    // «I» y «Iª».
    let romano = ROMANOS[..3].iter().position(|r| *r == junta.trim_end_matches(['ª', 'º', '°'])).map(|n| n + 1);
    let antes = i.checked_sub(1).map(|a| libros::clave(ps[a])).unwrap_or_default();
    let mut j = i + 1;
    let n = match libros::de_ordinal(&junta).or(romano) {
        Some(n) => n,
        None if solo => {
            // «1 ª» y «1 ra».
            let suelta = ps.get(j).map(|m| p.clone() + &plana(m).replace('.', ""));
            // «De Mateo 1 a Juan 3»: ese 1 es de Mateo.
            let es_marca = suelta.is_some_and(|m| m.len() > 2 && libros::de_ordinal(&m).is_some());
            if es_marca && !(i > 0 && es_libro(ps[i - 1])) {
                j += 1;
            }
            p.parse().ok()?
        }
        None => return None,
    };
    let con_marca = !solo || j > i + 1;
    let cuenta = CUENTAN.contains(&antes.as_str()) || DIAS.contains(&antes.as_str());
    if !pegado.is_empty() {
        let libro = &pegado[..pegado.find(|c: char| c.is_ascii_digit()).unwrap_or(pegado.len())];
        return numerado(n, libro).filter(|_| !(cuenta && es_juan(libro))).map(|_| (n, pegado.to_owned(), 1));
    }
    let entre = ps[j..].iter().take(9).take_while(|p| libros::va_entre(libros::normalizar(p).trim_end_matches('.')));
    // «1ª S. Juan» es San Juan; «1ª S. 16:7», Samuel.
    let (entre, nombre) = (0..=entre.count()).rev().find_map(|e| {
        let libro = ps.get(j + e)?;
        let nombre = &libro[..libro.find(|c: char| c.is_ascii_digit()).unwrap_or(libro.len())];
        numerado(n, nombre).map(|_| (e, nombre))
    })?;
    let es_juan = es_juan(nombre);
    let es_otra_cosa = if con_marca {
        // «I. Juan 3:16» puede ser el punto I.
        es_juan && (cuenta && p.starts_with(|c: char| c.is_ascii_digit()) || romano.is_some() && p.ends_with('.'))
    } else {
        // «1 Juan» ya está; «Salmo 2 San Juan 3:16» son dos citas, y también
        // «Oseas 3:2 y 3 San Juan 2», que sube.
        entre == 0 || cuenta || sube(ps, i) || matches!(ps[j], "a" | "al") || i > 0 && es_libro(ps[i - 1])
    };
    (!es_otra_cosa).then(|| (n, String::new(), j + entre - i))
}

/// El número de `ps[i]` puede seguir al de antes: «3:2 y 3», «3:1 al 3».
fn sube(ps: &[&str], i: usize) -> bool {
    i > 1 && (es_y(ps[i - 1]) || es_hasta(ps[i - 1])) && {
        let ultimo = sin_punto(ps[i - 2]).rsplit(|c: char| !c.is_ascii_digit()).next().unwrap_or_default();
        let este = ps.get(i).map_or("", |p| sin_punto(p));
        es_numero(ultimo) && es_numero(este) && num(ultimo) < num(este)
    }
}

/// Un número que podría ser el de 1, 2 o 3 Juan y no se sabe: «1* Juan 4:8»,
/// «I. Juan 4:8». Leerlo como Juan proyectaría otro libro. Cuántas palabras hay
/// hasta la cita.
fn numero_dudoso(ps: &[&str]) -> Option<usize> {
    let p = libros::normalizar(ps.first()?);
    let entre = |desde: usize| {
        let va = |p: &&&str| matches!(libros::normalizar(p).as_str(), "de" | "san" | "s.");
        desde + ps.iter().skip(desde).take_while(va).count()
    };
    // «El 1 San Juan 4:8» y «Sábado 1 San Juan 4:8» pueden ser un día.
    let dia = || DIAS.contains(&sin_punto(&p)) && ps.get(2).is_some_and(|s| !s.eq_ignore_ascii_case("de"));
    if (p == "el" || dia()) && ps.get(1).is_some_and(|n| matches!(*n, "1" | "2" | "3")) {
        return Some(entre(2)).filter(|&n| n > 2 && ps.get(n).is_some_and(|l| es_juan(l)));
    }
    let marca = p.strip_prefix(['1', '2', '3']).unwrap_or_default();
    let raro = !matches!(marca, "" | ".") && !marca.contains(|c: char| c.is_ascii_digit());
    let romano = p.strip_suffix('.').is_some_and(|r| ROMANOS[..3].contains(&r));
    // «l Juan», con una ele por I, «¹ Juan» y «Uno de Juan».
    let parecido = ["l", "ll", "lll", "¹", "²", "³", "１", "２", "３", "ⅰ", "ⅱ", "ⅲ", "uno", "one"]
        .contains(&p.trim_end_matches('.'))
        || ps[0].starts_with('I') && matches!(p.trim_matches(['i', '.']), "a" | "ra" | "era" | "da");
    // «1.Juan», pegado.
    if marca.strip_prefix('.').is_some_and(es_juan) {
        return Some(0);
    }
    let n = entre(1);
    ((raro || romano || parecido) && ps.get(n).is_some_and(|l| es_juan(l))).then_some(n)
}

/// Como `numero_dudoso`, con lo de antes de `ps[i]`: «Éxodo 20, v. 1 Juan 5:3»
/// es el versículo 1 o es 1 Juan, y «Salmo 1:1-2 Juan 5», Juan o 2 Juan.
fn versiculo_o_carta(ps: &[&str], i: usize) -> Option<usize> {
    let antes = ps[i.checked_sub(1)?];
    if es_de_versiculo(ps[i]) && es_numero(sin_punto(antes)) {
        return es_de_otro(ps, i + 1).filter(|_| ps.get(i + 2).is_some_and(|p| es_juan(p))).map(|_| 2);
    }
    // «1:1,3» ya quedó como «1:1 1:3».
    let (resto, n) = antes.split_at(antes.trim_end_matches(|c: char| c.is_ascii_digit()).len());
    let con_coma = || i > 1 && ps[i - 2].starts_with(resto) && con_versiculo(ps[i - 2]);
    let ultimo = resto.ends_with(['-', '–', '—', ',']) || resto.ends_with(':') && con_coma();
    let entre = ps[i..].iter().take_while(|p| matches!(&*libros::normalizar(p), "san" | "s.")).count();
    let siguen = &ps[i + entre..];
    (ultimo
        && siguen.first().is_some_and(|p| es_juan(p))
        && matches!(con_numero(num(n), siguen.iter().copied()), Some((_, true))))
    .then_some(entre)
}

/// «1», «1ª», «I» o «Primera», al comienzo de un libro que lleva número.
pub(crate) fn empieza_con_el_numero(p: &str, siguen: &[&str]) -> bool {
    let ps: Vec<&str> = std::iter::once(p).chain(siguen.iter().take(12).copied()).collect();
    let ya_esta = || {
        let n = p.chars().next()?.to_digit(10)?;
        let pegado = p[1..].trim_start_matches('.');
        let libro = if pegado.is_empty() { siguen.first()? } else { pegado };
        let libro = &libro[..libro.find(|c: char| c.is_ascii_digit()).unwrap_or(libro.len())];
        (1..=3).contains(&n).then(|| numerado(n as usize, libro)).flatten()
    };
    numero_del_libro(&ps, 0).is_some() || ya_esta().is_some()
}

/// Con espacios, el número de un libro pegado a otra cosa: «Lectura:1ª Juan
/// 4:8», «Juan 3:16,1 Juan 4:8» y «*1 Juan 4:8*», la negrita de WhatsApp. Sin
/// eso, el número se perdía y quedaba Juan.
fn separar_signos(renglon: &str) -> String {
    let cifra = |c: char| c.is_ascii_digit();
    let ps: Vec<&str> = renglon.split_whitespace().collect();
    let mut hecho: Vec<String> = Vec::new();
    for (i, p) in ps.iter().enumerate() {
        // «Juan 3,» o «Juan 3:16 y 17,»: el número de antes es de una cita.
        let de_una_cita = i.checked_sub(1).is_some_and(|a| {
            // «Mateo 24/Marcos 13/Lucas 21».
            let ultima = ps[a].rsplit(['/', '-', '–', '—']).next().unwrap_or_default();
            ps[a].ends_with(':') && i > 1 && es_libro(ps[a - 1]) && es_numero(sin_punto(ps[a]))
                || ps[a] == ":"
                || es_versiculo(&libros::normalizar(sin_punto(ps[a])))
                || es_libro(ultima)
                || es_y(ps[a])
                || es_hasta(ps[a])
        });
        let mut signos = p.char_indices().rev().filter(|(_, c)| !c.is_alphanumeric());
        let corte = signos.find(|&(c, signo)| {
            let (antes, resto) = (&p[..c], &p[c + signo.len_utf8()..]);
            let solo = sin_punto(resto);
            let vale = if !antes.ends_with(cifra) {
                let antes = libros::normalizar(antes);
                signo != '#' && !es_versiculo(&antes) && !es_capitulo(&antes)
            } else if !es_numero(solo) {
                signo != ':'
            } else {
                // «Salmo 23:1-3 Juan 3:16» son versículos: suben. «Domingo 12/1
                // Juan 3:16» es una fecha.
                let sube = antes.rsplit(|c| !cifra(c)).next().is_some_and(|u| num(u) < num(solo));
                match signo {
                    ':' => false,
                    '.' => antes.contains(':'),
                    ',' | '-' | '–' | '—' if sube => false,
                    _ => antes.contains([':', '.']) || de_una_cita,
                }
            };
            // «Lectura:Mt 1» y «Mateo 24/Marcos 13».
            let libro = || {
                (signo == ':' || de_una_cita && antes.ends_with(cifra))
                    && resto.starts_with(char::is_alphabetic)
                    && (libros::exacto(&libros::clave(resto)).is_some()
                        || matches!(resto, "San" | "S.") && ps.get(i + 1).is_some_and(|l| es_libro(l)))
            };
            // «Juan 3-El nuevo nacimiento».
            let titulo = || {
                matches!(signo, '-' | '–' | '—')
                    && (de_una_cita && antes.ends_with(cifra) || con_versiculo(antes))
                    && resto.starts_with(char::is_uppercase)
                    && resto.chars().count() > 1
            };
            vale && (libro() || titulo() || empieza_con_el_numero(resto, &ps[i + 1..]))
        });
        let mut resto = *p;
        // «Juan 3- El nuevo nacimiento».
        let sin_guion = p.trim_end_matches(['-', '–', '—']);
        if sin_guion.len() < p.len()
            && (de_una_cita && es_numero(sin_guion) || con_versiculo(sin_guion))
            && ps.get(i + 1).is_some_and(|s| {
                s.starts_with(char::is_alphabetic) && !es_hasta(s)
                    || es_numero(sin_guion) && empieza_con_el_numero(s, &ps[i + 2..])
            })
        {
            hecho.push(format!("{sin_guion},"));
            continue;
        }
        if let Some((c, signo)) = corte {
            let antes = p[..c].trim_end_matches(['-', '–', '—']);
            hecho.push(format!("{antes}{}", if antes.ends_with(cifra) { ',' } else { signo }));
            resto = &p[c + signo.len_utf8()..];
        }
        // «4:8*», pero no «1* Juan», que no se sabe qué es.
        let limpio = resto.replace(['*', '_', '~'], "");
        let cita = resto.starts_with(cifra) && (de_una_cita || resto.contains([':', '.']));
        let del_que_sigue = || empieza_con_el_numero(sin_punto(&limpio), &ps[i + 1..]);
        hecho.push(if cita && limpio != resto && !del_que_sigue() { limpio } else { resto.to_owned() });
    }
    hecho.join(" ")
}

/// Con espacios, el guion de un rango: «Mateo 24:36- 25:13».
fn separar_citas(renglon: &str) -> String {
    let guion = |c: char| matches!(c, '-' | '–' | '—');
    let cifra = |c: char| c.is_ascii_digit();
    let ps: Vec<&str> = renglon.split_whitespace().collect();
    let mut hecho: Vec<String> = Vec::new();
    for (i, p) in ps.iter().enumerate() {
        let sigue = ps.get(i + 1).copied().unwrap_or_default();
        let con_numero = |p: &str| p.ends_with(cifra) && p.contains([':', '.']);
        let sin = p.trim_end_matches(guion);
        let suelto = p.trim_start_matches(guion);
        if sin.len() < p.len() && con_numero(sin) && sigue.starts_with(cifra) {
            hecho.extend([sin.to_owned(), "-".to_owned()]);
        } else if suelto.len() < p.len() && suelto.starts_with(cifra) && hecho.last().is_some_and(|h| con_numero(h)) {
            hecho.extend(["-".to_owned(), suelto.to_owned()]);
        } else {
            hecho.push((*p).to_owned());
        }
    }
    hecho.join(" ")
}

/// «Juan capítulo 3, versículos 16 al 18» y «Juan 3 vv. 16-18» se leen como
/// «Juan 3:16 al 18» y «Juan 3:16-18».
fn juntar_versiculo(renglon: &str) -> String {
    let empieza_con_numero = |p: &str| p.starts_with(|c: char| c.is_ascii_digit());
    let ps: Vec<&str> = renglon.split_whitespace().collect();
    let mut hecho: Vec<String> = Vec::new();
    let mut i = 0;
    while i < ps.len() {
        let sigue = ps.get(i + 1).filter(|p| empieza_con_numero(p));
        let este = libros::normalizar(ps[i].trim_end_matches(['.', ':']));
        let capitulo = hecho.len() > 1 && hecho.last().is_some_and(|c| es_numero(sin_punto(c)));
        match capitulo.then(|| versiculo_en(&ps, i, &hecho)).flatten() {
            Some((v, largo)) => {
                let c = hecho.pop().unwrap_or_default();
                hecho.push(format!("{}:{v}", sin_punto(&c)));
                i += largo;
            }
            None => {
                if !(sigue.is_some() && !hecho.is_empty() && es_capitulo(&este)) {
                    hecho.push(ps[i].to_owned());
                }
                i += 1;
            }
        }
    }
    hecho.join(" ")
}

/// El versículo que empieza en `ps[i]`, después de un capítulo, y cuántas
/// palabras ocupa: «v. 16», «: 16», «versículos del 1 al 3».
fn versiculo_en(ps: &[&str], i: usize, antes: &[String]) -> Option<(String, usize)> {
    let empieza_con_numero = |p: &str| p.starts_with(|c: char| c.is_ascii_digit());
    let [.., antes, capitulo] = antes else { return None };
    // «3: 16», «3 :16» y «3 : 16», de un libro o de la cita de antes.
    if capitulo.ends_with(':') || ps[i].starts_with(':') {
        let j = i + usize::from(ps[i] == ":");
        let v = ps.get(j)?.trim_start_matches(':');
        let de_una_cita = es_libro(antes) || i > 2 && con_versiculo(sin_punto(antes)) || es_y(antes) || es_hasta(antes);
        let otra = es_de_otro(ps, j).is_some() || cuenta_otra_cosa(ps.get(j + 1));
        return (de_una_cita && empieza_con_numero(v) && !con_versiculo(v) && !otra).then(|| (v.to_owned(), j + 1 - i));
    }
    // «v.16» y «vv16-18», pegados.
    let este = libros::normalizar(ps[i].trim_end_matches('.'));
    let pegado = este.trim_start_matches('v').trim_start_matches('.');
    if este.starts_with('v') && empieza_con_numero(pegado) {
        return Some((pegado.to_owned(), 1));
    }
    let salta = |i: usize| {
        let va = |p: &&&str| matches!(&*libros::normalizar(p), "de" | "del" | "desde" | "el" | "los" | "las");
        i + ps.iter().skip(i).take(2).take_while(va).count()
    };
    let palabra = salta(i);
    let dice = ps.get(palabra).is_some_and(|p| es_de_versiculo(p) || palabra == i && p.eq_ignore_ascii_case("ver"));
    let j = if dice { salta(palabra + 1) } else { palabra };
    let v = ps.get(j).filter(|v| empieza_con_numero(v) && j > i)?;
    // «Ver 1 Juan 5:3» es otra cita. «V. 2 Juan 3:16» es el versículo: 2 Juan
    // tiene un capítulo. También «v. 1 Juan lee».
    let seguro = ps[palabra].eq_ignore_ascii_case("ver") || v.contains(char::is_alphabetic);
    if seguro && es_de_otro(ps, j).is_some() || libro_con_su_numero(ps, j).is_some() {
        return None;
    }
    // «Salmo 23 del 1 al 6 de enero» y «de 1 a 3 pm» son otra cosa.
    let otra = |h: usize| {
        !dice && (cuenta_otra_cosa(ps.get(h + 1)) || ps.get(h + 1).is_some_and(|p| p.eq_ignore_ascii_case("de")))
    };
    // «Del 1 al 3» y «desde el 1 hasta el 3».
    let hasta = ps.get(j + 1).filter(|a| es_hasta(a)).map(|_| salta(j + 2));
    let hasta = hasta
        .filter(|&h| es_numero(v) && ps.get(h).is_some_and(|b| es_numero(sin_punto(b))) && es_de_otro(ps, h).is_none());
    match hasta {
        Some(h) if !otra(h) => Some((format!("{v}-{}", ps[h]), h + 1 - i)),
        _ => (dice || v.contains('-') && es_rango(v) && !otra(j)).then(|| ((*v).to_owned(), j + 1 - i)),
    }
}

/// «V.», «versículo» y «ver.», que no es «ver».
fn es_de_versiculo(p: &str) -> bool {
    !p.eq_ignore_ascii_case("ver") && es_versiculo(&libros::normalizar(sin_punto(p)))
}

fn es_capitulo(p: &str) -> bool {
    matches!(p, "capitulo" | "capitulos" | "cap" | "caps" | "chapter" | "chapters" | "chapitre" | "chapitres")
}

fn es_versiculo(p: &str) -> bool {
    const ASI: [&str; 13] = [
        "v",
        "vv",
        "vs",
        "ver",
        "vers",
        "versiculo",
        "versiculos",
        "verso",
        "versos",
        "verse",
        "verses",
        "verset",
        "versets",
    ];
    ASI.contains(&p)
}

fn sin_punto(p: &str) -> &str {
    p.trim_end_matches(['.', ',', ':'])
}

/// «y», en los tres idiomas.
fn es_y(p: &str) -> bool {
    ["y", "and", "et", "&"].iter().any(|y| p.eq_ignore_ascii_case(y))
}

/// Lo que va entre las puntas de un rango.
fn es_hasta(p: &str) -> bool {
    matches!(&*libros::normalizar(p), "-" | "–" | "—" | "al" | "a" | "hasta" | "to" | "through")
}

fn es_numero(p: &str) -> bool {
    !p.is_empty() && p.chars().all(|c| c.is_ascii_digit())
}

/// «31» o «31-32».
fn es_rango(p: &str) -> bool {
    p.split(['-', '–']).all(es_numero)
}

/// Lo escrito puede ser la abreviatura de un libro: «Filip», «Apcl». Sirve para
/// distinguir una cita que no se entendió de «Culto 10:30».
fn puede_abreviar_un_libro(p: &str) -> bool {
    let p = libros::clave(p);
    let abrevia = |nombre: &str| nombre.starts_with(&p[..1]) && faltan_letras(&p, nombre);
    p.is_ascii()
        && p.len() > 2
        && !matches!(p.as_str(), "las" | "los")
        && (0..LIBROS.len()).any(|l| {
            let nombres = libros::nombres_de_afuera(l).iter().map(String::as_str).chain([libros::clave_de(l)]);
            nombres.into_iter().any(|n| abrevia(n.trim_start_matches(|c: char| c.is_ascii_digit())))
        })
}

/// `corto` es `largo` con letras de menos.
fn faltan_letras(corto: &str, largo: &str) -> bool {
    let mut letras = largo.chars();
    corto.chars().all(|c| letras.any(|l| l == c))
}

/// «am», «p.m.» u «hs», con un número pegado o sin él.
fn es_am(p: &str) -> bool {
    let letras = p.chars().filter(|c| c.is_alphabetic()).collect::<String>().to_lowercase();
    matches!(letras.as_str(), "am" | "pm" | "h" | "hs" | "hrs" | "hora" | "horas")
}

/// «5 minutos», «7 pm» y «3 de enero» no son versículos.
fn cuenta_otra_cosa(sigue: Option<&&str>) -> bool {
    const COSAS: [&str; 11] =
        ["min", "mins", "minuto", "minutos", "personas", "puntos", "veces", "ano", "anos", "lectores", "estrofas"];
    sigue.is_some_and(|p| {
        let plana = libros::normalizar(p);
        let plana = plana.trim_end_matches(|c: char| !c.is_alphanumeric());
        es_am(p) || COSAS.contains(&plana) || crate::semana::es_mes(plana)
    })
}

/// «10:30» al lado de esa palabra, y antes de `sigue`, es una hora.
fn es_hora(palabra: &str, numero: &str, sigue: Option<&&str>) -> bool {
    let (h, resto) = numero.split_once([':', '.']).unwrap_or_default();
    let m = &resto[..resto.find(|c: char| !c.is_ascii_digit()).unwrap_or(resto.len())];
    let puede = num(h) < 24 && m.len() == 2 && num(m) < 60;
    let en_punto =
        num(m).is_multiple_of(5) && palabra.chars().all(char::is_alphabetic) && !puede_abreviar_un_libro(palabra);
    puede
        && (en_punto
            || matches!(libros::clave(palabra).as_str(), "a" | "la" | "las")
            || es_am(resto)
            || sigue.is_some_and(|p| es_am(p)))
}

/// «8:28,31-33», todo junto, son dos citas del mismo capítulo: «8:28 8:31-33».
fn separar_versiculos(texto: &str) -> String {
    let numeros = |x: &str| !x.is_empty() && x.chars().all(|c| c.is_ascii_digit() || matches!(c, '-' | '–'));
    let una = |p: &str| -> Option<String> {
        let limpia = p.trim_end_matches(['.', ',', ';']);
        let (cap, versiculos) = limpia.split_once([':', '.'])?;
        let sueltos: Vec<&str> = versiculos.split(',').collect();
        if sueltos.len() < 2 || !cap.chars().all(|c| c.is_ascii_digit()) || !sueltos.iter().all(|x| numeros(x)) {
            return None;
        }
        let citas: Vec<String> = sueltos.iter().map(|v| format!("{cap}:{v}")).collect();
        Some(citas.join(" ") + &p[limpia.len()..])
    };
    texto.split_inclusive(char::is_whitespace).fold(String::new(), |hecho, x| {
        let p = x.trim_end();
        hecho + una(p).as_deref().unwrap_or(p) + &x[p.len()..]
    })
}

enum Hallazgo {
    Cita(Pasaje),
    Duda(String),
}

const SALMOS: usize = 18;
const JUAN: usize = 42;

/// «3:16», «8.28» y «13:4-7».
fn con_versiculo(n: &str) -> bool {
    let (cap, resto) = n.split_once([':', '.']).unwrap_or_default();
    es_numero(cap) && resto.starts_with(|c: char| c.is_ascii_digit())
}

/// «Éxodo 20 y Deuteronomio 5», «Éxodo 20 e Isaías 53» o «Éxodo 20 y el Salmo
/// 23»: en `ps[i]`, o después de lo que une, hay otro libro con su número.
fn sigue_otro_libro(ps: &[&str], i: usize) -> bool {
    let une = |p: &&&str| {
        const UNEN: [&str; 15] =
            ["e", "con", "tambien", "luego", "ver", "el", "la", "los", "las", "san", "/", "-", "–", "—", "+"];
        es_y(p) || UNEN.contains(&&*libros::normalizar(p))
    };
    let i = i + ps.iter().skip(i).take(4).take_while(une).count();
    (1..=4).any(|n| {
        ps.get(i + n).is_some_and(|p| p.starts_with(|c: char| c.is_ascii_digit()))
            && libros::exacto(&libros::clave(&ps[i..i + n].join(" "))).is_some()
    })
}

/// «Juan 3 - El nuevo nacimiento»: el guion termina la cita.
fn sigue_un_titulo(ps: &[&str], i: usize) -> bool {
    ps.get(i..i + 2).is_some_and(|x| matches!(x[0], "-" | "–" | "—") && x[1].starts_with(char::is_alphabetic))
}

fn citas_del_tramo(tramo: &str, libro: Option<usize>, biblia: &Biblia) -> Vec<Hallazgo> {
    let ps: Vec<&str> = tramo.split_whitespace().collect();
    let nombra_un_libro = |p: &str| nombra_un_libro(p, Idioma::Espanol) || nombra_un_libro(p, Idioma::Ingles);
    let leer = |texto: &str| match leer_cita(texto, biblia) {
        Lectura::Pasaje(p) => Some(p),
        _ => None,
    };
    let mut hay = Vec::new();
    // El libro de la cita anterior, mientras no haya otra palabra en el medio.
    let mut anterior = libro.map(|l| LIBROS[l].nombre);
    let mut i = 0;
    while i < ps.len() {
        let suelta = sin_punto(ps[i]);
        let (n, nombre) = match anterior {
            Some(_) if es_y(ps[i]) && ps.get(i + 1).is_some_and(|p| con_versiculo(sin_punto(p))) => {
                i += 1;
                continue;
            }
            Some(l) if con_versiculo(suelta) && !es_hora("-", suelta, ps.get(i + 1)) => (0, l.to_owned()),
            _ => {
                anterior = None;
                // Ni un guion suelto ni «la» son parte del libro: «la 1 Juan 4:8».
                // «El 1 Juan 3:16» puede ser un día.
                let la = |p: &&&str| !p.eq_ignore_ascii_case("el") && RELLENO.contains(&&*libros::normalizar(p));
                let la = ps[i..].iter().take_while(la).count();
                let la = la > 0 && ps.get(i + la).is_some_and(|p| matches!(sin_punto(p), "1" | "2" | "3"));
                // «Oseas 2:1 - 3 Juan 1:8» puede ser hasta el 3: con el guion, es una duda.
                let hasta = ps.get(i + 2..i + 4).is_some_and(|x| es_juan(x[0]) && con_versiculo(x[1]))
                    && es_hasta(ps[i])
                    && sube(&ps, i + 1);
                if la || !hasta && !ps[i].contains(char::is_alphanumeric) {
                    i += 1;
                    continue;
                }
                if let Some(n) = numero_dudoso(&ps[i..]).or_else(|| versiculo_o_carta(&ps, i))
                    && let Some(numero) = ps.get(i + n + 1).filter(|p| p.starts_with(|c: char| c.is_ascii_digit()))
                {
                    hay.push(Hallazgo::Duda(format!("{} {}", ps[i..=i + n].join(" "), sin_punto(numero))));
                    i += n + 2;
                    continue;
                }
                // «Salmo 23, ver 1 Juan»: el versículo o la carta.
                if i > 0
                    && ps[i].eq_ignore_ascii_case("ver")
                    && es_numero(sin_punto(ps[i - 1]))
                    && ps.get(i + 1).is_some_and(|n| es_numero(sin_punto(n)))
                    && es_de_otro(&ps, i + 1).is_some()
                    && let Some(libro) = ps.get(i + 2)
                    && !ps.get(i + 3).is_some_and(|p| p.contains(|c: char| c.is_ascii_digit()))
                {
                    hay.push(Hallazgo::Duda(format!("{} {} {}", ps[i], ps[i + 1], sin_punto(libro))));
                    i += 3;
                    continue;
                }
                // El libro lleva hasta cuatro palabras y la cita, el número que sigue.
                let cual = (1..=4).rev().find_map(|n| {
                    let numero = sin_punto(ps.get(i + n)?);
                    // «Primera: Juan 3:16» no es 1 Juan.
                    // Ni «Mateo 1 a Juan 3»: la marca ya quedó como «1».
                    let marca = n > 2 && es_numero(ps[i]) && matches!(ps[i + 1], "a" | "o");
                    if marca || ps[i..i + n - 1].iter().any(|p| p.ends_with([':', ','])) {
                        return None;
                    }
                    let libro = ps[i..i + n].join(" ");
                    let exacto = libros::exacto(&libros::clave(&libro));
                    let conocido =
                        exacto.is_some() || ordinal(&libros::normalizar(&libro)).0.is_some() && nombra_un_libro(&libro);
                    // «Salmo 23» es el salmo entero; «Daniel 10 años», no.
                    let capitulo = es_numero(numero)
                        && (exacto == Some(SALMOS)
                            || numero.len() < ps[i + n].len()
                            || i + n + 1 == ps.len()
                            || exacto.is_some()
                                && es_de_otro(&ps, i + n).is_none()
                                && (sigue_otro_libro(&ps, i + n + 1) || sigue_un_titulo(&ps, i + n + 1)));
                    let sirve = if con_versiculo(numero) {
                        conocido || nombra_un_libro(&libro) && libro.chars().count() > 3
                    } else {
                        conocido && (capitulo || es_numero(numero) && exacto.is_some_and(libros::un_capitulo))
                    };
                    sirve.then_some((n, libro))
                });
                match cual {
                    Some(x) => x,
                    None => {
                        let (n, x) = lo_que_parece_una_cita(&ps[i..], biblia).unwrap_or((1, None));
                        hay.extend(x);
                        i += n;
                        continue;
                    }
                }
            }
        };
        let numero = sin_punto(ps[i + n]);
        let cita = format!("{nombre} {numero}");
        let mut fin = i + n + 1;
        let solo_capitulo = es_numero(numero);
        let mut leida = leer(&cita)
            .filter(|p| !solo_capitulo || libros::un_capitulo(p.libro) || p.entero && p.capitulo.to_string() == numero);
        // «Juan 3:16 al 18» y «Juan 3:16 y 17».
        let sigue = ps.get(fin).zip(ps.get(fin + 1)).map(|(a, b)| (*a, sin_punto(b)));
        // «Mateo 24:36 - 25:13» es un rango; «Mateo 24:36 - 10:30 am», no.
        let otro_capitulo =
            |a: &str, b: &str| es_hasta(a) && !solo_capitulo && con_versiculo(b) && !es_hora("-", b, ps.get(fin + 2));
        let sigue = sigue.filter(|(a, b)| {
            let une = (es_hasta(a) || es_y(a)) && es_rango(b) && es_de_otro(&ps, fin + 1).is_none();
            leida.is_some() && (une || otro_capitulo(a, b))
        });
        let mut dicho = cita.clone();
        let mut sobra = false;
        if let Some((a, b)) = sigue.filter(|_| !ps[fin - 1].ends_with(',')) {
            fin += 2;
            // «16 y 17» es seguido.
            let seguido = es_y(a) && leida.is_some_and(|p| (u32::from(p.hasta) + 1).to_string() == b);
            dicho += &if seguido { format!("-{b}") } else { format!(" {a} {b}") };
            match leer(&dicho).filter(|_| !solo_capitulo) {
                Some(p) => leida = Some(p),
                None => sobra = true,
            }
        }
        // «Salmo 23 del 1 al 6 de enero».
        if leida.is_some()
            && solo_capitulo
            && let Some([del, de, al, a]) = ps.get(fin..fin + 4)
            && del.eq_ignore_ascii_case("del")
            && es_numero(de)
            && es_hasta(al)
        {
            let fecha = es_numero(sin_punto(a)) && es_de_otro(&ps, fin + 3).is_none();
            dicho += &if fecha { format!(" {del} {de} {al} {}", sin_punto(a)) } else { format!(" {del} {de}") };
            fin += if fecha { 4 } else { 2 };
            sobra = true;
        }
        // Con coma, lo que sigue puede ser otra cosa: entra lo seguro. Después
        // de un capítulo, también sin ella: «Salmo 119. 105».
        while leida.is_some()
            && (ps[fin - 1].ends_with(',') || solo_capitulo && !sobra)
            && let y = usize::from(ps.get(fin).is_some_and(|p| es_y(p)))
            && let Some(b) =
                ps.get(fin + y).map(|p| sin_punto(p)).filter(|b| es_rango(b) && es_de_otro(&ps, fin + y).is_none())
            && !cuenta_otra_cosa(ps.get(fin + y + 1))
        {
            let signo = &ps[fin - 1][sin_punto(ps[fin - 1]).len()..];
            dicho += &if y == 1 { format!("{signo} {} {b}", ps[fin]) } else { format!("{signo} {b}") };
            fin += 1 + y;
            sobra = true;
        }
        if sobra {
            while let Some(y) = ps.get(fin).filter(|p| es_y(p))
                && let Some(b) =
                    ps.get(fin + 1).map(|p| sin_punto(p)).filter(|b| es_rango(b) && es_de_otro(&ps, fin + 1).is_none())
            {
                dicho += &format!(" {y} {b}");
                fin += 2;
            }
            hay.push(Hallazgo::Duda(dicho));
        }
        match leida {
            Some(p) => {
                anterior = Some(LIBROS[p.libro].nombre);
                hay.push(Hallazgo::Cita(p));
            }
            // Un número al lado de «Juan» puede no ser una cita, si hay más.
            None if solo_capitulo && (i > 0 || fin < ps.len()) && !nombre.starts_with(|c: char| c.is_ascii_digit()) => {
            }
            None => hay.push(Hallazgo::Duda(cita)),
        }
        i = fin;
    }
    hay
}

/// Algo con forma de cita que no se lee como las demás, al comienzo de `ps`, y
/// cuántas palabras ocupa. Lo que no se entiende se nombra: callarlo es perderlo.
fn lo_que_parece_una_cita(ps: &[&str], biblia: &Biblia) -> Option<(usize, Option<Hallazgo>)> {
    // «1Cor13» y «Jn3:16»: el libro pegado al número.
    for n in [2, 1] {
        let junto = ps.get(..n).map(|x| x.join(" ")).unwrap_or_default();
        let junto = sin_punto(&junto);
        let corte = junto.rfind(char::is_alphabetic).map_or(0, |i| i + 1);
        let (libro, numero) = junto.split_at_checked(corte).unwrap_or_default();
        let conocido = (n == 1 || es_numero(ps[0])) && libros::exacto_en_espanol(&libros::clave(libro)).is_some();
        if conocido && numero.starts_with(|c: char| c.is_ascii_digit()) {
            let x = match leer_cita(junto, biblia) {
                Lectura::Pasaje(p) => Hallazgo::Cita(p),
                _ => Hallazgo::Duda(junto.to_owned()),
            };
            return Some((n, Some(x)));
        }
    }
    // «Mateo 5-7», «Daniel 2 y 7» y «Mateo 5 al 7»: más de un capítulo.
    for n in (1..=4).rev() {
        let Some(numero) = ps.get(n).map(|p| sin_punto(p)) else { continue };
        let libro = ps[..n].join(" ");
        // «Juan 3,16», entre otras palabras, puede ser también Juan 3 y 16.
        let con_coma = numero.split_once(',').is_some_and(|(a, b)| es_numero(a) && b.split(',').all(es_rango));
        if !es_rango(numero) && !con_coma || libros::exacto(&libros::clave(&libro)).is_none() {
            continue;
        }
        let mut fin = n + 1;
        while ps.get(fin).is_some_and(|a| es_y(a) || es_hasta(a))
            && ps.get(fin + 1).is_some_and(|b| es_rango(sin_punto(b)))
            && es_de_otro(ps, fin + 1).is_none()
        {
            fin += 2;
        }
        if fin > n + 1 || !es_numero(numero) {
            return Some((fin, Some(Hallazgo::Duda(sin_punto(&ps[..fin].join(" ")).to_owned()))));
        }
        // «Leer Génesis 3 la caída»: ese capítulo existe. «Son mi 3 hijos» no
        // es Miqueas, ni «de Mateo 1 a Juan 3» una cita.
        let nombra = libro.len() > 3 || libro.starts_with(char::is_uppercase);
        let existe = libros::exacto(&libros::clave(&libro))
            .is_some_and(|l| (1..=u32::from(biblia.capitulos(l))).contains(&num(numero)));
        let marca = n > 2 && es_numero(ps[0]);
        if nombra
            && existe
            && !marca
            && es_de_otro(ps, n).is_none()
            && !ps
                .get(n + 1)
                .is_some_and(|p| es_am(p) || matches!(&*libros::normalizar(p), "a" | "al" | "hasta" | "to"))
        {
            return Some((n + 1, Some(Hallazgo::Duda(format!("{libro} {numero}")))));
        }
    }
    // «Cris. 4:13»: un libro que no existe.
    let (palabra, numero) = (ps.first()?, sin_punto(ps.get(1)?));
    let (cap, resto) = numero.split_once([':', '.'])?;
    // Con punto puede ser la página de un libro: «CC 45.2».
    let forma = (numero.contains(':') || puede_abreviar_un_libro(palabra))
        && palabra.contains(char::is_alphabetic)
        && es_numero(cap)
        && resto.starts_with(|c: char| c.is_ascii_digit());
    let duda = || Hallazgo::Duda(format!("{palabra} {numero}"));
    forma.then(|| (2, (!es_hora(palabra, numero, ps.get(2))).then(duda)))
}

/// Lee una cita contra la Biblia activa.
fn leer_cita(consulta: &str, biblia: &Biblia) -> Lectura {
    let norm = libros::normalizar(consulta);
    let s = norm.trim();
    if s.is_empty() {
        return Lectura::Vacia;
    }
    let (ordinal, resto) = ordinal(s);
    let inicio_num = resto.find(|c: char| c.is_ascii_digit()).unwrap_or(resto.len());
    let (letras, numeros) = resto.split_at(inicio_num);
    let pegado = letras.chars().last().is_some_and(char::is_alphabetic);
    let mut palabras: Vec<&str> = letras.split(|c: char| !c.is_alphanumeric()).filter(|p| !p.is_empty()).collect();
    // «juan capítulo 3»: la palabra no es parte del nombre del libro.
    if palabras.len() > 1 && palabras.last().is_some_and(|p| es_capitulo(p)) {
        palabras.pop();
    }
    if palabras.is_empty() {
        return Lectura::Problema(t("cita.primero_libro").into());
    }
    let prefijo = ordinal.map(|o| o.to_string()).unwrap_or_default();
    let clave = format!("{prefijo}{}", palabras.concat());
    let sin_relleno: String =
        format!("{prefijo}{}", palabras.iter().filter(|p| !RELLENO.contains(p)).copied().collect::<String>());
    let mut candidatos = resolver(&clave, ordinal.is_some());
    if candidatos.is_empty() && sin_relleno != clave && !sin_relleno.is_empty() {
        candidatos = resolver(&sin_relleno, ordinal.is_some());
    }
    if candidatos.is_empty() {
        return Lectura::Problema(tf("cita.sin_libro", &[&letras.trim()]));
    }
    let presentes: Vec<usize> = candidatos.iter().copied().filter(|&l| biblia.capitulos(l) > 0).collect();
    if presentes.is_empty() {
        return Lectura::Problema(tf("cita.libro_falta", &[&libros::nombre(candidatos[0], biblia.idioma())]));
    }
    let numeros = match grupos(numeros) {
        Ok(g) => g,
        Err(()) => return Lectura::Problema(tf("cita.no_entiendo", &[&consulta.trim()])),
    };
    if numeros.digitos.is_empty() {
        return if let [l] = presentes[..] {
            Lectura::Problema(tf("cita.falta_capitulo", &[&libros::nombre(l, biblia.idioma())]))
        } else {
            Lectura::Problema(tf("cita.cual_libro", &[&nombres(&presentes, biblia.idioma())]))
        };
    }

    let mut validas: Vec<Pasaje> = Vec::new();
    let mut primer_error = None;
    for &l in &presentes {
        let unico = crate::libros::un_capitulo(l);
        match lecturas(&numeros, pegado, unico, biblia.capitulos(l)) {
            Ok(ls) => {
                for (cap, desde, hasta, entero) in ls {
                    match validar(biblia, l, cap, desde, hasta, entero) {
                        Ok(p) if !validas.contains(&p) => validas.push(p),
                        Ok(_) => {}
                        Err(e) => {
                            primer_error.get_or_insert(e);
                        }
                    }
                }
            }
            Err(e) => {
                primer_error.get_or_insert(e);
            }
        }
    }
    match validas.len() {
        0 => Lectura::Problema(primer_error.unwrap_or_else(|| t("cita.no_encuentro").into())),
        1 => Lectura::Pasaje(validas[0]),
        _ => {
            // El capítulo completo primero («sal 23» es el salmo entero); el resto, en el orden en que se leyó.
            validas.sort_by_key(|p| !p.entero);
            validas.truncate(MAX_OPCIONES);
            Lectura::Opciones(validas)
        }
    }
}

fn nombres(libros: &[usize], idioma: Idioma) -> String {
    libros.iter().map(|&l| libros::nombre(l, idioma)).collect::<Vec<_>>().join(", ")
}

/// Separa un ordinal inicial («1co», «primera corintios», «II reyes»).
fn ordinal(s: &str) -> (Option<u8>, &str) {
    let s = ["san ", "saint "].iter().find_map(|x| s.strip_prefix(x)).unwrap_or(s).trim_start();
    for (palabras, n) in [
        (
            &[
                "primera ",
                "primero ",
                "primer ",
                "1ra ",
                "1ro ",
                "1era ",
                "1er ",
                "1a ",
                "1o ",
                "1. ",
                "i ",
                "first ",
                "1st ",
                "premier ",
                "premiere ",
                "1ere ",
            ][..],
            1,
        ),
        (
            &[
                "segunda ",
                "segundo ",
                "2da ",
                "2do ",
                "2a ",
                "2o ",
                "2. ",
                "ii ",
                "second ",
                "2nd ",
                "deuxieme ",
                "2eme ",
            ][..],
            2,
        ),
        (
            &[
                "tercera ",
                "tercero ",
                "tercer ",
                "3ra ",
                "3ro ",
                "3era ",
                "3er ",
                "3a ",
                "3o ",
                "3. ",
                "iii ",
                "third ",
                "3rd ",
                "troisieme ",
                "3eme ",
            ][..],
            3,
        ),
    ] {
        for p in palabras {
            if let Some(resto) = s.strip_prefix(p) {
                return (Some(n), resto.trim_start());
            }
        }
    }
    let mut cs = s.chars();
    if let Some(d @ '1'..='3') = cs.next() {
        let resto = cs.as_str().trim_start();
        if resto.starts_with(|c: char| c.is_alphabetic()) {
            return (Some(d as u8 - b'0'), resto);
        }
    }
    (None, s)
}

/// Libros que corresponden a la clave: exacto, por prefijo y, si no hay
/// ninguno, por parecido (errores de dedo).
fn resolver(clave: &str, con_ordinal: bool) -> Vec<usize> {
    let seguros = resolver_seguro(clave, con_ordinal);
    if !seguros.is_empty() {
        return seguros;
    }
    let afuera = resolver_de_afuera(clave);
    if !afuera.is_empty() {
        return afuera;
    }
    let letras = clave.chars().filter(|c| c.is_alphabetic()).count();
    // «Martes 7:30» no es Marcos.
    if letras < 3 || DIAS.contains(&clave) {
        return Vec::new();
    }
    let parecidos = |nombres: &dyn Fn(usize) -> Vec<&'static str>| -> Vec<usize> {
        // (distancia, 1 si solo se parece sin el ordinal): «jaun» es Juan, no 1 Juan.
        let de = |nombre: &&str| {
            let entero = errores(clave, nombre).map(|d| (d, 0));
            let sin = nombre.strip_prefix(['1', '2', '3']).filter(|_| !con_ordinal);
            entero.into_iter().chain(sin.and_then(|n| errores(clave, n)).map(|d| (d, 1))).min()
        };
        let distancias: Vec<(usize, (usize, u8))> =
            (0..LIBROS.len()).filter_map(|l| nombres(l).iter().filter_map(de).min().map(|d| (l, d))).collect();
        let minima = distancias.iter().map(|&(_, d)| d).min();
        distancias.into_iter().filter(|&(_, d)| Some(d) == minima).map(|(l, _)| l).collect()
    };
    let hay = parecidos(&|l| vec![libros::clave_de(l)]);
    // Con menos letras, un nombre de afuera se parece a cualquier cosa.
    if hay.is_empty() && letras >= 5 {
        parecidos(&|l| libros::nombres_de_afuera(l).iter().map(String::as_str).collect())
    } else {
        hay
    }
}

/// Cuántos errores de dedo hay de lo escrito al nombre, si son pocos. Dos son
/// muchos en una palabra corta: «james» no es Amós ni «peter» es Ester.
fn errores(clave: &str, nombre: &str) -> Option<usize> {
    let n = clave.chars().count();
    let d = distancia(clave, nombre);
    let suena = |p: &str| como_suena(p).chars().next();
    let sirve = match d {
        0 | 1 => true,
        2 if n == 5 => faltan_letras(clave, nombre),
        2 => n > 5 && suena(clave) == suena(nombre),
        _ => false,
    };
    sirve.then_some(d)
}

/// En inglés o en francés, exacto o por su comienzo.
fn resolver_de_afuera(clave: &str) -> Vec<usize> {
    let hay = libros::exactos_de_afuera(clave);
    if !hay.is_empty() || clave.chars().filter(|c| c.is_alphabetic()).count() < 3 {
        return hay;
    }
    let empieza = |n: &String| n.starts_with(clave) || n[1..].starts_with(clave) && n.starts_with(['1', '2', '3']);
    (0..LIBROS.len()).filter(|&l| libros::nombres_de_afuera(l).iter().any(empieza)).collect()
}

/// Exacto o por prefijo, sin adivinar errores de dedo.
fn resolver_seguro(clave: &str, con_ordinal: bool) -> Vec<usize> {
    if let Some(l) = libros::exacto_en_espanol(clave) {
        return vec![l];
    }
    let letras = clave.chars().filter(|c| c.is_alphabetic()).count();
    let empieza = |l: usize| {
        let nombre = libros::clave_de(l);
        let sin = nombre.strip_prefix(['1', '2', '3']).filter(|_| !con_ordinal);
        LIBROS[l].abreviaturas.iter().copied().chain([nombre]).chain(sin).any(|f| f.starts_with(clave))
    };
    if letras >= 2 {
        let prefijo: Vec<usize> = (0..LIBROS.len()).filter(|&l| empieza(l)).collect();
        if !prefijo.is_empty() {
            return prefijo;
        }
    }
    Vec::new()
}

/// Distancia de edición con transposiciones (Damerau, alineación óptima).
pub(crate) fn distancia(a: &str, b: &str) -> usize {
    distancia_hasta(a, b, usize::MAX)
}

/// La distancia, o cualquier número mayor que `tope` si lo pasa: ahí deja de
/// contar. Se compara contra las 28.000 palabras de la Biblia con cada letra
/// que se escribe, así que lo normal no pide memoria.
pub(crate) fn distancia_hasta(a: &str, b: &str, tope: usize) -> usize {
    const ENTRA: usize = 24;
    // Tres filas de la tabla: la de ahora y las dos de antes (una transposición
    // mira dos para atrás).
    fn filas(a: &str, b: &mut [char], filas: [&mut [usize]; 3], letras: &str, tope: usize) -> usize {
        for (lugar, c) in b.iter_mut().zip(letras.chars()) {
            *lugar = c;
        }
        let n = b.len();
        let [mut dos, mut una, mut esta] = filas;
        for (j, x) in una.iter_mut().enumerate() {
            *x = j;
        }
        let mut anterior = None;
        for (i, ca) in a.chars().enumerate() {
            esta[0] = i + 1;
            let mut menor = i + 1;
            for j in 1..=n {
                let mut d = (una[j] + 1).min(esta[j - 1] + 1).min(una[j - 1] + usize::from(ca != b[j - 1]));
                if j > 1 && anterior == Some(b[j - 1]) && ca == b[j - 2] {
                    d = d.min(dos[j - 2] + 1);
                }
                esta[j] = d;
                menor = menor.min(d);
            }
            // Una transposición parte de la fila de antes: también cuenta.
            if menor.min(una.iter().copied().min().unwrap_or(0)) > tope {
                return usize::MAX;
            }
            anterior = Some(ca);
            (dos, una, esta) = (una, esta, dos);
        }
        una[n]
    }
    let n = b.chars().count();
    if n <= ENTRA {
        let (mut x, mut y, mut z) = ([0; ENTRA + 1], [0; ENTRA + 1], [0; ENTRA + 1]);
        filas(a, &mut ['\0'; ENTRA][..n], [&mut x[..=n], &mut y[..=n], &mut z[..=n]], b, tope)
    } else {
        let (mut x, mut y, mut z) = (vec![0; n + 1], vec![0; n + 1], vec![0; n + 1]);
        filas(a, &mut vec!['\0'; n], [&mut x, &mut y, &mut z], b, tope)
    }
}

struct Numeros<'a> {
    digitos: Vec<&'a str>,
    /// Índice del grupo que va después de un guion o «al».
    rango: Option<usize>,
    /// Hay una coma o una «y» entre números («3:16,18»): versículos sueltos.
    sueltos: bool,
    /// Después de cuántos números viene la «y».
    con_y: Option<usize>,
}

fn grupos(s: &str) -> Result<Numeros<'_>, ()> {
    let mut digitos = Vec::new();
    let mut rango = None;
    let mut sueltos = false;
    let mut con_y = None;
    let mut i = 0;
    while i < s.len() {
        let c = s[i..].chars().next().ok_or(())?;
        if c.is_ascii_digit() {
            let fin = s[i..].find(|c: char| !c.is_ascii_digit()).map_or(s.len(), |f| f + i);
            digitos.push(&s[i..fin]);
            i = fin;
        } else if c.is_alphabetic() {
            let fin = s[i..].find(|c: char| !c.is_alphabetic()).map_or(s.len(), |f| f + i);
            match &s[i..fin] {
                "al" | "a" | "hasta" | "to" | "through" => rango = Some(digitos.len()),
                p if es_y(p) => {
                    sueltos = !digitos.is_empty();
                    con_y = Some(digitos.len());
                }
                // «Capítulo 3 y versículo 16» es una cita.
                p if es_versiculo(p) => con_y = None,
                _ => return Err(()),
            }
            i = fin;
        } else {
            if matches!(c, '-' | '–' | '—') {
                rango = Some(digitos.len());
            }
            if c == '&' {
                con_y = Some(digitos.len());
            }
            if matches!(c, ',' | '&') && !digitos.is_empty() {
                sueltos = true;
            }
            i += c.len_utf8();
        }
    }
    if rango.is_some_and(|r| r == 0 || r >= digitos.len()) {
        rango = None;
    }
    Ok(Numeros { digitos, rango, sueltos, con_y })
}

type Crudo = (u32, u32, u32, bool);

fn num(s: &str) -> u32 {
    s.parse().unwrap_or(u32::MAX)
}

/// Cortes de un número pegado: «316» → (3, 16) y (31, 6).
fn cortes(g: &str) -> impl Iterator<Item = (u32, u32)> + '_ {
    (1..g.len()).filter(|&i| !g[i..].starts_with('0')).map(|i| (num(&g[..i]), num(&g[i..])))
}

/// Todas las lecturas posibles de los números, sin validar todavía.
fn lecturas(n: &Numeros, pegado: bool, unico: bool, capitulos: u16) -> Result<Vec<Crudo>, String> {
    let d = &n.digitos;
    Ok(match (d.len(), n.rango) {
        (1, _) => {
            let g = num(d[0]);
            let mut ls = Vec::new();
            if unico {
                ls.push((1, g, g, false));
            }
            if pegado || !unico {
                // Separado del libro, un número es el capítulo. Solo si tiene
                // tres cifras o más y no existe como capítulo se lo parte («jn 316»).
                if !unico && !pegado && (g <= u32::from(capitulos) || d[0].len() < 3) {
                    return Ok(vec![(g, 0, 0, true)]);
                }
                ls.extend(cortes(d[0]).map(|(c, v)| (c, v, v, false)));
                if !unico {
                    ls.push((g, 0, 0, true));
                }
            }
            ls
        }
        // «Daniel 2 y 7» son dos capítulos, no un versículo.
        (2, None) if n.con_y == Some(1) => return Err(t("cita.sueltos").into()),
        (2, None) => vec![(num(d[0]), num(d[1]), num(d[1]), false)],
        (2, Some(1)) if unico => vec![(1, num(d[0]), num(d[1]), false)],
        (2, Some(1)) if d[0].len() >= 2 => cortes(d[0]).map(|(c, v)| (c, v, num(d[1]), false)).collect(),
        (2, Some(1)) => return Err(t("cita.falta_versiculos").into()),
        (3, Some(2)) => vec![(num(d[0]), num(d[1]), num(d[2]), false)],
        (3, None) if unico && num(d[0]) == 1 => vec![(1, num(d[1]), num(d[2]), false)],
        // «3:16-3:18»: el capítulo repetido después del guion.
        (4, Some(2)) if d[0] == d[2] => vec![(num(d[0]), num(d[1]), num(d[3]), false)],
        (4, Some(2)) => return Err(t("cita.rango_un_capitulo").into()),
        _ if n.sueltos => return Err(t("cita.sueltos").into()),
        _ => return Err(t("cita.falta_todo").into()),
    })
}

fn validar(b: &Biblia, libro: usize, cap: u32, desde: u32, hasta: u32, entero: bool) -> Result<Pasaje, String> {
    let nombre = libros::nombre(libro, b.idioma());
    let caps = b.capitulos(libro);
    let unico = crate::libros::un_capitulo(libro);
    if cap == 0 {
        return Err(t("cita.capitulo_cero").into());
    }
    let Some(vs) = u16::try_from(cap).ok().and_then(|c| b.capitulo(libro, c)) else {
        return Err(if cap <= u32::from(caps) {
            // Una Biblia parcial: el capítulo está en el medio y falta.
            tf("cita.capitulo_no_esta", &[&nombre, &cap])
        } else if caps == 1 {
            tf("cita.un_capitulo", &[&nombre])
        } else {
            tf("cita.capitulos", &[&nombre, &caps])
        });
    };
    let cap = cap as u16;
    let total = vs.len() as u32;
    if entero {
        // En una Biblia parcial el capítulo empieza en el primer versículo que hay.
        let desde = (1..=total as u16).find(|&v| b.versiculo(libro, cap, v).is_some()).unwrap_or(1);
        return Ok(Pasaje { libro, capitulo: cap, desde, hasta: total as u16, entero: true, unico, turnos: false });
    }
    let donde = if unico { nombre.to_owned() } else { format!("{nombre} {cap}") };
    if desde == 0 || hasta == 0 {
        return Err(t("cita.versiculo_cero").into());
    }
    if hasta < desde {
        return Err(t("cita.al_reves").into());
    }
    if hasta > total {
        return Err(tf("cita.versiculos", &[&donde, &total]));
    }
    if let Some(falta) = (desde..=hasta).find(|&v| b.versiculo(libro, cap, v as u16).is_none()) {
        return Err(tf("cita.no_esta", &[&donde, &falta]));
    }
    Ok(Pasaje { libro, capitulo: cap, desde: desde as u16, hasta: hasta as u16, entero: false, unico, turnos: false })
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::sync::LazyLock;

    static B: LazyLock<Biblia> = LazyLock::new(Biblia::rv1909);

    fn pasaje(q: &str) -> String {
        match leer(q, &B) {
            Lectura::Pasaje(p) => p.titulo(),
            otra => panic!("«{q}» → {otra:?}"),
        }
    }

    fn opciones(q: &str) -> Vec<String> {
        match leer(q, &B) {
            Lectura::Opciones(o) => o.iter().map(Pasaje::titulo).collect(),
            otra => panic!("«{q}» → {otra:?}"),
        }
    }

    fn problema(q: &str) -> String {
        match leer(q, &B) {
            Lectura::Problema(m) => m,
            otra => panic!("«{q}» → {otra:?}"),
        }
    }

    #[test]
    fn citas_de_ejemplo() {
        assert_eq!(pasaje("jn316"), "Juan 3:16");
        assert_eq!(pasaje("jn 3 16"), "Juan 3:16");
        assert_eq!(pasaje("Juan 3:16-18"), "Juan 3:16-18");
        assert_eq!(pasaje("1co13:4-7"), "1 Corintios 13:4-7");
        assert_eq!(pasaje("primera corintios 13"), "1 Corintios 13");
        assert_eq!(pasaje("sal 23"), "Salmos 23");
        assert_eq!(pasaje("genisis 1 1"), "Génesis 1:1");
        assert_eq!(pasaje("judas 5"), "Judas 5");
    }

    #[test]
    fn perdona() {
        assert_eq!(pasaje("JUAN 3:16"), "Juan 3:16");
        assert_eq!(pasaje("jaun 3:16"), "Juan 3:16");
        assert_eq!(pasaje("génesis 1:1"), "Génesis 1:1");
        assert_eq!(pasaje("san juan 3 16"), "Juan 3:16");
        assert_eq!(pasaje("1 de juan 4:8"), "1 Juan 4:8");
        assert_eq!(pasaje("apocalipsys 22:21"), "Apocalipsis 22:21");
        assert_eq!(pasaje("2 reyes 5:1"), "2 Reyes 5:1");
        assert_eq!(pasaje("II reyes 5:1"), "2 Reyes 5:1");
        assert_eq!(pasaje("jn 3 v 16"), "Juan 3:16");
        assert_eq!(pasaje("cantar de los cantares 2:1"), "Cantares 2:1");
        assert_eq!(pasaje("jn316-18"), "Juan 3:16-18");
        assert_eq!(pasaje("jn 3:16 al 18"), "Juan 3:16-18");
    }

    #[test]
    fn nunca_adivina() {
        // El capítulo completo va primero.
        assert_eq!(opciones("sal23"), ["Salmos 23", "Salmos 2:3"]);
        assert_eq!(opciones("gn11"), ["Génesis 11", "Génesis 1:1"]);
        assert_eq!(opciones("corintios 13:4"), ["1 Corintios 13:4", "2 Corintios 13:4"]);
        assert_eq!(opciones("jud15"), ["Judas 15", "Judas 5"]);
    }

    /// En un renglón, un capítulo entero y después otra cita: entran las dos.
    #[test]
    fn un_capitulo_y_otra_cita_entran_los_dos() {
        let b = Biblia::rv1909();
        for (q, van) in [
            ("Éxodo 20 y Deuteronomio 5", vec!["Éxodo 20", "Deuteronomio 5"]),
            ("Lectura: Romanos 2 / 1 Juan 3:4", vec!["Romanos 2", "1 Juan 3:4"]),
            ("Lectura: Romanos 2 y 1 Juan 3:4", vec!["Romanos 2", "1 Juan 3:4"]),
            ("Lectura: Isaías 53 y Juan 3:16", vec!["Isaías 53", "Juan 3:16"]),
            ("Daniel 10 años y Juan 3:16", vec!["Juan 3:16"]),
        ] {
            let (hay, dudas) = leer_texto(q, &b);
            let hay: Vec<_> = hay.iter().map(Pasaje::titulo).collect();
            assert!(
                hay.len() == van.len() && hay.iter().zip(&van).all(|(a, b)| a.starts_with(b)),
                "«{q}» → {hay:?} {dudas:?}"
            );
        }
    }

    /// Ronda 13: en una Biblia parcial, un capítulo que falta en el medio no
    /// se explica con «Juan tiene 5 capítulos»: se dice que ese no está.
    #[test]
    fn biblia_parcial_el_capitulo_que_falta_se_nombra() {
        let b = Biblia::leer_texto("#nombre: Parcial\nJuan 3:16\tUno.\nJuan 5:2\tDos.\n").expect("parcial");
        for (q, dice) in [("jn 4", "Juan 4 no está en esta Biblia."), ("jn 1:1", "Juan 1 no está en esta Biblia.")] {
            match leer(q, &b) {
                Lectura::Problema(p) => assert_eq!(p, dice, "«{q}»"),
                otra => panic!("«{q}» → {otra:?}"),
            }
        }
        match leer("jn 9", &b) {
            Lectura::Problema(p) => assert_eq!(p, "Juan tiene 5 capítulos."),
            otra => panic!("{otra:?}"),
        }
    }

    /// Ronda 14: en una Biblia parcial, el aviso nombra el versículo que
    /// falta (no el primero del rango), y el capítulo entero empieza en el
    /// primer versículo que hay.
    #[test]
    fn biblia_parcial_nombra_el_versiculo_que_falta_y_el_capitulo_empieza_donde_hay() {
        let b = Biblia::leer_texto("#nombre: Parcial\nJuan 3:16\tUno.\nJuan 3:18\tTres.\n").expect("parcial");
        match leer("jn 3:16-18", &b) {
            Lectura::Problema(p) => assert_eq!(p, "Juan 3:17 no está en esta Biblia."),
            otra => panic!("{otra:?}"),
        }
        match leer("jn 3", &b) {
            Lectura::Pasaje(p) => assert_eq!((p.desde, p.entero), (16, true)),
            otra => panic!("{otra:?}"),
        }
    }

    /// Varios versículos sueltos no se mandan juntos: el mensaje dice cómo
    /// se manda un rango (antes pedía libro, capítulo y versículo, que ya
    /// estaban). El capítulo repetido en un rango se entiende.
    #[test]
    fn rangos_con_coma_o_con_el_capitulo_repetido() {
        assert_eq!(problema("jn 3:16,18"), "Se manda un versículo o un rango seguido, por ejemplo: Juan 3:16-18");
        assert_eq!(problema("jn 3:16 y 18"), "Se manda un versículo o un rango seguido, por ejemplo: Juan 3:16-18");
        assert_eq!(pasaje("jn 3:16-3:18"), "Juan 3:16-18");
        assert_eq!(problema("jn 3:16-4:2"), "Un rango va dentro de un capítulo, por ejemplo: Juan 3:16-18");
        // La coma entre capítulo y versículo, como se escribe a veces, sigue valiendo.
        assert_eq!(pasaje("jn 3,16"), "Juan 3:16");
    }

    #[test]
    fn dice_por_que() {
        assert_eq!(leer("  ", &B), Lectura::Vacia);
        assert_eq!(problema("juan"), "Falta el capítulo, por ejemplo: Juan 1");
        assert_eq!(problema("juan 22"), "Juan tiene 21 capítulos.");
        assert_eq!(problema("jn 3:99"), "Juan 3 tiene 36 versículos.");
        assert_eq!(problema("jn 3:18-16"), "El rango está al revés: el primer versículo va antes.");
        assert_eq!(problema("xyz 3:16"), "No encuentro el libro «xyz».");
        assert_eq!(problema("3:16"), "Escribí primero el libro, por ejemplo: Juan 3:16");
        assert_eq!(problema("judas 2:1"), "Judas tiene un solo capítulo.");
        assert!(problema("ju").starts_with("¿Cuál libro?"));
        assert_eq!(problema("jn 0:1"), "No hay capítulo 0.");
        assert_eq!(problema("jn 3:16 hola"), "No entiendo «jn 3:16 hola».");
    }

    #[test]
    fn distancia_con_transposicion() {
        assert_eq!(distancia("jaun", "juan"), 1);
        assert_eq!(distancia("genisis", "genesis"), 1);
        assert_eq!(distancia("", "abc"), 3);
        // Borrar, agregar y cambiar cuestan uno cada uno.
        assert_eq!(distancia("abc", "ab"), 1);
        assert_eq!(distancia("ab", "abc"), 1);
        assert_eq!(distancia("kitten", "sitting"), 3);
        // Una transposición cuenta uno también lejos del comienzo.
        assert_eq!(distancia("abcdef", "abcdfe"), 1);
        assert_eq!(distancia("apocalipsis", "apocalipssi"), 1);
        assert_eq!(distancia("deuteronomoi", "deuteronomio"), 1);
    }

    /// La cuenta rápida da lo mismo que la tabla entera de siempre.
    #[test]
    fn la_distancia_con_tope_es_la_de_siempre() {
        fn tabla(a: &str, b: &str) -> usize {
            let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
            let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
            for i in 0..=a.len() {
                for j in 0..=b.len() {
                    if i == 0 || j == 0 {
                        d[i][j] = i + j;
                        continue;
                    }
                    let costo = usize::from(a[i - 1] != b[j - 1]);
                    d[i][j] = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + costo);
                    if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                        d[i][j] = d[i][j].min(d[i - 2][j - 2] + 1);
                    }
                }
            }
            d[a.len()][b.len()]
        }
        // Palabras de pocas letras distintas: muchas se parecen.
        let mut n = 7u64;
        let mut palabra = |max: u64| {
            let mut otro = |hasta: u64| {
                n = n.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
                (n >> 33) % hasta
            };
            let largo = otro(max);
            (0..largo).map(|_| ['a', 'b', 'ñ', 'é'][otro(4) as usize]).collect::<String>()
        };
        for i in 0..20_000 {
            let max = if i % 10 == 0 { 40 } else { 9 };
            let (a, b) = (palabra(max), palabra(max));
            let debe = tabla(&a, &b);
            assert_eq!(distancia(&a, &b), debe, "{a} {b}");
            for tope in 0..3 {
                let d = distancia_hasta(&a, &b, tope);
                assert!(if debe <= tope { d == debe } else { d > tope }, "{a} {b} tope {tope}: {d}, y es {debe}");
            }
        }
    }

    fn libros_de(clave: &str, con_ordinal: bool) -> Vec<&'static str> {
        resolver(clave, con_ordinal).into_iter().map(|l| LIBROS[l].nombre).collect()
    }

    #[test]
    fn libros_por_comienzo_y_por_parecido() {
        // El comienzo del nombre sin el número sirve para los libros numerados...
        assert_eq!(libros_de("corin", false), ["1 Corintios", "2 Corintios"]);
        // ...pero a los demás no se les saca la primera letra.
        assert!(libros_de("oman", false).is_empty());
        assert!(libros_de("uanx", false).is_empty());
        // Con una letra de más o de menos, también sin el número.
        assert_eq!(libros_de("reys", false), ["1 Reyes", "2 Reyes"]);
        // Dos letras que no empiezan ningún nombre no se adivinan.
        assert!(libros_de("ob", false).is_empty());
        // Tres letras sí se corrigen.
        assert_eq!(libros_de("jun", false), ["Juan"]);
        // Hasta cuatro letras se perdona un error; desde cinco, dos.
        assert!(libros_de("jxxn", false).is_empty());
        assert_eq!(libros_de("gexesix", false), ["Génesis"]);
    }

    #[test]
    fn sin_palabras_de_relleno() {
        assert_eq!(pasaje("el apocalipsis 1:1"), "Apocalipsis 1:1");
        assert_eq!(pasaje("los hechos 2:1"), "Hechos 2:1");
    }

    #[test]
    fn libro_que_la_biblia_no_tiene() {
        let vacia = Biblia::vacia("Prueba");
        assert_eq!(leer("gn 1:1", &vacia), Lectura::Problema("Esta Biblia no tiene Génesis.".into()));
    }

    #[test]
    fn libro_ambiguo_sin_numeros_nombra_los_candidatos() {
        assert_eq!(problema("corintios"), "¿Cuál libro? 1 Corintios, 2 Corintios");
    }

    #[test]
    fn opciones_sin_repetir() {
        for q in ["jud11", "abd11", "flm11", "3jn11", "sal11", "sal111", "gn11", "jn11", "jud 1 1", "abd 1:1"] {
            if let Lectura::Opciones(o) = leer(q, &B) {
                for (i, p) in o.iter().enumerate() {
                    assert!(!o[i + 1..].contains(p), "«{q}» repite {}", p.titulo());
                }
            }
        }
    }
}
