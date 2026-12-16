# Licencias de terceros

Lo que va dentro de `versebeam.exe` y no es código propio.

## Fuentes (SIL Open Font License 1.1)

| Fuente | Pesos | Autor | Licencia |
|---|---|---|---|
| Inter | Regular, Medium, SemiBold | Rasmus Andersson y colaboradores | SIL Open Font License 1.1: `crates/versebeam-core/fuentes/OFL-Inter.txt` |
| Noto Serif | Medium, SemiBold | Google y colaboradores (proyecto Noto) | SIL Open Font License 1.1: `crates/versebeam-core/fuentes/OFL-NotoSerif.txt` |

Las fuentes van sin modificar, embebidas en el programa. La OFL lo permite si el texto de la licencia acompaña al software, y se puede leer en esas dos rutas.

## Texto bíblico

**Reina-Valera 1909**, de dominio público. La fuente es la edición USFX del proyecto open-bibles. La división de capítulos y versículos se corrigió contra Wikisource en once capítulos (ver D9 en `decisiones.md`), sin tocar las palabras. No se incluye ninguna otra versión.

## Bibliotecas de Rust

El programa usa 426 bibliotecas (las de `Cargo.lock` que entran en el `.exe`; las de pruebas no se cuentan). Todas tienen licencias permisivas: MIT, Apache-2.0, Zlib, BSD-2-Clause, BSD-3-Clause, ISC, BSL-1.0, Unicode-3.0, CC0-1.0, 0BSD o Unlicense. Tres permiten además elegir GPL o LGPL; en esas se toma la opción MIT o Apache-2.0. La lista sale de `cargo metadata`, del árbol de dependencias de `versebeam` [EJECUTADO el 15/12/2026].

Las principales: iced (MIT), cosmic-text (MIT o Apache-2.0), tiny-skia (BSD-3-Clause), display-info (Apache-2.0), rfd (MIT), windows-rs (MIT o Apache-2.0), png (MIT o Apache-2.0).

## El propio Versebeam

Licencia MIT: ver `LICENSE`.
