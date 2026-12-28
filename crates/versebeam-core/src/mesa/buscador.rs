//! Un solo buscador para todo: Biblia, himnos, canciones, videos y programa.

use super::*;

/// Cuántos de cada clase se ofrecen.
const MAX_POR_CLASE: usize = 6;

/// Algo encontrado. Se ofrecen agrupados, en el orden en que se recorren.
#[derive(Clone, Debug, PartialEq)]
pub struct Hallado {
    pub cosa: Cosa,
    /// La estrofa que lo dice.
    pub i: usize,
    pub fila: Option<u32>,
    /// Un renglón para reconocerlo.
    pub texto: String,
}

impl Mesa {
    pub(super) fn escribir(&mut self, texto: &str) {
        let texto: String = texto.chars().take(MAX_CONSULTA).collect();
        if self.consulta.is_empty() && !texto.is_empty() {
            self.antes = Some((self.listo.clone(), self.pagina.clone()));
        }
        self.por_voz = None;
        self.aviso = None;
        self.elegido_en = None;
        self.consulta = texto;
        self.rebuscar();
    }

    /// Busca otra vez lo escrito: cambió, o cambió lo que hay para encontrar.
    pub(super) fn rebuscar(&mut self) {
        self.marcado = 0;
        self.hallados.clear();
        self.exacta = false;
        if self.consulta.is_empty() {
            self.lectura = Lectura::Vacia;
            // Se borró lo escrito: todo queda como antes de escribir.
            if let Some((listo, pagina)) = self.antes.take() {
                (self.listo, self.pagina) = (listo, pagina);
                self.cuidar_pagina();
            }
            return;
        }
        let antes = self.antes.clone().unwrap_or((None, Pagina::Inicio));
        if let Some(cosa) = self.himno_escrito() {
            self.lectura = Lectura::Vacia;
            self.exacta = true;
            self.abrir_pagina_de(&cosa);
            self.listo = Some(Listo::de(cosa));
            return;
        }
        self.lectura = cita::leer(&self.consulta, &self.e.biblia);
        if let Lectura::Pasaje(p) = self.lectura {
            self.exacta = true;
            self.abrir_pagina_de(&Cosa::Pasaje(p));
            self.listo = Some(Listo::de(Cosa::Pasaje(p)));
            return;
        }
        (self.listo, self.pagina) = antes;
        self.hallados = self.juntar();
    }

    /// Cambió la Biblia o el himnario: lo escrito se lee otra vez.
    pub(super) fn releer(&mut self) {
        if !self.consulta.is_empty() {
            self.rebuscar();
        }
    }

    pub(super) fn limpiar_busqueda(&mut self) {
        self.consulta.clear();
        self.hallados.clear();
        self.marcado = 0;
        self.exacta = false;
        self.antes = None;
        self.elegido_en = None;
        self.lectura = Lectura::Vacia;
    }

    /// «h331», «himno 331» o el número solo.
    fn himno_escrito(&self) -> Option<Cosa> {
        let q = self.consulta.trim().to_lowercase();
        let n = ["himno", "hymn", "h", "#"].iter().find_map(|p| q.strip_prefix(p)).unwrap_or(&q);
        let n = n.trim_start_matches(['.', ' ']);
        self.himnario.himno(n.parse().ok()?).map(|h| h.cosa())
    }

    /// Todo lo que dice algo así. El orden es el de la pantalla: por título
    /// (himnos y canciones), el programa y los archivos, la Biblia y, al final,
    /// lo que solo lo dice en la letra.
    fn juntar(&self) -> Vec<Hallado> {
        let pasajes = |ps: &[Pasaje]| -> Vec<Hallado> {
            let texto =
                |p: &Pasaje| self.e.biblia.versiculo(p.libro, p.capitulo, p.desde).unwrap_or_default().to_owned();
            ps.iter().map(|p| Hallado { cosa: Cosa::Pasaje(*p), i: 0, fila: None, texto: texto(p) }).collect()
        };
        let frases = match &self.lectura {
            // Una cita con más de una lectura: se elige entre esas.
            Lectura::Opciones(o) => return pasajes(o),
            Lectura::Frases(f) => pasajes(f),
            _ => Vec::new(),
        };
        let renglon = |c: &Cancion, i: usize| {
            c.estrofas().get(i).or(c.estrofas().first()).map(|e| e.renglones.join(" ")).unwrap_or_default()
        };
        let canto = |(c, i): cancion::Hallada| Hallado {
            texto: renglon(&c, i),
            cosa: Cosa::Canto(c.titulo().into()),
            i,
            fila: None,
        };
        let himno = |(c, i): cancion::Hallada| {
            let texto = renglon(&c, i);
            self.himnario.de_letra(&c).map(|h| Hallado { cosa: h.cosa(), i, fila: None, texto })
        };
        let (himnos, himnos_letra) = cancion::buscar(self.himnario.letras(), &self.consulta);
        let (cantos, cantos_letra) = cancion::buscar(&self.e.canciones, &self.consulta);
        let mut hay: Vec<Hallado> = himnos.into_iter().filter_map(himno).collect();
        hay.extend(cantos.into_iter().map(canto));
        hay.extend(self.medios_que_dicen());
        hay.extend(frases);
        hay.extend(himnos_letra.into_iter().filter_map(himno));
        hay.extend(cantos_letra.into_iter().map(canto));
        hay
    }

    /// Los archivos, y lo del programa que no es texto, por su nombre.
    fn medios_que_dicen(&self) -> Vec<Hallado> {
        let buscadas = crate::buscar::palabras(&self.consulta);
        let Some((ultima, enteras)) = buscadas.split_last() else { return Vec::new() };
        if buscadas.concat().chars().count() < 2 {
            return Vec::new();
        }
        let dice = |titulo: &str| {
            let ps = crate::buscar::palabras(titulo);
            enteras.iter().all(|b| ps.contains(b)) && ps.iter().any(|p| p.starts_with(ultima.as_str()))
        };
        let mut hay: Vec<Hallado> = Vec::new();
        let del_programa =
            self.programa.filas().filter(|f| !matches!(f.cosa, Cosa::Pasaje(_) | Cosa::Canto(_) | Cosa::Himno { .. }));
        let del_programa = del_programa.map(|f| (f.cosa.clone(), Some(f.id)));
        let biblioteca = self.biblioteca.iter().map(|m| (Cosa::Medio(m.clone()), None));
        for (cosa, fila) in del_programa.chain(biblioteca).chain([(Cosa::Portada, None)]) {
            if dice(&cosa.titulo()) && !hay.iter().any(|h| h.cosa.es_lo_mismo(&cosa)) {
                let texto = match &cosa {
                    Cosa::Aviso { texto, .. } => texto.replace('\n', " "),
                    _ => String::new(),
                };
                hay.push(Hallado { cosa, i: 0, fila, texto });
                if hay.len() == MAX_POR_CLASE {
                    break;
                }
            }
        }
        hay
    }
}
