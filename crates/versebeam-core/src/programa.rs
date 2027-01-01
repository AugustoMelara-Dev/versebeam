//! El programa del culto: secciones con lo que se va a mostrar, en orden.
//!
//! Se guarda como texto simple, para leerlo y corregirlo también a mano.

use crate::cancion::{self, Item, limpiar};
use crate::cita::Pasaje;
use crate::libros::Idioma;
use crate::textos::{t, tf};

/// Cuántas cosas entran en un programa.
pub const MAX_FILAS: usize = 500;
pub const MAX_SECCIONES: usize = 20;
/// Letras del nombre de una sección, de un título o de una hora.
const MAX_NOMBRE: usize = 80;
/// Lo que puede durar una cuenta o un momento.
const MAX_MINUTOS: u16 = 600;
/// Letras de una bienvenida o de un anuncio corto.
pub const MAX_AVISO: usize = 600;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "camelCase"))]
pub enum Clase {
    Video,
    Audio,
    Imagen,
    Pdf,
}

impl Clase {
    const TODAS: [(Clase, &'static str, &'static [&'static str]); 4] = [
        (Clase::Video, "video", &["mp4", "m4v", "webm", "mov"]),
        (Clase::Audio, "audio", &["mp3", "m4a", "wav", "ogg", "flac", "aac"]),
        (Clase::Imagen, "imagen", &["jpg", "jpeg", "png", "webp", "bmp", "gif"]),
        (Clase::Pdf, "pdf", &["pdf"]),
    ];

    /// Qué es un archivo, por su extensión.
    pub fn de_archivo(nombre: &str) -> Option<Self> {
        let ext = nombre.rsplit_once('.')?.1.to_lowercase();
        Self::TODAS.iter().find(|(_, _, exts)| exts.contains(&ext.as_str())).map(|(c, ..)| *c)
    }

    pub fn extensiones(self) -> &'static [&'static str] {
        Self::TODAS.iter().find(|(c, ..)| *c == self).map_or(&[], |(_, _, e)| e)
    }

    /// Todo lo que se puede agregar, para el diálogo.
    pub fn todas_las_extensiones() -> Vec<&'static str> {
        Self::TODAS.iter().flat_map(|(_, _, e)| e.iter().copied()).collect()
    }

    fn clave(self) -> &'static str {
        Self::TODAS.iter().find(|(c, ..)| *c == self).map_or("", |(_, k, _)| k)
    }

    fn de_clave(k: &str) -> Option<Self> {
        Self::TODAS.iter().find(|(_, x, _)| *x == k).map(|(c, ..)| *c)
    }
}

/// «Uno», «Dos» y «Tres»; de muchos, los primeros y cuántos más.
pub fn nombrar(nombres: &[&str]) -> String {
    const A_LA_VISTA: usize = 3;
    let entre: Vec<String> = nombres.iter().take(A_LA_VISTA).map(|n| tf("entre_comillas", &[n])).collect();
    match (&entre[..], nombres.len().saturating_sub(A_LA_VISTA)) {
        ([], _) => String::new(),
        ([uno], _) => uno.clone(),
        ([resto @ .., ultimo], 0) => tf("lista.y", &[&resto.join(", "), ultimo]),
        (todos, mas) => todos.join(", ") + &tf("y_mas", &[&mas]),
    }
}

/// Un archivo de la iglesia. Acá solo está su nombre: la app lo abre.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Medio {
    pub clase: Clase,
    pub titulo: String,
    pub ruta: String,
    /// Cuánto dura, si ya se sabe.
    pub segundos: Option<u32>,
}

/// Hasta cuándo cuenta la cuenta regresiva.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "camelCase"))]
pub enum Hasta {
    /// Tantos minutos desde que se manda.
    Minutos(u16),
    /// Una hora del día, en minutos desde la medianoche.
    Hora(u16),
}

/// Algo que se puede preparar, poner en el programa y mandar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cosa {
    Pasaje(Pasaje),
    /// Una canción de la iglesia, por su título.
    Canto(String),
    /// Un himno del himnario. El nombre es para leer el programa aunque la
    /// carpeta del himnario no esté.
    Himno {
        numero: u16,
        nombre: String,
    },
    Portada,
    /// Bienvenida, despedida o un anuncio corto: se escribe en el programa.
    Aviso {
        titulo: String,
        texto: String,
    },
    Cuenta {
        titulo: String,
        hasta: Hasta,
    },
    Medio(Medio),
    /// Oración, sermón, ofrenda: pasa en el culto y no en el proyector. Nunca
    /// se manda (ADR 0015).
    Momento {
        nombre: String,
        /// Quién lo hace. Puede faltar.
        quien: String,
        minutos: Option<u16>,
    },
}

impl Cosa {
    /// Con los libros en español, como va en los archivos.
    pub fn titulo(&self) -> String {
        self.titulo_en(Idioma::Espanol)
    }

    /// Como se muestra mientras se lee una Biblia en ese idioma.
    pub fn titulo_en(&self, idioma: Idioma) -> String {
        match self {
            Cosa::Pasaje(p) => p.titulo_en(idioma),
            Cosa::Canto(c) => c.clone(),
            Cosa::Himno { numero, nombre } if nombre.is_empty() => numero.to_string(),
            Cosa::Himno { numero, nombre } => format!("{numero}. {nombre}"),
            Cosa::Portada => t("portada").into(),
            Cosa::Aviso { titulo, .. } | Cosa::Cuenta { titulo, .. } => titulo.clone(),
            Cosa::Medio(m) => m.titulo.clone(),
            Cosa::Momento { nombre, .. } => nombre.clone(),
        }
    }

    /// Un momento del culto. Sin nombre no es nada.
    pub fn momento(n: &str, quien: &str, minutos: Option<u16>) -> Option<Self> {
        let minutos = minutos.filter(|m| *m > 0).map(|m| m.min(MAX_MINUTOS));
        Some(nombre(n)).filter(|n| !n.is_empty()).map(|n| Cosa::Momento { nombre: n, quien: nombre(quien), minutos })
    }

    pub fn es_momento(&self) -> bool {
        matches!(self, Cosa::Momento { .. })
    }

    /// La misma cosa, aunque el título se haya vuelto a escribir distinto.
    pub fn es_lo_mismo(&self, otra: &Cosa) -> bool {
        match (self, otra) {
            (Cosa::Pasaje(a), Cosa::Pasaje(b)) => Pasaje { turnos: a.turnos, ..*b } == *a,
            (Cosa::Canto(a), Cosa::Canto(b)) => cancion::clave(a) == cancion::clave(b),
            (Cosa::Himno { numero: a, .. }, Cosa::Himno { numero: b, .. }) => a == b,
            (Cosa::Medio(a), Cosa::Medio(b)) => (a.clase, &a.ruta) == (b.clase, &b.ruta),
            _ => self == otra,
        }
    }

    pub fn es_canto(&self, clave: &str) -> bool {
        matches!(self, Cosa::Canto(x) if cancion::clave(x) == clave)
    }

    /// Suena, y no cambia lo que ve la iglesia.
    pub fn solo_suena(&self) -> bool {
        matches!(self, Cosa::Medio(Medio { clase: Clase::Audio, .. }))
    }

    /// Corre solo: tiene un tiempo que pasa.
    pub fn corre(&self) -> bool {
        matches!(self, Cosa::Medio(Medio { clase: Clase::Video, .. }) | Cosa::Cuenta { .. })
    }

    fn renglon(&self) -> String {
        match self {
            Cosa::Pasaje(p) => format!("pasaje\t{}", p.renglon()),
            Cosa::Canto(c) => format!("canción\t{}", plano(c)),
            Cosa::Himno { numero, nombre } => format!("himno\t{numero}\t{}", plano(nombre)),
            Cosa::Portada => "portada".into(),
            Cosa::Aviso { titulo, texto } => {
                format!("aviso\t{}\t{}", plano(titulo), texto.lines().map(plano).collect::<Vec<_>>().join("\t"))
            }
            Cosa::Cuenta { titulo, hasta } => {
                let (k, n) = match hasta {
                    Hasta::Minutos(n) => ("minutos", *n),
                    Hasta::Hora(n) => ("hora", *n),
                };
                format!("cuenta\t{}\t{k}\t{n}", plano(titulo))
            }
            Cosa::Medio(m) => {
                let dura = m.segundos.map(|s| s.to_string()).unwrap_or_default();
                format!("{}\t{}\t{}\t{dura}", m.clase.clave(), plano(&m.titulo), plano(&m.ruta))
            }
            Cosa::Momento { nombre, quien, minutos } => {
                let minutos = minutos.map(|m| m.to_string()).unwrap_or_default();
                format!("momento\t{}\t{}\t{minutos}", plano(nombre), plano(quien))
            }
        }
    }

    fn de_renglon(r: &str) -> Option<Self> {
        let (que, resto) = r.split_once('\t').unwrap_or((r, ""));
        let partes: Vec<&str> = resto.split('\t').collect();
        let parte = |i: usize| partes.get(i).map(|x| nombre(x)).unwrap_or_default();
        let lleno = |s: String| (!s.is_empty()).then_some(s);
        Some(match que {
            "pasaje" => Cosa::Pasaje(Pasaje::de_renglon(resto)?),
            "canción" => Cosa::Canto(lleno(parte(0))?),
            "himno" => Cosa::Himno { numero: partes.first()?.parse().ok()?, nombre: parte(1) },
            "portada" => Cosa::Portada,
            "aviso" => {
                let texto = partes.get(1..)?.join("\n");
                Cosa::Aviso { titulo: lleno(parte(0))?, texto: lleno(limpiar(&texto).trim().to_owned())? }
            }
            "cuenta" => {
                let n: u16 = partes.get(2)?.parse().ok()?;
                let hasta = match *partes.get(1)? {
                    "minutos" if (1..=MAX_MINUTOS).contains(&n) => Hasta::Minutos(n),
                    "hora" if n < 24 * 60 => Hasta::Hora(n),
                    _ => return None,
                };
                Cosa::Cuenta { titulo: lleno(parte(0))?, hasta }
            }
            "momento" => {
                let minutos = partes.get(2).and_then(|m| m.trim().parse().ok());
                Cosa::momento(partes.first()?, partes.get(1).unwrap_or(&""), minutos)?
            }
            _ => Cosa::Medio(Medio {
                clase: Clase::de_clave(que)?,
                titulo: lleno(parte(0))?,
                ruta: lleno((*partes.get(1)?).to_owned())?,
                segundos: partes.get(2).and_then(|s| s.parse().ok()),
            }),
        })
    }
}

impl From<Item> for Cosa {
    fn from(i: Item) -> Self {
        match i {
            Item::Pasaje(p) => Cosa::Pasaje(p),
            Item::Canto(c) => Cosa::Canto(c),
        }
    }
}

/// Un texto en un solo renglón del archivo.
fn plano(s: &str) -> String {
    s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().trim().to_owned()
}

fn nombre(s: &str) -> String {
    plano(&limpiar(s)).chars().take(MAX_NOMBRE).collect()
}

/// Una cosa en su lugar del programa. El número la distingue de otra igual.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fila {
    pub id: u32,
    pub cosa: Cosa,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Seccion {
    pub nombre: String,
    /// Como la escribe la iglesia: «9:00». Puede faltar.
    pub hora: String,
    pub filas: Vec<Fila>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Programa {
    pub secciones: Vec<Seccion>,
    proximo: u32,
}

impl Default for Programa {
    fn default() -> Self {
        Self::con_secciones(&[
            (t("programa.escuela").into(), String::new()),
            (t("programa.culto").into(), String::new()),
        ])
    }
}

const ENCABEZADO: &str = "versebeam-programa 1";

impl Programa {
    /// Vacío, con estas secciones. Sin ninguna queda una: siempre hay dónde poner algo.
    pub fn con_secciones(nombres: &[(String, String)]) -> Self {
        let mut secciones: Vec<Seccion> = nombres
            .iter()
            .map(|(n, h)| Seccion { nombre: nombre(n), hora: nombre(h), filas: Vec::new() })
            .filter(|s| !s.nombre.is_empty())
            .take(MAX_SECCIONES)
            .collect();
        if secciones.is_empty() {
            secciones.push(Seccion { nombre: t("programa.culto").into(), ..Seccion::default() });
        }
        Self { secciones, proximo: 1 }
    }

    /// Las secciones de este programa, sin lo que tienen.
    pub fn nombres(&self) -> Vec<(String, String)> {
        self.secciones.iter().map(|s| (s.nombre.clone(), s.hora.clone())).collect()
    }

    pub fn filas(&self) -> impl DoubleEndedIterator<Item = &Fila> {
        self.secciones.iter().flat_map(|s| &s.filas)
    }

    pub fn len(&self) -> usize {
        self.secciones.iter().map(|s| s.filas.len()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.filas().next().is_none()
    }

    /// El número de lo próximo que se agregue.
    pub(crate) fn proximo(&self) -> u32 {
        self.proximo
    }

    /// Pone adelante lo de otro programa, sección por sección. Sus filas se
    /// numeran desde `desde`: lo que ya estaba acá no cambia de número.
    pub(crate) fn poner_antes(&mut self, otro: &Self, desde: u32) {
        let (mut secciones, mut n) = (otro.secciones.clone(), desde);
        for f in secciones.iter_mut().flat_map(|s| &mut s.filas) {
            (f.id, n) = (n, n + 1);
        }
        let de_fabrica = Self::default().secciones;
        for s in std::mem::take(&mut self.secciones) {
            match secciones.iter_mut().find(|x| x.nombre == s.nombre) {
                Some(x) => x.filas.extend(s.filas),
                None if de_fabrica.contains(&s) => {}
                None => secciones.push(s),
            }
        }
        *self = Self { secciones, proximo: n };
    }

    pub fn fila(&self, id: u32) -> Option<&Fila> {
        self.filas().find(|f| f.id == id)
    }

    /// En qué sección está y en qué lugar.
    pub fn lugar(&self, id: u32) -> Option<(usize, usize)> {
        self.secciones.iter().enumerate().find_map(|(s, x)| Some((s, x.filas.iter().position(|f| f.id == id)?)))
    }

    /// La que está `paso` lugares después de `id`; sin `id`, la primera.
    pub fn sigue(&self, id: Option<u32>, paso: i8) -> Option<&Fila> {
        let i = id.and_then(|id| self.filas().position(|f| f.id == id));
        let i = match i {
            Some(i) => i.checked_add_signed(paso.into())?,
            None => 0,
        };
        self.filas().nth(i)
    }

    /// La fila `id` del mismo programa como está en `otro`. Si acá no está, el
    /// «por elegir» que había en su lugar o, si no hay, la de antes.
    pub(crate) fn lugar_de_otro(&self, otro: &Self, id: u32) -> Option<u32> {
        if self.fila(id).is_some() {
            return Some(id);
        }
        let antes = otro.filas().take_while(|f| f.id != id).filter(|f| self.fila(f.id).is_some()).last().map(|f| f.id);
        let en_su_lugar = self.sigue(antes, 1).filter(|f| f.cosa.es_momento() && otro.fila(f.id).is_none());
        en_su_lugar.map(|f| f.id).or(antes)
    }

    /// Cambia lo que dice una fila. Devuelve si cambió algo.
    pub fn corregir(&mut self, id: u32, nueva: Cosa) -> bool {
        let fila = self.secciones.iter_mut().flat_map(|s| &mut s.filas).find(|f| f.id == id);
        fila.is_some_and(|f| std::mem::replace(&mut f.cosa, nueva.clone()) != nueva)
    }

    /// Lo próximo que se proyecta: los momentos no cuentan.
    pub fn sigue_en_el_proyector(&self, id: Option<u32>) -> Option<&Fila> {
        let van = id.and_then(|id| self.filas().position(|f| f.id == id)).map_or(0, |i| i + 1);
        self.filas().skip(van).find(|f| !f.cosa.es_momento())
    }

    /// Lo saca y pone eso en su lugar. Devuelve cuántas entraron.
    pub fn cambiar_por(&mut self, id: u32, cosas: Vec<Cosa>) -> usize {
        let Some((s, _)) = self.lugar(id) else { return 0 };
        let mut entraron = 0;
        for c in cosas {
            let Some(nueva) = self.agregar(s, c) else { break };
            self.mover(nueva, s, Some(id));
            entraron += 1;
        }
        if entraron > 0 {
            self.quitar(id);
        }
        entraron
    }

    /// La agrega al final de la sección. `None`: ya no entra.
    pub fn agregar(&mut self, seccion: usize, cosa: Cosa) -> Option<u32> {
        if self.len() >= MAX_FILAS {
            return None;
        }
        let id = self.proximo;
        let ultima = self.secciones.len().checked_sub(1)?;
        self.secciones.get_mut(seccion.min(ultima))?.filas.push(Fila { id, cosa });
        self.proximo += 1;
        Some(id)
    }

    pub fn quitar(&mut self, id: u32) -> Option<Fila> {
        let (s, i) = self.lugar(id)?;
        Some(self.secciones.get_mut(s)?.filas.remove(i))
    }

    /// La pone en `seccion`, delante de `antes_de` o al final. Devuelve si cambió algo.
    pub fn mover(&mut self, id: u32, seccion: usize, antes_de: Option<u32>) -> bool {
        if seccion >= self.secciones.len() || antes_de == Some(id) {
            return false;
        }
        let antes = self.lugar(id);
        let Some(f) = self.quitar(id) else { return false };
        let filas = &mut self.secciones[seccion].filas;
        let i = antes_de.and_then(|x| filas.iter().position(|f| f.id == x)).unwrap_or(filas.len());
        filas.insert(i, f);
        self.lugar(id) != antes
    }

    /// Un lugar para arriba o para abajo. En la punta de una sección pasa a la de al lado.
    pub fn correr(&mut self, id: u32, paso: i8) -> bool {
        let Some((s, i)) = self.lugar(id) else { return false };
        let filas = &self.secciones[s].filas;
        let (seccion, antes_de) = if paso < 0 {
            match i.checked_sub(1) {
                Some(j) => (s, Some(filas[j].id)),
                None if s > 0 => (s - 1, None),
                None => return false,
            }
        } else if i + 1 < filas.len() {
            (s, filas.get(i + 2).map(|f| f.id))
        } else {
            let Some(otra) = self.secciones.get(s + 1) else { return false };
            (s + 1, otra.filas.first().map(|f| f.id))
        };
        self.mover(id, seccion, antes_de)
    }

    /// Cambia el nombre y la hora de una sección. Sin nombre no cambia.
    pub fn nombrar(&mut self, seccion: usize, n: &str, hora: &str) -> bool {
        let (n, hora) = (nombre(n), nombre(hora));
        match self.secciones.get_mut(seccion).filter(|_| !n.is_empty()) {
            Some(s) if (&s.nombre, &s.hora) != (&n, &hora) => {
                (s.nombre, s.hora) = (n, hora);
                true
            }
            _ => false,
        }
    }

    pub fn agregar_seccion(&mut self, n: &str) -> bool {
        let n = nombre(n);
        let entra = !n.is_empty() && self.secciones.len() < MAX_SECCIONES;
        if entra {
            self.secciones.push(Seccion { nombre: n, ..Seccion::default() });
        }
        entra
    }

    /// Saca una sección con todo lo que tiene. La última que queda no se saca.
    pub fn quitar_seccion(&mut self, seccion: usize) -> bool {
        let se_puede = self.secciones.len() > 1 && seccion < self.secciones.len();
        if se_puede {
            self.secciones.remove(seccion);
        }
        se_puede
    }

    pub fn mover_seccion(&mut self, seccion: usize, paso: i8) -> bool {
        let Some(otra) = seccion.checked_add_signed(paso.into()).filter(|&x| x < self.secciones.len()) else {
            return false;
        };
        if seccion < self.secciones.len() {
            self.secciones.swap(seccion, otra);
        }
        otra != seccion
    }

    /// La canción cambió de título: el programa la sigue.
    pub fn renombrar_canto(&mut self, clave: &str, titulo: &str) -> bool {
        let mut cambio = false;
        for f in self.secciones.iter_mut().flat_map(|s| &mut s.filas).filter(|f| f.cosa.es_canto(clave)) {
            f.cosa = Cosa::Canto(titulo.to_owned());
            cambio = true;
        }
        cambio
    }

    pub fn quitar_canto(&mut self, clave: &str) -> bool {
        let antes = self.len();
        self.secciones.iter_mut().for_each(|s| s.filas.retain(|f| !f.cosa.es_canto(clave)));
        antes != self.len()
    }

    /// Lo que dura un video o un audio se sabe recién al abrirlo.
    pub fn anotar_duracion(&mut self, clase: Clase, ruta: &str, segundos: u32) -> bool {
        let mut cambio = false;
        for f in self.secciones.iter_mut().flat_map(|s| &mut s.filas) {
            if let Cosa::Medio(m) = &mut f.cosa
                && (m.clase, m.ruta.as_str()) == (clase, ruta)
                && m.segundos != Some(segundos)
            {
                m.segundos = Some(segundos);
                cambio = true;
            }
        }
        cambio
    }

    pub fn a_texto(&self) -> String {
        let mut s = format!("{ENCABEZADO}\n");
        for x in &self.secciones {
            s += &format!("\nsección\t{}\t{}\n", plano(&x.nombre), plano(&x.hora));
            for f in &x.filas {
                s += &f.cosa.renglon();
                s.push('\n');
            }
        }
        s
    }

    /// El programa del archivo y cuántos renglones no se entendieron. `None`:
    /// no es un programa.
    pub fn de_texto(texto: &str) -> Option<(Self, usize)> {
        let texto = texto.trim_start_matches('\u{FEFF}').replace("\r\n", "\n");
        let mut renglones = texto.lines();
        if renglones.next()?.trim() != ENCABEZADO {
            return None;
        }
        let mut p = Self { secciones: Vec::new(), proximo: 1 };
        let mut malos = 0;
        for r in renglones.filter(|r| !r.trim().is_empty()) {
            if let Some(resto) = r.strip_prefix("sección\t") {
                let (n, hora) = resto.split_once('\t').unwrap_or((resto, ""));
                if !p.agregar_seccion(n) {
                    malos += 1;
                    continue;
                }
                if let Some(s) = p.secciones.last_mut() {
                    s.hora = nombre(hora);
                }
                continue;
            }
            // Algo antes de la primera sección: no se pierde.
            if p.secciones.is_empty() {
                p.agregar_seccion(t("programa.culto"));
            }
            let entro = Cosa::de_renglon(r).and_then(|c| p.agregar(usize::MAX, c));
            malos += usize::from(entro.is_none());
        }
        if p.secciones.is_empty() {
            p.secciones = Self::default().secciones;
        }
        Some((p, malos))
    }

    /// La lista del culto de la 0.5.0: va entera a la última sección.
    pub fn de_lista(items: impl IntoIterator<Item = Item>) -> Self {
        let mut p = Self::default();
        for i in items {
            p.agregar(usize::MAX, i.into());
        }
        p
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn canto(n: &str) -> Cosa {
        Cosa::Canto(n.into())
    }

    fn orden(p: &Programa) -> String {
        let s = |s: &Seccion| s.filas.iter().map(|f| f.cosa.titulo()).collect::<Vec<_>>().join(" ");
        p.secciones.iter().map(s).collect::<Vec<_>>().join(" | ")
    }

    fn abcd() -> (Programa, [u32; 4]) {
        let mut p = Programa::default();
        let ids = [(0, "a"), (0, "b"), (1, "c"), (1, "d")].map(|(s, n)| p.agregar(s, canto(n)).unwrap());
        (p, ids)
    }

    #[test]
    fn correr_pasa_por_todos_los_lugares_ida_y_vuelta() {
        let (mut p, [a, ..]) = abcd();
        let mut vistos = vec![orden(&p)];
        while p.correr(a, 1) {
            vistos.push(orden(&p));
        }
        assert_eq!(vistos, ["a b | c d", "b a | c d", "b | a c d", "b | c a d", "b | c d a"]);
        while p.correr(a, -1) {
            assert_eq!(vistos.iter().rfind(|x| **x == orden(&p)), Some(&orden(&p)));
        }
        assert_eq!(orden(&p), "a b | c d");
    }

    #[test]
    fn lo_leido_va_adelante_sin_cambiar_los_numeros_de_aca() {
        let (leido, _) = abcd();
        let mut p = Programa::default();
        let e = p.agregar(1, canto("e")).unwrap();
        p.agregar_seccion("Jóvenes");
        p.poner_antes(&leido, 2);
        assert_eq!(orden(&p), "a b | c d e | ");
        assert_eq!(p.fila(e).unwrap().cosa, canto("e"));
        let ids: std::collections::HashSet<u32> = p.filas().map(|f| f.id).collect();
        assert_eq!((ids.len(), p.agregar(0, canto("f"))), (5, Some(6)));
    }

    #[test]
    fn mover_deja_cada_cosa_una_sola_vez() {
        let (mut p, [a, b, c, d]) = abcd();
        assert!(p.mover(a, 1, Some(d)));
        assert_eq!(orden(&p), "b | c a d");
        assert!(p.mover(d, 0, Some(b)));
        assert_eq!(orden(&p), "d b | c a");
        assert!(!p.mover(c, 9, None), "una sección que no existe");
        assert!(!p.mover(b, 0, None), "ya estaba ahí");
        assert!(!p.mover(b, 0, Some(b)));
        assert_eq!(p.len(), 4);
    }

    #[test]
    fn lo_que_sigue_cruza_las_secciones() {
        let (p, [a, b, c, d]) = abcd();
        let sigue = |id, paso| p.sigue(id, paso).map(|f| f.id);
        assert_eq!((sigue(None, 1), sigue(Some(b), 1), sigue(Some(c), -1)), (Some(a), Some(c), Some(b)));
        assert_eq!((sigue(Some(d), 1), sigue(Some(a), -1)), (None, None));
    }

    /// Todo lo que se puede poner vuelve igual del archivo.
    #[test]
    fn ida_y_vuelta_por_el_archivo() {
        let mut p =
            Programa::con_secciones(&[("Escuela Sabática".into(), "9:00".into()), ("Culto".into(), String::new())]);
        let medio = |clase, ruta: &str| {
            Cosa::Medio(Medio { clase, titulo: "Informativo".into(), ruta: ruta.into(), segundos: Some(312) })
        };
        for c in [
            Cosa::Pasaje(Pasaje::versiculo(42, 14, 1)),
            Cosa::Pasaje(Pasaje { hasta: 6, turnos: true, ..Pasaje::versiculo(18, 23, 1) }),
            canto("Sublime gracia"),
            Cosa::Himno { numero: 331, nombre: "Firmes y adelante".into() },
            Cosa::Himno { numero: 5, nombre: String::new() },
            Cosa::Portada,
            Cosa::Aviso { titulo: "Bienvenida".into(), texto: "Feliz sábado\n¡Qué bueno verte!".into() },
            Cosa::Cuenta { titulo: "Empezamos en".into(), hasta: Hasta::Minutos(10) },
            Cosa::Cuenta { titulo: "Empezamos en".into(), hasta: Hasta::Hora(570) },
            medio(Clase::Video, r"C:\Videos\sábado 1.mp4"),
            medio(Clase::Audio, "/música/coro.mp3"),
            medio(Clase::Imagen, "a.png"),
            medio(Clase::Pdf, "b.pdf"),
            Cosa::momento("Oración", "Ana", Some(3)).unwrap(),
            Cosa::momento("Informe secretarial", "", None).unwrap(),
        ] {
            p.agregar(1, c).unwrap();
        }
        let (q, malos) = Programa::de_texto(&p.a_texto()).unwrap();
        assert_eq!((q, malos), (p, 0));
    }

    #[test]
    fn un_archivo_roto_no_pierde_lo_que_si_se_entiende() {
        let t = "versebeam-programa 1\r\nportada\r\nsección\tCulto\t11:00\r\nbasura\r\ncuenta\tX\tminutos\t0\r\nhimno\tabc\r\ncanción\tSanto\r\n";
        let (p, malos) = Programa::de_texto(t).unwrap();
        assert_eq!((orden(&p), malos), ("Portada | Santo".into(), 3));
        assert!(Programa::de_texto("otra cosa").is_none());
        assert_eq!(Programa::de_texto("versebeam-programa 1\n").unwrap().0.secciones.len(), 2);
    }

    /// Lo que se escribe a mano también se entiende: lo que falta, falta.
    #[test]
    fn un_momento_puede_tener_solo_el_nombre() {
        let t = "versebeam-programa 1\nsección\tCulto\nmomento\tOración\nmomento\tSermón\tPr. Luis\nmomento\t\tAna\t5\nmomento\tOfrenda\t\tx\n";
        let (p, malos) = Programa::de_texto(t).unwrap();
        assert_eq!((orden(&p), malos), ("Oración Sermón Ofrenda".into(), 1));
        assert_eq!(p.filas().nth(1).unwrap().cosa, Cosa::momento("Sermón", "Pr. Luis", None).unwrap());
    }

    /// Una versión de antes no conoce «momento»: es un renglón que no entiende,
    /// y el resto queda. Con esa misma regla se lee acá lo que no existe.
    #[test]
    fn un_renglon_de_otra_version_no_se_lleva_el_resto() {
        let mut p = Programa::con_secciones(&[("Culto".into(), String::new())]);
        for c in [canto("Santo"), Cosa::momento("Oración", "Ana", Some(3)).unwrap(), Cosa::Portada] {
            p.agregar(0, c).unwrap();
        }
        let de_otra = p.a_texto().replace("momento\t", "algonuevo\t");
        let (q, malos) = Programa::de_texto(&de_otra).unwrap();
        assert_eq!((orden(&q), malos), ("Santo Portada".into(), 1));
    }

    /// Las versiones de antes leen los cinco números y no miran el nombre: la
    /// marca va en el nombre, y los números son los de siempre.
    #[test]
    fn la_marca_de_los_turnos_no_estorba_a_las_versiones_de_antes() {
        let p = Pasaje { hasta: 6, ..Pasaje::versiculo(18, 23, 1) };
        let (sin, con) = (p.renglon(), Pasaje { turnos: true, ..p }.renglon());
        assert_eq!(con, "Salmos 23:1-6 (por turnos)\t18 23 1 6 0");
        assert_eq!(sin.split_once('\t').unwrap().1, con.split_once('\t').unwrap().1);
    }

    #[test]
    fn la_lista_de_la_0_5_pasa_entera() {
        let p = Programa::de_lista([Item::Canto("Santo".into()), Item::Pasaje(Pasaje::versiculo(42, 3, 16))]);
        assert_eq!(orden(&p), " | Santo Juan 3:16");
    }

    #[test]
    fn hay_un_limite() {
        let mut p = Programa::default();
        for i in 0..MAX_FILAS {
            assert!(p.agregar(0, canto(&i.to_string())).is_some());
        }
        assert!(p.agregar(0, canto("más")).is_none());
        assert!(p.quitar_seccion(0) && !p.quitar_seccion(0), "la última sección no se saca");
    }

    #[test]
    fn la_clase_sale_de_la_extension() {
        assert_eq!(Clase::de_archivo("Informativo 02.MP4"), Some(Clase::Video));
        assert_eq!(Clase::de_archivo("001.mp3"), Some(Clase::Audio));
        assert_eq!(Clase::de_archivo("notas.docx"), None);
        assert_eq!(Clase::de_archivo("sin extensión"), None);
    }
}
