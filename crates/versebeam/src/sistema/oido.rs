//! La voz para la app de iced: lo que avisa `versebeam_sistema::oido` llega
//! como mensajes.

use crate::app::Msj;
use iced::Task;
use iced::futures::{SinkExt as _, Stream, StreamExt as _, channel::mpsc};
use versebeam_sistema::oido;

pub use versebeam_sistema::oido::{Aviso, Oido, PIEZAS, Voz, bajar_todo, instalada};

/// Baja el reconocedor y lo deja listo. Si la tarea se corta, deja de bajar.
pub fn bajar() -> Task<Msj> {
    Task::stream(avisos(|tx| oido::bajar(por(tx))))
}

/// Escucha el micrófono de Windows hasta que la app deja de mirar.
pub fn escuchar() -> impl Stream<Item = Msj> {
    avisos(|tx| oido::escuchar(por(tx)))
}

/// Pasa los avisos por el canal hasta que la app lo cierra.
fn por(tx: mpsc::UnboundedSender<Aviso>) -> impl FnMut(Aviso) -> bool + Send + 'static {
    move |a| match a {
        Aviso::Sigue => !tx.is_closed(),
        a => tx.unbounded_send(a).is_ok(),
    }
}

/// Lo que avisa `empezar`, como mensajes. Si la app deja de escuchar, el canal
/// se cierra y el hilo termina.
fn avisos(empezar: impl FnOnce(mpsc::UnboundedSender<Aviso>) + Send + 'static) -> impl Stream<Item = Msj> {
    iced::stream::channel(8, async move |mut tx: mpsc::Sender<Msj>| {
        let (enviar, mut recibir) = mpsc::unbounded();
        empezar(enviar);
        while let Some(a) = recibir.next().await {
            if tx.send(Msj::Voz(a)).await.is_err() {
                return;
            }
        }
    })
}
