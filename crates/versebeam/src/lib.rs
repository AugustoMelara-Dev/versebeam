//! Versebeam: proyecta versículos de la Biblia en la iglesia.

// Nada de `unwrap` ni `expect` fuera de las pruebas: la proyección no se cae.
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod app;
pub mod captura;
pub mod laminas;
pub mod sistema;
pub mod vista;
