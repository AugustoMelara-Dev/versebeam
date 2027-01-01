# Los himnos que vienen en el programa

Son 35 himnos del Himnario Adventista que ya no tienen dueño, con su número de ese himnario. El himnario entero (edición de 2009, 613 himnos) sí tiene dueño, la Asociación Casa Editora Sudamericana: de él no se copió letra, música ni grabación, y los demás himnos los pone cada iglesia desde su carpeta.

## La letra

Sale de himnarios evangélicos en español publicados hace más de un siglo:

- *El Himnario evangélico*, 1893 ([archive.org](https://archive.org/details/elhimevangl93amer)).
- *Himnos evangélicos*, 1895.
- *El Nuevo Himnario Evangélico*, 1915 ([archive.org](https://archive.org/details/elnuevohimnarioe00unse)).

Se puso la ortografía de hoy. **Alguna palabra o estrofa puede ser distinta de la edición de 2009.** Si tu iglesia tiene la suya en una carpeta, sale la de ella.

## La música

Se armó para este programa con tonadas y armonías de dominio público, con las partituras del [Open Hymnal Project](http://openhymnal.org) como fuente principal, y se tocó con el banco de sonidos FluidR3 GM, de Frank Wen (licencia MIT). Es **instrumental: no tiene voces**.

Cada himno son dos o tres archivos: `entrada_N.mp3`, `estrofa_N.mp3` y, si el coro va aparte, `coro_N.mp3`. El programa los une según la letra, y por eso sabe cuándo pasar de estrofa. Los segundos de cada parte están en `letras.txt`.

La tonada de los himnos 1, 304 y 394 se eligió por la letra y la medida: falta que alguien la compare con el himnario impreso. Si una no es la de tu iglesia, contalo en un issue.

## Sumar uno

Hace falta que la letra **en español**, la tonada y la armonía sean de dominio público, con la fuente a la vista. Va en `letras.txt`, con sus archivos de música, y su número en `src/clasicos.rs`.
