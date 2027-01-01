# 0011. El celular y la plataforma por la red local

Fecha: 2026-12-28

## Contexto

Quien predica o dirige el canto quiere pasar las estrofas desde su celular, y ver adelante la hora, lo que sigue y algún mensaje. Eso abre una puerta en la computadora del culto: cualquiera en el wifi de la iglesia podría mandar algo al proyector.

## Decisión

- **Apagado.** Se enciende en el panel y al cerrar la app se apaga: no se guarda encendido.
- **Solo la red de la iglesia.** Escucha en una dirección privada de esta computadora (192.168…, 10…, 172.16…), nunca en todas. No pasa por internet ni por ningún servidor nuestro. Se comprueban `Host` y `Origin`: una página de otro sitio abierta en el celular no puede dar órdenes.
- **Con PIN**, de seis números, nuevo cada vez que se enciende. A los cinco errores cambia y hay que esperar; cada vez, el doble. Hasta cinco aparatos. «Desconectar a todos» cambia el PIN, y la clave se mira otra vez en el momento de cumplir: un pedido que ya había empezado no sale.
- **Mandar es mantener apretado.** Un roce no manda nada. Pasar, negro y pausa son un toque.
- **La orden dice sobre qué es.** Lleva el número del cuadro que se estaba mirando, o la huella de la fila que se apretó, y la hora. Si mientras tanto cambió algo, o llegó más de tres segundos tarde, no se cumple y el celular lo dice. Lo que se manda tampoco sale si, entre que se apretó y que llegó, el operador u otro celular cambió lo que se ve. El negro se cumple siempre. Si la respuesta no llega, el celular dice que no sabe qué pasó.
- **No toca lo del operador**: ni lo que tiene listo, ni lo que está escribiendo. Un aviso le dice qué se mandó desde el celular.
- **Solo lo que eligió el operador.** El celular busca en la Biblia, los himnos, las canciones y el programa. Lo que la app encontró en Descargas no se nombra hasta que está en el programa. Y de los archivos se da solo la imagen o el PDF que está en vivo, no cualquier número.
- **Si se corta el wifi el proyector no cambia.** El servidor vive en sus propios hilos y le habla al culto por la misma cola que el panel.
- **La plataforma solo mira.** Es una ventana en otra pantalla o una página en una tablet. No se puede poner en la pantalla de la iglesia, y si el proyector pasa a usar la suya, se cierra antes.

- **Hasta 64 conexiones, 16 de un mismo aparato.** Una por la que no sale nada en diez segundos se corta. La que escucha recibe la hora cada dos, y sigue.

Todo lo de red está en un solo archivo (`crates/versebeam-app/src/red.rs`) y `cargo xtask reglas` no deja que aparezca en otro.

### La página para transmitir

`/transmision` es el texto en vivo sobre un fondo transparente, para la fuente «Navegador» de OBS. OBS no puede escribir un PIN cada sábado, y guardar una clave fija sería una puerta que queda abierta. Entonces:

- **Sin PIN, pero solo en esta misma computadora.** Es otro oyente, en `127.0.0.1`: desde el wifi no se llega. En el del wifi esa página no existe, ni con el PIN. Se enciende y se apaga con el celular, y anda aunque no haya red.
- **Solo esa página, y solo mirar.** No hay ninguna dirección que cambie algo: cualquier otro pedido se rechaza. Lleva el texto que la iglesia ya está viendo y nada más: ni lo que está listo, ni los mensajes a la plataforma, ni los videos. En negro no lleva nada.
- **Ninguna otra web la lee.** Una página abierta en el navegador de esa computadora también sale de `127.0.0.1`. Por eso el `Host` tiene que ser exactamente la dirección y el puerto (un nombre ajeno que de golpe apunta acá, *DNS rebinding*, trae el suyo), el `Origin` y el `Sec-Fetch-Site` no pueden ser de otro sitio, no se puede meter en un marco y no se dan permisos a otros orígenes.

Otro programa de la misma computadora sí la puede leer: también puede mirar la pantalla. Con OBS en otra computadora no se puede usar; abrirla al wifi pediría el PIN, y el formulario saldría en la transmisión.

### Qué no protege

La conexión es HTTP, sin cifrar: en la red local no hay forma de tener un certificado que el celular acepte sin instalar nada. Alguien conectado al mismo wifi, con las herramientas para mirar lo que pasa, podría copiar la clave de un aparato. También puede gastar los intentos del PIN para que nadie nuevo entre por un rato; los que ya entraron siguen. Conviene usar el wifi de quienes ayudan y no el de las visitas, y apagarlo cuando no se usa.

## Consecuencias

- Windows pregunta una vez si deja entrar conexiones en redes privadas. Sin ese permiso el celular no llega.
- Entran `axum` y `tokio`, que corren solo mientras está encendido.
- No se probó con un celular real, con el cortafuegos de Windows ni con OBS: está en la lista del dueño.

## Cómo se prueba

- `puerta.rs`: el PIN, los errores, la espera y los aparatos.
- `tests/promesa.rs`: órdenes viejas, tardías o de otra cosa, mezcladas al azar con todo lo demás, no cambian el proyector.
- `tests/red.rs`: el servidor de verdad, con pedidos a medias, conexiones colgadas, otros `Host` y otros orígenes.
- `interfaz/pruebas/app-celular.cjs`, `app-plataforma.cjs` y `app-transmision.cjs`: las páginas en un Chrome, con un wifi que se corta de verdad.
- `docs/tla/Celular.tla`: los cruces entre el servidor, el culto y dos celulares, todos.
