# Licencias de terceros

Lo que va dentro de `versebeam.exe` y no es código propio.

## Fuentes (SIL Open Font License 1.1)

| Fuente | Archivos | Autor | Licencia |
|---|---|---|---|
| Source Serif 4 (Subhead) | Regular, Semibold | Adobe (Frank Grießhammer) | `crates/versebeam-core/fuentes/OFL-SourceSerif4.md` |
| Source Sans 3 | Regular, Semibold | Adobe (Paul D. Hunt) | `crates/versebeam-core/fuentes/OFL-SourceSans3.md` |

Van sin modificar, embebidas en el programa, con el texto de su licencia.

## Grabados

Gustave Doré, de *La Sainte Bible* (1866) y de ediciones posteriores con sus grabados; dominio público. Se usan recortados, en gris y oscurecidos hacia la izquierda. La lista completa, con la página de Wikimedia Commons de cada uno, está en [`laminas/CREDITOS.md`](laminas/CREDITOS.md).

## Íconos

[Lucide](https://lucide.dev), licencia ISC: `crates/versebeam/assets/iconos/LICENSE-lucide.txt`.

## Texto bíblico

**Reina-Valera 1909**, de dominio público. La fuente es la edición USFX del proyecto open-bibles. La división de capítulos y versículos se corrigió contra Wikisource en once capítulos (ver `docs/adr/0003-biblia-y-citas.md`), sin tocar las palabras; se arreglaron dos erratas de puntuación (Job 16:11 y 32:2).

**La Biblia en Español Sencillo 2026**, de Irma Flores ([AudioBiblia.org](https://audiobiblia.org)), de dominio público. La fuente es la edición USFX de [eBible.org](https://ebible.org/spabes/) del 25 de diciembre de 2026, sin tocar las palabras: solo se quitaron títulos y notas. Su 1 Samuel 13:1 viene sin texto: se muestra el de la 1909, con su nombre.

**Reina Valera Gómez**, © 2004, 2010, 2023 Dr. Humberto Gómez Caballero. Se puede reproducir para repartirla gratis, sin cambiar ninguna palabra; **no se puede vender**. Quien reparta Versebeam cobrando tiene que sacarla. La fuente es [eBible.org](https://ebible.org/sparvg/).

**Versión Biblia Libre**, © 2025 Jonathan Gallagher y Shelly Barrios de Avila, con licencia [Creative Commons Atribución-CompartirIgual 4.0](https://creativecommons.org/licenses/by-sa/4.0/deed.es). La fuente es [eBible.org](https://ebible.org/spavbl/). Le faltan 16 versículos, que se muestran de la 1909, con su nombre. Cambio hecho acá, como pide la licencia avisarlo: en Génesis 30:35 se juntó «ma ndó» en «mandó».

**King James Version**, de dominio público, salvo en el Reino Unido, donde la Corona tiene la patente de impresión. La fuente es [eBible.org](https://ebible.org/eng-kjv2006/).

A las tres solo se les quitaron títulos, notas y marcas de párrafo, y se arreglaron espacios: las palabras son las de sus autores.

## Himnos

38 himnos del Himnario Adventista cuya letra en español y cuya tonada son de dominio público. La música se tocó con el banco de sonidos **FluidR3 GM**, de Frank Wen (licencia MIT), a partir de partituras del [Open Hymnal Project](http://openhymnal.org) y de himnarios impresos de antes de 1930. Todas las letras se publicaron antes de 1930 y son libres en Estados Unidos. Las traducciones de Vicente Mendoza (himnos 394, 446 y 449) pueden seguir protegidas en los países donde el plazo es más largo, porque él murió en 1955: donde dura 80 años desde la muerte, hasta fines de 2035. No lo revisamos país por país. De dónde sale cada cosa: [`crates/versebeam-core/datos/himnos/LEEME.md`](crates/versebeam-core/datos/himnos/LEEME.md).

## Reconocedor de voz (no va en el programa)

Si el operador lo pide, la app baja [Vosk](https://github.com/alphacep/vosk-api) 0.3.45 y el modelo `vosk-model-small-es-0.42`, de Alpha Cephei, los dos con licencia Apache 2.0, sin modificar y desde los sitios de sus autores.

## Bibliotecas de Rust

El programa usa unas 320 bibliotecas (las de `Cargo.lock` que entran en el `.exe` de Windows; las de pruebas no se cuentan). `cargo deny check` (parte de `cargo xtask check` y del CI) falla si alguna trae una licencia fuera de la lista de `deny.toml`: MIT, Apache-2.0, Zlib, BSD-2-Clause, BSD-3-Clause, ISC, BSL-1.0, Unicode-3.0, CC0-1.0, 0BSD, Unlicense o CDLA-Permissive-2.0 (los certificados raíz de `webpki-roots`). Cuando una permite elegir GPL o LGPL, se toma la opción MIT o Apache-2.0.

Las principales: iced (MIT), cosmic-text (MIT o Apache-2.0), tiny-skia (BSD-3-Clause), resvg (Apache-2.0 o MIT), velopack (MIT), rfd (MIT), windows-rs (MIT o Apache-2.0), image y png (MIT o Apache-2.0). Para el celular: axum y tokio (MIT), qrcodegen (MIT), if-addrs (MIT o BSD-3-Clause) y getrandom (MIT o Apache-2.0).

## Bibliotecas de las páginas (la interfaz nueva)

React, Tailwind CSS, Radix UI, shadcn/ui y `cn` (MIT), class-variance-authority (Apache-2.0), Tauri (MIT o Apache-2.0), Lucide (ISC) y [PDF.js](https://mozilla.github.io/pdf.js/) de Mozilla (Apache-2.0), que lleva las fuentes estándar de Foxit (BSD-3-Clause) y Liberation (OFL 1.1), los mapas de caracteres de Adobe (BSD-3-Clause) y decodificadores de imagen en WebAssembly. Sus licencias se copian junto a esos archivos, en la carpeta `pdf/`.

## El propio Versebeam

Licencia MIT: ver `LICENSE`.
