//! Lo que se guarda solo en esta computadora. Lo que no se pudo leer no se
//! pisa, y nada se escribe mientras el operador espera.

use super::ajustes::jpg_de;
use super::orden::en_hilo;
use super::*;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use versebeam_core::cancion::Cancion;
use versebeam_core::preferencias::Preferencias;
use versebeam_core::textos::tf;
use versebeam_sistema::archivos::{self, SegundaGuardada};
use versebeam_sistema::{imagen::FotoLeida, programas};

/// Lo que no se pudo escribir se prueba de nuevo solo, cada tantos milisegundos.
const REINTENTO: u64 = 10_000;

/// Lo que falta escribir, con todo adentro: se escribe en otro hilo.
#[derive(Clone, Default, PartialEq)]
struct Escritura {
    preferencias: Option<Preferencias>,
    /// Cambió el fondo propio: la foto de antes sobra.
    otra_foto: bool,
    canciones: Option<(u64, Vec<Arc<Cancion>>)>,
    programa: Option<(u64, versebeam_core::programa::Programa)>,
    /// Hoy se usó: queda guardado con la fecha, para repetirlo otra semana.
    de_hoy: Option<(u64, String)>,
    /// La Biblia que abrió la iglesia, como vino en su archivo.
    copia: Option<Arc<Vec<u8>>>,
    segunda: Option<Option<SegundaGuardada>>,
    opciones: Option<Opciones>,
    tiempos: Option<(u64, BTreeMap<String, Vec<f64>>)>,
}

/// Cómo salió: lo que llegó al disco, lo que no, y por qué.
#[derive(Default)]
struct Escrita {
    bien: Escritura,
    mal: Escritura,
    por: Option<String>,
}

impl Escritura {
    fn vacia(&self) -> bool {
        *self == Self::default()
    }

    /// Cada archivo por su lado: uno trabado no frena a los demás.
    fn escribir(self) -> Escrita {
        fn uno<T>(
            que: Option<T>,
            (bien, mal): (&mut Option<T>, &mut Option<T>),
            por: &mut Option<String>,
            guardar: impl FnOnce(&T) -> Result<(), String>,
        ) {
            let Some(x) = que else { return };
            match guardar(&x) {
                Ok(()) => *bien = Some(x),
                Err(e) => {
                    por.get_or_insert(e);
                    *mal = Some(x);
                }
            }
        }
        let Escrita { mut bien, mut mal, mut por } = Escrita::default();
        uno(self.preferencias, (&mut bien.preferencias, &mut mal.preferencias), &mut por, |p| {
            archivos::guardar_preferencias(p)?;
            if self.otra_foto {
                archivos::quitar_otras_fotos(p.propio);
            }
            Ok(())
        });
        mal.otra_foto = self.otra_foto && mal.preferencias.is_some();
        uno(self.canciones, (&mut bien.canciones, &mut mal.canciones), &mut por, |(_, c)| {
            archivos::guardar_canciones(c)
        });
        uno(self.de_hoy, (&mut bien.de_hoy, &mut mal.de_hoy), &mut por, |(_, nombre)| match &self.programa {
            Some((_, p)) => programas::guardar_como(p, nombre).map(drop),
            None => Ok(()),
        });
        uno(self.programa, (&mut bien.programa, &mut mal.programa), &mut por, |(_, p)| programas::guardar(p));
        if mal.de_hoy.is_some() {
            // Van juntos: así se reconoce que es lo mismo que ya falló.
            mal.programa = mal.programa.or_else(|| bien.programa.clone());
        }
        uno(self.copia, (&mut bien.copia, &mut mal.copia), &mut por, |d| archivos::guardar_copia(d));
        uno(self.segunda, (&mut bien.segunda, &mut mal.segunda), &mut por, |s| match s {
            Some(s) => archivos::guardar_segunda(Some(s)),
            None => archivos::soltar_segunda(),
        });
        uno(self.opciones, (&mut bien.opciones, &mut mal.opciones), &mut por, Opciones::guardar);
        uno(self.tiempos, (&mut bien.tiempos, &mut mal.tiempos), &mut por, |(_, t)| archivos::guardar_tiempos(t));
        Escrita { bien, mal, por }
    }

    /// Escribe uno por vez. Si ya se escribió algo más nuevo, esto sobra: lo
    /// nuevo lo tenía adentro, porque esto todavía no estaba anotado.
    fn en_su_turno(self, n: u64, ultima: &Mutex<u64>) -> Escrita {
        let mut ultima = ultima.lock().unwrap_or_else(PoisonError::into_inner);
        if n < *ultima {
            return Escrita::default();
        }
        *ultima = n;
        self.escribir()
    }

    /// Qué es, como lo llama la gente.
    fn nombres(&self) -> Vec<&'static str> {
        [
            (self.canciones.is_some(), "cierre.canciones"),
            (self.programa.is_some(), "cierre.programa"),
            (self.preferencias.is_some() || self.opciones.is_some(), "cierre.preferencias"),
            (self.segunda.is_some() || self.copia.is_some(), "cierre.segunda"),
        ]
        .into_iter()
        .filter(|(si, _)| *si)
        .map(|(_, c)| t(c))
        .collect()
    }
}

/// Lo que no se pudo escribir la última vez.
struct Fallo {
    que: Escritura,
    por: String,
    cuando: u64,
}

/// La línea fija del panel mientras algo no llega al disco.
#[derive(Serialize)]
pub(super) struct SinGuardar {
    texto: String,
    /// Qué falta, con sus nombres.
    falta: String,
}

/// Lo que ya está en el disco. `None`: todavía no se leyó, o no se pudo leer,
/// y entonces no se escribe.
#[derive(Default)]
pub struct Guardado {
    /// Las pruebas no tocan el disco.
    pub guarda: bool,
    preferencias: Option<Preferencias>,
    canciones: Option<u64>,
    programa: Option<u64>,
    de_hoy: Option<u64>,
    segunda: Option<Option<SegundaGuardada>>,
    opciones: Option<Opciones>,
    tiempos: u64,
    /// De qué archivo salió la segunda versión: nombre y lugar.
    pub archivo_segunda: Option<(String, PathBuf)>,
    /// La Biblia que se acaba de abrir, hasta que su copia está en el disco.
    pub copia: Option<Arc<Vec<u8>>>,
    en_curso: bool,
    /// Cuántas veces se mandó a escribir, y la última que se anotó.
    escrituras: u64,
    anotada: u64,
    /// La última que escribió. Es también el candado: el hilo y la X no
    /// escriben a la vez.
    ultima: Arc<Mutex<u64>>,
    fallo: Option<Fallo>,
    /// De qué programa es [`Opciones::del_dia`], y los de los que estuvieron
    /// abiertos antes: «Deshacer» puede volver a cualquiera.
    de_cual: u64,
    del_dia: BTreeMap<u64, String>,
    /// Ya se dijo que cerrar pierde lo que no se guardó.
    pub insistio: bool,
    /// Se tocó la X antes de terminar de leer.
    cierra_al_leer: bool,
    primera_vez: bool,
}

impl Guardado {
    pub fn ya_se_uso(&mut self) {
        if std::mem::take(&mut self.primera_vez) {
            // Sin cambios no habría nada que escribir, y la guía volvería.
            self.preferencias = Some(Preferencias { tamano: i8::MIN, ..Preferencias::default() });
        }
    }

    /// Hizo otra cosa: ya no quiere cerrar.
    pub fn sigue_trabajando(&mut self) {
        (self.insistio, self.cierra_al_leer) = (false, false);
    }
}

impl Culto {
    /// Lo guardado en esta computadora. La Biblia y lo pesado se leen en otro
    /// hilo: el panel no los espera.
    pub fn abrir() -> (Self, Vec<Tarea>) {
        let mut c = Self::new(Arc::new(Biblia::vacia("Reina-Valera 1909")));
        c.leyendo = true;
        c.guardado.guarda = true;
        c.guardado.primera_vez = archivos::primera_vez();
        c.opciones = Opciones::leer();
        (c.mesa.volumen, c.mesa.volumen_musica) = (c.opciones.volumen, c.opciones.volumen_musica);
        c.mesa.con_musica = c.opciones.con_musica;
        c.mesa.poner_aprendidos(archivos::leer_tiempos());
        c.opciones.biblia_propia = c.opciones.biblia_propia.take().filter(|_| archivos::hay_propia());
        c.guardado.opciones = Some(c.opciones.clone());
        let logo = match archivos::leer_iglesia() {
            Some((i, logo)) => {
                c.mesa.poner_iglesia(Some(i));
                logo
            }
            None => None,
        };
        let p = archivos::leer_preferencias();
        c.mesa.aplicar(&p);
        // Recién actualizada: qué cambió, una sola vez.
        let ahora = env!("CARGO_PKG_VERSION");
        if archivos::version_anterior().is_some_and(|v| v != ahora)
            && let Some(n) = versebeam_core::cambios::notas(include_str!("../../../../CHANGELOG.md"), ahora)
        {
            c.mesa.avisar(format!("Versebeam {ahora}: {n}"));
        }
        if c.guardado.primera_vez {
            c.abrir_guia();
        }
        let companera = c.opciones.companera.clone();
        let mut tareas = vec![en_hilo(move || {
            // Las elegidas la última vez se leen a la vez que la 1909 y entran
            // con ella: nunca se ve primero la que no es.
            let segunda = std::thread::spawn(archivos::segunda_guardada);
            let otra = companera.map(|id| std::thread::spawn(move || archivos::leer_incluida(&id).ok()));
            let base = Arc::new(Biblia::rv1909());
            let (pegados, malos) = archivos::leer_pegados();
            let b = if pegados.is_empty() { base.clone() } else { Arc::new(pegados.sobre(&base)) };
            // La búsqueda por palabras, antes de la primera letra.
            b.indice();
            let guardados = Leido {
                canciones: archivos::leer_canciones(),
                programa: programas::leer(&b),
                biblia: b,
                base,
                pegados,
                malos,
                preferencias: p,
                segunda: segunda.join().ok().flatten(),
                companera: otra.and_then(|h| h.join().ok().flatten()),
            };
            Box::new(move |c| c.leido(guardados))
        })];
        if let Some(r) = logo {
            let turno = de_antes(&c.elecciones.logo);
            tareas.push(en_hilo(move || {
                let l = LogoLeido::leer(r);
                Box::new(move |c| {
                    if let Some(l) = l
                        && turno.sigue()
                    {
                        c.poner_logo(l);
                    }
                    Vec::new()
                })
            }));
        }
        if let Some(Propio::Foto(_)) = c.propio() {
            tareas.push(en_hilo(|| {
                let f = archivos::foto_guardada().map(|f| (jpg_de(&f), f));
                Box::new(move |c| c.foto_leida(f))
            }));
        }
        tareas.extend(c.buscar_novedades());
        (c, tareas)
    }

    fn foto_leida(&mut self, f: Option<(Vec<u8>, FotoLeida)>) -> Vec<Tarea> {
        match f {
            Some((jpg, f)) if self.propio() == Some(Propio::Foto(f.huella)) => {
                self.poner_foto(f, jpg);
                self.cambio_ajustes();
            }
            // Mientras se leía, el operador eligió otro fondo.
            _ if !matches!(self.propio(), Some(Propio::Foto(_))) || self.ajustes.foto.is_some() => {}
            _ => {
                self.poner_fondo(None);
                self.mesa.avisar_problema(t("aviso.foto_perdida"));
            }
        }
        Vec::new()
    }

    fn leido(&mut self, x: Leido) -> Vec<Tarea> {
        self.leyendo = false;
        let aviso = self.mesa.aviso().filter(|a| a.texto != t("biblia.cargando")).cloned();
        if let Some(g) = &mut self.guia {
            *g = guia::Guia::new(x.biblia.clone(), self.mesa.fondo());
        }
        (self.base, self.pegados) = (x.base, x.pegados);
        // Mientras se leía se pudo elegir otra: esta queda al lado.
        let e = self.mesa.estado();
        let (p, al_lado, doble) = (e.biblia.clone(), e.segunda.clone(), e.doble);
        if p.nombre == x.biblia.nombre {
            self.mesa.biblia_leida(Ok(x.biblia));
        } else if al_lado.is_some_and(|b| b.nombre == x.biblia.nombre) {
            self.mesa.leer_con(p, Some(x.biblia), doble);
        }
        // Lo demás ya se aplicó al abrir, y desde entonces se pudo cambiar.
        self.mesa.volver_al_capitulo(x.preferencias.capitulo);
        let capitulo = self.mesa.preferencias().capitulo;
        self.guardado.preferencias.get_or_insert(Preferencias { capitulo, ..x.preferencias });
        let mut problemas = Vec::new();
        match x.malos {
            Ok(0) => {}
            Ok(n) => problemas.push(tf("pegados.rotos", &[&n])),
            Err(e) => {
                self.pegados_sin_leer = true;
                problemas.push(tf("pegados.no_leidos", &[&e]));
            }
        }
        match x.canciones {
            Ok((c, rotas)) => {
                let de_hoy = self.mesa.estado().canciones.clone();
                if !c.is_empty() {
                    self.mesa.sumar_canciones(c);
                }
                // Las que se escribieron mientras se leía ganan, y falta guardarlas.
                self.guardado.canciones = Some(if de_hoy.is_empty() { self.mesa.cambios().canciones } else { 0 });
                if !de_hoy.is_empty() {
                    self.mesa.sumar_canciones(de_hoy);
                }
                problemas.extend(rotas);
            }
            Err(e) => problemas.push(tf("error.leer_canciones", &[&e])),
        }
        match x.programa {
            Ok((p, roto)) => {
                // Uno vacío no es el que quedó en el archivo de hoy.
                if p.is_empty() {
                    self.opciones.del_dia = None;
                }
                // El mismo día sigue por donde iba; otro, desde el principio.
                let hoy = self.opciones.del_dia.as_ref().is_some_and(|n| programas::es_del_dia(n, &reloj::hoy()));
                self.mesa.poner_programa(p, self.opciones.iba.filter(|_| hoy));
                // Mientras se leía se pudo vaciar lo que había: con lo leído, es el de siempre.
                self.guardado.de_cual = self.mesa.cual_programa();
                self.guardado.de_hoy = Some(0);
                self.enviado.programa = None;
                // Si se armó algo mientras se leía, ya no es 0: falta guardarlo.
                self.guardado.programa = Some(0);
                problemas.extend(roto);
            }
            Err(e) => problemas.push(tf("programa.no_leido", &[&e])),
        }
        // Leer no es avisar: queda lo que ya decía, o lo que salió mal.
        match (problemas.is_empty(), aviso) {
            (false, _) => self.mesa.avisar_problema(problemas.join(" ")),
            (true, Some(a)) if a.problema => self.mesa.avisar_problema(a.texto),
            (true, Some(a)) => self.mesa.avisar(a.texto),
            (true, None) => self.mesa.callar(),
        }
        self.cambio_ajustes();
        self.segunda_guardada(x.segunda, x.companera);
        let mut tareas = Vec::new();
        let turno = de_antes(&self.elecciones.himnario);
        if let Some(r) = self.opciones.himnario.clone().filter(|_| turno.sigue()) {
            tareas.push(Self::leer_himnario(r, false, turno));
        }
        tareas.extend(self.mirar_la_semana());
        if self.guardado.cierra_al_leer {
            self.guardado.sigue_trabajando();
            if self.se_puede_cerrar() {
                tareas.push(Tarea::Salir);
            }
        }
        tareas
    }

    fn segunda_guardada(
        &mut self,
        s: Option<Result<(SegundaGuardada, Arc<Biblia>), String>>,
        otra: Option<Arc<Biblia>>,
    ) {
        // Mientras se leía, el operador eligió otra. Que haya algo en vivo no
        // importa: leer con otra no lo cambia.
        let elegida = ![&self.elecciones.biblia, &self.elecciones.segunda].iter().all(|e| de_antes(e).sigue());
        match s {
            None => _ = self.guardado.segunda.get_or_insert(None),
            Some(Ok((g, _))) if elegida => _ = self.guardado.segunda.get_or_insert(Some(g)),
            Some(Err(_)) if elegida => {}
            Some(Err(nombre)) => self.mesa.sumar_problema(&tf("segunda.perdida", &[&nombre])),
            Some(Ok((g, b))) => {
                self.guardado.archivo_segunda = Some((b.nombre.clone(), g.ruta.clone()));
                // Guardada por una versión que no anotaba su nombre.
                if archivos::hay_propia() && !g.ruta.starts_with("incluida:") && self.opciones.biblia_propia.is_none() {
                    self.opciones.biblia_propia = Some(b.nombre.clone());
                    self.ajustes.cambio();
                }
                let otra = otra.unwrap_or_else(|| self.mesa.estado().biblia.clone());
                let (p, al_lado) = if g.primera { (b, otra) } else { (otra, b) };
                self.mesa.leer_con(p, Some(al_lado), g.doble);
                self.guardado.segunda = Some(Some(g));
                self.vuelta += 1;
            }
        }
    }

    fn segunda_de_ahora(&self) -> Option<SegundaGuardada> {
        let (nombre, ruta) = self.guardado.archivo_segunda.as_ref()?;
        let e = self.mesa.estado();
        let primera = e.biblia.nombre == *nombre;
        let segunda = e.segunda.as_ref()?;
        (primera || segunda.nombre == *nombre).then(|| SegundaGuardada { ruta: ruta.clone(), primera, doble: e.doble })
    }

    /// Lo que cambió desde la última vez que se escribió.
    fn pendiente(&self) -> Escritura {
        let mut x = Escritura::default();
        let g = &self.guardado;
        if !g.guarda {
            return x;
        }
        // Con la Biblia sin leer, el capítulo recordado todavía no vale.
        if let Some(antes) = g.preferencias.as_ref().filter(|_| !self.leyendo) {
            let ahora = self.mesa.preferencias();
            if *antes != ahora {
                x.otra_foto = antes.propio != ahora.propio;
                x.preferencias = Some(ahora);
            }
        }
        let c = self.mesa.cambios();
        if g.canciones.is_some_and(|n| n != c.canciones) {
            x.canciones = Some((c.canciones, self.mesa.estado().canciones.clone()));
        }
        if let Some(n) = g.programa {
            let usado = self.mesa.ultimo().is_some() && g.de_hoy != Some(c.programa);
            if n != c.programa || usado {
                x.programa = Some((c.programa, self.mesa.programa.clone()));
                let nombre = self.opciones.del_dia.clone().filter(|_| self.mesa.ultimo().is_some());
                x.de_hoy = nombre.map(|n| (c.programa, n));
            }
        }
        x.copia.clone_from(&g.copia);
        // Que no se haya podido leer no impide guardar la que se eligió hoy.
        let segunda = self.segunda_de_ahora();
        if g.segunda.as_ref().map_or(segunda.is_some(), |s| *s != segunda) {
            x.segunda = Some(segunda);
        }
        let (volumen, volumen_musica) = (self.mesa.volumen, self.mesa.volumen_musica);
        let con_musica = self.mesa.con_musica;
        let iba = if self.leyendo { self.opciones.iba } else { self.mesa.lugar_del_ultimo() };
        let opciones = Opciones { volumen, volumen_musica, con_musica, iba, ..self.opciones.clone() };
        if g.opciones.as_ref().is_some_and(|o| *o != opciones) {
            x.opciones = Some(opciones);
        }
        if g.tiempos != c.aprendidos {
            x.tiempos = Some((c.aprendidos, self.mesa.aprendidos().clone()));
        }
        x
    }

    /// Con qué nombre se guarda solo el programa: uno por día, o más si se
    /// vació o se abrió otro. Los cambios al mismo siguen en el suyo.
    fn nombrar_el_de_hoy(&mut self) {
        if !self.guardado.guarda || self.leyendo {
            return;
        }
        self.seguir_al_programa();
        if self.mesa.programa.is_empty() {
            self.opciones.del_dia = None;
        } else if self.mesa.ultimo().is_some() {
            let hoy = reloj::hoy();
            if !self.opciones.del_dia.as_ref().is_some_and(|n| programas::es_del_dia(n, &hoy)) {
                self.opciones.del_dia =
                    Some(programas::libre(&hoy, |n| self.guardado.del_dia.values().any(|x| x == n)));
            }
        }
    }

    /// El archivo del día es del programa, no de lo que esté a la vista: si
    /// ahora es otro, el nombre queda con el de antes y vuelve con él.
    pub(super) fn seguir_al_programa(&mut self) {
        let cual = self.mesa.cual_programa();
        if self.leyendo || cual == self.guardado.de_cual {
            return;
        }
        let antes = std::mem::replace(&mut self.guardado.de_cual, cual);
        if let Some(n) = self.opciones.del_dia.take() {
            self.guardado.del_dia.insert(antes, n);
        }
        self.opciones.del_dia = self.guardado.del_dia.remove(&cual);
    }

    /// Hay canciones en el disco que no se pudieron leer: las de hoy no se guardan.
    pub(super) fn canciones_sin_leer(&self) -> bool {
        self.guardado.guarda && !self.leyendo && self.guardado.canciones.is_none()
    }

    /// Anota lo que llegó al disco y lo que no. De una escritura más vieja que
    /// la última anotada, nada.
    fn anotar_escrita(&mut self, n: u64, x: Escrita) -> Result<(), String> {
        let ahora = self.mesa.ahora();
        let g = &mut self.guardado;
        if n < g.anotada {
            return Ok(());
        }
        g.anotada = n;
        let Escrita { bien, mal, por } = x;
        g.preferencias = bien.preferencias.or(g.preferencias.take());
        g.canciones = bien.canciones.map(|(n, _)| n).or(g.canciones);
        g.programa = bien.programa.map(|(n, _)| n).or(g.programa);
        g.de_hoy = bien.de_hoy.map(|(n, _)| n).or(g.de_hoy);
        g.copia.take_if(|c| bien.copia.as_ref().is_some_and(|b| Arc::ptr_eq(b, c)));
        g.segunda = bien.segunda.or(g.segunda.take());
        g.opciones = bien.opciones.or(g.opciones.take());
        g.tiempos = bien.tiempos.map_or(g.tiempos, |(n, _)| n);
        g.fallo = por.clone().map(|por| Fallo { que: mal, por, cuando: ahora });
        por.map_or(Ok(()), Err)
    }

    fn proxima_escritura(&mut self) -> (u64, Arc<Mutex<u64>>) {
        self.guardado.escrituras += 1;
        (self.guardado.escrituras, self.guardado.ultima.clone())
    }

    pub(super) fn guardar(&mut self) -> Option<Tarea> {
        self.nombrar_el_de_hoy();
        if self.guardado.en_curso {
            return None;
        }
        let x = self.pendiente();
        if x.vacia() {
            self.guardado.fallo = None;
            return None;
        }
        // Lo mismo que ya falló espera; con algo nuevo se prueba enseguida.
        let espera = |f: &Fallo| f.que == x && self.mesa.ahora() < f.cuando + REINTENTO;
        if self.guardado.fallo.as_ref().is_some_and(espera) {
            return None;
        }
        self.guardado.en_curso = true;
        let (n, ultima) = self.proxima_escritura();
        Some(en_hilo(move || {
            let r = x.en_su_turno(n, &ultima);
            Box::new(move |c| {
                c.guardado.en_curso = false;
                let canciones = |f: &Option<Fallo>| f.as_ref().and_then(|f| f.que.canciones.as_ref().map(|(n, _)| *n));
                let (habia, antes) = (c.guardado.fallo.is_some(), canciones(&c.guardado.fallo));
                let r = c.anotar_escrita(n, r);
                // La línea fija queda. Además se dice al empezar, y cada vez que
                // el aviso dijo «está guardada» y no era cierto.
                let ahora = canciones(&c.guardado.fallo);
                if let Err(e) = r
                    && (!habia || (ahora.is_some() && ahora != antes))
                {
                    c.mesa.avisar_problema(tf("error.guardar", &[&e]));
                }
                Vec::new()
            })
        }))
    }

    /// Escribe todo ahora, sin otro hilo: antes de cerrar o de importar. Espera
    /// al que esté escribiendo.
    pub(super) fn guardar_ya(&mut self) -> Result<(), String> {
        self.nombrar_el_de_hoy();
        let x = self.pendiente();
        if x.vacia() {
            return Ok(());
        }
        let (n, ultima) = self.proxima_escritura();
        let r = x.en_su_turno(n, &ultima);
        self.anotar_escrita(n, r)
    }

    /// Lo que no está en el disco, para decirlo mientras dure.
    pub(super) fn sin_guardar(&self) -> Option<SinGuardar> {
        let g = &self.guardado;
        if let Some(f) = &g.fallo {
            let falta = tf("sin_guardar.falta", &[&f.que.nombres().join(", ")]);
            return Some(SinGuardar { texto: tf("sin_guardar", &[&f.por]), falta });
        }
        // Lo que no se pudo leer no se pisa: lo de hoy tampoco se guarda.
        let c = self.mesa.cambios();
        let nombres: Vec<&str> = [
            (g.canciones.is_none() && c.canciones > 0, "cierre.canciones"),
            (g.programa.is_none() && c.programa > 0, "cierre.programa"),
        ]
        .into_iter()
        .filter(|(si, _)| *si && g.guarda && !self.leyendo)
        .map(|(_, c)| t(c))
        .collect();
        let falta = tf("sin_guardar.falta", &[&nombres.join(", ")]);
        (!nombres.is_empty()).then(|| SinGuardar { texto: t("sin_guardar.no_leido").to_owned(), falta })
    }

    /// La X antes de terminar de leer: lo de recién todavía no se puede
    /// escribir sin pisar lo guardado.
    pub(super) fn cerrar_al_leer(&mut self) {
        (self.guardado.cierra_al_leer, self.guardado.insistio) = (true, true);
        self.mesa.avisar(t("cierre.leyendo"));
    }

    /// Lo último que se cambió llega al disco. Si no se puede, se dice; con
    /// otra X seguida se cierra igual.
    pub(super) fn se_puede_cerrar(&mut self) -> bool {
        let Err(_) = self.guardar_ya() else { return true };
        if std::mem::replace(&mut self.guardado.insistio, true) {
            return true;
        }
        let que = self.guardado.fallo.as_ref().map(|f| f.que.nombres().join(", ")).unwrap_or_default();
        self.mesa.avisar_problema(tf("cierre.varias", &[&que]));
        false
    }
}

struct Leido {
    biblia: Arc<Biblia>,
    /// La misma, sin lo pegado.
    base: Arc<Biblia>,
    pegados: Pegados,
    /// Cuántos pegados no se entendieron, o por qué no se leyeron.
    malos: Result<usize, String>,
    preferencias: Preferencias,
    canciones: Result<(Vec<Arc<Cancion>>, Option<String>), String>,
    programa: Result<(versebeam_core::programa::Programa, Option<String>), String>,
    /// La segunda versión de la última vez, y la que iba con ella.
    segunda: Option<Result<(SegundaGuardada, Arc<Biblia>), String>>,
    companera: Option<Arc<Biblia>>,
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use versebeam_core::mesa::Accion;

    /// El aviso de que la Biblia se está leyendo se va cuando se leyó.
    #[test]
    fn el_aviso_de_que_carga_no_queda() {
        let mut c = Culto::new(Arc::new(Biblia::vacia("Reina-Valera 1909")));
        c.mesa.hacer(Accion::Escribir { texto: "rom828".into() });
        c.mesa.hacer(Accion::Enter);
        assert_eq!(c.mesa.aviso().map(|a| a.texto.as_str()), Some(t("biblia.cargando")));
        let b = Arc::new(Biblia::rv1909());
        c.leido(Leido {
            biblia: b.clone(),
            base: b,
            pegados: Pegados::default(),
            malos: Ok(0),
            preferencias: Preferencias::default(),
            canciones: Ok((Vec::new(), None)),
            programa: Ok((Default::default(), None)),
            segunda: None,
            companera: None,
        });
        assert_eq!(c.mesa.aviso(), None);
    }
}
