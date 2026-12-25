//! La regla central, escrita una sola vez: la usan la prueba al azar
//! (`nada_sale_por_error.rs`) y la que recorre todos los estados
//! (`src/estado/explorar.rs`).

use versebeam_core::estado::Mensaje;

/// ¿Puede este mensaje cambiar lo que se ve? (`docs/adr/0002-nada-sale-por-error.md`)
/// `escribiendo`: hay algo del operador en el buscador, y Esc es para borrarlo.
pub fn puede_cambiar(m: &Mensaje, escribiendo: bool) -> bool {
    match m {
        Mensaje::Enter
        | Mensaje::Siguiente
        | Mensaje::Anterior
        | Mensaje::Negro
        | Mensaje::Letra(_)
        | Mensaje::Fondo
        | Mensaje::ElegirFondo(_)
        | Mensaje::Presentar
        | Mensaje::Portada
        | Mensaje::Resaltar(_)
        | Mensaje::MarcarFrase
        | Mensaje::Confirmar => true,
        Mensaje::Escape => !escribiendo,
        // Escribir nunca cambia el proyector, tampoco «b» o «.» (el control
        // remoto llega como `Negro`).
        Mensaje::Escribir(_) => false,
        // Sin `_`: un mensaje nuevo no compila hasta que se decide acá.
        Mensaje::Clic { .. }
        | Mensaje::ElegirOpcion(_)
        // La lista, volver, la segunda versión y la voz dejan algo listo:
        // sale recién con Enter.
        | Mensaje::Marcar(_)
        | Mensaje::Anotar
        | Mensaje::PegarLista(_)
        | Mensaje::QuitarDeLista(_)
        | Mensaje::VaciarLista
        | Mensaje::DeshacerLista
        | Mensaje::Preparar(_)
        | Mensaje::TocarLista(_)
        | Mensaje::DeLaLista(_)
        // Las canciones se leen, se preparan y se corrigen sin tocar el
        // proyector: lo que está en vivo es una copia.
        | Mensaje::Canciones(_)
        | Mensaje::VerCanciones
        | Mensaje::AbrirHoja(_)
        | Mensaje::PrepararCancion { .. }
        | Mensaje::EditarCancion(_)
        | Mensaje::GuardarCancion { .. }
        | Mensaje::BorrarCancion(_)
        | Mensaje::Volver
        | Mensaje::AbrirSegunda
        | Mensaje::SegundaLeida(_)
        | Mensaje::QuitarSegunda
        | Mensaje::Intercambiar
        | Mensaje::Doble
        | Mensaje::Oido(_)
        | Mensaje::Capitulo(_)
        | Mensaje::EditarIglesia
        | Mensaje::GuardarIglesia(_)
        | Mensaje::CambiarBiblia
        | Mensaje::FondoPropio(_)
        | Mensaje::BibliaLeida(_)
        | Mensaje::Pantallas(_)
        | Mensaje::ElegirPantalla(_)
        | Mensaje::Extender
        | Mensaje::Cancelar
        | Mensaje::Cerrar
        | Mensaje::Tic(_)
        | Mensaje::BuscarNovedades
        | Mensaje::Novedad(_)
        | Mensaje::Actualizar
        | Mensaje::NovedadBajada => false,
    }
}
