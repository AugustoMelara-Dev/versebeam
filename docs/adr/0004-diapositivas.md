# 4. Cómo se reparte un versículo en la pantalla

Estado: aceptada.

## Decisión

- Un versículo por diapositiva. Si no entra, se reparte en la menor cantidad de partes parejas, cortando de preferencia en punto, punto y coma o dos puntos. El pie dice «2 de 3» junto al nombre de la versión; la cita no cambia.
- La letra no se achica para que entre: mismo tamaño en todo el culto (salvo una palabra más ancha que la línea, que se parte).
- Ninguna línea termina en una palabra de una letra («á», «y»).
- El texto va a la izquierda en Source Serif 4; la cita y la versión en Source Sans 3. Las fuentes van embebidas y la medición usa solo ellas (cosmic-text), así da igual en cualquier máquina.
- Con lámina, el texto termina antes de la mitad derecha de la pantalla; en 4:3 ninguna letra cae sobre una cara.

## Cómo se prueba

`todo_cabe.rs`: los 31.102 versículos en 1920×1080, 1366×768 y 1024×768, con 7 tamaños de letra, con y sin lámina. Cada línea medida con su fuente real tiene que quedar dentro de la caja y unir las partes tiene que devolver el texto original. 0 fallas.
