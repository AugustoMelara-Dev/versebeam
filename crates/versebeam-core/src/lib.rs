//! Lógica pura de Versebeam: citas, Biblia, diapositivas y estado.
//!
//! Este crate no conoce la interfaz ni el sistema operativo.
#![forbid(unsafe_code)]
// Nada de `unwrap` ni `expect` fuera de las pruebas: el núcleo no se cae.
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod biblia;
pub mod cambios;
pub mod cita;
pub mod estado;
pub mod icono;
pub mod iglesia;
pub mod laminas;
pub mod libros;
pub mod maqueta;
pub mod preferencias;
pub mod textos;

pub use biblia::Biblia;
