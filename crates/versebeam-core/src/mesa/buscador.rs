//! Un solo buscador para todo: Biblia, himnos, canciones, videos y programa.

use super::*;

/// Cuántos de cada clase se ofrecen.
const MAX_POR_CLASE: usize = 6;
/// Cuántas listas de antes se recuerdan: más letras que estas no llegan a viajar
/// a la vez.
const MAX_ANTERIORES: usize = 16;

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

/// El número de lo escrito, y si decía que era un himno.
fn numero_de_himno(consulta: &str) -> Option<(u16, bool)> {
    let q = consulta.trim().to_lowercase();
    let dicho = ["himno", "hymn", "h", "#"].iter().find_map(|p| q.strip_prefix(p));
    let n = dicho.unwrap_or(&q).trim_start_matches(['.', ' ']);
    if let Ok(n) = n.parse() {
        return Some((n, dicho.is_some()));
    }
    // «himno: 61» y «Himno No. 61», como al pegar.
    let ps: Vec<&str> = consulta.split_whitespace().collect();
    ps.first()?;
    match pegar::himnos_desde(&ps, 0)? {
        (numeros, fin) if numeros.len() == 1 && fin == ps.len() => Some((numeros[0], true)),
        _ => None,
    }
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
        self.otra_lista();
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
        if let Some(cosa) = self.himno_escrito(&self.consulta) {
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
        self.hallados = self.juntar(&self.consulta, &self.lectura, &self.biblioteca);
        if let (Lectura::Problema(_), Some(p)) = (&self.lectura, self.himno_que_no_esta(&self.consulta)) {
            self.lectura = Lectura::Problema(p);
        }
    }

    /// La que había queda a mano: el que toca puede estar viéndola todavía.
    fn otra_lista(&mut self) {
        self.marcado = 0;
        if self.hallados.is_empty() {
            return;
        }
        if self.anteriores.len() == MAX_ANTERIORES {
            self.anteriores.pop_front();
        }
        self.anteriores.push_back((self.lista, std::mem::take(&mut self.hallados)));
        self.lista += 1;
    }

    /// Cambió la Biblia, el himnario o una canción: lo escrito se lee otra vez,
    /// y de las listas de antes no sale nada.
    pub(super) fn releer(&mut self) {
        if !self.consulta.is_empty() {
            self.rebuscar();
        }
        self.anteriores.clear();
    }

    pub(super) fn limpiar_busqueda(&mut self) {
        self.consulta.clear();
        self.otra_lista();
        self.exacta = false;
        self.antes = None;
        self.elegido_en = None;
        self.lectura = Lectura::Vacia;
    }

    /// Lo mismo que el buscador, sin tocar lo que el operador está escribiendo.
    /// Es para el celular: lo de la carpeta de descargas que nadie puso en el
    /// programa no se nombra, puede ser privado.
    /// El error dice por qué no se entiende.
    pub fn buscar_aparte(&self, consulta: &str) -> Result<Vec<Hallado>, String> {
        let consulta: String = consulta.chars().take(MAX_CONSULTA).collect();
        let uno = |cosa| Ok(vec![Hallado { cosa, i: 0, fila: None, texto: String::new() }]);
        if let Some(cosa) = self.himno_escrito(&consulta) {
            return uno(cosa);
        }
        let lectura = cita::leer(&consulta, &self.e.biblia);
        if let Lectura::Pasaje(p) = lectura {
            let texto = self.e.biblia.versiculo(p.libro, p.capitulo, p.desde).unwrap_or_default().to_owned();
            return Ok(vec![Hallado { cosa: Cosa::Pasaje(p), i: 0, fila: None, texto }]);
        }
        let hay = self.juntar(&consulta, &lectura, &[]);
        match lectura {
            Lectura::Problema(p) if hay.is_empty() => Err(self.himno_que_no_esta(&consulta).unwrap_or(p)),
            _ => Ok(hay),
        }
    }

    /// «h331», «himno 331» o el número solo.
    fn himno_escrito(&self, consulta: &str) -> Option<Cosa> {
        let (n, _) = numero_de_himno(consulta)?;
        self.himnario.himno(n).map(|h| h.cosa())
    }

    /// Pidió un himno por su número y no está: eso hay que decir, no que «h»
    /// no es un libro.
    fn himno_que_no_esta(&self, consulta: &str) -> Option<String> {
        let (n, _) = numero_de_himno(consulta).filter(|(_, lo_dice)| *lo_dice)?;
        self.himnario.falta(n)
    }

    /// Todo lo que dice algo así. El orden es el de la pantalla: por título
    /// (himnos y canciones), el programa y los archivos, la Biblia y, al final,
    /// lo que solo lo dice en la letra.
    fn juntar(&self, consulta: &str, lectura: &Lectura, biblioteca: &[Medio]) -> Vec<Hallado> {
        let pasajes = |ps: &[Pasaje]| -> Vec<Hallado> {
            let texto =
                |p: &Pasaje| self.e.biblia.versiculo(p.libro, p.capitulo, p.desde).unwrap_or_default().to_owned();
            ps.iter().map(|p| Hallado { cosa: Cosa::Pasaje(*p), i: 0, fila: None, texto: texto(p) }).collect()
        };
        let frases = match lectura {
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
        let (himnos, himnos_letra) = cancion::buscar(self.himnario.letras(), consulta);
        let (cantos, cantos_letra) = cancion::buscar(&self.e.canciones, consulta);
        let mut hay: Vec<Hallado> = himnos.into_iter().filter_map(himno).collect();
        hay.extend(cantos.into_iter().map(canto));
        hay.extend(self.medios_que_dicen(consulta, biblioteca));
        hay.extend(frases);
        hay.extend(himnos_letra.into_iter().filter_map(himno));
        hay.extend(cantos_letra.into_iter().map(canto));
        hay
    }

    /// Los archivos, y lo del programa que no es texto, por su nombre.
    fn medios_que_dicen(&self, consulta: &str, biblioteca: &[Medio]) -> Vec<Hallado> {
        let buscadas = crate::buscar::palabras(consulta);
        let Some((ultima, enteras)) = buscadas.split_last() else { return Vec::new() };
        if buscadas.concat().chars().count() < 2 {
            return Vec::new();
        }
        let dice = |titulo: &str| {
            let ps = crate::buscar::palabras(titulo);
            enteras.iter().all(|b| ps.contains(b)) && ps.iter().any(|p| p.starts_with(ultima.as_str()))
        };
        let mut hay: Vec<Hallado> = Vec::new();
        // Lo de texto ya se buscó, y un momento no tiene nada para mandar.
        let otro = |c: &Cosa| matches!(c, Cosa::Pasaje(_) | Cosa::Canto(_) | Cosa::Himno { .. } | Cosa::Momento { .. });
        let del_programa = self.programa.filas().filter(|f| !otro(&f.cosa));
        let del_programa = del_programa.map(|f| (f.cosa.clone(), Some(f.id)));
        let biblioteca = biblioteca.iter().map(|m| (Cosa::Medio(m.clone()), None));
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
