//! La guía de la primera vez: tu iglesia, el fondo, las pantallas y una
//! práctica. La práctica corre en una mesa aparte, con un proyector de
//! mentira: por construcción, no puede tocar el de verdad.

use super::*;
use crate::vista::GuiaVista;
use versebeam_core::mesa::Accion;

pub struct Guia {
    mesa: Mesa,
    /// Cuántas de las cuatro van: escribir, Enter, flecha abajo y Esc.
    hechas: usize,
}

impl Guia {
    pub fn new(biblia: Arc<Biblia>, fondo: Fondo) -> Self {
        let mut mesa = Mesa::new(Estado::new(biblia));
        let p = |id, x, ancho, alto| Pantalla { id, x, y: 0, ancho, alto, escala: 1.0 };
        let lista = vec![p(1, 0, 1366, 768), p(2, 1366, 1920, 1080)];
        mesa.pantallas(Pantallas { lista, duplicadas: false, panel: Some(1) });
        // Con el fondo de la iglesia saldría su foto: la práctica va lisa.
        let fondo = if let Fondo::Propio(_) = fondo { Fondo::Oscuro } else { fondo };
        mesa.hacer(Accion::ElegirFondo { fondo: fondo.clave().into() });
        Self { mesa, hechas: 0 }
    }

    /// Una acción del operador. Las que no se practican se ignoran.
    pub fn practicar(&mut self, a: Accion, ahora: u64) {
        if !matches!(a, Accion::Escribir { .. } | Accion::Enter | Accion::Paso { .. } | Accion::Escape) {
            return;
        }
        self.mesa.tic(ahora);
        let antes = self.mesa.estado().vivo().map(|v| (v.versiculo, v.parte));
        let abajo = a == Accion::Paso { paso: 1 };
        self.mesa.hacer(a);
        let vivo = self.mesa.estado().vivo().map(|v| (v.versiculo, v.parte));
        let hecha = match self.hechas {
            0 => self.mesa.listo().is_some(),
            1 => self.mesa.al_aire(),
            2 => abajo && vivo != antes,
            3 => self.mesa.negro(),
            _ => false,
        };
        self.hechas += usize::from(hecha);
    }
}

impl Culto {
    pub(super) fn abrir_guia(&mut self) {
        self.guia = Some(Guia::new(self.mesa.estado().biblia.clone(), self.mesa.fondo()));
        self.ajustes.cambio();
    }

    pub(super) fn vista_de_la_guia(&mut self) -> Option<GuiaVista> {
        let mut g = self.guia.take()?;
        let fondo = g.mesa.estado().fondo;
        let cuadro = match g.mesa.visible() {
            Visible::Texto(Cuadro::Diapositiva(d)) => CuadroVista::de_texto(d, fondo, None),
            _ => CuadroVista::default(),
        };
        let previa = g.mesa.listo().cloned().and_then(|l| g.mesa.vista_de(&l));
        let v = GuiaVista {
            consulta: g.mesa.consulta().to_owned(),
            hechas: g.hechas,
            cuadro,
            previa: previa.map(|d| CuadroVista::de_texto(&d, g.mesa.fondo(), None)),
        };
        self.guia = Some(g);
        Some(v)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn nueva() -> Guia {
        Guia::new(Arc::new(Biblia::rv1909()), Fondo::Lamina)
    }

    fn escribir(t: &str) -> Accion {
        Accion::Escribir { texto: t.into() }
    }

    #[test]
    fn las_cuatro_tareas_en_orden() {
        let mut g = nueva();
        let tareas = [escribir("jn316"), Accion::Enter, Accion::Paso { paso: 1 }, Accion::Escape];
        for (i, a) in tareas.into_iter().enumerate() {
            assert_eq!(g.hechas, i);
            g.practicar(a, 1000 * (i as u64 + 1));
        }
        assert_eq!(g.hechas, 4);
    }

    /// Equivocarse no adelanta ni rompe: la tarea sigue esperando.
    #[test]
    fn equivocarse_no_adelanta() {
        let mut g = nueva();
        for a in [Accion::Enter, Accion::Paso { paso: 1 }, Accion::Escape, escribir("xyz"), Accion::Enter] {
            g.practicar(a, 0);
            assert_eq!(g.hechas, 0);
        }
        g.practicar(Accion::Presentar, 0);
        assert!(g.mesa.estado().presentando(), "la práctica no se puede cerrar sola");
        for a in [Accion::Escape, escribir("jn316"), Accion::Enter] {
            g.practicar(a, 5000);
        }
        assert_eq!(g.hechas, 2);
        g.practicar(Accion::Paso { paso: -1 }, 6000);
        assert_eq!(g.hechas, 2, "se pide la flecha para abajo");
    }
}
