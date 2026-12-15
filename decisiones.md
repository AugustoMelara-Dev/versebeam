# Decisiones

Cada entrada: qué se decidió y por qué. La más nueva va abajo.

## Ola 0

**D1. Carpeta `C:\dev\Verbo` en vez de `C:\verbo`.** La sesión se abrió en `C:\dev\Verbo`, vacía; `C:\verbo` no existe y el archivo del encargo no estaba adentro. Crear otra carpeta fuera de la de trabajo contradice «no toqués nada más». El encargo quedó guardado tal cual en `PROMPT.md`.

**D2. Rust edition 2024, `rust-version = "1.88"`, resolver 3.** La máquina tiene Rust 1.100 [EJECUTADO]; 1.88 es el mínimo que pide el encargo, y se declara para que el CI y otros clones fallen con un mensaje claro si usan uno más viejo.

**D3. Crates en `crates/versebeam-core` y `crates/versebeam`.** Dos crates, como pide el encargo. `versebeam-core` lleva `#![forbid(unsafe_code)]`: lo que necesite `unsafe` (API de Windows) va solo en el módulo del sistema de `versebeam`.

**D4. `check.ps1` crece con el proyecto.** En la ola 0 corre archivos, formato, clippy y pruebas. Los pasos de guion y capturas se suman cuando existan el modo guion y el modo captura (olas 1 y 3). No hay pasos que se salten solos: si un paso está en el script, tiene que pasar.

**D5. Commits con la identidad de git ya configurada** (`AugustoMelara-Dev`), sin líneas de atribución. `.claude/settings.json` deja la atribución vacía.

**D6. LICENSE MIT desde el primer commit.** Cuesta nada y deja claro desde el principio que el código es abierto.

**D7. Finales de línea LF en todo el repo** (`.gitattributes`). Así rustfmt, el CI de macOS y los clones en Windows ven los mismos bytes; las imágenes y fuentes se marcan como binarias.

**D8. El software se llama Versebeam.** Lo pidió el dueño. Cambian los crates (`versebeam-core`, `versebeam`), el ejecutable (`versebeam.exe`), la app y los documentos, `PROMPT.md` incluido, con una nota arriba. La carpeta de trabajo sigue siendo `C:\dev\Verbo`.

## Ola 1

**D9. Versificación de Wikisource: 31.102 versículos, no 31.087.** La fuente de open-bibles no solo pega versículos (Job 39:30 junta nueve): también corre límites de capítulo y parte otros. Se contrastaron los once capítulos afectados con es.wikisource.org/wiki/Biblia_Reina-Valera_1909 [LEÍDO, por un subagente]: Números 12–13 y 29–30, 1 Samuel 23–24, 2 Crónicas 33, Job 38–40, Oseas 11–12, Jonás 1–2, Jueces 14, 1 Crónicas 21, 1 Reyes 22 y 2 Corintios 13. Wikisource usa en todos la misma división que la KJV; con las correcciones el total es 31.102. Las metas que decían 31.087 se miden ahora sobre 31.102, que es más exigente. Las correcciones son operaciones explícitas (mover, partir, unir) en `crates/versebeam-core/examples/rv1909.rs`, y `tests/rv1909.rs` comprueba cada límite contra lo leído en Wikisource. Fuera de espacios y mayúsculas, el texto es idéntico a la fuente: 3.108.103 caracteres [EJECUTADO].

**D10. Versalitas de inicio de capítulo en caja normal.** La edición impresa abre cada capítulo con versalitas («EN el principio», «Y DESPUÉS movió»). En pantalla eso parece un error de tipeo y no se puede reproducir la versalita. Se pasa a caja normal el primer grupo en mayúsculas del versículo que abre cada capítulo (1.052 versículos, más Lucas 1:5 y los siete versículos que cambiaron de capítulo). Los nombres propios se reconocen por su uso en el resto de la Biblia («MOISÉS» → «Moisés»). No se tocan las mayúsculas del texto (JAH, TEKEL, EFESO, las letras del Salmo 119). La ortografía («á», «fué», «crió») queda intacta.

**D11. La Biblia incluida va como texto plano, el mismo formato que se importa.** `Juan 3:16<TAB>texto`, 4,4 MB embebidos con `include_str!`. Un solo lector sirve para la Biblia incluida y para las importadas. El USFX se lee con un lector propio de ~60 líneas, sin dependencia XML.

**D12. Un número suelto separado del libro es el capítulo.** «sal 23» es el Salmo 23 aunque 2:3 también exista: así lo escribe la gente. Si tiene una o dos cifras y ese capítulo no existe, es error («Juan tiene 21 capítulos»), no se reinterpreta. Con tres cifras o más se parte («jn 316» → 3:16). Pegado al libro («sal23», «jn316») se consideran todas las lecturas y, si hay más de una válida, se muestran como opciones. La meta 2 prueba la forma pegada sobre los 31.102 versículos.

**D13. Libros con un solo capítulo se citan sin capítulo** («Judas 5»). «judas 1:5» también funciona.

**D14. Un versículo por diapositiva; los largos se reparten.** Un pasaje avanza versículo a versículo, como diapositivas. Si un versículo no entra a ese tamaño, se reparte en la menor cantidad de partes parejas, cortando preferentemente en punto, punto y coma o dos puntos. Las líneas se equilibran para que el bloque centrado no deje palabras sueltas. El tamaño de letra no se achica para que entre (salvo una palabra más ancha que la línea): mismo tamaño en todo el culto.

**D15. Inter Display e Inter (OFL), embebidas.** La medición usa cosmic-text 0.15 con solo estas fuentes cargadas, sin las del sistema, así da igual en cualquier máquina. La ola 2 puede cambiar peso y proporciones; la familia queda.

**D16. Enter nunca confirma un aviso.** La prueba de propiedad lo encontró: con «¿Terminar la presentación?» abierto, escribir la próxima cita y dar Enter terminaba la presentación. Ahora Enter manda la cita y el aviso espera su botón (o Esc).

**D17. Cambiar de pantallas siempre vuelve en negro.** La prueba de propiedad lo encontró: con una sola pantalla, F5 y Esc, al conectar el proyector reaparecía el versículo. Ahora, si conectar, desconectar o elegir pantalla mueve, muestra o esconde la proyección, queda en negro hasta que el operador decide (Esc o una cita nueva).

**D18. En negro, avanzar o retroceder primero solo vuelve del negro.** Como en una presentación: así el operador no se saltea un versículo al volver.

**D19. Las pruebas corren en release.** Las metas son exhaustivas (653.142 maquetas, 3,2 millones de mensajes); en release tardan segundos.

## Ola 2

**D20. Propuesta A · Keynote.** La sans de pantalla con peso medio se lee desde la última banca aun en un proyector viejo de 1024×768, y el panel oscuro no encandila en una sala con poca luz. Valores: tamaño 0, interlineado 1,32, márgenes 8 % × 10 %, peso 500, transición 400 ms (fundido con curva suave). Son los valores por defecto de `Estilo` en el núcleo. Las propuestas B (serifa, panel claro) y C (a la izquierda, cita arriba) quedan en `diseno/propuestas.html`, publicada como artifact «Propuestas de proyección».

**D21. Las referencias salen de la página de diseño, no de la app.** `refs/` tiene la propuesta elegida dibujada por el navegador (`scripts/refs.ps1`, Chrome sin ventana): 3 resoluciones × oscuro y claro con Juan 3:16, más el panel oscuro y claro. Así la comparación de la ola 4 mide la app contra el diseño y no contra sí misma. Las capturas de la app las genera el modo captura y las verifica `check.ps1`.
