# Los himnos que vienen en el programa

Son 38 himnos del Himnario Adventista cuya letra en español y cuya tonada ya no tienen dueño (con una salvedad por países, [abajo](#la-letra)), con su número de ese himnario. El himnario entero (edición de 2009, 613 himnos) sí tiene dueño, la Asociación Casa Editora Sudamericana: de él no se copió letra, música ni grabación, y los demás himnos los pone cada iglesia desde su carpeta.

## La letra

Sale de himnarios evangélicos en español publicados hace más de un siglo:

- *El Himnario evangélico*, 1893 ([archive.org](https://archive.org/details/elhimevangl93amer)).
- *Himnos evangélicos*, 1895.
- *El Nuevo Himnario Evangélico*, 1915 ([archive.org](https://archive.org/details/elnuevohimnarioe00unse)).

Todas esas letras se publicaron antes de 1930 y son libres en Estados Unidos. Las traducciones de Vicente Mendoza (himnos 394, 446 y 449) pueden seguir protegidas en los países donde el plazo es más largo, porque él murió en 1955: donde dura 80 años desde la muerte, hasta fines de 2035. No lo revisamos país por país.

Se puso la ortografía de hoy. **Alguna palabra o estrofa puede ser distinta de la edición de 2009.** Si tu iglesia tiene la suya en una carpeta, sale la de ella.

## La música

Se armó para este programa con tonadas y armonías de dominio público, con las partituras del [Open Hymnal Project](http://openhymnal.org) como fuente principal (las demás, de himnarios impresos de antes de 1930), y se tocó con el banco de sonidos FluidR3 GM, de Frank Wen (licencia MIT). Es **instrumental: no tiene voces**.

Cada himno son dos archivos: `entrada_N.mp3` y `estrofa_N.mp3`, que lleva también el coro si lo hay. El programa los une según la letra, y por eso sabe cuándo pasar de estrofa. Los segundos de cada parte están en `letras.txt`.

La tonada de cada número se comparó con el índice público del himnario de 2009 ([hymnary.org](https://hymnary.org/hymnal/HA2010)) y coinciden las 38. Un programa las comparó también, nota por nota, con una grabación instrumental de ese himnario: confirmó 27, dudó en 139, 444, 448, 449 y 532, y no pudo decidir en 119, 246, 304, 421, 492 y 516. **Nadie las comparó todavía con el himnario impreso.** Si una no es la de tu iglesia, contalo en un issue.

Estas se copiaron nota por nota de un impreso y se compararon con otro (la del 374, con el MIDI de [hymntime.com](http://www.hymntime.com/tch/)):

| Himno | Tonada | Impresos |
|---|---|---|
| 96 | McCabe, de E. S. Widdemer | [*Better Than Pearls*](https://archive.org/details/betterthanpearls00whit), 1881, n.º 84 · [*Christ in Song*](https://archive.org/details/christinsongfora00beld), 1908, n.º 172 |
| 159 | *Only Waiting*, de James H. Fillmore (murió en 1936) | [*Gospel Hymns Nos. 1 to 6*](https://archive.org/details/gospelhymns16sank), n.º 232 · [*Christ in Song*](https://archive.org/details/christins00beld), 1900, n.º 692 |
| 316 | *Sweet By and By*, de Joseph P. Webster (murió en 1875) | *Christ in Song*, 1908, n.º 879 · *Gospel Hymns Nos. 1 to 6*, n.º 110 |
| 374 | *Leaning on the Everlasting Arms*, de Anthony J. Showalter (murió en 1924) | *Christ in Song*, 1908, n.º 503 |

De E. S. Widdemer no encontramos cuándo murió: su tonada es libre en Estados Unidos por haberse publicado en 1881. Los traductores de 159 y 374 (Pedro Grado, murió en 1923) y de 316 (H. G. Jackson, murió en 1914) firman la letra en el himnario de 1915.

## Sumar uno

Hace falta que la letra **en español**, la tonada y la armonía sean de dominio público, con la fuente a la vista. Va en `letras.txt`, con sus archivos de música (los arma `hechura/hacer.py`), y su número en `src/clasicos.rs`. La tonada es la que dice el índice del himnario para ese número: que la letra calce en otra no alcanza.
