//! El programa que llegó por mensaje: himnos, canciones y citas de un texto.

use super::*;
use crate::libros::{self, normalizar};

/// Cuánto de lo que no se entendió se nombra en el aviso.
const MAX_DUDAS: usize = 4;

impl Mesa {
    pub(super) fn pegar(&mut self, texto: &str, seccion: Option<usize>) {
        let (hay, dudas, notas) = self.leer_pegado(texto);
        let mut nombres = dudas.iter().take(MAX_DUDAS).map(|d| format!("«{d}»")).collect::<Vec<_>>().join(", ");
        if dudas.len() > MAX_DUDAS {
            nombres += &tf("y_mas", &[&(dudas.len() - MAX_DUDAS)]);
        }
        let no_entro = (!dudas.is_empty()).then(|| tf("lista.no_se_entendio", &[&nombres]));
        let no_entro = no_entro.into_iter().chain(notas.into_iter().take(1)).reduce(|a, b| format!("{a} {b}"));
        if hay.is_empty() {
            return self.avisar_problema(no_entro.unwrap_or_else(|| t("lista.sin_citas").into()));
        }
        self.listo_el_formulario();
        self.agregar(hay, seccion);
        if let Some(d) = no_entro {
            let entro = self.aviso.as_ref().map(|a| a.texto.clone()).unwrap_or_default();
            self.avisar_problema(format!("{entro} {d}"));
        }
    }

    /// Lo que entra, lo que no se entendió y lo que conviene mirar.
    fn leer_pegado(&self, texto: &str) -> (Vec<Cosa>, Vec<String>, Vec<String>) {
        let titulos: HashMap<String, u16> =
            self.himnario.todos().iter().map(|h| (cancion::clave(&h.nombre), h.numero)).collect();
        let (mut hay, mut dudas, mut notas) = (Vec::<Cosa>::new(), Vec::new(), Vec::new());
        for r in cita::sin_numeracion(&cancion::limpiar(texto)).split(['\n', '\t']) {
            let r = r.trim().trim_start_matches(['-', '*', '•', '–']).trim();
            let leido = match self.por_su_titulo(r, &titulos) {
                Some(c) => vec![c],
                None => {
                    let ya = dudas.len();
                    let hay = self.himnos_y_citas(r, &mut dudas);
                    // Un himno que no se reconoció no se pierde callado.
                    if hay.is_empty() && dudas.len() == ya && r.split_whitespace().next().is_some_and(es_himno) {
                        dudas.push(r.chars().take(60).collect());
                    }
                    notas.extend(self.puede_ser_de_una_lista(r));
                    hay
                }
            };
            for c in leido {
                if hay.last().is_none_or(|h| !h.es_lo_mismo(&c)) {
                    hay.push(c);
                }
            }
        }
        (hay, dudas, notas)
    }

    /// «1. Juan 4:8» se lee 1 Juan, pero el 1 puede ser de una lista. Juan es el
    /// único que está con número y sin número.
    fn puede_ser_de_una_lista(&self, r: &str) -> Option<String> {
        let ps: Vec<&str> = r.split_whitespace().collect();
        let es_juan = |p: &str| libros::exacto(&libros::clave(p)) == Some(crate::estado::JUAN);
        let x = ps.windows(3).find(|w| matches!(w[0], "1." | "2." | "3.") && es_juan(w[1]))?.join(" ");
        match cita::leer(&x, &self.e.biblia) {
            Lectura::Pasaje(p) => Some(tf("lista.se_leyo", &[&x, &p.titulo_en(self.e.biblia.idioma())])),
            _ => None,
        }
    }

    /// Un renglón que es el título de una canción o de un himno. También
    /// «3. Sublime gracia» y «canción: Sublime gracia».
    fn por_su_titulo(&self, r: &str, himnos: &HashMap<String, u16>) -> Option<Cosa> {
        let sin_numero =
            r.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start_matches(['.', ')', ' ', '-', '–']);
        let sin_rotulo = r.strip_prefix(cancion::CANTO).unwrap_or(r);
        // «Himno de apertura: Firmes» y «Himno Firmes».
        let de_himno = r.split_once(' ').filter(|(p, _)| es_himno(p)).map_or("", |(_, x)| x.trim());
        let tras_los_dos_puntos = de_himno.split_once(':').map_or("", |(_, x)| x.trim());
        let sin_comillas = |x: &'_ str| x.trim_matches(['"', '«', '»', '“', '”']).to_owned();
        let (de_himno, tras) = (sin_comillas(de_himno), sin_comillas(tras_los_dos_puntos));
        [r, sin_numero, sin_rotulo, &de_himno, &tras].iter().filter(|x| !x.is_empty()).find_map(|x| {
            let canto = self.e.cancion(x).map(|c| Cosa::Canto(c.titulo().into()));
            let himno = || himnos.get(&cancion::clave(x)).and_then(|n| self.himnario.himno(*n)).map(|h| h.cosa());
            canto.or_else(himno)
        })
    }

    fn himnos_y_citas(&self, r: &str, dudas: &mut Vec<String>) -> Vec<Cosa> {
        let mut hay = Vec::new();
        let citas = |texto: &[&str], hay: &mut Vec<Cosa>, dudas: &mut Vec<String>| {
            let (ps, ds) = cita::leer_texto(&texto.join(" "), &self.e.biblia);
            hay.extend(ps.into_iter().map(Cosa::Pasaje));
            dudas.extend(ds);
        };
        let ps = separar_numeros(r);
        let (mut desde, mut i) = (0, 0);
        while i < ps.len() {
            let Some((numeros, fin)) = himnos_desde(&ps, i) else {
                i += 1;
                continue;
            };
            citas(&ps[desde..i], &mut hay, dudas);
            if numeros.is_empty() {
                dudas.push(ps[i..fin].join(" "));
            }
            for n in numeros {
                match self.himnario.himno(n) {
                    Some(h) => hay.push(h.cosa()),
                    None => dudas.push(tf("himno.nombre", &[&n])),
                }
            }
            (desde, i) = (fin, fin);
        }
        citas(&ps[desde..], &mut hay, dudas);
        hay
    }
}

fn palabra(p: &str) -> String {
    normalizar(p).trim_matches(|c: char| !c.is_alphanumeric()).to_owned()
}

fn es_himno(p: &str) -> bool {
    matches!(palabra(p).as_str(), "himno" | "himnos" | "him" | "hymn" | "hymns")
}

/// Lo que se escribe entre «himno» y su número: «inicial», «de apertura», «N°».
fn une_con_el_numero(p: &str) -> bool {
    const UNEN: [&str; 38] = [
        "",
        "n",
        "nº",
        "no",
        "nro",
        "num",
        "numero",
        "number",
        "de",
        "del",
        "la",
        "el",
        "para",
        "ha",
        "inicial",
        "final",
        "apertura",
        "entrada",
        "bienvenida",
        "clausura",
        "cierre",
        "salida",
        "despedida",
        "alabanza",
        "adoracion",
        "ofrenda",
        "ofrendas",
        "oracion",
        "respuesta",
        "tema",
        "lema",
        "especial",
        "congregacional",
        "consagracion",
        "opening",
        "closing",
        "primer",
        "ultimo",
    ];
    UNEN.contains(&palabra(p).as_str())
}

/// Las palabras, con los números de los himnos sueltos: «himno 5,1 Juan 4:8»,
/// «himno 5- Salmo 23», «himnos 5,331» y «N°331».
fn separar_numeros(r: &str) -> Vec<&str> {
    const SIGNOS: [char; 8] = [',', ';', '/', '-', '–', '—', '.', ':'];
    let ps: Vec<&str> = r.split_whitespace().collect();
    let cifra = |c: char| c.is_ascii_digit();
    let (mut hecho, mut de_himno) = (Vec::new(), false);
    for (i, p) in ps.iter().enumerate() {
        let (marca, n) = p.split_at(p.find(cifra).unwrap_or(p.len()));
        de_himno = es_himno(p)
            || matches!(marca, "h" | "H" | "h." | "H." | "HA" | "#")
            || de_himno && (!n.is_empty() || *p == "y" || une_con_el_numero(p));
        let mut resto = *p;
        if de_himno && matches!(&*normalizar(marca), "n°" | "nº" | "n." | "no." | "nro.") && !n.is_empty() {
            hecho.push(marca);
            resto = n;
        }
        while de_himno && let Some(c) = resto.find(SIGNOS).filter(|&c| resto[..c].ends_with(cifra)) {
            let signo = resto[c..].chars().next().map_or(1, char::len_utf8);
            let sigue = &resto[c + signo..];
            // «5-7» y «5/331» no se sabe qué son; «del 12/1» es una fecha.
            let separa = resto[c..].starts_with([',', ';'])
                || !sigue.starts_with(cifra)
                || cita::empieza_con_el_numero(sigue, &ps[i + 1..]) && !(i > 0 && ps[i - 1] == "del");
            if !separa {
                break;
            }
            if resto[c..].starts_with(['/', '-', '–', '—']) {
                hecho.extend([&resto[..c], &resto[c..c + signo]]);
            } else {
                hecho.push(&resto[..c + signo]);
            }
            resto = sigue;
        }
        if !resto.is_empty() {
            hecho.push(resto);
        }
        if !n.is_empty() {
            de_himno = p.ends_with([',', ';']) || ps.get(i + 1).is_some_and(|y| *y == "y");
        }
    }
    hecho
}

/// «Himno 331», «himno inicial: N° 5», «himnos 5, 12 y 331», «#331», «h331»,
/// «H. 331» o «HA 331» en esa palabra: los números y dónde terminan. Sin
/// números si no se sabe de quién es: «Himno 1 Juan 4:8».
pub(super) fn himnos_desde(ps: &[&str], i: usize) -> Option<(Vec<u16>, usize)> {
    let numero = |p: &str| {
        let p = p.trim_start_matches('#').trim_end_matches(['.', ',', ':', ';', ')']);
        (!p.starts_with('+')).then(|| p.parse::<u16>().ok()).flatten()
    };
    let corto = |p: &str| matches!(p.trim_end_matches('.'), "h" | "H" | "HA");
    let mut k = i;
    if let Some(n) = ps[i].strip_prefix(['h', 'H']).filter(|n| n.starts_with(|c: char| c.is_ascii_digit())) {
        return Some((vec![numero(n)?], i + 1));
    }
    if !ps[i].starts_with('#') {
        if !es_himno(ps[i]) && !corto(ps[i]) {
            return None;
        }
        k += 1;
        // Una coma corta: «Himno, Salmos 23».
        let hasta = if es_himno(ps[i]) && !ps[i].ends_with(',') { i + 5 } else { k };
        while k < hasta && ps.get(k).is_some_and(|p| !p.starts_with('#') && une_con_el_numero(p)) {
            k += 1;
        }
    }
    let es_el_numero = |p: &str| matches!(&*palabra(p), "n" | "nº" | "no" | "nro" | "num" | "numero" | "number");
    if let Some((libro, fin)) = cita::libro_con_su_numero(ps, k).filter(|_| k > i && !es_el_numero(ps[k - 1])) {
        let es_juan = libros::LIBROS[libro].codigo.ends_with("JN");
        return (es_juan && !ps[k - 1].ends_with([':', ','])).then(|| (Vec::new(), fin));
    }
    let mut hay = vec![numero(ps.get(k)?)?];
    k += 1;
    loop {
        let y = ps.get(k).is_some_and(|p| *p == "y");
        let otro = ps.get(k + usize::from(y)).filter(|_| y || ps[k - 1].ends_with([',', ';'])).and_then(|p| numero(p));
        // «Himno 5, 1 Juan 4:8»: ese 1 es del libro.
        let otro = otro.filter(|_| cita::libro_con_su_numero(ps, k + usize::from(y)).is_none());
        let Some(n) = otro else { return Some((hay, k)) };
        hay.push(n);
        k += 1 + usize::from(y);
    }
}
