# 0010. Cómo se hablan las páginas y el núcleo

Fecha: 2026-12-28

## Contexto

El panel y la proyección son dos páginas web y todo lo que decide está en Rust. Entre los dos hay mensajes que tardan. Si cada lado guardara su versión de lo que está pasando, tarde o temprano saldría algo por error.

## Decisión

- **Un solo hilo tiene el estado** (`central.rs`). Órdenes del panel, relojes, pantallas, voz y archivos entran en una cola y se atienden de a uno, en orden. No hay candados: nada puede ver el estado a medio cambiar ni trabar el negro.
- **Rust manda y las páginas dibujan.** Después de cada orden sale solo lo que cambió, en partes (`busca`, `estado`, `programa`, `cuadro`…). La página no calcula nada de lo que se ve en el proyector.
- **La proyección no pide nada.** Recibe cuadros numerados y contesta mediciones: cuándo se pintó, por dónde va el video, si falló. Un cuadro atrasado no pisa a uno nuevo.
- **Lo que se escribe no espera.** El campo del buscador escribe solo y cada letra viaja a Rust. Como la app también lo borra al mandar, cada orden dice qué borrados ya se ven en la página: así lo tecleado de apuro no queda pegado a la cita anterior.
- **Los archivos se piden por número** (`medio://`), nunca por ruta. La página solo puede leer lo que Rust le nombró. El video va directo en `<video>`, por partes, sin cargarlo entero.
- **El audio suena en el panel y el video en la proyección.** La música no pasa por la ventana que ve la iglesia: ponerla no puede cambiar la pantalla.
- **La misma app corre en un Chrome** (`examples/navegador.rs`), con el transporte cambiado y nada más. Ahí se prueban la interfaz y la promesa sin abrir ventanas.

### YouTube no

Las condiciones de YouTube no permiten mostrar sus videos en público («you may not publicly screen videos», [Términos, Permissions and Restrictions](https://www.youtube.com/t/terms)), y el reproductor oficial no cambia eso. Descargarlos tampoco se puede. La 1.0 no lo incluye: el material se baja de donde su dueño lo ofrece y se agrega como archivo.

## Consecuencias

- Agregar algo a la pantalla es agregar una parte y dibujarla; las reglas quedan en el núcleo, con sus pruebas.
- El video se ve en el panel como una foto por segundo que manda la proyección: no se decodifica dos veces.
- En Linux los videos no se ven: su motor (WebKitGTK con GStreamer) no acepta direcciones propias como `medio://`. Linux no es un sistema al que se apunte; ahí el video se prueba en Chrome. En Windows la dirección es `http://medio.localhost` y no pasa por ese camino.
- Mac no se probó. `medio://` con videos largos puede fallar ahí ([tauri 16910](https://github.com/tauri-apps/tauri/issues/16910)).

## Cómo se prueba

`crates/versebeam-app/tests/promesa.rs` manda miles de órdenes al azar y revisa que la proyección cambie solo con las que mandan. `interfaz/pruebas/app-*.cjs` usa la app entera con teclado y mouse, y compara lo que se ve en el proyector.
