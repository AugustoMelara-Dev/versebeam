# 0015. El programa dice el culto entero

Fecha: 2027-01-01

## Contexto

El programa solo tenía lo que se proyecta. La oración, el sermón o la ofrenda no estaban en ningún lado: quien opera perdía la cuenta de por dónde iba el culto, y quien espera su turno en la plataforma no lo veía. Armarlo de cero, además, era mucho para quien recién empieza. Y la lectura antifonal se hacía de memoria.

## Decisión

- **Un momento es una fila que no se proyecta.** Tiene nombre y, si se quiere, quién lo hace y cuántos minutos. Las teclas del programa lo marcan («Ahora») y siguen; Enter no manda nada. Lo que está en el proyector se queda como está: taparlo es una decisión de quien opera. En el celular se ve y no se aprieta.
- **Los huecos de una plantilla también son momentos.** «Himno por elegir» no puede salir por error, porque no hay nada que mandar. «Poner algo en su lugar» lo cambia por lo que se elija.
- **Seis plantillas**, con el orden largo y el corto que recomienda el Manual de la Iglesia y los cultos de costumbre. Son nombres de partes, no texto del Manual. Solo llevan minutos donde hay una recomendación: la lección y el estudio del culto de oración. Con un programa armado, primero se pregunta, y se deshace.
- **Por turnos, el versículo impar de la lectura es de quien dirige y el par, de todos.** Se cuenta desde el primero que se lee. Lo dicen el rótulo de arriba y el grosor de la letra: un color solo no lo ve todo el mundo, ni sale en cualquier proyector.
- **El archivo del programa no cambia de versión.** Un momento es un renglón nuevo, que una versión vieja saltea. La marca de los turnos va en el título del pasaje, que las versiones viejas no usan.

## Consecuencias

- Una versión vieja que abre el programa y lo guarda pierde los momentos, y nada más.
- Con la letra sin remates, el versículo de quien dirige va más fino de lo habitual.
- Las plantillas quedan escritas en el idioma en que se eligieron.

## Cómo se prueba

`mesa/pruebas.rs` y `promesa.rs` pasan por un momento con algo en vivo y comparan lo que ve la iglesia. `nada_sale_de_la_mesa` incluye las órdenes nuevas en sus secuencias al azar. `todo_cabe_por_turnos` mide los versículos más largos con el rótulo puesto. `app-momento` recorre todo en un navegador, con la plataforma y el celular.
