# Para asistentes de código

Versebeam proyecta versículos en la iglesia. Textos de la app y de los commits en español.

## Antes de terminar

`cargo xtask check` tiene que terminar en `TODO EN VERDE`. No abre ventanas.

## Reglas

- Al proyector no llega nada que el operador no haya mandado (`docs/adr/0002-nada-sale-por-error.md`). Toda función nueva entra en la prueba `nada_sale_por_error`.
- `crates/versebeam-core` no depende de la interfaz ni del sistema: la prueba `nucleo_sin_interfaz` lo vigila.
- Lo que toca el sistema operativo va en `crates/versebeam/src/sistema.rs`.
- Un arreglo viene con la prueba que fallaba antes. No se borran ni se aflojan pruebas.
- Si cambia lo que se ve: `cargo xtask capturas`, mirar las capturas y recién después `cargo xtask capturas --nuevas`.
- Sin `unwrap()` en el camino que lleva un versículo al proyector. Cada `#[allow]` o `#[expect]` lleva su motivo.
- Textos bíblicos: solo de dominio público (la Reina-Valera 1909 incluida).
- Ninguna conexión a internet nueva y nada de telemetría.
- Imágenes: solo de dominio público con su fuente en `laminas/laminas.toml`.

## Mapa

- `crates/versebeam-core`: citas, Biblia, diapositivas, estado.
- `crates/versebeam`: la app (iced 0.14).
- `xtask`: check, guion, capturas, láminas.
- `docs/adr`: decisiones y por qué.
