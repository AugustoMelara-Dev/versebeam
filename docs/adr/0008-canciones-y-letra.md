# 0008. Canciones, anuncios y letra de la iglesia

Fecha: 2026-12-22

## Decisión

- Una canción es título, autor y letra en texto común. Un renglón en blanco separa las pantallas; un renglón solo como «Coro» o «Estrofa 2» le pone nombre a la que sigue, y si no tiene letra abajo repite la que ya se escribió con ese nombre («Coro x2», «Repetir coro» y «Coro final» también); si no encuentra cuál, el formulario lo dice. Un número solo nombra una estrofa si sigue la serie (1, 2, 3…); si no, es letra. No hay un formato que aprender: sirve pegar una letra de cualquier lado.
- Un anuncio es una canción sin pie. No hay un segundo tipo de cosa para guardar, buscar y mandar.
- Pasan por el mismo camino que un versículo: se buscan en el mismo campo, quedan en «Sigue» y salen con Enter. Lo que dice la decisión 0002 vale igual, y la prueba de las 100.000 secuencias las incluye.
- Corregir la canción que está al aire no cambia lo que ve la iglesia hasta el próximo Enter, ↓ o ↑.
- Se guardan en `canciones.txt`, legible y con una copia aparte si algo no se entiende. Mientras no están en el disco, el aviso no dice «guardada» y cerrar lo advierte. Una canción con un signo que las fuentes no tienen no se acepta: se vería un cuadrado en el proyector.
- Al importar archivos sueltos, un título que ya está queda como estaba. Al importar la configuración de otra computadora, gana la del archivo.
- Las canciones de Holyrics (JSON y TXT), OpenLyrics, OpenSong y ChordPro se leen en `traer.rs` y quedan como texto común: sin acordes, con el coro escrito una vez y repetido donde lo dice el orden. El `.muf` de Holyrics es un objeto de Java: no se lee.
- La app no trae canciones ni las busca en internet: casi todas tienen dueño. Los himnos de dominio público sí vienen (decisión [0014](0014-ahora.md)).
- Para la proyección se elige entre dos letras y dos alineaciones. Una fuente cualquiera del sistema rompería la decisión 0004: la medida dejaría de ser igual en todas las máquinas.

## Qué no entra

> La decisión [0009](0009-el-culto-entero.md) cambia esto: los videos y el control desde el teléfono entran.

Videos de fondo, control desde el teléfono y bajar Biblias. Los dos últimos abren una conexión nueva, y eso está fuera de lo que el proyecto acepta (CONTRIBUTING).

## Cómo se prueba

`cancion.rs` (leer y guardar), `todo_cabe.rs` (que entre con las cuatro combinaciones), `nada_sale_por_error.rs`, `canciones_guardadas.rs` (que no se pierdan) y `canciones_panel.rs` (que todo se vea y que 5.000 canciones no traben).
