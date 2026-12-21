# 2. Al proyector no llega nada que el operador no haya mandado

Estado: aceptada.

## Contexto

Lo peor que puede pasar en un culto es que en la pantalla aparezca algo que nadie pidió: lo que se está escribiendo, un error, la portada o un versículo viejo en el monitor equivocado.

## Decisión

- Solo cambian el proyector Enter, F6, ↓ ↑, Esc, F5 y la letra o el fondo de lo que ya está al aire. Escribir, buscar, hacer clic en la página, cambiar de Biblia, importar o conectar pantallas no muestran nada nuevo.
- Enter nunca confirma un aviso: manda lo que sigue y el aviso espera su botón.
- Cualquier cambio de pantallas vuelve en negro, sin fundido heredado. El proyector se reconoce por el monitor entero (número, posición, medida y escala), no por su número.
- Si el cable se va, la proyección se cierra y el panel queda a la vista; cuando vuelve, aparece en negro.
- El aviso de versión nueva nunca se busca, se muestra ni se instala mientras se presenta, y nunca va al proyector.

## Cómo se prueba

`tests/nada_sale_por_error.rs`: 100.000 secuencias aleatorias de mensajes (citas, pantallas que van y vienen, Biblias dañadas, portada, avisos, versiones nuevas) y, después de cada uno, se compara lo que se ve con lo que se pidió. Tiene que dar 0 violaciones.

`src/estado/explorar.rs`: con pocas acciones y una Biblia de cuatro versículos, prueba cada acción en **cada** estado al que se puede llegar, hasta que no aparece ninguno nuevo. La regla (`tests/comun/puede_cambiar.rs`) es la misma en las dos pruebas.
