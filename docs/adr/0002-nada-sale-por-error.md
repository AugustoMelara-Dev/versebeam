# 2. Al proyector no llega nada que el operador no haya mandado

Estado: aceptada.

## Contexto

Lo peor que puede pasar en un culto es que en la pantalla aparezca algo que nadie pidió: lo que se está escribiendo, un error, la portada o un versículo viejo en el monitor equivocado.

## Decisión

- Solo cambian el proyector Enter, F6, ↓ ↑, Esc, F8, F5, resaltar (Ctrl M o un clic en el monitor) y la letra o el fondo de lo que ya está al aire. Escribir, buscar, hacer clic en la página, cambiar de Biblia, importar o conectar pantallas no muestran nada nuevo.
- Enter nunca confirma un aviso: manda lo que sigue y el aviso espera su botón.
- Con Ajustes o una pregunta abiertos, el teclado del panel no cambia el proyector. Solo F8 lo apaga. El control remoto sigue.
- Lo que deja lista la voz no se puede mandar ni tocar con un clic durante 0,6 s. Una tecla apretada vale una vez.
- El fondo se elige por su nombre: no se pasa por los demás.
- Un monitor se da por perdido cuando falta en dos lecturas seguidas; que Windows no pueda leerlos no es que falten.
- Cualquier cambio de pantallas vuelve en negro, sin fundido heredado. El proyector se reconoce por el monitor entero (número, posición, medida y escala), no por su número.
- Si el cable se va, la proyección se cierra y el panel queda a la vista; cuando vuelve, aparece en negro.
- Si se cae el proceso que dibuja la página del proyector, se abre de nuevo sola y muestra lo que el operador tiene en vivo; un video sigue por donde iba, y en negro sigue en negro. No vuelve en negro como con un cable, porque la pantalla es la misma y lo que se ve ya se había mandado. Si se cae otra vez antes de un minuto, puede ser por eso mismo: queda en negro y el video no se vuelve a cargar. El panel lo dice siempre.
- Si en Windows se cae el navegador entero, el programa se abre de nuevo, en negro.
- La ventana de proyección se vuelve a poner si no cubre su pantalla, nunca en una que cambió: eso lo decide el cambio de pantallas.
- El aviso de versión nueva nunca se busca, se muestra ni se instala mientras se presenta (si terminó de bajar durante el culto, espera otro clic), y nunca va al proyector.

> La decisión [0014](0014-ahora.md) suma tres maneras de mandar a propósito: Ctrl Enter, dos clics en un renglón y el botón «Proyectar». Un clic solo sigue sin mostrar nada.

## Cómo se prueba

`tests/nada_sale_por_error.rs`: 100.000 secuencias aleatorias de mensajes (citas, pantallas que van y vienen, Biblias dañadas, portada, avisos, versiones nuevas) y, después de cada uno, se compara lo que se ve con lo que se pidió: después de Enter, justo la cita que estaba en «Sigue». Tiene que dar 0 violaciones.

`src/estado/explorar.rs`: con pocas acciones y una Biblia de cuatro versículos, prueba cada acción en **cada** estado al que se puede llegar, hasta que no aparece ninguno nuevo. La regla (`tests/comun/puede_cambiar.rs`) es la misma en las dos pruebas.

Las caídas: `si_se_cae_la_proyeccion_vuelve_sola` y las que siguen en `crates/versebeam-app/tests/promesa.rs`, `app-caida` en un Chrome, y `empaque/probar-windows.ps1`, que mata los procesos en un Windows de verdad.
