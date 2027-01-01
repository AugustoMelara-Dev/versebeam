//! Un solo hilo toca el culto. Todo lo que pasa (una tecla, un cable que se
//! suelta, un archivo que terminó de leerse) entra en una cola y se atiende en
//! orden; después se avisa a las páginas, primero a la proyección, y recién
//! entonces se hace lo que tarda. Así dos teclas seguidas no se cruzan y la
//! ventana nunca se traba esperando.

use crate::culto::{Culto, Para, Salida, Tarea};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

/// Donde vive la app: las ventanas de Tauri, o el servidor de las pruebas.
pub trait Casa: Send + 'static {
    /// Le manda una parte a una página. No espera a que la dibuje.
    fn mandar(&self, s: Salida);
    /// Lo que no es del culto: diálogos, ventanas, micrófono, salir.
    fn hacer(&self, t: Tarea, central: &Arc<Central>);
}

type Cambio = Box<dyn FnOnce(&mut Culto) -> Vec<Tarea> + Send>;

enum Pedido {
    Cambio(Cambio),
    /// Solo mira: no hay nada que avisar después.
    Mirada(Box<dyn FnOnce(&Culto) + Send>),
}

pub struct Central(Sender<Pedido>);

impl Central {
    pub fn new(culto: Culto, casa: impl Casa) -> Arc<Self> {
        let (cola, llegan) = channel();
        let central = Arc::new(Self(cola));
        let yo = central.clone();
        std::thread::spawn(move || yo.atender(culto, &casa, &llegan));
        central
    }

    /// Un cambio, en su turno.
    pub fn con(&self, f: impl FnOnce(&mut Culto) -> Vec<Tarea> + Send + 'static) {
        // Si el hilo ya no está, la app se está cerrando.
        let _ = self.0.send(Pedido::Cambio(Box::new(f)));
    }

    pub fn mirar(&self, f: impl FnOnce(&Culto) + Send + 'static) {
        let _ = self.0.send(Pedido::Mirada(Box::new(f)));
    }

    /// El reloj: lo que cambia sin que nadie toque nada.
    pub fn latir(self: &Arc<Self>) {
        let yo = self.clone();
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(Duration::from_millis(200));
                yo.con(|_| Vec::new());
            }
        });
    }

    fn atender(self: &Arc<Self>, mut culto: Culto, casa: &impl Casa, llegan: &Receiver<Pedido>) {
        while let Ok(p) = llegan.recv() {
            let f = match p {
                Pedido::Cambio(f) => f,
                Pedido::Mirada(f) => {
                    let _ = catch_unwind(AssertUnwindSafe(|| f(&culto)));
                    continue;
                }
            };
            // Un error en un cambio no deja al operador sin negro: se pierde
            // ese cambio y se sigue atendiendo.
            let mut tareas = catch_unwind(AssertUnwindSafe(|| {
                culto.tic();
                f(&mut culto)
            }))
            .unwrap_or_default();
            match catch_unwind(AssertUnwindSafe(|| culto.novedades())) {
                Ok(s) => s.into_iter().for_each(|s| casa.mandar(s)),
                // No se sabe qué hay que mostrar: negro.
                Err(_) => casa.mandar(culto.ante_la_duda()),
            }
            tareas.extend(catch_unwind(AssertUnwindSafe(|| culto.despues())).unwrap_or_default());
            for t in tareas {
                match t {
                    Tarea::EnHilo(f) => {
                        let yo = self.clone();
                        std::thread::spawn(move || {
                            let luego = f();
                            yo.con(luego);
                        });
                    }
                    t => casa.hacer(t, self),
                }
            }
        }
    }
}

impl Para {
    pub fn de(nombre: &str) -> Option<Self> {
        match nombre {
            "panel" => Some(Self::Panel),
            "proyeccion" => Some(Self::Proyeccion),
            "plataforma" => Some(Self::Plataforma),
            "celular" => Some(Self::Celular),
            "transmision" => Some(Self::Transmision),
            _ => None,
        }
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Panel => "panel",
            Self::Proyeccion => "proyeccion",
            Self::Plataforma => "plataforma",
            Self::Celular => "celular",
            Self::Transmision => "transmision",
        }
    }
}
