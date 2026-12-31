# 0012. Versículos de una versión con dueño

Fecha: 2026-12-31

## Contexto

Las iglesias adventistas de habla hispana leen mucho la Reina-Valera 1995. Es de las Sociedades Bíblicas Unidas: no se puede repartir con el programa ni bajar desde él, y sus condiciones no permiten entregarla por una API. Sí permiten citar hasta 500 versículos, menos de la mitad de un libro, con la sigla.

## Decisión

- **La iglesia pega lo que va a citar.** Versebeam entiende la cita antes o después del texto, como lo copian los sitios de la Biblia. Lo que no se entiende se nombra, y no se guarda nada a medias.
- **Reemplaza ese versículo en la Biblia de siempre.** Se busca, se avanza con ↓ y se proyecta igual. El versículo pegado lleva su sigla, y el que no, el nombre de la otra versión: nunca se muestra uno con el nombre del otro.
- **El programa cuida el límite.** Más de 500 de una versión, o medio libro, no entra.
- **Queda solo en esa computadora**, en `versiculos.txt`. No va en Exportar: pasar el texto a otros es repartirlo.
- **Viene otra Biblia entera en el español de hoy**, para no tener que pegar: la Biblia en Español Sencillo 2026, de dominio público, con los 31.102 versículos menos uno (1 Samuel 13:1, que se muestra de la 1909). Se compararon también la Versión Biblia Libre, a la que le faltan 16, y la Nueva Biblia Viva, que junta 2.000 y no deja separarlos. Es nueva y ninguna iglesia la revisó por nosotros: la de siempre sigue siendo la 1909. Después se sumaron otras tres ([0014](0014-ahora.md)).
- **Pegar no toca el proyector**, como todo (0002).
- **Quien tenga un archivo con licencia lo abre.** Además de USFX y texto se leen OSIS, Zefania, OpenSong y el XML de `<testament>`.

## Consecuencias

- La 1995 entera sigue necesitando un permiso. La carta para pedirlo está en [`docs/reina-valera-1995.md`](../reina-valera-1995.md).
- Las pruebas usan textos inventados: los de verdad no pueden estar en el repositorio.
