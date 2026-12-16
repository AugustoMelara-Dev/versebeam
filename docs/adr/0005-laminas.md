# 5. Grabados de Doré detrás del versículo

Estado: aceptada.

## Decisión

- 23 grabados de Gustave Doré (dominio público) cubren los 66 libros: uno propio o el de su sección (pentateuco, históricos, poéticos, profetas, evangelios, epístolas), y por capítulo donde hay uno mejor (Mateo 14 es Jesús sobre el mar). Quedan fuera los grabados con desnudos, sangre, niños muriendo o escenas de miedo.
- `laminas/laminas.toml` dice de dónde sale cada uno, cómo se recorta y dónde empiezan las caras. `cargo xtask laminas` los baja de Wikimedia Commons y los deja en `laminas/img/` en gris cálido, con un fundido a #05090d hacia la izquierda. La app los incrusta: no baja nada al usarse.
- Contraste: cada columna de la lámina se oscurece hasta que la letra da 7,4:1 contra el píxel más claro de esa columna. Se mide sobre el JPEG ya comprimido, porque la compresión aclara las rayas finas del grabado.
- La lámina es la misma para todo un capítulo: pasar de versículo no la vuelve a pintar.

## Cómo se prueba

`tests/laminas.rs`: los 66 libros tienen lámina con fuente y licencia y no hay choques en la lista. En cada versículo, cada renglón tiene que dar 7:1 o más contra el píxel más claro que tiene detrás, en las 3 resoluciones y los 7 tamaños. En 4:3 ninguna letra cae sobre una cara.
