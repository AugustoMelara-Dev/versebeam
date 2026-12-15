# Decisiones

Cada entrada: qué se decidió y por qué. La más nueva va abajo.

## Ola 0

**D1. Carpeta `C:\dev\Verbo` en vez de `C:\verbo`.** La sesión se abrió en `C:\dev\Verbo`, vacía; `C:\verbo` no existe y el archivo del encargo no estaba adentro. Crear otra carpeta fuera de la de trabajo contradice «no toqués nada más». El encargo quedó guardado tal cual en `PROMPT.md`.

**D2. Rust edition 2024, `rust-version = "1.88"`, resolver 3.** La máquina tiene Rust 1.100 [EJECUTADO]; 1.88 es el mínimo que pide el encargo, y se declara para que el CI y otros clones fallen con un mensaje claro si usan uno más viejo.

**D3. Crates en `crates/verbo-core` y `crates/verbo`.** Dos crates, como pide el encargo. `verbo-core` lleva `#![forbid(unsafe_code)]`: lo que necesite `unsafe` (API de Windows) va solo en el módulo del sistema de `verbo`.

**D4. `check.ps1` crece con el proyecto.** En la ola 0 corre archivos, formato, clippy y pruebas. Los pasos de guion y capturas se suman cuando existan el modo guion y el modo captura (olas 1 y 3). No hay pasos que se salten solos: si un paso está en el script, tiene que pasar.

**D5. Commits con la identidad de git ya configurada** (`AugustoMelara-Dev`), sin líneas de atribución. `.claude/settings.json` deja la atribución vacía.

**D6. LICENSE MIT desde el primer commit.** Cuesta nada y deja claro desde el principio que el código es abierto.

**D7. Finales de línea LF en todo el repo** (`.gitattributes`). Así rustfmt, el CI de macOS y los clones en Windows ven los mismos bytes; las imágenes y fuentes se marcan como binarias.
