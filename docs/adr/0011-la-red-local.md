# 0011. El celular y la plataforma por la red local

Fecha: 2026-12-28

## Contexto

Quien predica o dirige el canto quiere pasar las estrofas desde su celular, y ver adelante la hora, lo que sigue y algún mensaje. Eso abre una puerta en la computadora del culto: cualquiera en el wifi de la iglesia podría mandar algo al proyector.

## Decisión

- **Apagado.** Se enciende en el panel y al cerrar la app se apaga: no se guarda encendido.
- **Solo la red de la iglesia.** Escucha en una dirección privada de esta computadora (192.168…, 10…, 172.16…), nunca en todas. No pasa por internet ni por ningún servidor nuestro. Se comprueban `Host` y `Origin`: una página de otro sitio abierta en el celular no puede dar órdenes.
- **Con PIN**, de seis números, nuevo cada vez que se enciende. A los cinco errores cambia y hay que esperar; cada vez, el doble. Hasta cinco aparatos. «Sacar a todos» cambia el PIN.
- **Mandar es mantener apretado.** Un roce no manda nada. Pasar, negro y pausa son un toque.
- **La orden dice sobre qué es.** Lleva el número del cuadro que se estaba mirando, o la huella de la fila que se apretó, y la hora. Si mientras tanto cambió algo, o llegó más de tres segundos tarde, no se cumple y el celular lo dice. El negro se cumple siempre.
- **No toca lo del operador**: ni lo que tiene listo, ni lo que está escribiendo. Un aviso le dice qué se mandó desde el celular.
- **Si se corta el wifi el proyector no cambia.** El servidor vive en sus propios hilos y le habla al culto por la misma cola que el panel.
- **La plataforma solo mira.** Es una ventana en otra pantalla o una página en una tablet. No se puede poner en la pantalla de la iglesia, y si el proyector pasa a usar la suya, se cierra antes.

Todo lo de red está en un solo archivo (`crates/versebeam-app/src/red.rs`) y `cargo xtask reglas` no deja que aparezca en otro.

### Qué no protege

La conexión es HTTP, sin cifrar: en la red local no hay forma de tener un certificado que el celular acepte sin instalar nada. Alguien conectado al mismo wifi, con las herramientas para mirar lo que pasa, podría copiar la clave de un aparato. Conviene usar el wifi de quienes ayudan y no el de las visitas, y apagarlo cuando no se usa.

## Consecuencias

- Windows pregunta una vez si deja entrar conexiones en redes privadas. Sin ese permiso el celular no llega.
- Entran `axum` y `tokio`, que corren solo mientras está encendido.
- No se probó con un celular real ni con el cortafuegos de Windows: está en la lista del dueño.

## Cómo se prueba

- `puerta.rs`: el PIN, los errores, la espera y los aparatos.
- `tests/promesa.rs`: órdenes viejas, tardías o de otra cosa, mezcladas al azar con todo lo demás, no cambian el proyector.
- `interfaz/pruebas/app-celular.cjs` y `app-plataforma.cjs`: las páginas en un Chrome, con un wifi que se corta de verdad.
