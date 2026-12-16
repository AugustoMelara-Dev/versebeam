//! Lógica pura de Versebeam: citas, Biblia, diapositivas y estado.
//!
//! Este crate no conoce la interfaz ni el sistema operativo.
#![forbid(unsafe_code)]

pub mod biblia;
pub mod cita;
pub mod estado;
pub mod icono;
pub mod libros;
pub mod maqueta;

pub use biblia::Biblia;
