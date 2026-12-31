# Cómo colaborar

Gracias por querer ayudar. Versebeam lo mantiene una sola persona en su tiempo libre, así que las respuestas pueden tardar unos días.

## Tres comandos

Hace falta [Rust](https://rustup.rs) (la versión la fija `rust-toolchain.toml` y rustup la baja sola). En Windows, además, las Build Tools de Visual Studio con el SDK de Windows.

```
cargo run --release -p versebeam-app  # abre la app (antes, `pnpm install` y `pnpm build` en interfaz/)
cargo xtask check                     # formato, clippy, pruebas, guion y capturas (como el CI)
cargo xtask capturas                  # rehace las capturas en target/capturas para mirarlas
```

`cargo xtask check` tiene que terminar en verde antes de abrir un pull request. No abre ventanas: todo se dibuja sin pantalla. En el CI corre además `typos` (erratas), `cargo-machete` (dependencias que sobran) y `cargo-deny` (licencias y avisos de seguridad); si no los tenés instalados, `check` los salta y lo dice.

Otros, para cuando hacen falta: `cargo xtask comparar` rehace `comparacion/RESULTADOS.md` (el check falla si no está al día; con `--medir` vuelve a tomar los tiempos y el tamaño, y con el comando de otro lector de citas le pasa los mismos casos); `cargo xtask guion` corre un culto entero sin pantalla y guarda en `salida/guion` las capturas que pide; `cargo xtask laminas` vuelve a armar los grabados desde `laminas/laminas.toml` (baja los originales de Wikimedia Commons).

Las páginas de la app necesitan además [Node](https://nodejs.org) y [pnpm](https://pnpm.io). Desde `interfaz/`:

```
pnpm install
pnpm build            # arma las páginas que van dentro de versebeam-app
pnpm propuestas       # arma dist-propuestas/propuestas.html, que se abre en cualquier navegador
```

y después, desde la raíz, `cargo run --release -p versebeam-app`.

Para usarla entera en un Chrome, sin abrir ventanas y sin tocar tu configuración (hace falta [Playwright](https://playwright.dev)): `pnpm probar` corre las pruebas de `interfaz/pruebas`, que son lo mismo que hace `cargo xtask check`. Aparte, porque tardan: `node pruebas/medir.cjs` mide la rapidez y `node pruebas/sabado.cjs` la usa noventa minutos seguidos.

## Probar sin ventanas

La app de antes, después de `cargo build --release -p versebeam`, dibuja sin abrir ninguna ventana:

```
target/release/versebeam --captura "jn 3:16" --fondo oscuro --tam 1366x768 --salida salida/jn316.png
target/release/versebeam --captura "sal 23" --vista panel --salida salida/panel.png
target/release/versebeam --guion guiones/culto.txt --salida salida/guion
```

`--fondo` acepta `lamina`, `oscuro`, `claro`, un color (`#12372a`) o una imagen. Una cita que no existe hace que `--captura` termine con error y diga por qué. El ejecutable es de ventana, así que PowerShell no lo espera: agregá `| Out-Default` al final del comando para que espere y deje el código en `$LASTEXITCODE` (en Git Bash y en cmd no hace falta).

El panel se dibuja como la ventana de la app, que no se achica de 960×600: con `--vista panel --tam 800x600` (o un guion con esa pantalla para el panel) la captura sale de 960×600.

Un guion es un culto escrito, una acción por línea: `pantallas 1366x768 1920x1080` (agregar `duplicadas` para ese caso), `f5`, `f6`, `f7`, `escribir jn316`, `enter`, `siguiente`, `anterior`, `negro`, `esc`, `opcion 1`, `clic 17`, `shift-clic 18`, `capitulo 1`, `letra 1`, `fondo`, `elegir-pantalla 1`, `extender`, `confirmar`, `cancelar`, `esperar 400`, `portada-editar`, `portada-guardar Nombre|Ciudad`, `cancion Título|un renglón/otro//Coro/otra estrofa`, `cambiar-biblia`, `biblia archivo` (lee una Biblia, USFX o texto plano, que está junto al guion), `cerrar`, `ver nota` (anota en `ver.txt` qué está en el proyector) y `captura nombre` (guarda la proyección y el panel). `guiones/culto.txt` es un ejemplo completo.

## Cómo está armado

- `crates/versebeam-core`: la lógica, sin interfaz ni sistema operativo: citas, la Biblia, cómo se reparte un versículo en la pantalla, el estado de la app. Una prueba falla si este crate pasa a depender de la interfaz o del sistema.
- `crates/versebeam-sistema`: lo que toca el sistema operativo, sin interfaz: archivos, pantallas y ventanas, versiones nuevas, imágenes y micrófono. Lo usan las dos apps.
- `crates/versebeam`: la app de antes (iced), hasta la 0.5.0. Se conserva hasta que la nueva haya pasado unos sábados de verdad. Los diálogos y lo que le llega como mensaje están en `src/sistema.rs`.
- `crates/versebeam-app`: la app de ahora (Tauri), sobre el mismo núcleo. Es la que va en el instalador desde la 1.0. Ver [`docs/adr/0009`](docs/adr/0009-el-culto-entero.md) y [`docs/estado.md`](docs/estado.md).
- `interfaz`: las páginas de esa app (React, TypeScript, Tailwind). Solo dibujan: la búsqueda y el estado están en Rust.
- `xtask`: las tareas de arriba.
- `docs/adr`: las decisiones grandes y por qué.

## Cómo proponer un cambio

1. Para algo más grande que un arreglo chico, abrí primero un issue y contá qué querés cambiar. Así no trabajás en algo que después no entra.
2. Hacé el cambio en una rama, con pruebas. Un arreglo viene con la prueba que fallaba antes.
3. Si cambia lo que se ve, las capturas de referencia cambian: corré `cargo xtask capturas`, miralas en `target/capturas`, aceptalas con `cargo xtask capturas --nuevas` y mencioná en el pull request qué cambió.
4. Abrí el pull request contando qué y por qué. Agregá una línea a `CHANGELOG.md` si lo nota quien usa la app.

## Qué no se acepta

- Otras traducciones de la Biblia dentro del programa, salvo de dominio público o con permiso escrito para repartirlas gratis. Cada iglesia puede abrir la suya con su licencia.
- Telemetría, cuentas, publicidad o cualquier conexión nueva a internet. La red del celular (decisión 0009) es la wifi del salón, apagada al abrir y con PIN.
- Letras o audios con dueño, como los del himnario de 2009. Los himnos que vienen son de dominio público, con su fuente en `crates/versebeam-core/datos/himnos/LEEME.md`. La iglesia carga lo demás.
- Descargar videos.
- Cosas que puedan mostrar algo en el proyector sin que el operador lo mande.
- Logos o marcas de iglesias o denominaciones.
- Imágenes que no sean de dominio público o con licencia libre comprobada.
- Pruebas borradas o debilitadas para que algo pase.

## Textos de la interfaz

Están en `crates/versebeam-core/textos/`, un archivo por idioma (`es.toml` y `en.toml`). Para traducir a otro, copiá `es.toml` con el código del idioma, traducí los valores dejando los `{}` y sumalo a `ARCHIVOS` e `IDIOMAS` en `crates/versebeam-core/src/textos.rs`. Una prueba falla si a un idioma le falta una clave o un `{}`. La app elige el idioma de Windows; `VERSEBEAM_IDIOMA=en` lo fuerza.

## Publicar una versión (mantenedor)

1. Subí `version` en `Cargo.toml`, corré `cargo build` para que se actualice `Cargo.lock` y agregá la sección `## [X.Y.Z]` en `CHANGELOG.md`.
2. Con eso unido a `main`, subí el tag: `git tag vX.Y.Z` y `git push origin vX.Y.Z`.
3. `release.yml` corre `cargo xtask check`, arma el instalador y el portable con Velopack y publica la Release. Desde ese momento, la app instalada ofrece la actualización y el botón de descarga del sitio baja la versión nueva.

El sitio (`web/`) se publica solo en GitHub Pages cada vez que cambia en `main`.

## Conducta

Este proyecto sigue el [Código de conducta](CODE_OF_CONDUCT.md). Los problemas de seguridad se informan como dice [SECURITY.md](SECURITY.md), no en un issue público.
