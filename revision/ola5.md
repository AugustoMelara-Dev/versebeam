# Ola 5: revisión adversaria

Hubo tres rondas, y en cada una corrieron dos revisores en paralelo que nunca vieron el código:

- **Probador.** Intentó que llegara al proyector algo no mandado, que la app se cayera o se congelara, o que algo saliera de la pantalla. Usó solo guiones sin pantalla (`versebeam.exe --guion`) y no abrió ninguna ventana.
- **Diseñador.** Criticó la app solo desde las capturas, comparándolas con `refs/` y `diseno/referencia-2.html`.

Cada hallazgo grave se arregló con una prueba que falló primero (D38–D49). Después se volvió a correr el guion mínimo del hallazgo sobre el `.exe` nuevo.

## Ronda 1

Volumen: unos 215 guiones y 17.600 órdenes, más 34 capturas revisadas.

| Grave | Arreglo | Prueba | Decisión |
|---|---|---|---|
| El versículo saltaba a otro monitor que ocupaba el número del proyector | Se compara el monitor entero, no su número | `pantallas_otro_monitor_en_el_lugar_del_proyector_va_en_negro` | D38 |
| Un versículo de 500 a 5.000 palabras congelaba la app de 28 s a más de 8 min | Reparto lineal en vez de cúbico | `versiculo_enorme_se_reparte_rapido` | D39 |
| La lista no mostraba lo listo ni lo en vivo, y en la ventana real quedaba media línea cortada | La lista se mueve exacto a la fila | `capturas_lista_muestra_lo_listo` | D41 |
| Con varias opciones, la lista saltaba a una lectura que nadie había elegido | La lista no se mueve | `opciones_no_mueven_la_lista_a_una_lectura_que_no_se_eligio` | D41 |
| En negro, el botón decía «Negro» y volvía a mostrar | Dice «Mostrar», está marcado y el título dice «Pantalla en negro» | `capturas_boton_negro_dice_mostrar_en_negro` | D42 |
| Sin tecla para las opciones | Decidido: es una función nueva, no se agrega | — | D43 |

También se arreglaron tres hallazgos menores: líneas que terminaban en «á» o «y» (D40), los arcos que se oscurecían en la transición (D42) y la portada de 3.000 letras (D43).

## Ronda 2

Volumen: unos 660 guiones y 112.000 órdenes, más 34 capturas.

| Grave | Arreglo | Prueba | Decisión |
|---|---|---|---|
| El monitor nuevo arrancaba con un fundido del contenido anterior (también al reconectar rápido o al volver a presentar) | Se corta la transición: negro desde el primer cuadro (brillo 0 en la primera captura) | `pantallas_la_pantalla_nueva_no_hereda_el_fundido` | D44 |
| 10.000 palabras o más pasaban de 1 s | Versículos de más de 2.000 letras se rechazan al importar | `importar_versiculo_enorme_se_rechaza` | D46 |
| Un texto sin espacios o con letras sin fuente salía de la pantalla | Se parte la palabra y se rechazan las letras sin fuente | `texto_sin_espacios_se_corta_y_cabe`, `importar_letras_sin_fuente_se_rechazan` | D46 |
| En una Biblia parcial salía «Génesis 2» en vez de «Génesis 1:2» | «Un solo capítulo» depende del libro | `pantallas_cita_correcta_en_una_biblia_parcial` | D45 |
| Diseño: en negro y con la portada, la lista no mostraba a qué se volvía | Muestra el versículo en vivo en rojo y dice «Mostrar vuelve a Juan 3:16.» | `capturas_en_negro_la_lista_muestra_a_que_se_vuelve` | D41 |

## Ronda 3

Volumen: 249 guiones y unas 24.800 órdenes, más 34 capturas. Confirmó los arreglos de la ronda 2 y encontró lo siguiente:

| Grave | Arreglo | Prueba | Decisión |
|---|---|---|---|
| Después de cambiar de Biblia, letra o Esc le ponían el nombre de la versión nueva al texto viejo | Lo que está en vivo guarda su versión | `cambiar_biblia_no_cambia_el_nombre_de_lo_que_esta_en_vivo` | D49 |
| Un nombre de versión largo pisaba los arcos | Se acorta con «…» | `nombre_de_biblia_largo_no_toca_la_columna` | D49 |
| La ciudad de la portada pisaba los arcos | Se acorta con «…» y se guardan solo letras con fuente | `portada_ciudad_larga_entra_en_la_pantalla` | D49 |
| Un `#nombre` de 1,4 millones de letras hacía tardar 2,3 s cada diapositiva | Nombre de hasta 60 letras con fuente; marcas apiladas e inversores de texto se rechazan | `importar_nombre_y_marcas_raras_se_rechazan` | D49 |
| Cambiar la letra en un versículo partido saltaba a otras palabras | Se sigue en la parte que contiene la misma palabra | `letra_en_un_versiculo_partido_sigue_en_el_mismo_lugar` | D49 |
| Diseño: con la portada al aire, la lista marcaba en rojo un versículo que no se veía | Ya no lo marca, y el panel dice «Esc pone negro. Enter manda lo que está en Listo.» | `capturas_con_la_portada_el_panel_dice_que_esta_al_aire` | D48 |

Sobre el `.exe` nuevo se volvieron a correr los guiones de la ronda 3 (`cb4`, `cb5`, `re_1024x768_0`, `tu_nomlargo`, `tu_nomsinesp`, `po2`, `tpc`, `tne`, `tr3`, `tu_zalgo` y `tu_rtlo`). Todos terminaron con código 0 y el resultado esperado. Las capturas se miraron una por una [EJECUTADO].

## Menores que quedan, y por qué

Ninguno hace llegar al proyector algo que no se mandó, ni muestra contenido o cita incorrectos, ni congela la app, ni saca algo de la pantalla con la RV1909.

- **Enter con un aviso abierto manda.** Esc y `b` alternan negro, y ↓/↑ desde negro vuelven a mostrar. Es la regla de siempre (D43).
- **Con una sola pantalla, Esc saca la proyección para ver el panel.** Esc con texto en el buscador primero lo borra. Con la proyección cerrada, lo que está en vivo puede cambiar, pero la pantalla vuelve siempre en negro (D47).
- **Biblias con huecos o con textos raros.** ↓ se queda en un versículo que falta, `18-19` se muestra como el 18 y `sal 151` se lee como Salmos 15:1 (Listo lo muestra antes de mandar). CDATA y `<fig>` del USFX salen como texto (D47, D49).
- **Pulido del panel.** La última fila de la lista queda cortada contra el pie. El borde de las miniaturas es tenue. «Primero F5» está alineado arriba. Quedan palabras sueltas en textos del panel. El aviso de duplicadas no tiene título. Un versículo partido no muestra «1/3» en la cita.

Hallazgos graves abiertos: 0
