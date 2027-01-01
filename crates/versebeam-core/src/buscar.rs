//! Buscar un versículo por lo que dice: «acordarte has del día», aunque falten
//! tildes, haya un error de dedo o se recuerde de otra traducción.
//!
//! Cada palabra vale según lo rara que es (idf). Gana el versículo que junta
//! más valor, y entre parecidos el que las tiene seguidas y en orden.

use crate::{Biblia, cita::Pasaje, cita::distancia_hasta, libros::Idioma, libros::normalizar, libros::normalizar_en};
use std::collections::HashMap;

/// Palabras de la búsqueda que se miran.
const MAX_PALABRAS: usize = 24;
/// Cuántos candidatos se comparan palabra por palabra.
const FINALISTAS: usize = 60;
/// Parte del valor de lo buscado que un versículo tiene que juntar.
const MINIMO: f32 = 0.42;

/// Lo que vale una palabra que se dice por otra: casi lo mismo. Entre la que
/// está así escrita y otra que la dice mejor en conjunto, gana el conjunto.
const IGUAL: f32 = 0.98;

/// Formas que otras traducciones o el habla de hoy usan por las de la
/// Reina-Valera 1909. Palabras sueltas, no texto de otra versión.
const EQUIVALEN: &[(&str, &str)] = &[
    ("acuerdate", "acordarte"),
    ("senor", "jehova"),
    ("sabado", "reposo"),
    ("amor", "caridad"),
    ("ustedes", "vosotros"),
    ("su", "vuestro"),
    ("angustie", "turbe"),
    ("preocupe", "turbe"),
    ("creen", "creeis"),
    ("hogar", "casa"),
    ("mansiones", "moradas"),
    ("habitaciones", "moradas"),
    ("prepararles", "aparejar"),
    ("preparar", "aparejar"),
    ("preparo", "aparejare"),
    ("fatigados", "trabajados"),
    ("cansados", "trabajados"),
    ("agobiados", "cargados"),
    ("descanso", "descansar"),
    ("perseverancia", "paciencia"),
    ("enjugara", "limpiara"),
    ("secara", "limpiara"),
    ("oren", "orad"),
    ("vayan", "id"),
    ("doctrinad", "discipulos"),
    ("ensenen", "doctrinad"),
    ("discipulos", "doctrinad"),
    ("haced", "doctrinad"),
    ("hagan", "doctrinad"),
    ("naciones", "gentiles"),
    ("certeza", "sustancia"),
    ("conviccion", "demostracion"),
    ("espera", "esperan"),
    ("confia", "fiate"),
    ("reposo", "sabado"),
    ("de", "del"),
];

/// Las palabras de un texto, en minúscula y sin tildes.
pub fn palabras(texto: &str) -> Vec<String> {
    sueltas(&normalizar(texto)).map(str::to_owned).collect()
}

/// Las palabras de un texto ya normalizado, sin copiarlas.
fn sueltas(normal: &str) -> impl Iterator<Item = &str> {
    normal.split(|c: char| !c.is_alphanumeric()).filter(|p| !p.is_empty())
}

/// Cómo suena una palabra ya normalizada: «lloro» y «yoro», «bino» y «vino».
pub(crate) fn como_suena(p: &str) -> String {
    let mut suena = String::with_capacity(p.len());
    let mut letras = p.chars().peekable();
    while let Some(c) = letras.next() {
        suena.push(match (c, letras.peek()) {
            ('h', _) => continue,
            // Dos letras, un sonido.
            ('l', Some('l')) | ('q', Some('u')) | ('c', Some('h')) => {
                letras.next();
                match c {
                    'l' => 'y',
                    'q' => 'k',
                    _ => 'x',
                }
            }
            ('c', Some('e' | 'i')) | ('z', _) => 's',
            ('c', _) => 'k',
            ('v', _) => 'b',
            _ => c,
        });
    }
    suena
}

#[derive(Debug)]
struct Palabra {
    texto: Box<str>,
    /// `como_suena`, ya hecho: comparar con las 28.000 tardaba 30 ms.
    suena: Box<str>,
    letras: usize,
    en: Vec<u32>,
}

/// En qué versículos está cada palabra.
#[derive(Debug, Default)]
pub struct Indice {
    versos: Vec<(u8, u16, u16)>,
    /// Ordenado: permite buscar por comienzo.
    vocabulario: Vec<Palabra>,
}

impl Indice {
    pub fn new(b: &Biblia) -> Self {
        let mut versos = Vec::new();
        let mut mapa: HashMap<String, Vec<u32>> = HashMap::new();
        let mut normal = String::new();
        for (l, caps) in b.libros.iter().enumerate() {
            for (c, vs) in caps.iter().enumerate() {
                for (v, t) in vs.iter().enumerate().filter(|(_, t)| !t.is_empty()) {
                    let n = versos.len() as u32;
                    versos.push((l as u8, c as u16 + 1, v as u16 + 1));
                    normal.clear();
                    normalizar_en(t, &mut normal);
                    // Casi todas ya salieron: copiar cada una tardaba segundos
                    // en una computadora cargada, y la Biblia elegida esperaba.
                    for p in sueltas(&normal) {
                        match mapa.get_mut(p) {
                            Some(en) if en.last() == Some(&n) => {}
                            Some(en) => en.push(n),
                            None => _ = mapa.insert(p.to_owned(), vec![n]),
                        }
                    }
                }
            }
        }
        let palabra = |(p, en): (String, _)| Palabra {
            suena: como_suena(&p).into(),
            letras: p.chars().count(),
            texto: p.into(),
            en,
        };
        let mut vocabulario: Vec<_> = mapa.into_iter().map(palabra).collect();
        vocabulario.sort_unstable_by(|a, b| a.texto.cmp(&b.texto));
        Self { versos, vocabulario }
    }

    fn exacta(&self, p: &str) -> Option<usize> {
        self.vocabulario.binary_search_by(|q| (*q.texto).cmp(p)).ok()
    }

    fn que_empiezan(&self, p: &str) -> std::ops::Range<usize> {
        let desde = self.vocabulario.partition_point(|q| *q.texto < *p);
        let largo = self.vocabulario[desde..].partition_point(|q| q.texto.starts_with(p));
        desde..desde + largo
    }

    /// Qué palabras de la Biblia pueden ser `p`, y cuánto vale cada una (0 a 1).
    fn formas(&self, p: &str, a_medio_escribir: bool, con_errores: bool) -> Vec<(usize, f32)> {
        let mut f: Vec<(usize, f32)> = self.exacta(p).map(|i| (i, 1.0)).into_iter().collect();
        for (dicha, escrita) in EQUIVALEN {
            if *dicha == p {
                f.extend(self.exacta(escrita).map(|i| (i, IGUAL)));
            }
        }
        // «sufrido» por «sufrida»: el género cambia con la palabra que se recuerda.
        for (una, otra) in [("o", "a"), ("a", "o"), ("os", "as"), ("as", "os")] {
            if let Some(raiz) = p.strip_suffix(una).filter(|r| r.len() >= 4) {
                f.extend(self.exacta(&format!("{raiz}{otra}")).map(|i| (i, 0.8)));
            }
        }
        let n = p.chars().count();
        if a_medio_escribir && n >= 2 {
            f.extend(self.que_empiezan(p).map(|i| (i, 0.85)));
        }
        if !f.is_empty() || n < 4 {
            return f;
        }
        // «amaba» por «amó»: otra terminación de la misma palabra.
        let raiz: String = p.chars().take((n - n / 3).max(4)).collect();
        f.extend(self.que_empiezan(&raiz).filter(|&i| self.vocabulario[i].letras.abs_diff(n) <= 3).map(|i| (i, 0.7)));
        if f.is_empty() && con_errores {
            let tope = if n >= 8 { 2 } else { 1 };
            let suena = como_suena(p);
            let largo = suena.chars().count();
            f.extend(self.vocabulario.iter().enumerate().filter_map(|(i, q)| {
                if q.letras.abs_diff(n) > 2 {
                    return None;
                }
                if *q.suena == *suena {
                    return Some((i, 0.8));
                }
                // Más letras de diferencia que errores: no hace falta comparar.
                (q.suena.chars().count().abs_diff(largo) <= tope && distancia_hasta(&suena, &q.suena, tope) <= tope)
                    .then_some((i, 0.65))
            }));
        }
        f
    }

    /// Los versículos que mejor responden a lo escrito, el mejor primero.
    pub fn buscar(&self, b: &Biblia, texto: &str, cuantos: usize) -> Vec<Pasaje> {
        let mut hay = self.con_valor(b, texto, cuantos, true);
        if let Some((m, indice)) = memoria(b) {
            for (p, v) in indice.con_valor(m, texto, cuantos, true) {
                match hay.iter_mut().find(|(q, _)| *q == p) {
                    Some((_, otro)) => *otro = otro.max(v),
                    None if b.versiculo(p.libro, p.capitulo, p.desde).is_some() => hay.push((p, v)),
                    None => {}
                }
            }
            hay.sort_by(|a, b| b.1.total_cmp(&a.1));
            hay.truncate(cuantos);
        }
        hay.into_iter().map(|(p, _)| p).collect()
    }

    /// Lo mismo para una frase oída, con el valor de cada uno. El reconocedor
    /// no comete errores de dedo: no se buscan, que es lo que más tarda.
    pub fn dicho(&self, b: &Biblia, texto: &str, cuantos: usize) -> Vec<(Pasaje, f32)> {
        self.con_valor(b, texto, cuantos, false)
    }

    /// Como `buscar`, con el valor de cada uno: 1 es que está todo, y hasta 1,5
    /// si además está seguido y en orden.
    fn con_valor(&self, b: &Biblia, texto: &str, cuantos: usize, con_errores: bool) -> Vec<(Pasaje, f32)> {
        let mut pedidas = palabras(texto);
        pedidas.truncate(MAX_PALABRAS);
        if pedidas.iter().map(|p| p.chars().count()).max().unwrap_or(0) < 3 || self.versos.is_empty() {
            return Vec::new();
        }
        let total = self.versos.len() as f32;
        let idf = |veces: usize| (total / (veces as f32 + 1.0)).ln().max(0.05);
        let en_curso = !texto.ends_with(|c: char| !c.is_alphanumeric());
        let mut suma = vec![0.0_f32; self.versos.len()];
        let mut esta = vec![0.0_f32; self.versos.len()];
        let mut valor = 0.0;
        // Una palabra repetida en la búsqueda cuenta una vez.
        let mut ya: Vec<&str> = Vec::new();
        for (k, p) in pedidas.iter().enumerate() {
            if ya.contains(&p.as_str()) {
                continue;
            }
            ya.push(p);
            let formas = self.formas(p, en_curso && k + 1 == pedidas.len(), con_errores);
            let veces = formas.iter().map(|&(i, _)| self.vocabulario[i].en.len()).sum();
            // Una palabra que esta Biblia no tiene pesa como una poco común.
            let peso = if formas.is_empty() { idf(300) } else { idf(veces) };
            valor += peso;
            for &(i, f) in &formas {
                for &n in &self.vocabulario[i].en {
                    esta[n as usize] = esta[n as usize].max(peso * f);
                }
            }
            for &(i, _) in &formas {
                for &n in &self.vocabulario[i].en {
                    suma[n as usize] += std::mem::take(&mut esta[n as usize]);
                }
            }
        }
        let minimo = valor * MINIMO;
        let mut hay: Vec<(u32, f32)> =
            suma.iter().enumerate().filter(|&(_, &s)| s >= minimo && s > 0.0).map(|(n, &s)| (n as u32, s)).collect();
        hay.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        hay.truncate(FINALISTAS);
        let mut finales: Vec<(u32, f32)> = hay
            .into_iter()
            .map(|(n, s)| {
                let (l, c, v) = self.versos[n as usize];
                let dice = palabras(b.versiculo(l.into(), c, v).unwrap_or_default());
                let es = |p: &String, d: &String| p == d || EQUIVALEN.iter().any(|(x, y)| x == p && y == d);
                let junto = |w: &[String]| dice.windows(2).any(|d| es(&w[0], &d[0]) && es(&w[1], &d[1]));
                let pares = pedidas.windows(2).filter(|w| junto(w)).count();
                let seguidas = pares as f32 / (pedidas.len().max(2) - 1) as f32;
                // Entre dos iguales, el más corto: lo buscado es más parte de él.
                (n, s / valor + 0.5 * seguidas - dice.len() as f32 * 0.001)
            })
            .collect();
        finales.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        finales.truncate(cuantos);
        finales
            .into_iter()
            .map(|(n, s)| {
                let (l, c, v) = self.versos[n as usize];
                (Pasaje::versiculo(l.into(), c, v), s)
            })
            .collect()
    }
}

/// La gente aprendió los versículos en la Reina-Valera, aunque lea en otra
/// versión en español: se busca también ahí, y se muestra el de la que se lee.
fn memoria(b: &Biblia) -> Option<(&'static Biblia, &'static Indice)> {
    static REINA_VALERA: std::sync::LazyLock<(Biblia, Indice)> = std::sync::LazyLock::new(|| {
        let b = Biblia::rv1909();
        let indice = Indice::new(&b);
        (b, indice)
    });
    let otra = b.nombre != crate::biblia::BASE && b.idioma() == Idioma::Espanol && !b.esta_vacia();
    otra.then(|| (&REINA_VALERA.0, &REINA_VALERA.1))
}

/// El índice de una Biblia, que se arma la primera vez que se usa. No cuenta
/// al comparar dos Biblias: sale del texto.
#[derive(Default)]
pub struct Perezoso(std::sync::OnceLock<Indice>);

impl Perezoso {
    pub(crate) fn de(&self, b: &Biblia) -> &Indice {
        // La de memoria, también ahora: la app llama acá desde el hilo que lee.
        memoria(b);
        self.0.get_or_init(|| Indice::new(b))
    }
}

impl Clone for Perezoso {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl PartialEq for Perezoso {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Perezoso {}

impl std::fmt::Debug for Perezoso {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Perezoso")
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Lo que un operador escribe cuando no sabe la cita, y la que buscaba.
    /// Con tildes de menos, errores de dedo, palabras de otra traducción y
    /// frases a medio escribir.
    const FRASES: [(&str, &str); 36] = [
        ("acordarte has del dia", "Éxodo 20:8"),
        ("acuerdate del dia de reposo", "Éxodo 20:8"),
        ("no se turbe vuestro corazon", "Juan 14:1"),
        ("no se angustie su corazon", "Juan 14:1"),
        ("porque de tal manera amo dios al mundo", "Juan 3:16"),
        ("de tal manera amo", "Juan 3:16"),
        ("jehova es mi pastor", "Salmos 23:1"),
        ("el senor es mi pastor nada me faltara", "Salmos 23:1"),
        ("aqui esta la paciencia de los santos", "Apocalipsis 14:12"),
        ("en el principio crio dios", "Génesis 1:1"),
        ("en el principio era el verbo", "Juan 1:1"),
        ("venid a mi todos los que estais trabajados", "Mateo 11:28"),
        ("vengan a mi todos los cansados y agobiados", "Mateo 11:28"),
        ("todo lo puedo en cristo que me fortalece", "Filipenses 4:13"),
        ("todo lo puedo en cristo", "Filipenses 4:13"),
        ("la fe es la sustancia de las cosas", "Hebreos 11:1"),
        ("lampara es a mis pies tu palabra", "Salmos 119:105"),
        ("yo soy el camino y la verdad", "Juan 14:6"),
        ("y conocereis la verdad", "Juan 8:32"),
        ("cree en el senor jesucristo y seras salvo", "Hechos 16:31"),
        ("la paga del pecado es muerte", "Romanos 6:23"),
        ("por gracia sois salvos por la fe", "Efesios 2:8"),
        ("limpiara dios toda lagrima", "Apocalipsis 21:4"),
        ("traed todos los diezmos al alfoli", "Malaquías 3:10"),
        ("instruye al nino en su carrera", "Proverbios 22:6"),
        ("jesus lloro", "Juan 11:35"),
        ("jesus yoro", "Juan 11:35"),
        ("el amor es sufrido es benigno", "1 Corintios 13:4"),
        ("he aqui yo estoy a la puerta y llamo", "Apocalipsis 3:20"),
        ("los que esperan a jehova tendran nuevas fuerzas", "Isaías 40:31"),
        ("no temas que yo soy contigo", "Isaías 41:10"),
        ("fiate de jehova de todo tu corazon", "Proverbios 3:5"),
        ("a las cosas que a los que a dios aman todas ayudan a bien", "Romanos 8:28"),
        ("pedid y se os dara", "Mateo 7:7"),
        ("la palabra de dios es viva y eficaz", "Hebreos 4:12"),
        ("hasta dos mil y trescientos dias de tarde y manana", "Daniel 8:14"),
    ];

    /// Armado de la manera más simple, palabra por palabra, da lo mismo.
    #[test]
    fn suena_igual_lo_que_se_escribe_distinto() {
        for (una, otra) in [
            ("lloro", "yoro"),
            ("bino", "vino"),
            ("zielo", "cielo"),
            ("haser", "hacer"),
            ("kiero", "quiero"),
            ("accion", "aksion"),
        ] {
            assert_eq!(como_suena(una), como_suena(otra), "{una} {otra}");
        }
        assert_eq!(como_suena("noche"), "noxe");
        assert_eq!(como_suena("ahi"), "ai");
    }

    #[test]
    fn el_indice_tiene_cada_palabra_en_su_versiculo() {
        for id in ["rv1909", "kjv"] {
            let b = Biblia::incluida(id).unwrap();
            let mut esperado = std::collections::BTreeMap::<String, Vec<(u8, u16, u16)>>::new();
            for (l, caps) in b.libros.iter().enumerate() {
                for (c, vs) in caps.iter().enumerate() {
                    for (v, t) in vs.iter().enumerate() {
                        for p in palabras(t) {
                            let en = esperado.entry(p).or_default();
                            let este = (l as u8, c as u16 + 1, v as u16 + 1);
                            if en.last() != Some(&este) {
                                en.push(este);
                            }
                        }
                    }
                }
            }
            let i = b.indice();
            assert_eq!(i.vocabulario.len(), esperado.len(), "{id}");
            for (q, (p, en)) in i.vocabulario.iter().zip(&esperado) {
                assert_eq!(*q.texto, **p);
                assert!(q.en.iter().map(|&n| i.versos[n as usize]).eq(en.iter().copied()), "{id}: {p}");
            }
        }
    }

    #[test]
    fn frases_que_dice_la_gente() {
        let b = Biblia::rv1909();
        let t = std::time::Instant::now();
        let indice = b.indice();
        println!("índice en {:?}", t.elapsed());
        let (mut primero, mut entre_seis) = (0, 0);
        for (f, cita) in FRASES {
            let t = std::time::Instant::now();
            let r: Vec<String> = indice.buscar(&b, f, 6).iter().map(Pasaje::titulo).collect();
            let lugar = r.iter().position(|x| x == cita);
            println!("{:?} {:?} {f}: {r:?}", t.elapsed(), lugar);
            primero += usize::from(lugar == Some(0));
            entre_seis += usize::from(lugar.is_some());
        }
        println!("{primero} primeros y {entre_seis} entre los seis, de {}", FRASES.len());
        assert_eq!(entre_seis, FRASES.len());
        assert!(primero * 10 >= FRASES.len() * 9);
    }

    /// Las que más se buscan en una iglesia adventista, como las dice la gente,
    /// que las aprendió de la 1960.
    const CONOCIDAS: &[(&str, &str)] = &[
        ("id y haced discipulos", "Mateo 28:19"),
        ("id y haced discipulos a todas las naciones", "Mateo 28:19"),
        ("haced discipulos", "Mateo 28:19"),
        ("vayan y hagan discipulos", "Mateo 28:19"),
        ("la fe es la certeza", "Hebreos 11:1"),
        ("certeza de lo que se espera", "Hebreos 11:1"),
        ("es pues la fe la certeza de lo que se espera la conviccion de lo que no se ve", "Hebreos 11:1"),
        ("la conviccion de lo que no se ve", "Hebreos 11:1"),
        ("fiate de jehova de todo tu corazon", "Proverbios 3:5"),
        ("confia en jehova con todo tu corazon", "Proverbios 3:5"),
        ("acuerdate del dia de reposo", "Éxodo 20:8"),
        ("acuerdate del dia de reposo para santificarlo", "Éxodo 20:8"),
        ("acuerdate del sabado", "Éxodo 20:8"),
        ("vi volar por en medio del cielo a otro angel que tenia el evangelio eterno", "Apocalipsis 14:6"),
        ("temed a dios y dadle gloria", "Apocalipsis 14:7"),
        ("ha caido babilonia porque ha hecho beber a todas las naciones", "Apocalipsis 14:8"),
        ("aqui esta la paciencia de los santos", "Apocalipsis 14:12"),
        ("los que guardan los mandamientos de dios y la fe de jesus", "Apocalipsis 14:12"),
        ("el dragon se lleno de ira contra la mujer", "Apocalipsis 12:17"),
        ("he aqui que viene con las nubes y todo ojo le vera", "Apocalipsis 1:7"),
        ("he aqui yo estoy a la puerta y llamo", "Apocalipsis 3:20"),
        ("enjugara dios toda lagrima de los ojos de ellos", "Apocalipsis 21:4"),
        ("he aqui yo vengo pronto y mi galardon conmigo", "Apocalipsis 22:12"),
        ("hasta dos mil trescientas tardes y mañanas", "Daniel 8:14"),
        ("luego el santuario sera purificado", "Daniel 8:14"),
        ("pensara en cambiar los tiempos y la ley", "Daniel 7:25"),
        ("el dios del cielo levantara un reino que no sera jamas destruido", "Daniel 2:44"),
        ("los que viven saben que han de morir pero los muertos nada saben", "Eclesiastés 9:5"),
        ("el señor mismo con voz de mando con voz de arcangel", "1 Tesalonicenses 4:16"),
        ("no se turbe vuestro corazon", "Juan 14:1"),
        ("en la casa de mi padre muchas moradas hay", "Juan 14:2"),
        ("escudriñad las escrituras", "Juan 5:39"),
        ("si me amais guardad mis mandamientos", "Juan 14:15"),
        ("este mismo jesus que ha sido tomado de vosotros al cielo", "Hechos 1:11"),
        ("si retrajeres del dia de reposo tu pie", "Isaías 58:13"),
        ("a la ley y al testimonio", "Isaías 8:20"),
        ("bendijo dios al dia septimo y lo santifico", "Génesis 2:3"),
        ("el dia de reposo fue hecho por causa del hombre", "Marcos 2:27"),
        ("sera predicado este evangelio del reino en todo el mundo", "Mateo 24:14"),
        ("toda la escritura es inspirada por dios", "2 Timoteo 3:16"),
        ("por gracia sois salvos por medio de la fe", "Efesios 2:8"),
        ("la paga del pecado es muerte", "Romanos 6:23"),
        ("vuestro cuerpo es templo del espiritu santo", "1 Corintios 6:19"),
        ("traed todos los diezmos al alfoli", "Malaquías 3:10"),
        ("yo os envio el profeta elias", "Malaquías 4:5"),
        ("revele su secreto a sus siervos los profetas", "Amós 3:7"),
        ("instruye al niño en su camino", "Proverbios 22:6"),
        ("porque de tal manera amo dios al mundo", "Juan 3:16"),
        ("jehova es mi pastor nada me faltara", "Salmos 23:1"),
        ("todo lo puedo en cristo que me fortalece", "Filipenses 4:13"),
        ("venid a mi todos los que estais trabajados y cargados", "Mateo 11:28"),
    ];

    #[test]
    fn las_mas_conocidas_salen_primeras_en_todas_las_biblias_en_espanol() {
        let mut mal = Vec::new();
        for id in ["rv1909", "gomez", "sencilla", "libre"] {
            let b = Biblia::incluida(id).unwrap();
            for (f, cita) in CONOCIDAS {
                let r: Vec<String> = b.indice().buscar(&b, f, 6).iter().map(Pasaje::titulo).collect();
                if r.first().is_none_or(|x| x != cita) {
                    mal.push(format!("{id}: «{f}» es {cita}: {r:?}"));
                }
            }
        }
        assert!(mal.is_empty(), "{} mal:\n{}", mal.len(), mal.join("\n"));
    }

    #[test]
    fn lo_que_no_esta_no_inventa() {
        let b = Biblia::rv1909();
        for f in ["", "a", "de la", "zzzz qqqq", "computadora satelite internet"] {
            assert_eq!(b.indice().buscar(&b, f, 6), [], "{f}");
        }
    }

    /// Escritas después de terminar la búsqueda y sin tocarla para que den:
    /// miden cómo le va con frases que no se tuvieron en cuenta al hacerla.
    const NUEVAS: [(&str, &str); 30] = [
        ("el llanto dura una noche pero a la mañana viene la alegria", "Salmos 30:5"),
        ("crea en mi un corazon limpio", "Salmos 51:10"),
        ("bienaventurados los de limpio corazon", "Mateo 5:8"),
        ("bienaventurados los pacificadores", "Mateo 5:9"),
        ("buscad primero el reino de dios", "Mateo 6:33"),
        ("busquen primeramente el reino de dios y su justicia", "Mateo 6:33"),
        ("alzare mis ojos a los montes", "Salmos 121:1"),
        ("levanto la vista a las montañas", "Salmos 121:1"),
        ("ninguna condenacion hay para los que estan en cristo", "Romanos 8:1"),
        ("si dios es por nosotros quien contra nosotros", "Romanos 8:31"),
        ("temed a dios y dadle gloria porque la hora de su juicio es venida", "Apocalipsis 14:7"),
        ("teman a dios y denle gloria", "Apocalipsis 14:7"),
        ("mas buscad las cosas de arriba", "Colosenses 3:1"),
        ("si confesamos nuestros pecados", "1 Juan 1:9"),
        ("dios es amor", "1 Juan 4:8"),
        ("el que no ama no conoce a dios", "1 Juan 4:8"),
        ("esfuerzate y se valiente", "Josué 1:9"),
        ("mira que te mando que te esfuerces y seas valiente", "Josué 1:9"),
        ("yo y mi casa serviremos a jehova", "Josué 24:15"),
        ("no os conformeis a este siglo", "Romanos 12:2"),
        ("sus misericordias son nuevas cada mañana", "Lamentaciones 3:23"),
        ("vengo pronto y mi galardon conmigo", "Apocalipsis 22:12"),
        ("el angel de jehova acampa alrededor de los que le temen", "Salmos 34:7"),
        ("los muertos nada saben", "Eclesiastés 9:5"),
        ("vestios de toda la armadura de dios", "Efesios 6:11"),
        ("pelea la buena batalla de la fe", "1 Timoteo 6:12"),
        ("he peleado la buena batalla he acabado la carrera", "2 Timoteo 4:7"),
        ("vuestro cuerpo es templo del espiritu santo", "1 Corintios 6:19"),
        ("hagase tu voluntad como en el cielo", "Mateo 6:10"),
        ("separados de mi nada podeis hacer", "Juan 15:5"),
    ];

    #[test]
    fn frases_que_no_se_conocian() {
        let b = Biblia::rv1909();
        let (mut primero, mut entre_seis) = (0, 0);
        for (f, cita) in NUEVAS {
            let r: Vec<String> = b.indice().buscar(&b, f, 6).iter().map(Pasaje::titulo).collect();
            let lugar = r.iter().position(|x| x == cita);
            if lugar != Some(0) {
                println!("{lugar:?} {f} ({cita}): {r:?}");
            }
            primero += usize::from(lugar == Some(0));
            entre_seis += usize::from(lugar.is_some());
        }
        println!("NUEVAS: {primero} primeros y {entre_seis} entre los seis, de {}", NUEVAS.len());
        assert!(entre_seis * 10 >= NUEVAS.len() * 8);
    }
}
