//! La guía de la primera vez: tu iglesia, el fondo, las pantallas y una
//! práctica. La práctica corre en un `Estado` aparte, con un proyector de
//! mentira: por construcción, no puede tocar el de verdad.

use crate::app::Msj;
use crate::sistema;
use std::sync::Arc;
use versebeam_core::{
    Biblia,
    estado::{Estado, Fondo, Mensaje, Pantalla, Pantallas},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paso {
    Iglesia,
    Fondo,
    Pantallas,
    Practica,
}

impl Paso {
    pub const TODOS: [Paso; 4] = [Paso::Iglesia, Paso::Fondo, Paso::Pantallas, Paso::Practica];

    pub fn numero(self) -> usize {
        self as usize + 1
    }

    pub fn siguiente(self) -> Option<Self> {
        Self::TODOS.get(self as usize + 1).copied()
    }

    pub fn anterior(self) -> Option<Self> {
        (self as usize).checked_sub(1).map(|i| Self::TODOS[i])
    }
}

/// Lo que se practica, en orden: las cuatro acciones de un culto.
pub const TAREAS: [&str; 4] =
    ["guia.practica.escribir", "guia.practica.enter", "guia.practica.flecha", "guia.practica.esc"];

pub struct Practica {
    pub estado: Estado,
    /// Cuántas tareas van hechas.
    pub hechas: usize,
}

impl Practica {
    pub fn new(biblia: Arc<Biblia>, fondo: Fondo) -> Self {
        let mut estado = Estado::new(biblia);
        let p = |id, x, ancho, alto| Pantalla { id, x, y: 0, ancho, alto, escala: 1.0 };
        let lista = vec![p(1, 0, 1366, 768), p(2, 1366, 1920, 1080)];
        estado.actualizar(Mensaje::Pantallas(Pantallas { lista, duplicadas: false, panel: Some(1) }));
        estado.actualizar(Mensaje::ElegirFondo(fondo));
        estado.actualizar(Mensaje::Presentar);
        Self { estado, hechas: 0 }
    }

    pub fn termino(&self) -> bool {
        self.hechas == TAREAS.len()
    }

    /// Una acción del operador. Las que no se practican se ignoran.
    pub fn actualizar(&mut self, m: Mensaje) {
        let sirve = matches!(
            m,
            Mensaje::Escribir(_)
                | Mensaje::Enter
                | Mensaje::Siguiente
                | Mensaje::Anterior
                | Mensaje::Escape
                | Mensaje::Tic(_)
        );
        if !sirve {
            return;
        }
        let antes = self.estado.mandados();
        let siguiente = m == Mensaje::Siguiente;
        self.estado.actualizar(m);
        let e = &self.estado;
        let hecha = match self.hechas {
            0 => e.listo.is_some(),
            1 => e.vivo().is_some(),
            2 => siguiente && e.mandados() > antes,
            3 => e.negro(),
            _ => false,
        };
        self.hechas += usize::from(hecha);
    }
}

pub struct Guia {
    pub paso: Paso,
    /// Lo elegido en el paso del fondo.
    pub fondo: Fondo,
    pub practica: Practica,
}

impl Guia {
    pub fn new(biblia: Arc<Biblia>, fondo: Fondo) -> Self {
        Self { paso: Paso::Iglesia, fondo, practica: Practica::new(biblia, fondo) }
    }

    /// Vuelve a empezar la práctica con el fondo elegido.
    pub fn practicar(&mut self, biblia: Arc<Biblia>) {
        self.practica = Practica::new(biblia, self.fondo);
    }
}

/// Lo que se toca en la guía.
#[derive(Clone, Debug)]
pub enum Toque {
    /// Desde Ajustes: verla otra vez.
    Abrir,
    Atras,
    Siguiente,
    /// Cerrarla sin terminar: no vuelve sola.
    Saltar,
    Fondo(Fondo),
    Practica(Mensaje),
}

impl From<Toque> for Msj {
    fn from(t: Toque) -> Self {
        Msj::Guia(t)
    }
}

/// Terminada o saltada, no vuelve a abrirse sola.
pub fn cerrar(e: &Estado) {
    // Si falla, la app lo dice con el próximo cambio.
    let _ = sistema::guardar_preferencias(&e.preferencias());
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn nueva() -> Practica {
        Practica::new(Arc::new(Biblia::rv1909()), Fondo::Lamina)
    }

    #[test]
    fn guia_las_cuatro_tareas_en_orden() {
        let mut p = nueva();
        for (i, m) in [Mensaje::Escribir("jn316".into()), Mensaje::Enter, Mensaje::Siguiente, Mensaje::Escape]
            .into_iter()
            .enumerate()
        {
            assert_eq!(p.hechas, i);
            p.actualizar(m);
        }
        assert!(p.termino());
    }

    /// Equivocarse no adelanta ni rompe: la tarea sigue esperando.
    #[test]
    fn guia_equivocarse_no_adelanta() {
        let mut p = nueva();
        for m in [Mensaje::Enter, Mensaje::Siguiente, Mensaje::Escape, Mensaje::Escribir("xyz".into()), Mensaje::Enter]
        {
            p.actualizar(m);
            assert_eq!(p.hechas, 0);
        }
        p.actualizar(Mensaje::Presentar);
        assert!(p.estado.presentando(), "la práctica no se puede cerrar sola");
        for m in [Mensaje::Escape, Mensaje::Escribir("jn316".into()), Mensaje::Enter] {
            p.actualizar(m);
        }
        assert_eq!(p.hechas, 2);
        p.actualizar(Mensaje::Anterior);
        assert_eq!(p.hechas, 2, "se pide la flecha para abajo");
    }

    #[test]
    fn guia_ida_y_vuelta_por_los_pasos() {
        let mut p = Paso::Iglesia;
        assert_eq!(p.anterior(), None);
        for n in 1..=4 {
            assert_eq!(p.numero(), n);
            if let Some(s) = p.siguiente() {
                assert_eq!(s.anterior(), Some(p));
                p = s;
            }
        }
        assert_eq!(p.siguiente(), None);
    }
}
