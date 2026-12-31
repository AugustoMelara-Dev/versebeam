//! Lo que se guarda solo en esta computadora. Lo que no se pudo leer no se
//! pisa, y nada se escribe mientras el operador espera.

use super::ajustes::jpg_de;
use super::orden::en_hilo;
use super::*;
use std::collections::BTreeMap;
use std::path::PathBuf;
use versebeam_core::cancion::Cancion;
use versebeam_core::preferencias::Preferencias;
use versebeam_core::textos::tf;
use versebeam_sistema::archivos::{self, SegundaGuardada};
use versebeam_sistema::{imagen::FotoLeida, programas};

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
    segunda: Option<Option<SegundaGuardada>>,
    opciones: Option<Opciones>,
    tiempos: Option<(u64, BTreeMap<String, Vec<f64>>)>,
}

impl Escritura {
    fn vacia(&self) -> bool {
        *self == Self::default()
    }

    fn escribir(&self) -> Result<(), String> {
        if let Some(p) = &self.preferencias {
            archivos::guardar_preferencias(p)?;
            if self.otra_foto {
                archivos::quitar_otras_fotos(p.propio);
            }
        }
        if let Some((_, c)) = &self.canciones {
            archivos::guardar_canciones(c)?;
        }
        if let Some((_, p)) = &self.programa {
            programas::guardar(p)?;
            if let Some((_, fecha)) = &self.de_hoy {
                programas::guardar_como(p, fecha)?;
            }
        }
        if let Some(s) = &self.segunda {
            archivos::guardar_segunda(s.as_ref())?;
        }
        if let Some(o) = &self.opciones {
            o.guardar()?;
        }
        if let Some((_, t)) = &self.tiempos {
            archivos::guardar_tiempos(t)?;
        }
        Ok(())
    }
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
    en_curso: bool,
    /// Esto no se pudo escribir: se prueba de nuevo cuando algo cambia.
    fallo: Option<Escritura>,
    avisado: bool,
    /// Ya se dijo que cerrar pierde lo que no se guardó.
    pub insistio: bool,
    primera_vez: bool,
}

impl Guardado {
    pub fn ya_se_uso(&mut self) {
        if std::mem::take(&mut self.primera_vez) {
            // Sin cambios no habría nada que escribir, y la guía volvería.
            self.preferencias = Some(Preferencias { tamano: i8::MIN, ..Preferencias::default() });
        }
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
        let mut tareas = vec![en_hilo(move || {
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
            };
            Box::new(move |c| c.leido(guardados))
        })];
        if let Some(r) = logo {
            tareas.push(en_hilo(move || {
                let l = LogoLeido::leer(r);
                Box::new(move |c| {
                    if let Some(l) = l
                        && c.logo.is_none()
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
        self.mesa.biblia_leida(Ok(x.biblia));
        // El capítulo recordado se entiende recién con la Biblia leída.
        self.mesa.aplicar(&x.preferencias);
        self.guardado.preferencias = Some(self.mesa.preferencias());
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
                if !c.is_empty() {
                    self.mesa.sumar_canciones(c);
                }
                self.guardado.canciones = Some(self.mesa.cambios().canciones);
                problemas.extend(rotas);
            }
            Err(e) => problemas.push(tf("error.leer_canciones", &[&e])),
        }
        match x.programa {
            Ok((p, roto)) => {
                // Lo que se armó mientras se leía no se pierde.
                if self.mesa.programa.is_empty() && self.mesa.cambios().programa == 0 {
                    self.mesa.poner_programa(p);
                    self.enviado.programa = None;
                }
                self.guardado.programa = Some(self.mesa.cambios().programa);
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
        let companera = self.opciones.companera.clone();
        let mut tareas = vec![en_hilo(move || {
            let s = archivos::segunda_guardada();
            let otra = companera.and_then(|id| archivos::leer_incluida(&id).ok());
            Box::new(move |c| c.segunda_guardada(s, otra))
        })];
        if let Some(r) = self.opciones.himnario.clone() {
            tareas.push(Self::leer_himnario(r, false));
        }
        tareas.extend(self.mirar_la_semana());
        tareas
    }

    fn segunda_guardada(
        &mut self,
        s: Option<Result<(SegundaGuardada, Arc<Biblia>), String>>,
        otra: Option<Arc<Biblia>>,
    ) -> Vec<Tarea> {
        // Mientras se leía, el operador abrió otra o ya mandó algo.
        let tarde = self.mesa.estado().segunda.is_some() || self.mesa.vivo().is_some();
        match s {
            Some(_) if tarde => {}
            None => self.guardado.segunda = Some(None),
            Some(Err(nombre)) => self.mesa.avisar_problema(tf("segunda.perdida", &[&nombre])),
            Some(Ok((g, b))) => {
                self.guardado.archivo_segunda = Some((b.nombre.clone(), g.ruta.clone()));
                // Guardada por una versión que no anotaba su nombre.
                if archivos::hay_propia() && !g.ruta.starts_with("incluida:") && self.opciones.biblia_propia.is_none() {
                    self.opciones.biblia_propia = Some(b.nombre.clone());
                    self.ajustes.cambio();
                }
                match otra {
                    Some(o) if g.primera => self.mesa.leer_con(b, Some(o), g.doble),
                    Some(o) => self.mesa.leer_con(o, Some(b), g.doble),
                    None => self.mesa.segunda_de_antes(b, g.primera, g.doble),
                }
                self.guardado.segunda = Some(Some(g));
                self.vuelta += 1;
            }
        }
        Vec::new()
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
                x.de_hoy = self.mesa.ultimo().map(|_| (c.programa, reloj::hoy()));
            }
        }
        // Que no se haya podido leer no impide guardar la que se eligió hoy.
        let segunda = self.segunda_de_ahora();
        if g.segunda.as_ref().map_or(segunda.is_some(), |s| *s != segunda) {
            x.segunda = Some(segunda);
        }
        let (volumen, volumen_musica) = (self.mesa.volumen, self.mesa.volumen_musica);
        let con_musica = self.mesa.con_musica;
        let opciones = Opciones { volumen, volumen_musica, con_musica, ..self.opciones.clone() };
        if g.opciones.as_ref().is_some_and(|o| *o != opciones) {
            x.opciones = Some(opciones);
        }
        if g.tiempos != c.aprendidos {
            x.tiempos = Some((c.aprendidos, self.mesa.aprendidos().clone()));
        }
        x
    }

    fn anotar_guardado(&mut self, x: Escritura) {
        let g = &mut self.guardado;
        if x.preferencias.is_some() {
            g.preferencias = x.preferencias;
        }
        g.canciones = x.canciones.map(|(n, _)| n).or(g.canciones);
        g.programa = x.programa.map(|(n, _)| n).or(g.programa);
        g.de_hoy = x.de_hoy.map(|(n, _)| n).or(g.de_hoy);
        g.segunda = x.segunda.or(g.segunda.take());
        g.opciones = x.opciones.or(g.opciones.take());
        g.tiempos = x.tiempos.map_or(g.tiempos, |(n, _)| n);
        (g.fallo, g.avisado) = (None, false);
    }

    pub(super) fn guardar(&mut self) -> Option<Tarea> {
        if self.guardado.en_curso {
            return None;
        }
        let x = self.pendiente();
        if x.vacia() || self.guardado.fallo.as_ref() == Some(&x) {
            return None;
        }
        self.guardado.en_curso = true;
        Some(en_hilo(move || {
            let r = x.escribir();
            Box::new(move |c| {
                c.guardado.en_curso = false;
                match r {
                    Ok(()) => c.anotar_guardado(x),
                    Err(e) => {
                        c.guardado.fallo = Some(x);
                        if !std::mem::replace(&mut c.guardado.avisado, true) {
                            c.mesa.avisar_problema(tf("error.guardar", &[&e]));
                        }
                    }
                }
                Vec::new()
            })
        }))
    }

    /// Escribe todo ahora, sin otro hilo: antes de cerrar o de importar.
    pub(super) fn guardar_ya(&mut self) -> Result<(), String> {
        let x = self.pendiente();
        if x.vacia() {
            return Ok(());
        }
        x.escribir()?;
        self.anotar_guardado(x);
        Ok(())
    }

    /// Lo último que se cambió llega al disco. Si no se puede, se dice; con
    /// otra X seguida se cierra igual.
    pub(super) fn se_puede_cerrar(&mut self) -> bool {
        let falta = self.pendiente();
        let Err(_) = self.guardar_ya() else { return true };
        if std::mem::replace(&mut self.guardado.insistio, true) {
            return true;
        }
        let que: Vec<&str> = [
            (falta.canciones.is_some(), "cierre.canciones"),
            (falta.programa.is_some(), "cierre.programa"),
            (falta.preferencias.is_some() || falta.opciones.is_some(), "cierre.preferencias"),
            (falta.segunda.is_some(), "cierre.segunda"),
        ]
        .into_iter()
        .filter(|(si, _)| *si)
        .map(|(_, c)| t(c))
        .collect();
        self.mesa.avisar_problema(tf("cierre.varias", &[&que.join(", ")]));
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
        });
        assert_eq!(c.mesa.aviso(), None);
    }
}
