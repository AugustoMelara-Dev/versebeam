# 1. Dos crates, iced y dibujo sin ventana

Estado: aceptada.

## Contexto

La app tiene que poder probarse entera sin abrir ventanas: en el CI de Windows y macOS, y en la computadora de quien colabora mientras trabaja.

## Decisión

- `versebeam-core` tiene toda la lógica (citas, Biblia, diapositivas, estado) y no depende de la interfaz ni del sistema operativo. Lleva `#![forbid(unsafe_code)]`. Una prueba (`nucleo_sin_interfaz`) falla si pasa a depender de iced, de la API de Windows o de otra biblioteca de sistema.
- `versebeam` es la app con iced 0.14. Todo lo que toca el sistema (pantallas, archivos, diálogos, actualizaciones) está en `src/sistema.rs`. Desde el 2026-12-28 lo que no depende de iced está en `versebeam-sistema`, que también usa la app de Tauri ([0009](0009-el-culto-entero.md)); en `src/sistema.rs` quedan los diálogos y lo que llega como mensaje.
- Se dibuja con tiny-skia salvo que `ICED_BACKEND` diga otra cosa. Medido en una laptop: con wgpu el panel tardó de 4 a 13 s en aparecer; con tiny-skia, 0,48 s.
- Las capturas de referencia se dibujan sin pantalla con el mismo dibujante y se comparan con tolerancia (falla si cambia más del 0,2 % de los píxeles).
- Estados imposibles no se pueden escribir: algo «en vivo» solo existe dentro de una `Sesion` de presentación (prueba `compile_fail`).

## Alternativas

Se probó GPUI con su kit de componentes. No tiene dibujante sin ventana en Windows, así que no hay capturas en el CI, y el `.exe` mínimo pesaba 32 MB. Se quedó iced.
