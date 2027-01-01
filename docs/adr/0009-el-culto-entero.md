# 0009. El culto entero, con una interfaz nueva

Fecha: 2026-12-28

## Contexto

Hasta la 0.5.0, Versebeam proyecta versículos y canciones. Un sábado lleva además himnos con música, videos, cuenta regresiva y anuncios, y hoy el voluntario salta entre varios programas: ahí es donde sale algo por error. La meta de la 1.0 es que alguien que nunca lo usó lleve un sábado completo sin ayuda.

## Decisión

- **Entra el culto entero**: himnario, video, audio, imágenes, PDF, programa por secciones, pantalla de plataforma y control desde el celular. Reemplaza lo que dejaban afuera la decisión 0008 y CONTRIBUTING.
- **La promesa no cambia** (decisión 0002): al proyector solo llega lo que el operador mandó a propósito. Vale igual para video, audio y celular. Ante la duda, negro.
- **Red local para el celular**: apagada cada vez que se abre la app, solo dentro de la wifi del salón y con PIN. Siguen prohibidas la telemetría, las cuentas y la publicidad.
- **Contenido con dueño**: letras y audios del himnario, Biblias con derechos y el logo de la Iglesia Adventista no van en el repositorio, las pruebas ni el instalador. La iglesia carga lo suyo desde su carpeta. No se descargan videos.
- **Interfaz nueva**: Tauri 2 con React, TypeScript, Tailwind y shadcn/ui, sobre `versebeam-core`. iced no reproduce video, y con las páginas el panel se puede probar en un navegador.
- **La lógica sigue en Rust.** La búsqueda y el estado están en el núcleo; las páginas dibujan lo que reciben. El núcleo mide cada renglón y la página lo pone donde le dicen, así que la decisión 0004 sigue en pie.
- **Dos ventanas con permisos mínimos.** Las páginas solo pueden escuchar los cambios que manda Rust: ni archivos, ni red, ni abrir ventanas. La de proyección no cambia el estado: Rust rechaza las órdenes que no vienen del panel.
- **La ventana de proyección se crea al abrir**, en negro, apenas se ve el panel. Mandar no abre nada.
- **La app de iced queda como está** y es la que se publica hasta que la nueva haga todo lo suyo sin perder datos. Desde la 1.0 el instalador lleva la nueva, con el mismo nombre (`versebeam.exe`) y el mismo paquete: se instala encima y encuentra lo guardado.
- **Primero Windows.** Nada tiene que impedir Mac.

## Consecuencias

- Hay dos interfaces por un tiempo. Lo compartido va al núcleo, no se copia.
- Para armar la nueva hacen falta Node y pnpm. `cargo xtask check` anda sin ellos: si las páginas no están armadas, el ejecutable lleva una que lo dice.
- Tauri trae cinco bibliotecas con licencia MPL-2.0. Se usan sin modificar y están nombradas una por una en `deny.toml`.
- El instalador pesa más y usa el WebView2 de Windows.

## Cómo se prueba

`crates/versebeam-app/tests/promesa.rs`: escribir, buscar y hacer clic no cambian lo que ve la iglesia; sin proyector no se dice «en vivo». `nucleo_sin_interfaz.rs` falla si el núcleo pasa a depender de Tauri.
