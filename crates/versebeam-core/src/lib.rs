//! Lógica pura de Versebeam: citas, Biblia, diapositivas y estado.
//!
//! Este crate no conoce la interfaz ni el sistema operativo.
#![forbid(unsafe_code)]
// Nada de `unwrap` ni `expect` fuera de las pruebas: el núcleo no se cae.
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

// Para que las pruebas de adentro usen los mismos archivos que las de afuera.
#[cfg(test)]
extern crate self as versebeam_core;

pub mod biblia;
pub mod buscar;
pub mod cambios;
pub mod cancion;
pub mod cita;
pub mod clasicos;
pub mod color;
pub mod estado;
pub mod himnario;
pub mod icono;
pub mod iglesia;
mod importar;
pub mod laminas;
pub mod libros;
pub mod maqueta;
pub mod mesa;
pub mod pegados;
pub mod plantilla;
pub mod preferencias;
pub mod programa;
pub mod semana;
pub mod textos;
pub mod traer;
pub mod voz;

pub use biblia::Biblia;
