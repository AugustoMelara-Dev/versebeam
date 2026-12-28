//! El programa que llegó por mensaje: himnos, canciones y citas de un texto.

use super::*;
use crate::libros::normalizar;

/// Cuánto de lo que no se entendió se nombra en el aviso.
const MAX_DUDAS: usize = 4;

impl Mesa {
    pub(super) fn pegar(&mut self, texto: &str, seccion: Option<usize>) {
        let (hay, dudas) = self.leer_pegado(texto);
        let mut nombres = dudas.iter().take(MAX_DUDAS).map(|d| format!("«{d}»")).collect::<Vec<_>>().join(", ");
        if dudas.len() > MAX_DUDAS {
            nombres += &tf("y_mas", &[&(dudas.len() - MAX_DUDAS)]);
        }
        let no_entro = (!dudas.is_empty()).then(|| tf("lista.no_se_entendio", &[&nombres]));
        if hay.is_empty() {
            return self.avisar_problema(no_entro.unwrap_or_else(|| t("lista.sin_citas").into()));
        }
        self.formulario = false;
        self.agregar(hay, seccion);
        if let Some(d) = no_entro {
            let entro = self.aviso.as_ref().map(|a| a.texto.clone()).unwrap_or_default();
            self.avisar_problema(format!("{entro} {d}"));
        }
    }

    fn leer_pegado(&self, texto: &str) -> (Vec<Cosa>, Vec<String>) {
        let titulos: HashMap<String, u16> =
            self.himnario.himnos().iter().map(|h| (cancion::clave(&h.nombre), h.numero)).collect();
        let (mut hay, mut dudas) = (Vec::<Cosa>::new(), Vec::new());
        for r in cancion::limpiar(texto).split(['\n', '\t']) {
            let r = r.trim().trim_start_matches(['-', '*', '•', '–']).trim();
            let leido = match self.por_su_titulo(r, &titulos) {
                Some(c) => vec![c],
                None => self.himnos_y_citas(r, &mut dudas),
            };
            for c in leido {
                if hay.last().is_none_or(|h| !h.es_lo_mismo(&c)) {
                    hay.push(c);
                }
            }
        }
        (hay, dudas)
    }

    /// Un renglón que es el título de una canción o de un himno. También
    /// «3. Sublime gracia» y «canción: Sublime gracia».
    fn por_su_titulo(&self, r: &str, himnos: &HashMap<String, u16>) -> Option<Cosa> {
        let sin_numero =
            r.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start_matches(['.', ')', ' ', '-', '–']);
        let sin_rotulo = r.strip_prefix(cancion::CANTO).unwrap_or(r);
        [r, sin_numero, sin_rotulo].iter().filter(|x| !x.is_empty()).find_map(|x| {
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
        let ps: Vec<&str> = r.split_whitespace().collect();
        let (mut desde, mut i) = (0, 0);
        while i < ps.len() {
            let Some((numeros, fin)) = himnos_desde(&ps, i) else {
                i += 1;
                continue;
            };
            citas(&ps[desde..i], &mut hay, dudas);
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

/// «Himno 331», «himno N° 5», «himnos 5, 12 y 331» o «#331» en esa palabra: los
/// números y dónde terminan.
fn himnos_desde(ps: &[&str], i: usize) -> Option<(Vec<u16>, usize)> {
    let numero = |p: &str| p.trim_start_matches('#').trim_end_matches(['.', ',', ':', ';', ')']).parse::<u16>().ok();
    let palabra = |p: &str| normalizar(p).trim_matches(|c: char| !c.is_alphanumeric()).to_owned();
    let mut k = i;
    if !ps[i].starts_with('#') {
        if !matches!(palabra(ps[i]).as_str(), "himno" | "himnos" | "hymn" | "hymns") {
            return None;
        }
        k += 1;
        if ps.get(k).is_some_and(|p| matches!(palabra(p).as_str(), "n" | "nº" | "no" | "nro" | "num" | "numero" | ""))
        {
            k += 1;
        }
    }
    let mut hay = vec![numero(ps.get(k)?)?];
    k += 1;
    loop {
        let y = ps.get(k).is_some_and(|p| *p == "y");
        let otro = ps.get(k + usize::from(y)).filter(|_| y || ps[k - 1].ends_with(',')).and_then(|p| numero(p));
        let Some(n) = otro else { return Some((hay, k)) };
        hay.push(n);
        k += 1 + usize::from(y);
    }
}
