# 0014. Un versículo ahora, un himno ahora

Fecha: 2026-12-31

## Contexto

La app pedía pensar en un programa armado de antes. En un culto se pide un himno en el momento, y quien lo busca puede no saber las teclas. Además el himnario venía vacío: hasta que la iglesia elegía una carpeta, `h61` no encontraba nada.

## Decisión

- **Tres pestañas: Biblia, Himnos y Canciones.** Se llega a todo con el mouse: libro, capítulo, versículo. Pasar de una a otra no toca lo que está listo ni lo que está en vivo.
- **Mandar en un gesto, siempre a propósito.** Dos clics en un renglón, el botón «Proyectar» y Ctrl Enter mandan sin pasar por «Listo». Un clic solo elige. Es un cambio a la decisión [0002](0002-nada-sale-por-error.md): lo que no cambia es que el proyector espera una orden.
- **El programa es optativo.** Se puede esconder, y aparece cuando se le agrega algo.
- **Vienen himnos del Himnario Adventista, con su número.** Solo los que tienen de dominio público la letra en español, la tonada y la armonía: 38 de 613. La edición de 2009 tiene dueño. La fuente de cada cosa está en [`datos/himnos/LEEME.md`](../../crates/versebeam-core/datos/himnos/LEEME.md).
- **El de la iglesia vale más.** Si la carpeta trae ese número, sale el suyo; el del programa solo completa lo que falta, si es el mismo himno y con las mismas estrofas.
- **La letra pasa sola con la música** de los himnos que vienen, porque se sabe cuánto dura cada parte. Con ↓ o ↑ manda el operador.
- **Cinco Biblias.** De dominio público, o con permiso escrito para repartirlas gratis. Cualquiera se pone al lado de otra. La que viene elegida sigue siendo la 1909.
- **Sigue siendo Tauri, y no GPUI.** El núcleo ya es Rust. GPUI no trae un reproductor de video, que acá es la mitad del culto, y habría que rehacer la interfaz sin que se note en la velocidad.

## Consecuencias

- El programa pesa unos 20 MB más. Las Biblias van comprimidas.
- La Reina Valera Gómez no se puede vender: quien reparta Versebeam cobrando tiene que sacarla.
- La música es instrumental. Un himno cantado lo pone la iglesia.

## Cómo se prueba

`app-ahora` recorre todo esto en un navegador. `nada_sale_de_la_mesa` incluye las pestañas y las órdenes nuevas en sus secuencias al azar. `clasicos.rs` comprueba que cada himno tenga letra, música y tiempos, y `rv1909.rs`, que cada Biblia tenga todos los versículos.
