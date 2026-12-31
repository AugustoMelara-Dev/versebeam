//! Versículos de otra versión que la iglesia pega para usarlos: la Reina-Valera
//! 1995, por ejemplo, que no puede venir en el programa.
//!
//! Las Sociedades Bíblicas dejan citar hasta 500 versículos sin pedir permiso,
//! con menos de la mitad de cada libro y la sigla al final de la cita
//! (`docs/reina-valera-1995.md`). Acá se cumplen las tres cosas.

use crate::biblia::{Biblia, limpiar};
use crate::cita::Pasaje;
use crate::libros::{self, LIBROS};
use crate::textos::{t, tf};
use std::collections::BTreeMap;

/// Las versiones que se pueden citar así: su sigla, su nombre y el aviso que
/// piden sus dueños.
pub const VERSIONES: [(&str, &str, &str); 4] = [
    (
        "RVR 95",
        "Reina-Valera 1995",
        "Texto bíblico: Reina-Valera 95® © Sociedades Bíblicas Unidas, 1995. Utilizado con permiso.",
    ),
    (
        "RVR 1960",
        "Reina-Valera 1960",
        "Texto bíblico: Reina-Valera 1960® © Sociedades Bíblicas en América Latina, 1960. Renovado © Sociedades Bíblicas Unidas, 1988. Utilizado con permiso.",
    ),
    ("DHH", "Dios Habla Hoy", "Texto bíblico: Dios Habla Hoy® © Sociedades Bíblicas Unidas. Utilizado con permiso."),
    (
        "TLA",
        "Traducción en lenguaje actual",
        "Texto bíblico: Traducción en lenguaje actual® © Sociedades Bíblicas Unidas. Utilizado con permiso.",
    ),
];

/// Versículos como máximo de cada versión.
pub const MAX: usize = 500;
/// Letras de una pegada. Quinientos versículos largos no llegan.
const MAX_TEXTO: usize = 400_000;

/// Libro, capítulo y versículo.
pub type Lugar = (usize, u16, u16);

/// Lo que pegó la iglesia. En cada lugar hay un solo versículo, con su sigla.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pegados(BTreeMap<Lugar, (&'static str, Box<str>)>);

fn conocida(sigla: &str) -> Option<&'static str> {
    VERSIONES.iter().find(|v| v.0 == sigla.trim()).map(|v| v.0)
}

/// Cómo se nombra en la pantalla: «(RVR 95)», como lo piden sus dueños.
fn rotulo(sigla: &str) -> String {
    format!("({sigla})")
}

impl Pegados {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Cada uno, en el orden de la Biblia: dónde va, su sigla y su texto.
    pub fn todos(&self) -> impl Iterator<Item = (Lugar, &'static str, &str)> {
        self.0.iter().map(|(l, (s, x))| (*l, *s, &**x))
    }

    pub fn quitar(&mut self, lugar: Lugar) -> bool {
        self.0.remove(&lugar).is_some()
    }

    /// Entiende lo pegado y lo suma. Devuelve cuántos versículos trajo. Si algo
    /// no se entiende, o se pasa de lo permitido, no cambia nada y dice qué.
    pub fn pegar(&mut self, sigla: &str, texto: &str, base: &Biblia) -> Result<usize, String> {
        let sigla = conocida(sigla).ok_or(t("pegados.version"))?;
        if texto.len() > MAX_TEXTO {
            return Err(tf("pegados.muchos", &[&sigla, &MAX]));
        }
        let nuevos = entender(texto, base)?;
        // Las mismas reglas que un archivo: letras que se pueden dibujar, y ni
        // vacíos ni larguísimos.
        let mut prueba = Biblia::vacia("x");
        for ((l, c, v), x) in &nuevos {
            prueba.poner(*l, *c, *v, x.clone())?;
        }
        let mut junto = self.clone();
        let n = nuevos.len();
        junto.0.extend(nuevos.into_iter().map(|(l, x)| (l, (sigla, x.into_boxed_str()))));
        junto.dentro_de_lo_permitido(sigla, base)?;
        *self = junto;
        Ok(n)
    }

    fn dentro_de_lo_permitido(&self, sigla: &str, base: &Biblia) -> Result<(), String> {
        let mut por_libro: BTreeMap<usize, usize> = BTreeMap::new();
        for ((l, ..), s, _) in self.todos() {
            if s == sigla {
                *por_libro.entry(l).or_default() += 1;
            }
        }
        if por_libro.values().sum::<usize>() > MAX {
            return Err(tf("pegados.muchos", &[&sigla, &MAX]));
        }
        for (l, n) in por_libro {
            let tiene: usize = base.libros[l].iter().flatten().filter(|x| !x.is_empty()).count();
            if n * 2 >= tiene {
                return Err(tf("pegados.medio_libro", &[&LIBROS[l].nombre, &sigla]));
            }
        }
        Ok(())
    }

    /// Un renglón por versículo: la sigla, la cita y el texto.
    pub fn a_texto(&self) -> String {
        self.todos().map(|((l, c, v), s, x)| format!("{s}\t{} {c}:{v}\t{x}\n", LIBROS[l].nombre)).collect()
    }

    /// Lo guardado. Un renglón que no se entiende se saltea y se cuenta.
    pub fn de_texto(texto: &str) -> (Self, usize) {
        let (mut p, mut malos) = (Self::default(), 0);
        let mut prueba = Biblia::vacia("x");
        for r in texto.trim_start_matches('\u{feff}').lines().filter(|r| !r.trim().is_empty()) {
            let leido = (|| {
                let (s, resto) = r.split_once('\t')?;
                let (cita, x) = resto.split_once('\t')?;
                let (libro, numeros) = cita.rsplit_once(' ')?;
                let (c, v) = numeros.split_once(':')?;
                let l = (libros::exacto(&libros::clave(libro))?, c.parse().ok()?, v.parse().ok()?);
                let x = Some(limpiar(x)).filter(|x| !x.is_empty())?;
                // Números de un archivo tocado a mano no piden memoria de más.
                (l.1 <= 150 && l.2 <= 176).then_some(())?;
                prueba.poner(l.0, l.1, l.2, x.clone()).ok()?;
                Some((l, (conocida(s)?, x.into_boxed_str())))
            })();
            match leido {
                Some((l, x)) => _ = p.0.insert(l, x),
                None => malos += 1,
            }
        }
        (p, malos)
    }

    /// La misma Biblia, con estos versículos en su lugar y su sigla.
    pub fn sobre(&self, base: &Biblia) -> Biblia {
        let mut b = base.clone();
        for ((l, c, v), s, x) in self.todos() {
            b.prestar((l, c, v), x, &rotulo(s));
        }
        b
    }
}

/// Un renglón que empieza con una cita, partido en la cita y lo que sigue.
struct Cita<'a> {
    libro: usize,
    cap: u16,
    desde: u16,
    hasta: u16,
    resto: &'a str,
}

/// Los números con que empieza, y lo que sigue.
fn numero(s: &str) -> Option<(u16, &str)> {
    let fin = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    Some((s[..fin].parse().ok()?, &s[fin..]))
}

fn cita(r: &str) -> Option<Cita<'_>> {
    // «1 Corintios 13:4»: el primer número con dos puntos (o punto) es el capítulo.
    let dos = r.char_indices().find(|(i, c)| {
        matches!(c, ':' | '.')
            && r[..*i].ends_with(|c: char| c.is_ascii_digit())
            && r[i + 1..].starts_with(|c: char| c.is_ascii_digit())
    })?;
    let antes = &r[..dos.0];
    let cap =
        antes.rfind(|c: char| !c.is_ascii_digit()).map(|i| i + antes[i..].chars().next().map_or(1, char::len_utf8))?;
    let libro = libros::exacto(&libros::clave(antes[..cap].trim().trim_end_matches('.')))?;
    let (desde, resto) = numero(&r[dos.0 + 1..])?;
    let (hasta, resto) = match resto.trim_start().strip_prefix(['-', '–', '—']).and_then(|x| numero(x.trim_start()))
    {
        Some((h, x)) if h > desde => (h, x),
        _ => (desde, resto),
    };
    Some(Cita { libro, cap: antes[cap..].parse().ok()?, desde, hasta, resto })
}

/// Saca el nombre de la versión que ponen los sitios al lado de la cita, y la
/// puntuación que la separa del texto.
fn sin_version(mut r: &str) -> &str {
    const NOMBRES: [&str; 14] = [
        "reina-valera 1995",
        "reina valera 1995",
        "reina-valera 95",
        "reina-valera 1960",
        "reina valera 1960",
        "dios habla hoy",
        "traducción en lenguaje actual",
        "rvr1995",
        "rvr95",
        "rvr 95",
        "rvr1960",
        "rvr 1960",
        "dhh",
        "tla",
    ];
    loop {
        r = r.trim_start_matches(|c: char| c.is_whitespace() || matches!(c, ':' | '.' | '-' | '–' | '—' | '|'));
        let adentro = r.strip_prefix(['(', '[']).unwrap_or(r);
        let quedo = NOMBRES.iter().find_map(|n| {
            let cabeza = adentro.get(..n.len()).filter(|c| c.to_lowercase() == **n)?;
            let cola = &adentro[cabeza.len()..];
            (!cola.starts_with(char::is_alphanumeric)).then(|| cola.strip_prefix([')', ']']).unwrap_or(cola))
        });
        match quedo {
            Some(x) => r = x,
            None => return r,
        }
    }
}

/// La cita con que termina un renglón, el texto de antes, y si va entre
/// paréntesis: «Porque de tal manera… (Juan 3:16)».
fn al_final(r: &str) -> Option<(&str, Cita<'_>, bool)> {
    let mut antes = ' ';
    for (i, c) in r.char_indices() {
        // La primera que sirve: «1 Juan 4:8», y no «Juan 4:8».
        if i > 0
            && c.is_alphanumeric()
            && !antes.is_alphanumeric()
            && let Some(x) = cita(&r[i..])
            && sin_version(x.resto.trim_start_matches([')', ']', '.'])).is_empty()
        {
            let texto = r[..i].trim_end_matches([' ', '(', '[', '-', '–', '—']);
            return texto.contains(char::is_alphabetic).then_some((texto, x, matches!(antes, '(' | '[')));
        }
        antes = c;
    }
    None
}

/// Un renglón con texto, según dónde tiene la cita.
enum Renglon<'a> {
    Adelante(Cita<'a>),
    Atras(&'a str, Cita<'a>, bool),
    Texto(&'a str),
}

/// Lee «Juan 14:1-3» y su texto, antes o después de la cita, como lo copian los
/// sitios de la Biblia y como se escribe a mano. Un renglón vacío separa los que
/// la llevan antes de los que la llevan después.
fn entender(texto: &str, base: &Biblia) -> Result<BTreeMap<Lugar, String>, String> {
    let sola = |c: &Cita| sin_version(c.resto).is_empty();
    let mut grupos: Vec<Vec<Renglon>> = Vec::new();
    for r in texto.lines().map(|r| r.trim().trim_start_matches('\u{feff}')) {
        if r.is_empty() {
            grupos.push(Vec::new());
        } else if !r.starts_with("http") && !sin_version(r).is_empty() {
            let que = match cita(r) {
                Some(c) => Renglon::Adelante(c),
                None => al_final(r).map_or(Renglon::Texto(r), |(x, c, p)| Renglon::Atras(x, c, p)),
            };
            match grupos.last_mut() {
                Some(g) => g.push(que),
                None => grupos.push(vec![que]),
            }
        }
    }
    grupos.retain(|g| !g.is_empty());

    let puede_ir_atras = |g: &[Renglon]| {
        !matches!(g.first(), Some(Renglon::Adelante(_)))
            && !matches!(g.last(), Some(Renglon::Texto(_)))
            && g.iter().all(|r| !matches!(r, Renglon::Adelante(c) if !sola(c)))
    };
    // El texto y, en otro párrafo, su cita: va atrás si ninguna va adelante.
    let mut todos = grupos.iter().flatten();
    let siempre_atras = matches!(todos.next(), Some(Renglon::Texto(_)))
        && matches!(todos.next_back(), Some(Renglon::Adelante(c)) if sola(c))
        && todos.all(|r| !matches!(r, Renglon::Adelante(c) if !sola(c)) && !matches!(r, Renglon::Atras(..)));

    let mut hay = BTreeMap::new();
    let mut cuerpo = String::new();
    let mut abierta: Option<&Cita> = None;
    for g in &grupos {
        let esperando = abierta.is_some() && cuerpo.trim().is_empty();
        let atras = siempre_atras || (!esperando && puede_ir_atras(g));
        if atras && !siempre_atras {
            if let Some(a) = abierta.take() {
                repartir(a, &cuerpo, base, &mut hay)?;
            }
            cuerpo.clear();
        }
        for r in g {
            match r {
                Renglon::Adelante(c) if atras => repartir(c, &std::mem::take(&mut cuerpo), base, &mut hay)?,
                Renglon::Atras(x, c, _) if atras => {
                    cuerpo.push(' ');
                    cuerpo += x;
                    repartir(c, &std::mem::take(&mut cuerpo), base, &mut hay)?;
                }
                Renglon::Adelante(c) => {
                    if let Some(a) = abierta.replace(c) {
                        repartir(a, &cuerpo, base, &mut hay)?;
                    }
                    // Lo de antes de la primera cita es un título.
                    cuerpo = sin_version(c.resto).to_owned();
                }
                Renglon::Atras(x, c, entre_parentesis) => {
                    cuerpo.push(' ');
                    cuerpo += x;
                    // Una referencia del texto. Suelta puede ser de otro
                    // versículo: mejor preguntar que mezclar dos.
                    let igual = abierta.is_some_and(|a| (a.libro, a.cap, a.desde) == (c.libro, c.cap, c.desde));
                    if !igual && !entre_parentesis {
                        return Err(tf("pegados.mezclados", &[&pasaje(c)]));
                    }
                }
                Renglon::Texto(x) => {
                    cuerpo.push(' ');
                    cuerpo += x;
                }
            }
        }
    }
    if let Some(a) = abierta {
        repartir(a, &cuerpo, base, &mut hay)?;
    }
    if hay.is_empty() { Err(t("pegados.sin_citas").to_owned()) } else { Ok(hay) }
}

fn pasaje(c: &Cita) -> String {
    Pasaje { hasta: c.hasta, ..Pasaje::versiculo(c.libro, c.cap, c.desde) }.titulo()
}

/// Dónde está el número de ese versículo, entre espacios o pegado a su palabra
/// («2En la casa»), y dónde empieza su texto.
fn donde(texto: &str, n: u16) -> Option<(usize, usize)> {
    let mut antes = ' ';
    for (i, c) in texto.char_indices() {
        if c.is_ascii_digit() && !antes.is_alphanumeric() && !matches!(antes, ':' | '.' | ',') {
            let (x, resto) = numero(&texto[i..]).unwrap_or((0, ""));
            // «2:5» es otra cita, no el versículo 2.
            if x == n && !resto.starts_with([':', ',']) {
                return Some((i, texto.len() - resto.len()));
            }
        }
        antes = c;
    }
    None
}

fn repartir(c: &Cita, texto: &str, base: &Biblia, hay: &mut BTreeMap<Lugar, String>) -> Result<(), String> {
    let pasaje = pasaje(c);
    if (c.desde..=c.hasta).any(|v| base.versiculo(c.libro, c.cap, v).is_none()) {
        return Err(tf("pegados.no_existe", &[&pasaje]));
    }
    let mut resto = texto.trim();
    // El primero puede venir sin número, o con el del capítulo si es el 1.
    let primero = |n| donde(resto, n).filter(|(i, _)| resto[..*i].chars().all(|c| !c.is_alphanumeric()));
    if let Some((_, fin)) = primero(c.desde).or_else(|| (c.desde == 1).then(|| primero(c.cap)).flatten()) {
        resto = &resto[fin..];
    }
    for v in c.desde..=c.hasta {
        let este = if v == c.hasta {
            resto
        } else {
            let (i, fin) = donde(resto, v + 1).ok_or_else(|| tf("pegados.sin_numero", &[&pasaje, &(v + 1)]))?;
            let este = &resto[..i];
            resto = &resto[fin..];
            este
        };
        let este = limpiar(este.trim_start_matches(['.', ')', '-', ' ']));
        if !este.chars().any(char::is_alphabetic) {
            return Err(tf("pegados.vacio", &[&Pasaje::versiculo(c.libro, c.cap, v).titulo()]));
        }
        hay.insert((c.libro, c.cap, v), este);
    }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    // Textos inventados: los de verdad tienen dueño y no van en el repositorio.
    fn pegar(texto: &str) -> Result<Vec<(String, String)>, String> {
        let mut p = Pegados::default();
        p.pegar("RVR 95", texto, &Biblia::rv1909())?;
        Ok(p.todos().map(|((l, c, v), _, x)| (Pasaje::versiculo(l, c, v).titulo(), x.to_owned())).collect())
    }

    fn juntos(x: &[(&str, &str)]) -> Vec<(String, String)> {
        x.iter().map(|(a, b)| ((*a).to_owned(), (*b).to_owned())).collect()
    }

    #[test]
    fn como_lo_copian_los_sitios_y_a_mano() {
        let tres =
            juntos(&[("Juan 14:1", "Uno, con calma."), ("Juan 14:2", "Hay 12 casas."), ("Juan 14:3", "Vendrá.")]);
        for texto in ["Juan 14:1-3\nReina-Valera 1995\nUn título de sección\n", "Juan 14:1-3"] {
            assert!(pegar(texto).is_err(), "{texto}");
        }
        for texto in [
            "Juan 14:1-3\nReina-Valera 1995\n1 Uno, con calma. 2 Hay 12 casas. 3 Vendrá.",
            // El 1 de un capítulo sale con el número del capítulo.
            "Juan 14:1-3 (RVR1995)\n14 Uno, con calma. 2Hay 12 casas. 3Vendrá.\nhttps://ejemplo.org/x",
            // La cita después del texto.
            "Uno, con calma. 2 Hay 12 casas.\n3 Vendrá.\nJuan 14:1-3 RVR95\nhttps://ejemplo.org",
            "Jn 14:1 Uno, con calma.\nJn 14:2: Hay 12 casas.\nJn 14.3 — Vendrá.",
            "Versículos del sábado\n\nJuan 14:1\nUno, con calma.\nJuan 14:2–3\n2 Hay 12\ncasas. 3 Vendrá.",
        ] {
            assert_eq!(pegar(texto).unwrap(), tres, "{texto}");
        }
        // La cita al final del renglón, y las dos formas en lo mismo.
        for texto in [
            "Uno, con calma. Juan 14:1 RVR95\nHay 12 casas. (Juan 14:2)\nVendrá. — Juan 14:3",
            "Juan 14:1-2 (RVR95)\n1 Uno, con calma. 2 Hay 12 casas.\n\nVendrá. Juan 14:3",
            "Vendrá. Juan 14:3\n\nJuan 14:1-2\n\n1 Uno, con calma. 2 Hay 12 casas.",
            "Vendrá.\nJuan 14:3\n\nJuan 14:1 Uno, con calma.\nJuan 14:2 Hay 12 casas.",
            "Uno, con calma.\n\nJuan 14:1\n\nHay 12 casas.\n\nJuan 14:2\n\nVendrá.\n\nJuan 14:3",
        ] {
            assert_eq!(pegar(texto).unwrap(), tres, "{texto}");
        }
        let otro = pegar("1 Corintios 13:4 (RVR 95): El amor espera.").unwrap();
        assert_eq!(otro, juntos(&[("1 Corintios 13:4", "El amor espera.")]));
    }

    #[test]
    fn lo_que_no_se_entiende_se_nombra_y_no_cambia_nada() {
        let b = Biblia::rv1909();
        let mut p = Pegados::default();
        p.pegar("RVR 95", "Juan 3:16 Uno.", &b).unwrap();
        let antes = p.clone();
        for (texto, dice) in [
            ("Hola, ¿qué tal?", "cita"),
            ("Juan 14:1-3 Uno. 3 Tres.", "2"),
            ("Juan 3:99 Nada.", "Juan 3:99"),
            // Antes, el salmo quedaba adentro de Juan sin decir nada.
            ("Juan 14:1 Uno.\nUn faro. Salmos 23:1", "Salmos 23:1"),
            ("Juan 14:1-2 1 2 Dos.", "Juan 14:1"),
            ("Juan 3:17 Uno \u{202e}dos.", "U+202E"),
        ] {
            let e = p.pegar("RVR 95", texto, &b).unwrap_err();
            assert!(e.contains(dice), "{texto}: {e}");
            assert_eq!(p, antes);
        }
        assert!(p.pegar("NVI", "Juan 3:16 Uno.", &b).is_err());
    }

    /// Lo que piden sus dueños: 500 versículos, y menos de medio libro.
    #[test]
    fn no_se_pasa_de_lo_permitido() {
        let b = Biblia::rv1909();
        let capitulo = |libro: usize, c: u16| -> String {
            let vs = b.capitulo(libro, c).unwrap();
            (1..=vs.len()).map(|v| format!("{} {c}:{v} Texto.\n", LIBROS[libro].nombre)).collect()
        };
        let mut p = Pegados::default();
        // Judas tiene 25: con 13 ya es más de la mitad.
        let judas: Vec<_> = (1..=13).map(|v| format!("Judas 1:{v} Texto.")).collect();
        p.pegar("RVR 95", &judas[..12].join("\n"), &b).unwrap();
        assert!(p.pegar("RVR 95", &judas[12], &b).unwrap_err().contains("Judas"));
        let mut c = 1;
        let e = loop {
            if let Err(e) = p.pegar("RVR 95", &capitulo(18, c), &b) {
                break e;
            }
            c += 1;
        };
        assert!(p.len() <= MAX && p.len() > MAX - 80, "{}", p.len());
        assert!(e.contains("500"), "{e}");
        // Volver a pegar uno que ya está no suma. Otra versión lleva su cuenta.
        p.pegar("RVR 95", "Salmos 1:1 Otro.", &b).unwrap();
        p.pegar("TLA", &capitulo(18, 119), &b).unwrap();
    }

    #[test]
    fn salen_con_su_sigla_y_lo_demas_queda_igual() {
        let base = Biblia::rv1909();
        let mut p = Pegados::default();
        p.pegar("RVR 95", "Juan 3:16 Uno nuevo.", &base).unwrap();
        let b = p.sobre(&base);
        assert_eq!((b.versiculo(42, 3, 16), b.nombre_en(42, 3, 16)), (Some("Uno nuevo."), "(RVR 95)"));
        assert_eq!((b.versiculo(42, 3, 17), b.nombre_en(42, 3, 17)), (base.versiculo(42, 3, 17), "Reina-Valera 1909"));
        assert_eq!(b.nombre, base.nombre);
        assert!(p.quitar((42, 3, 16)) && !p.quitar((42, 3, 16)));
        assert_eq!(p.sobre(&base), base);
    }

    #[test]
    fn ida_y_vuelta_al_disco() {
        let b = Biblia::rv1909();
        let mut p = Pegados::default();
        p.pegar("RVR 95", "Juan 3:16-17 Uno. 17 Dos.", &b).unwrap();
        p.pegar("DHH", "1 Juan 4:8 Tres.", &b).unwrap();
        assert_eq!(Pegados::de_texto(&p.a_texto()), (p.clone(), 0));
        let tocado = format!("{}cualquier cosa\nNVI\tJuan 1:1\tx\nTLA\tJuan 1:60000\tx\n", p.a_texto());
        assert_eq!(Pegados::de_texto(&tocado), (p, 3));
    }
}
