//! La app: un solo estado, la ventana del panel y la de proyección.

use crate::{sistema, vista};
use iced::keyboard::{self, Key, Modifiers, key::Named};
use iced::widget::operation::{self, RelativeOffset};
use iced::{Element, Event, Size, Subscription, Task, event, window};
use std::sync::Arc;
use std::time::Instant;
use versebeam_core::{
    Biblia,
    estado::{Cuadro, Efecto, Estado, Mensaje, Pantalla},
    maqueta::fuentes,
};

pub const BUSCAR: &str = "buscar";
pub const LISTA: &str = "lista";

#[derive(Debug, Clone)]
pub enum Msj {
    Estado(Mensaje),
    /// Clic en un versículo de la lista (Shift se mira aparte).
    Clic(u16),
    Tecla(Key, Modifiers, window::Id),
    Modificadores(Modifiers),
    CerrarVentana(window::Id),
    PanelAbierto(u64),
    /// Un cuadro más de la transición.
    Cuadro,
    /// Paso de la demostración (`VERSEBEAM_DEMO=carpeta`).
    Demo(usize),
    Foto(String, window::Screenshot),
    Nada,
}

pub struct App {
    pub estado: Estado,
    /// Cómo se vería «Listo» en el proyector.
    pub listo: Option<Cuadro>,
    panel: Option<window::Id>,
    proyeccion: Option<(window::Id, Pantalla)>,
    inicio: Instant,
    shift: bool,
    demo: Option<std::path::PathBuf>,
}

/// La demostración: corre la app de verdad y saca fotos de sus propias ventanas.
/// No toca el teclado del sistema ni fotografía el escritorio.
const DEMO: &[(&str, u64)] = &[
    ("", 1500),
    ("foto 1-panel", 100),
    ("f5", 900),
    ("foto 2-f5", 100),
    ("escribir jn316", 300),
    ("enter", 150),
    ("foto 3-transicion", 900),
    ("foto 4-jn316", 100),
    ("esc", 700),
    ("foto 5-esc", 100),
    ("siguiente", 700),
    ("foto 6-siguiente", 300),
    ("salir", 0),
];

pub fn correr() -> iced::Result {
    let mut d = iced::daemon(App::boot, App::update, App::view)
        .title(|_: &App, _| "Versebeam".to_owned())
        .theme(|_: &App, _| vista::tema_iced())
        .subscription(App::subscription)
        .default_font(vista::INTER)
        .antialiasing(true);
    for f in fuentes::TODAS {
        d = d.font(f);
    }
    d.run()
}

impl App {
    pub fn new(estado: Estado) -> Self {
        let demo = std::env::var_os("VERSEBEAM_DEMO").map(Into::into);
        let mut app =
            Self { estado, listo: None, panel: None, proyeccion: None, inicio: Instant::now(), shift: false, demo };
        app.listo = app.estado.vista_listo().map(Cuadro::Diapositiva);
        app
    }

    fn boot() -> (Self, Task<Msj>) {
        let mut app = Self::new(Estado::new(Arc::new(Biblia::rv1909())));
        let (id, abrir) = window::open(window::Settings {
            size: Size::new(1366.0, 768.0),
            min_size: Some(Size::new(960.0, 600.0)),
            maximized: true,
            exit_on_close_request: false,
            ..Default::default()
        });
        app.panel = Some(id);
        let tarea = abrir.then(|id| window::raw_id::<Msj>(id).map(Msj::PanelAbierto));
        (app, tarea.chain(operation::focus(BUSCAR)))
    }

    /// Milisegundos desde que arrancó la app (el reloj del estado).
    pub fn ms(&self) -> u64 {
        self.inicio.elapsed().as_millis() as u64
    }

    pub fn update(&mut self, m: Msj) -> Task<Msj> {
        self.estado.actualizar(Mensaje::Tic(self.ms()));
        let mensaje = match m {
            Msj::Estado(m) => Some(m),
            Msj::Clic(n) => Some(Mensaje::Clic { versiculo: n, extender: self.shift }),
            Msj::Tecla(k, mods, id) => self.tecla(&k, mods, id),
            Msj::Modificadores(mods) => {
                self.shift = mods.shift();
                None
            }
            Msj::CerrarVentana(id) => (Some(id) == self.panel).then_some(Mensaje::Cerrar),
            Msj::PanelAbierto(raw) => {
                sistema::recordar_panel(raw);
                if let Some(dir) = &self.demo {
                    let _ = std::fs::create_dir_all(dir);
                    let _ = std::fs::write(dir.join("arranque.txt"), format!("{}\n", sistema::desde_el_inicio()));
                    return self.demo(0);
                }
                None
            }
            Msj::Demo(paso) => return self.demo(paso),
            Msj::Foto(nombre, f) => {
                if let Some(dir) = &self.demo {
                    let ruta = dir.join(format!("{nombre}.png"));
                    let _ = crate::captura::guardar_png(&ruta, &f.rgba, f.size.width, f.size.height);
                }
                return Task::none();
            }
            Msj::Cuadro | Msj::Nada => return Task::none(),
        };
        let Some(m) = mensaje else { return Task::none() };
        let listo_antes = self.estado.listo.map(|p| (p.libro, p.capitulo, p.desde));
        let mut tareas = Vec::new();
        for efecto in self.estado.actualizar(m) {
            tareas.push(match efecto {
                Efecto::ElegirArchivo => sistema::elegir_biblia(),
                Efecto::ExtenderPantallas => {
                    sistema::extender();
                    Task::none()
                }
                Efecto::Salir => iced::exit(),
            });
        }
        self.listo = self.estado.vista_listo().map(Cuadro::Diapositiva);
        let listo = self.estado.listo.map(|p| (p.libro, p.capitulo, p.desde));
        if listo != listo_antes
            && let Some((l, c, v)) = listo
        {
            let n = self.estado.biblia.capitulo(l, c).map_or(1, <[_]>::len).max(2);
            let y = f32::from(v.saturating_sub(1)) / (n - 1) as f32;
            tareas.push(operation::snap_to(LISTA, RelativeOffset { x: 0.0, y }));
        }
        tareas.push(self.sincronizar());
        tareas.push(operation::focus(BUSCAR));
        Task::batch(tareas)
    }

    fn demo(&mut self, paso: usize) -> Task<Msj> {
        let Some(&(accion, espera)) = DEMO.get(paso) else { return Task::none() };
        let (orden, resto) = accion.split_once(' ').unwrap_or((accion, ""));
        let mensaje = match orden {
            "f5" => Some(Mensaje::Presentar),
            "enter" => Some(Mensaje::Enter),
            "esc" => Some(Mensaje::Escape),
            "siguiente" => Some(Mensaje::Siguiente),
            "escribir" => Some(Mensaje::Escribir(resto.to_owned())),
            "salir" => return iced::exit(),
            _ => None,
        };
        let mut tareas = Vec::new();
        if orden == "foto" {
            let ventanas = [(self.panel, "panel"), (self.proyeccion.as_ref().map(|p| p.0), "proyeccion")];
            for (id, cual) in ventanas {
                if let Some(id) = id {
                    let nombre = format!("{resto}-{cual}");
                    tareas.push(window::screenshot(id).map(move |f| Msj::Foto(nombre.clone(), f)));
                }
            }
        }
        if let Some(m) = mensaje {
            tareas.push(self.update(Msj::Estado(m)));
        }
        tareas.push(Task::future(async move {
            let (tx, rx) = iced::futures::channel::oneshot::channel();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(espera));
                let _ = tx.send(());
            });
            let _ = rx.await;
            Msj::Demo(paso + 1)
        }));
        Task::batch(tareas)
    }

    /// Qué hace cada tecla. Las letras van al buscador; acá solo las que mandan.
    pub fn tecla(&self, k: &Key, mods: Modifiers, ventana: window::Id) -> Option<Mensaje> {
        match k.as_ref() {
            Key::Named(Named::F5) => Some(Mensaje::Presentar),
            Key::Named(Named::Enter) => Some(Mensaje::Enter),
            Key::Named(Named::ArrowDown | Named::PageDown) => Some(Mensaje::Siguiente),
            Key::Named(Named::ArrowUp | Named::PageUp) => Some(Mensaje::Anterior),
            Key::Named(Named::Escape) => Some(Mensaje::Escape),
            Key::Character(c) if mods.command() => match c {
                "+" | "=" => Some(Mensaje::Letra(1)),
                "-" => Some(Mensaje::Letra(-1)),
                "t" | "T" => Some(Mensaje::Tema),
                _ => None,
            },
            // Con la proyección al frente, el buscador no recibe teclas: el control remoto sí.
            Key::Character(c @ ("." | "b" | "B")) if Some(ventana) != self.panel && self.estado.consulta.is_empty() => {
                Some(Mensaje::Escribir(c.to_owned()))
            }
            _ => None,
        }
    }

    /// Abre, mueve o cierra la ventana de proyección según dónde tiene que estar.
    fn sincronizar(&mut self) -> Task<Msj> {
        let destino = self.estado.destino().cloned();
        match (&mut self.proyeccion, destino) {
            (None, None) => Task::none(),
            (Some((id, _)), None) => {
                let id = *id;
                self.proyeccion = None;
                window::close(id)
            }
            (Some((id, actual)), Some(d)) => {
                if *actual == d {
                    return Task::none();
                }
                *actual = d.clone();
                sistema::colocar(*id, &d)
            }
            (None, Some(d)) => {
                let (id, abrir) = window::open(window::Settings {
                    size: Size::new(640.0, 360.0),
                    decorations: false,
                    resizable: false,
                    visible: false,
                    level: window::Level::AlwaysOnTop,
                    exit_on_close_request: false,
                    #[cfg(windows)]
                    platform_specific: window::settings::PlatformSpecific { skip_taskbar: true, ..Default::default() },
                    ..Default::default()
                });
                self.proyeccion = Some((id, d.clone()));
                let volver = self.panel.map_or_else(Task::none, window::gain_focus);
                abrir.then(move |id| sistema::colocar(id, &d)).chain(volver)
            }
        }
    }

    pub fn view(&self, id: window::Id) -> Element<'_, Msj> {
        match &self.proyeccion {
            Some((p, _)) if *p == id => vista::proyeccion(&self.estado),
            _ => vista::panel(self),
        }
    }

    fn subscription(&self) -> Subscription<Msj> {
        let mut s = vec![event::listen_with(evento), Subscription::run(sistema::vigilar_pantallas)];
        if self.estado.proyeccion().1.is_some() {
            s.push(window::frames().map(|_| Msj::Cuadro));
        }
        Subscription::batch(s)
    }
}

fn evento(e: Event, _: event::Status, id: window::Id) -> Option<Msj> {
    match e {
        Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => Some(Msj::Tecla(key, modifiers, id)),
        Event::Keyboard(keyboard::Event::ModifiersChanged(m)) => Some(Msj::Modificadores(m)),
        Event::Window(window::Event::CloseRequested) => Some(Msj::CerrarVentana(id)),
        _ => None,
    }
}
