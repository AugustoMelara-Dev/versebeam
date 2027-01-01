//! Recorre TODOS los estados a los que se puede llegar, no una muestra.
//!
//! Desde la app recién abierta se prueba cada acción del operador en cada
//! estado, hasta que no aparece ninguno nuevo. Las acciones son pocas y la
//! Biblia es de cuatro versículos: así termina, y lo que se prueba vale para
//! cualquier secuencia de esas acciones, tenga el largo que tenga.
//!
//! Lo que se deja afuera de la comparación: el reloj, el fundido (`anterior`)
//! y el contador `mandados`. Ninguno decide qué se proyecta.

use super::*;
use std::collections::{HashMap, VecDeque};

#[path = "../../tests/comun/puede_cambiar.rs"]
mod permiso;

/// Todo el estado menos el medidor de texto (pesa y no decide nada).
/// La lista es completa: un campo nuevo en `Estado` no compila hasta sumarlo.
macro_rules! foto {
    ($($campo:ident: $tipo:ty),* $(,)?) => {
        #[derive(Clone)]
        struct Foto { $($campo: $tipo),* }

        impl Foto {
            fn de(e: &Estado) -> Self {
                let Estado { medidor: _, $($campo),* } = e;
                Self { $($campo: $campo.clone()),* }
            }

            fn poner(&self, e: &mut Estado) {
                $(e.$campo.clone_from(&self.$campo);)*
            }
        }
    };
}

foto! {
    biblia: Arc<Biblia>, consulta: String, lectura: Lectura, listo: Option<Pasaje>, ancla: Option<u16>,
    capitulo: Option<(usize, u16)>, sesion: Option<Sesion>, pantallas: Pantallas, elegida: Option<u32>,
    fondo: Fondo, propio: Option<Propio>, tamano: i8, buscar_novedades: bool, logo_en_esquina: bool,
    novedad: Option<String>, ahora: u64, duracion: u64, aviso: Option<String>, confirmar: Option<Confirmacion>,
    iglesia: Option<Iglesia>, editar_iglesia: bool, cuadro: Cuadro, debajo: Option<Cuadro>, resto: Option<String>,
    anterior: Option<(Cuadro, u64)>, clave_cuadro: Option<ClaveCuadro>, mandados: u64, destapada: bool,
    ciudad_avisada: Option<(u32, u32)>, marcado: usize, lista: Vec<Item>, en_lista: Option<usize>,
    puesta: bool, bajada: bool, antes_de_quitar: Vec<(Vec<Item>, Option<usize>)>,
    mostrados: Vec<Item>, segunda: Option<Arc<Biblia>>, doble: bool, por_voz: Option<u64>,
    hablando_de: Option<(usize, u16)>, ultimo_oido: Option<(Pasaje, u64)>,
    canto_listo: Option<(Arc<Cancion>, usize)>, canciones: Vec<Arc<Cancion>>, halladas: (Vec<Hallada>, Vec<Hallada>),
    hoja: Hoja, abierta: Option<Arc<Cancion>>, editar_cancion: bool, apariencia: Apariencia,
}

impl Foto {
    /// Dos estados con la misma clave se comportan igual.
    fn clave(&self) -> String {
        format!(
            "{}|{}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{}|{}|{}|{:?}|{:?}|{:?}|{:?}|{}|{:?}|{:?}|{:?}|{}|{:?}|{:?}",
            self.biblia.nombre,
            self.consulta,
            self.lectura,
            self.listo,
            self.ancla,
            self.capitulo,
            self.sesion,
            self.pantallas,
            self.elegida,
            self.fondo,
            self.propio,
            self.tamano,
            self.buscar_novedades,
            self.logo_en_esquina,
            self.novedad,
            self.aviso,
            self.confirmar,
            self.iglesia,
            self.editar_iglesia,
            self.cuadro.contenido(),
            self.debajo.as_ref().map(Cuadro::contenido),
            self.clave_cuadro,
            self.destapada,
            self.ciudad_avisada,
            (
                self.marcado,
                &self.lista,
                self.en_lista,
                &self.mostrados,
                self.segunda.as_ref().map(|b| &b.nombre),
                self.doble,
                self.por_voz.map(|t| self.ahora < t),
                (self.puesta, self.bajada, &self.antes_de_quitar),
                (self.hablando_de, self.ultimo_oido.map(|(p, t)| (p, self.ahora < t + MS_MISMA_FRASE))),
                (&self.canto_listo, &self.canciones, &self.halladas, self.hoja, &self.abierta),
                (self.editar_cancion, self.apariencia)
            )
        )
    }
}

fn biblia(nombre: &str) -> Arc<Biblia> {
    let t = format!(
        "#nombre: {nombre}\nJuan 3:16\tDe {nombre}, el dieciséis.\nJuan 3:17\tDe {nombre}, el diecisiete.\n\
         Salmos 23:1\tDe {nombre}, el salmo.\nSalmos 23:2\tDe {nombre}, el que sigue.\n"
    );
    Arc::new(Biblia::leer_texto(&t).unwrap())
}

fn pantallas(n: u32, duplicadas: bool) -> Mensaje {
    let lista = (0..n)
        .map(|i| Pantalla { id: i + 1, x: i as i32 * 1920, y: 0, ancho: 1920, alto: 1080, escala: 1.0 })
        .collect();
    Mensaje::Pantallas(Pantallas { lista, duplicadas, panel: Some(1) })
}

/// Lo que se ve en el proyector: nada, negro o un contenido.
fn visto(e: &Estado) -> Option<Option<(String, String)>> {
    e.visible().map(Cuadro::contenido)
}

/// Qué regla se rompió al pasar de `antes` a `e` con `m`, si se rompió alguna.
fn revisar(
    antes: &Foto,
    visto_antes: &Option<Option<(String, String)>>,
    destino: Option<&Pantalla>,
    m: &Mensaje,
    e: &Estado,
    efectos: &[Efecto],
) -> Option<&'static str> {
    let ahora = visto(e);
    let con_contenido = matches!(ahora, Some(Some(_)));
    let cambio = ahora != *visto_antes;
    let presentaba = antes.sesion.is_some();
    if matches!(m, Mensaje::Pantallas(_) | Mensaje::ElegirPantalla(_)) {
        if cambio && con_contenido {
            return Some("un cambio de pantalla mostró contenido");
        }
    } else if cambio && !permiso::puede_cambiar(m, !antes.consulta.is_empty() && !antes.puesta) {
        return Some("cambió el proyector sin que el operador lo mandara");
    }
    if *m == Mensaje::Enter && antes.listo.is_none() && antes.canto_listo.is_none() && cambio {
        return Some("Enter sin nada listo cambió el proyector");
    }
    if *m == Mensaje::Enter && cambio {
        // Sale justo lo que estaba en «Sigue», y con tiempo de haberlo mirado.
        let cita = ahora.as_ref().and_then(|c| c.as_ref()).map(|(_, cita)| cita.clone());
        let lista = match &antes.canto_listo {
            Some((c, _)) => Some(c.titulo().to_owned()),
            None => antes.listo.map(|p| p.cita(p.desde)),
        };
        if cita != lista {
            return Some("Enter mandó otra cosa que la que estaba lista");
        }
        if antes.por_voz.is_some_and(|desde| antes.ahora < desde) {
            return Some("Enter mandó lo que la voz acababa de poner");
        }
    }
    if !e.presentando() && ahora.is_some() {
        return Some("se proyecta sin estar presentando");
    }
    if e.destino() != destino && !e.superpuesta() && con_contenido {
        return Some("la proyección cambió de pantalla con contenido");
    }
    if presentaba
        && efectos.iter().any(|f| matches!(f, Efecto::BuscarNovedades | Efecto::Actualizar(_) | Efecto::Instalar))
    {
        return Some("se buscó o se instaló una versión nueva mientras se presentaba");
    }
    if e.presentando() && e.aviso_novedad().is_some() {
        return Some("el aviso de versión nueva apareció mientras se presentaba");
    }
    if matches!(m, Mensaje::Portada | Mensaje::EditarIglesia)
        && !antes.editar_iglesia
        && e.editar_iglesia
        && e.confirmar.is_some()
    {
        return Some("el formulario se abrió encima de una pregunta que sigue esperando");
    }
    if matches!(m, Mensaje::Escape | Mensaje::Cancelar)
        && antes.confirmar.is_some()
        && antes.editar_iglesia
        && !e.editar_iglesia
    {
        return Some("contestar la pregunta cerró también el formulario de abajo");
    }
    if e.vivo().is_some() && e.canto().is_some() {
        return Some("hay un versículo y una canción en vivo a la vez");
    }
    if e.listo.is_some() && e.canto_listo.is_some() {
        return Some("hay un versículo y una canción listos a la vez");
    }
    if e.editar_iglesia && e.editar_cancion {
        return Some("hay dos formularios abiertos a la vez");
    }
    if matches!(m, Mensaje::FondoPropio(_)) && presentaba && e.fondo != antes.fondo {
        return Some("guardar el fondo propio cambió lo que se ve");
    }
    None
}

/// Recorre todo y devuelve cuántos estados y cuántos pasos hubo.
fn recorrer(nombre: &str, inicio: &[Mensaje], acciones: &[Mensaje]) -> (usize, usize) {
    let mut e = Estado::new(biblia("A"));
    for m in inicio {
        e.actualizar(m.clone());
    }
    let mut vistos: HashMap<String, usize> = HashMap::new();
    // De dónde salió cada estado, para contar cómo se llega a una falla.
    let mut origen: Vec<(usize, usize)> = vec![(0, 0)];
    let primera = Foto::de(&e);
    vistos.insert(primera.clave(), 0);
    let mut cola = VecDeque::from([(0, primera)]);
    let mut pasos = 0;
    while let Some((n, f)) = cola.pop_front() {
        let camino = |origen: &[(usize, usize)], ultimo: &str| {
            let mut c = vec![ultimo.to_owned()];
            let mut i = n;
            while i != 0 {
                c.push(format!("{:?}", acciones[origen[i].1]));
                i = origen[i].0;
            }
            c.reverse();
            c.join("\n  ")
        };
        f.poner(&mut e);
        let (antes, destino) = (visto(&e), e.destino().cloned());
        for (a, m) in acciones.iter().enumerate() {
            f.poner(&mut e);
            // El reloj avanza eso desde donde estaba: si no, una espera que
            // empieza después no terminaría nunca.
            let m = &if let Mensaje::Tic(d) = m { Mensaje::Tic(f.ahora + d) } else { m.clone() };
            let efectos = e.actualizar(m.clone());
            pasos += 1;
            if let Some(q) = revisar(&f, &antes, destino.as_ref(), m, &e, &efectos) {
                panic!("{nombre}: {q}\n  {}", camino(&origen, &format!("{m:?}")));
            }
            let nueva = Foto::de(&e);
            let id = origen.len();
            if let std::collections::hash_map::Entry::Vacant(v) = vistos.entry(nueva.clave()) {
                v.insert(id);
                origen.push((n, a));
                cola.push_back((id, nueva));
                assert!(id < 400_000, "{nombre}: las acciones elegidas dan demasiados estados");
            }
        }
        // De cualquier estado se sale: apretando Esc, a lo sumo a la cuarta no
        // queda contenido a la vista (una más lo vuelve a mostrar).
        f.poner(&mut e);
        let apagado = (0..=4).any(|_| {
            let sin_nada = !matches!(visto(&e), Some(Some(_)));
            e.actualizar(Mensaje::Escape);
            sin_nada
        });
        assert!(apagado, "{nombre}: cuatro Esc no apagan el proyector\n  {}", camino(&origen, "Escape ×4"));
    }
    println!("{nombre}: {} estados, {pasos} pasos, 0 violaciones", origen.len());
    (origen.len(), pasos)
}

fn escribir(t: &str) -> Mensaje {
    Mensaje::Escribir(t.into())
}

/// El culto: buscar, mandar, avanzar, apagar, con uno o dos proyectores.
#[test]
fn explorar_el_culto_entero() {
    let (n, _) = recorrer(
        "culto",
        &[pantallas(2, false)],
        &[
            escribir("jn316"),
            escribir("sal 23"),
            escribir(""),
            Mensaje::Enter,
            Mensaje::Siguiente,
            Mensaje::Anterior,
            Mensaje::Escape,
            Mensaje::Negro,
            Mensaje::Presentar,
            Mensaje::Confirmar,
            Mensaje::Cancelar,
            pantallas(1, false),
            pantallas(2, false),
        ],
    );
    assert!(n > 100, "recorrió solo {n} estados: algo dejó de responder");
}

/// Enchufar, desenchufar, duplicar y elegir pantalla en cualquier momento.
#[test]
fn explorar_las_pantallas() {
    let (n, _) = recorrer(
        "pantallas",
        &[],
        &[
            escribir("jn316"),
            Mensaje::Enter,
            Mensaje::Escape,
            Mensaje::Negro,
            Mensaje::Presentar,
            Mensaje::Confirmar,
            Mensaje::Cancelar,
            Mensaje::Cerrar,
            Mensaje::Extender,
            Mensaje::ElegirPantalla(2),
            Mensaje::ElegirPantalla(3),
            pantallas(1, false),
            pantallas(2, false),
            pantallas(2, true),
            pantallas(3, false),
        ],
    );
    assert!(n > 100, "recorrió solo {n} estados: algo dejó de responder");
}

/// Los ajustes (portada, fondo, Biblia, versión nueva) en medio del culto.
#[test]
fn explorar_los_ajustes_en_medio_del_culto() {
    let color = Propio::Color([0x12, 0x37, 0x2A]);
    let (n, _) = recorrer(
        "ajustes",
        &[pantallas(2, false)],
        &[
            escribir("jn316"),
            Mensaje::Enter,
            Mensaje::Escape,
            Mensaje::Presentar,
            Mensaje::Confirmar,
            Mensaje::Cancelar,
            Mensaje::Cerrar,
            Mensaje::Portada,
            Mensaje::EditarIglesia,
            Mensaje::GuardarIglesia(Iglesia { nombre: "Betania".into(), ciudad: String::new() }),
            Mensaje::Fondo,
            Mensaje::FondoPropio(Some(color)),
            Mensaje::FondoPropio(None),
            Mensaje::BibliaLeida(Ok(biblia("B"))),
            Mensaje::BibliaLeida(Err("dañado".into())),
            Mensaje::Novedad(Some("9.9.9".into())),
            Mensaje::Actualizar,
            Mensaje::NovedadBajada,
            // Con una sola pantalla la proyección tapa el panel.
            pantallas(1, false),
        ],
    );
    assert!(n > 100, "recorrió solo {n} estados: algo dejó de responder");
}

/// Lo que prepara versículos (palabras, lista, volver, voz, dos versiones):
/// en ningún estado llega al proyector sin Enter.
#[test]
fn explorar_lo_que_prepara() {
    let (n, _) = recorrer(
        "preparar",
        &[pantallas(2, false), Mensaje::PegarLista("Juan 3:16; Salmos 23:1".into())],
        &[
            escribir("\"dieciseis"),
            Mensaje::Marcar(1),
            Mensaje::Enter,
            Mensaje::Siguiente,
            Mensaje::Escape,
            Mensaje::Presentar,
            Mensaje::Confirmar,
            Mensaje::DeLaLista(1),
            Mensaje::QuitarDeLista(0),
            Mensaje::Volver,
            Mensaje::Oido("juan tres diecisiete".into()),
            Mensaje::Tic(5_000),
        ],
    );
    assert!(n > 100, "recorrió solo {n} estados: algo dejó de responder");
}

/// Quitar, vaciar y deshacer, en cualquier momento.
#[test]
fn explorar_la_lista() {
    let (n, _) = recorrer(
        "lista",
        &[pantallas(2, false), Mensaje::PegarLista("Juan 3:16; Salmos 23:1".into())],
        &[
            Mensaje::DeLaLista(1),
            Mensaje::QuitarDeLista(0),
            Mensaje::VaciarLista,
            Mensaje::DeshacerLista,
            Mensaje::Enter,
            Mensaje::Escape,
            Mensaje::Presentar,
        ],
    );
    assert!(n > 100, "recorrió solo {n} estados: algo dejó de responder");
}

#[test]
fn explorar_dos_versiones_y_marcas() {
    let (n, _) = recorrer(
        "versiones",
        &[pantallas(2, false), Mensaje::Presentar],
        &[
            escribir("jn316"),
            escribir("dieciseis"),
            Mensaje::Enter,
            Mensaje::Siguiente,
            Mensaje::Negro,
            Mensaje::SegundaLeida(Ok(biblia("B"))),
            Mensaje::QuitarSegunda,
            Mensaje::Intercambiar,
            Mensaje::Doble,
            Mensaje::MarcarFrase,
            Mensaje::Resaltar(Some((0, 1))),
        ],
    );
    assert!(n > 100, "recorrió solo {n} estados: algo dejó de responder");
}

fn canto(titulo: &str, letra: &str) -> Arc<Cancion> {
    Arc::new(Cancion::new(titulo, "", letra, true).unwrap())
}

/// Las canciones: buscarlas, prepararlas, corregirlas y borrarlas en medio del
/// culto. Nada de eso llega al proyector sin Enter, y lo que está en vivo no
/// cambia aunque se corrija.
#[test]
fn explorar_las_canciones() {
    let santo = canto("Santo", "uno\ndos\n\ntres");
    let (n, _) = recorrer(
        "canciones",
        &[pantallas(2, false), Mensaje::Canciones(vec![santo.clone(), canto("Aleluya", "gloria")]), Mensaje::Presentar],
        &[
            escribir("santo"),
            escribir("jn316"),
            Mensaje::Enter,
            Mensaje::Siguiente,
            Mensaje::Anterior,
            Mensaje::Escape,
            Mensaje::Portada,
            Mensaje::PrepararCancion { titulo: "Santo".into(), estrofa: 1 },
            Mensaje::EditarCancion(true),
            Mensaje::GuardarCancion { antes: Some("Santo".into()), cancion: canto("Santo", "otra") },
            Mensaje::BorrarCancion("Santo".into()),
        ],
    );
    assert!(n > 100, "recorrió solo {n} estados: algo dejó de responder");
}

/// La lista del culto con canciones, y la hoja de la izquierda.
#[test]
fn explorar_la_lista_con_canciones() {
    let (n, _) = recorrer(
        "lista con canciones",
        &[pantallas(2, false), Mensaje::Canciones(vec![canto("Santo", "uno\n\ndos")])],
        &[
            Mensaje::PegarLista("Santo\nJuan 3:16".into()),
            Mensaje::DeLaLista(1),
            Mensaje::QuitarDeLista(0),
            Mensaje::DeshacerLista,
            Mensaje::Volver,
            Mensaje::VerCanciones,
            Mensaje::Enter,
            Mensaje::Presentar,
            Mensaje::Confirmar,
            Mensaje::GuardarCancion { antes: Some("Santo".into()), cancion: canto("Santísimo", "uno") },
            Mensaje::BorrarCancion("Santísimo".into()),
        ],
    );
    assert!(n > 100, "recorrió solo {n} estados: algo dejó de responder");
}
