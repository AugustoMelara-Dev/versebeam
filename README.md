<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/lockup.svg">
    <img src="docs/lockup-claro.svg" width="380" alt="Versebeam">
  </picture>
</h1>

<p align="center">
  <strong>Versículos y canciones en el proyector de la iglesia, sin mouse y sin sorpresas.</strong><br>
  Escribís <code>ex208</code>, apretás Enter y Éxodo 20:8 sale a pantalla completa.
</p>

<p align="center">
  <a href="https://github.com/AugustoMelara-Dev/versebeam/releases/latest"><img alt="Última versión" src="https://img.shields.io/github/v/release/AugustoMelara-Dev/versebeam?label=versi%C3%B3n&color=1ec8f0"></a>
  <a href="https://github.com/AugustoMelara-Dev/versebeam/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/AugustoMelara-Dev/versebeam/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="Licencia MIT" src="https://img.shields.io/badge/licencia-MIT-3b82f6"></a>
  <img alt="Windows 10 y 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4">
  <a href="https://github.com/AugustoMelara-Dev/versebeam/releases"><img alt="Descargas" src="https://img.shields.io/github/downloads/AugustoMelara-Dev/versebeam/total?label=descargas"></a>
</p>

<p align="center">
  <a href="https://github.com/AugustoMelara-Dev/versebeam/releases/latest/download/Versebeam-win-Setup.exe"><strong>Descargar para Windows</strong></a>
  ·
  <a href="https://augustomelara-dev.github.io/versebeam/">Sitio web</a>
  ·
  <a href="README.en.md">English</a>
</p>

<p align="center">
  <img src="docs/proyeccion.png" alt="Éxodo 20:8 en el proyector, en letra grande, con el grabado de Moisés y las tablas de la ley de Gustave Doré a la derecha">
</p>

## Por qué Versebeam

- **Rápido de verdad.** Escribís la cita como te salga (`jn316`, `juan 3 16`, `sal 23`, `1co 13:4-7`) y Enter la manda. No hay menús ni diapositivas que preparar.
- **Nada sale por error.** El proyector solo cambia cuando el operador lo pide. Buscar, escribir, hacer clic o conectar el cable no muestran nada. En cada cambio del código lo comprueban 100.000 secuencias al azar y otra prueba que recorre todos los estados de un culto.
- **Se lee desde el último banco.** Letra grande, con un contraste de 7 a 1 o más en los 31.102 versículos, sobre un grabado de Gustave Doré, un fondo oscuro, uno claro o el tuyo.
- **Hecho para el culto.** Funciona sin internet, con el control remoto del proyector y con una o dos pantallas. Si se desconecta el cable, vuelve en negro.
- **Gratis y abierto.** Sin cuentas, sin publicidad y sin telemetría. Licencia MIT.

## Capturas

| El panel del operador | Buscar mientras se presenta |
|---|---|
| ![El panel: a la izquierda Éxodo 20; a la derecha lo que ve la iglesia, con una frase resaltada, y la lista del culto](docs/panel.png) | ![Buscando «no se turbe vuestro corazon»: el panel ofrece Juan 14:1 y otros versículos, sin cambiar el proyector](docs/capturas/buscar.png) |
| **Una canción en vivo** | **Cómo la ve la iglesia** |
| ![El himno «Firmes y adelante»: a la izquierda las estrofas, a la derecha la que está en vivo y el coro listo para mandar](docs/capturas/canciones.png) | ![La primera estrofa de «Firmes y adelante» en letra grande, con el título y el autor abajo](docs/capturas/estrofa.png) |
| **Fondo con grabado** | **Fondo oscuro** |
| ![Apocalipsis 21:4 sobre el grabado de la nueva Jerusalén](docs/capturas/grabado.jpg) | ![Apocalipsis 14:12 sobre fondo oscuro](docs/capturas/fondo-oscuro.png) |
| **Fondo claro** | **Tu color o tu foto** |
| ![Isaías 66:23 sobre fondo claro](docs/capturas/fondo-claro.png) | ![Juan 14:3 sobre un degradado azul](docs/capturas/fondo-propio.png) |

## Descargar e instalar

Hace falta Windows 10 u 11.

1. Bajá **[Versebeam-win-Setup.exe](https://github.com/AugustoMelara-Dev/versebeam/releases/latest/download/Versebeam-win-Setup.exe)**. El enlace siempre lleva a la última versión.
2. Abrilo. Se instala en tu usuario, sin pedir permisos de administrador, y deja un acceso directo en el menú Inicio.
3. La primera vez, una guía de cuatro pasos: tu iglesia, el fondo, el proyector y una práctica que la iglesia no ve. Se puede saltar y volver a ver desde Ajustes.

¿No querés instalar nada? En [Releases](https://github.com/AugustoMelara-Dev/versebeam/releases/latest) está `Versebeam-win-Portable.zip`: se descomprime y se abre. Cada archivo tiene su SHA-256 en `SHA256SUMS.txt`.

Para desinstalar: Configuración → Aplicaciones → Versebeam → Desinstalar.

> [!NOTE]
> **Si Windows dice «Windows protegió su PC».** Mientras el instalador no esté firmado, Windows muestra ese aviso con cualquier programa nuevo que todavía bajó poca gente. Hacé clic en **Más información** y después en **Ejecutar de todas formas**. Bajalo solo de este repositorio o de su sitio. La firma está en trámite con [SignPath Foundation](docs/firma.md).

## Cómo se usa

| Tecla | Qué hace |
|---|---|
| <kbd>F1</kbd> | Muestra todas las teclas |
| <kbd>F5</kbd> | Empieza o termina de presentar |
| Escribir | Busca: `jn316`, `juan 3 16`, `Juan 3:16`, `sal 23`, `1co 13:4-7`, `judas 5` |
| Escribir palabras | Busca un versículo por lo que dice (`no se turbe vuestro corazon`) o una canción |
| <kbd>Tab</kbd> | Elige otro de los encontrados; Enter lo deja listo y otro Enter lo manda |
| <kbd>Enter</kbd> | Manda al proyector lo que sigue |
| <kbd>↓</kbd> <kbd>↑</kbd> (o Av Pág, Re Pág, el control remoto) | Versículo o estrofa siguiente o anterior |
| <kbd>Esc</kbd> | Borra lo que escribiste; si no escribiste nada, negro, y otra vez Esc vuelve |
| <kbd>F7</kbd> | Pasa de la Biblia a las canciones, y vuelve |
| <kbd>F8</kbd> | Negro siempre, aunque haya algo escrito o Ajustes esté abierto |
| <kbd>B</kbd> o <kbd>.</kbd> (el botón de negro del control remoto) | Negro y vuelve, con la proyección al frente |
| <kbd>F6</kbd> | Portada: el nombre de la iglesia, la ciudad y el logo |
| <kbd>Ctrl</kbd> <kbd>−</kbd> / <kbd>Ctrl</kbd> <kbd>+</kbd> | Letra más chica o más grande |
| <kbd>Ctrl</kbd> <kbd>T</kbd> | Fondo: lámina, oscuro, claro o el propio |
| <kbd>Ctrl</kbd> <kbd>L</kbd> | Suma lo que está listo a la lista del culto |
| <kbd>Ctrl</kbd> <kbd>↓</kbd> / <kbd>Ctrl</kbd> <kbd>↑</kbd> | Deja listo el siguiente o el anterior de la lista |
| <kbd>Ctrl</kbd> <kbd>Z</kbd> | Deja listo lo que se mostró antes |
| <kbd>Ctrl</kbd> <kbd>M</kbd> | Resalta en el proyector las palabras que escribiste; otra vez, lo saca |
| <kbd>Ctrl</kbd> <kbd>D</kbd> | Una o dos versiones a la vez, desde el próximo versículo |
| <kbd>Ctrl</kbd> <kbd>B</kbd> | Cambia entre la primera y la segunda versión |

El proyector solo cambia con Enter, ↓ ↑, Esc, F5, F6, F8, Ctrl − / Ctrl +, Ctrl T, Ctrl M (o un clic en el monitor, para resaltar) y el botón de negro del control remoto. Escribir (también «b» o «.» en el buscador), buscar, recorrer la lista, hacer clic en la página, cambiar de Biblia o conectar el proyector no muestran nada nuevo.

## Funciones

**Canciones y anuncios.** F7 (o el botón **Canciones**) abre las de tu iglesia. **Nueva** pide el título y la letra: un renglón en blanco pasa a otra pantalla, y «Coro» solo repite el coro. **Importar** suma varios archivos de texto de una vez, uno por canción. Se buscan en el mismo lugar que los versículos, por el título o por un pedazo de la letra, y ↓ ↑ pasan de estrofa. Un anuncio se escribe igual. La app no trae ninguna letra: usá las que tengas derecho a proyectar.

**Buscar por palabras.** Si no te acordás de la cita, escribí lo que recuerdes. No hacen falta los acentos, perdona errores de tecleo y entiende muchas palabras de otras versiones («angustie» por «turbe»). No acierta siempre: con 30 frases que no conocía encontró 26.

**La lista del culto.** Copiá el bosquejo o las citas que te pasó el predicador y tocá **Pegar citas**: la app saca las citas del texto y las deja en orden. Un renglón con el título de una canción tuya la suma también. La lista se guarda sola. Sin lista, ahí aparece lo que ya se mostró.

**Dos versiones a la vez.** **Segunda versión** abre otro archivo de Biblia y el versículo sale en las dos, lado a lado. Con dos versiones no hay grabado: el texto usa todo el ancho.

**Escuchar al predicador.** Con **Escuchar**, la app oye el micrófono y deja listo el versículo que se nombra: «Juan catorce, tres», «primera de Corintios trece», «y el versículo cinco». Nunca lo manda: hace falta tu Enter. Todo pasa en esa computadora. La primera vez pregunta y baja el reconocedor ([Vosk](https://alphacephei.com/vosk/), 55 MB); después funciona sin internet. No conoce los nombres Miqueas, Nahúm, Sofonías ni Hageo: esos se escriben. Funciona solo en español.

**Resaltar.** Hacé clic en una palabra del monitor «En vivo», o arrastrá hasta otra, y se marca en amarillo en el proyector. La marca se va al cambiar de versículo.

**Tu iglesia.** El nombre, la ciudad y el logo salen en la portada (F6) y, si querés, el logo va chico en una esquina de cada versículo. Todo queda en esa computadora (`%APPDATA%\Versebeam`). Con Exportar e Importar lo pasás a otra en un solo archivo, con las canciones. La app no trae ningún logo.

Sirve casi cualquier logo: PNG, JPG, SVG, WebP, GIF, BMP, ICO o TIFF. La app lo endereza, le quita el margen vacío y, si se confunde con el fondo, le pone una placa detrás. Un PDF o una foto HEIC hay que guardarlos antes como PNG o JPG.

**La letra.** En Ajustes se elige la letra de la proyección, clásica (con serifas) o moderna (sin serifas), y si el texto va a la izquierda o al centro. La muestra es la proyección de verdad.

**Tu fondo.** En Ajustes se elige un color o una imagen de la iglesia. Si hace falta, la app los oscurece para que la letra se lea. Guardarlo en medio del culto no cambia lo que se ve: sale cuando lo elegís con Ctrl T (o el botón Fondo) y Enter.

**Pantallas.** Con el proyector como pantalla extendida, la proyección va a ese monitor y el panel queda en la laptop. Con una sola pantalla, la proyección tapa el panel y Esc lo deja ver. Si las pantallas están duplicadas, la app avisa y ofrece extenderlas. Si se desconecta el cable, la proyección se cierra y, cuando vuelve, aparece en negro.

**Idioma.** La interfaz sigue el idioma de Windows: español, o inglés para cualquier otro. `VERSEBEAM_IDIOMA=es` la fuerza en español.

**Otra Biblia.** Viene con la Reina-Valera 1909, de dominio público. El nombre de la versión, arriba de la página, abre otro archivo:

- **Texto (UTF-8).** Un versículo por línea: la cita, un tabulador y el texto. Las líneas vacías y las que empiezan con `#` se saltean. `#nombre:` le pone nombre a la versión.

  ```
  #nombre: Mi versión
  Génesis 1:1	En el principio crió Dios los cielos y la tierra.
  Juan 3:16	Porque de tal manera amó Dios al mundo…
  ```

- **USFX** (XML), el formato que publican muchos proyectos de Biblias libres.

Si el archivo tiene un error, la app dice qué está mal y sigue con la Biblia que tenía. Usá solo versiones que tengas derecho a usar.

## Al lado de otros programas

[`comparacion/RESULTADOS.md`](comparacion/RESULTADOS.md) pone a Versebeam junto a FreeShow, OpenLP, Quelea, EasyWorship, ProPresenter y VideoPsalm, con la fuente de cada dato. En corto: Versebeam ya trae la Biblia en español y entiende `jn316`; los otros ponen videos de fondo y varios se manejan desde el teléfono, y Versebeam no.

## Actualizaciones

Al abrir, y solo si no se está presentando, Versebeam pregunta a las [Releases](https://github.com/AugustoMelara-Dev/versebeam/releases) de este repositorio si hay una versión nueva. Si la hay, el panel lo dice en una línea y un clic la instala. Nunca aparece en el proyector, y sin internet no pasa nada. Se apaga en Ajustes → «Avisar cuando haya una versión nueva».

## Privacidad

Versebeam no manda datos a ningún lado y no tiene telemetría. Se conecta a internet para dos cosas: la consulta de versiones nuevas y, si lo pedís, bajar una vez el reconocedor de voz. El micrófono está apagado hasta que tocás «Escuchar», y el audio no se guarda ni sale de la computadora.

## Compilar desde el código

Hace falta [Rust](https://rustup.rs); la versión exacta la fija `rust-toolchain.toml`.

```
git clone https://github.com/AugustoMelara-Dev/versebeam
cd versebeam
cargo build --release --locked -p versebeam
```

El programa queda en `target/release/versebeam.exe`. Para probar sin abrir ventanas:

```
target/release/versebeam --captura "jn 3:16" --fondo lamina --tam 1920x1080 --salida juan.png
```

## Contribuir

Las ideas y los errores van en [Issues](https://github.com/AugustoMelara-Dev/versebeam/issues). Para mandar código, leé [CONTRIBUTING.md](CONTRIBUTING.md): `cargo xtask check` tiene que terminar en verde, y todo arreglo viene con la prueba que fallaba antes. Las decisiones de diseño, con su porqué, están en [`docs/adr`](docs/adr).

Para avisar de un problema de seguridad, mirá [SECURITY.md](SECURITY.md).

## Créditos y licencia

- Grabados: Gustave Doré, *La Sainte Bible* (1866) y la Biblia de 1874, de dominio público. Cada lámina, con su fuente, en [`laminas/CREDITOS.md`](laminas/CREDITOS.md).
- Fuentes: Source Serif 4 y Source Sans 3, de Adobe (SIL Open Font License 1.1).
- Texto bíblico: Reina-Valera 1909, de dominio público.
- Iconos: [Lucide](https://lucide.dev) (ISC).

El detalle de cada licencia está en [`LICENCIAS-DE-TERCEROS.md`](LICENCIAS-DE-TERCEROS.md). El código de Versebeam tiene licencia [MIT](LICENSE).

Los ejemplos están pensados para iglesias adventistas, que son las que más lo usan; sirve en cualquier iglesia. Versebeam es un proyecto independiente, sin relación oficial con ninguna iglesia ni denominación.
