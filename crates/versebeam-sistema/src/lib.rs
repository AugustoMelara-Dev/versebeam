//! Lo que Versebeam le pide al sistema operativo: pantallas, ventanas,
//! archivos, versiones nuevas, imágenes y micrófono.
//!
//! Este crate no conoce la interfaz: lo usan la app de iced y la de Tauri.
// Nada de `unwrap` ni `expect` fuera de las pruebas: la proyección no se cae.
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod archivos;
pub mod arranque;
pub mod diapositivas;
pub mod himnario;
pub mod imagen;
pub mod medicion;
pub mod medios;
pub mod oido;
pub mod opciones;
pub mod programas;
pub mod reloj;
pub mod semana;
pub mod ventanas;
pub mod versiones;
mod vosk;
