# Estado de Versebeam 1.1

Qué está hecho, qué falta y qué no se pudo comprobar. Se actualiza al cerrar cada etapa. Las decisiones están en [`docs/adr`](adr); la guía para el sábado, en [`guia.md`](guia.md).

**[EJECUTADO]**: se corrió y se miró el resultado. **[LEÍDO]**: sale de la documentación o del código. **[NO VERIFICADO]**: no se pudo probar acá.

## Etapas

| Etapa | Qué | Estado |
|---|---|---|
| 0 | Tres propuestas del panel y esqueleto de Tauri | Hecha. El dueño eligió la **A · Mesa** |
| 1 | Igualar la 0.5.0 en la interfaz nueva | Hecha |
| 2 | Programa del culto e himnario | Hecha |
| 3 | Video, audio, PDF y material de la semana | Hecha, sin YouTube (ver abajo) |
| 4 | Plataforma y celular | Hecha |
| 5 | Guía, prueba de 90 minutos e instalador | Hecha. Se prueba en un Windows y una Mac de GitHub en cada cambio |
| 6 | Recuperarse de las caídas, momentos del culto, turnos, importar, OBS | Hecha (1.1) |

## Las doce casillas

| | Qué | Cómo está |
|---|---|---|
| 1 | Todo lo de la 0.5.0, sin perder datos | [EJECUTADO] `app-culto`, `app-ajustes` y `crates/versebeam-app/tests`. Lee los mismos archivos de `%APPDATA%\Versebeam` |
| 2 | Un buscador para todo | [EJECUTADO] Biblia, himnos, canciones, archivos y programa |
| 3 | Programa por secciones | [EJECUTADO] `app-programa`: ordenar, guardar, abrir, deshacer |
| 4 | Himnario | [EJECUTADO] 38 himnos adentro, con letra y música, en `app-ahora`; desde una carpeta, con himnos inventados. [NO VERIFICADO] con la carpeta de una iglesia |
| 5 | Video, audio, imágenes, PDF, cuenta y llamado | [EJECUTADO] `app-medios`, con WebM; MP4 en Windows y en Mac. [NO VERIFICADO] sonido por HDMI |
| 6 | Material de la semana | [EJECUTADO] `app-semana`: propone y nunca agrega solo |
| 7 | Pantalla de plataforma | [EJECUTADO] `app-plataforma`, con tres monitores simulados |
| 8 | Celular por wifi | [EJECUTADO] `app-celular`, con un celular simulado y el wifi cortado. [NO VERIFICADO] un celular real |
| 9 | Personalizar por iglesia | [EJECUTADO] Logo, nombre, fondo, letra y secciones |
| 10 | Metas de rapidez | [EJECUTADO] Medidas en Windows y en Mac, abajo. Abrir y la primera búsqueda no llegan a la meta |
| 11 | Interfaz revisada pantalla por pantalla | [EJECUTADO] Capturas en [`capturas/app`](capturas/app); contraste de 7 a 1 en `app-contraste` |
| 12 | Pruebas en verde y lista para Windows | [EJECUTADO] `cargo xtask check`: `TODO EN VERDE`. Lo que falta probar está al final |

## Usada de verdad en Windows y en Mac

[EJECUTADO] En cada cambio, GitHub instala el programa en un Windows y en una Mac y lo usa con el teclado, como una persona: se aprieta la tecla y se lee la pantalla (`empaque/probar-windows.ps1`, `empaque/probar-mac.sh`). Son máquinas virtuales, sin placa de video.

| Qué | Windows | Mac |
|---|---|---|
| Instalar sobre la 0.5.0 sin perder las canciones, y desinstalar | sí | no aplica |
| Al abrir, la iglesia no ve nada | sí | sí |
| Versículo, el que sigue, negro | sí | sí |
| Himno con música, y la letra que pasa sola | sí | sí |
| Un video MP4 | sí | sí |
| Dos pantallas | [NO VERIFICADO] | sí, la segunda es virtual |
| Sacar el cable y volver a ponerlo | [NO VERIFICADO] | sí: avisa, vuelve en negro y «Volver» muestra lo que estaba |
| Se cae lo que dibuja las páginas | vuelve con lo que estaba en vivo | vuelve con lo que estaba en vivo |
| Se cae el navegador entero | se abre de nuevo, en negro | no aplica |

## Rapidez

`versebeam --medir` en esas dos máquinas, con 5.000 canciones y 500 elementos en el programa. «La mitad» es lo de siempre; «95 de 100», casi lo peor.

| Qué | Meta | Windows, la mitad | 95 de 100 | Mac, la mitad | 95 de 100 |
|---|---|---|---|---|---|
| Abrir hasta poder escribir | < 1000 ms | 729 | 756 | **2154** | **4911** |
| Letra hasta ver los resultados | < 16 ms | 9,8 | **22,5** | **23** | **41** |
| Enter hasta verlo en el proyector | < 50 ms | 31,4 | 34,1 | 27 | **83** |
| ↓ hasta verlo | < 50 ms | 26,4 | 28,3 | 36 | **55** |
| Negro con un versículo | < 50 ms | 35,0 | 36,8 | 32 | **74** |
| Negro con un video | < 50 ms | 21,7 | 36,6 | 31 | 39 |
| Enter hasta que arranca un video (una vez) | < 50 ms | 36,6 | | **123** | |
| Fundidos en el proyector, por segundo | 60 | 64 | 64 | 60 | **54,4** |

En negrita, lo que **no llega a la meta**. De una corrida a otra cambia con la máquina que toca: abrir, la mitad de las veces, dio entre 496 y 816 ms en Windows y entre 2.154 y 3.946 en la Mac; el video, entre 34 y 64 ms en Windows. Una vez, en la Mac, un versículo tardó 710 ms en salir. Esa Mac es prestada y lenta: una ventana con una página vacía, sin Versebeam, tarda 1,8 s en verse (`empaque/vacia-mac.swift`). `--medir` dice ahora cada paso de la apertura. En un Chrome con el procesador frenado seis veces, un versículo sale en 57 ms y la búsqueda contesta en 47 ms. Falta medirlo en computadoras de iglesia, con placa de video.

## Los modelos en TLA+

[EJECUTADO] Ocho modelos de lo que más duele si el orden de las cosas se cruza, con unos 3,3 millones de situaciones miradas, y 31 fallas puestas a propósito que los modelos encuentran: [`docs/tla`](tla/LEEME.md).

## Un sábado de 90 minutos

[EJECUTADO] en Linux, con Chrome como panel y proyector: 90 minutos seguidos, 2783 acciones al azar (semilla 2026), 615 cambios en el proyector, ninguna falla. No es la app instalada ni Windows.

| | Minuto 5 | Minuto 90 |
|---|---|---|
| Memoria del panel | 8,3 MB | 9,3 MB |
| Memoria de la proyección | 3,0 MB | 3,4 MB |
| Memoria del programa (Rust) | 68 MB | 69 MB (entre 53 y 84) |
| Cambio en el proyector, p95 | 31 ms | 36 ms (entre 22 y 36) |

Una corrida anterior, con la versión de antes de los arreglos, marcó 56 fallas. Casi todas eran de la prueba, que tocaba botones que sí obedecen a un toque; tres eran ciertas: un toque en «Volver», en el celular, sacaba del negro. Se arreglaron las dos cosas y se corrió entera de nuevo.

Para repetirla: `node interfaz/pruebas/sabado.cjs 90 2026`.

## Lo que encontró quien la usó por primera vez

Un revisor que no había visto el trabajo usó la app con la guía como única ayuda. Se arregló todo lo que rompía la promesa o trababa, cada cosa con su prueba:

- **El botón «Negro» se convertía en «Volver».** Un toque de más, en el celular o en el panel, volvía a mostrar lo que se acababa de sacar. Ahora «Negro» nunca muestra nada, y volver desde el celular es manteniendo apretado.
- **El control remoto.** Dos toques pegados de su botón de negro cuentan como uno.
- **«Pegar citas» perdía himnos callado** («Himno inicial: 331», `h331`). Los reconoce, y lo que no entiende lo nombra.
- **La música no se podía parar** desde el celular ni con una tecla. Ahora sí: «Parar la música» y Ctrl Espacio.
- **Un archivo dañado** se descubría con la iglesia mirando. La fila dice «No abre» y se avisa al elegirlo.
- Avisos que seguían cuando ya no hacían falta, un programa guardado que se reemplazaba sin decirlo, y tres frases de la guía que no eran ciertas.

## Lo que encontró el pull request en Windows y Mac

Pasaron todas las pruebas de Rust en los dos sistemas. [EJECUTADO] En Windows el chequeo completo terminó en verde, y dejó armado el programa. Antes hubo que arreglar esto:

- **El `.exe` dejaba afuera una parte del runtime de C.** Lo hace Tauri por su cuenta. Ahora va entero adentro, como en la 0.5.0.
- **En Mac, tres pruebas miraban antes de tiempo** en una máquina cargada. Ahora esperan a que el programa conteste, no un tiempo fijo.
- **Enter podía quedar trabado.** Si un cuadro se cerraba y se abría otro antes de que el programa contestara, Enter dejaba de mandar. Tiene su prueba.
- **La lista de himnos daba un error al cerrarse**, sin efecto a la vista. Tiene su prueba.

Con `VERSEBEAM_FRENO=6 VERSEBEAM_LENTA=20 node interfaz/pruebas/todas.cjs` se corre todo como en una computadora lenta.

## Reina-Valera 1995

- **Versículos pegados.** [EJECUTADO] `app-iglesia`: pegar, proyectar, buscar y quitar, con textos inventados. [NO VERIFICADO] con lo que copia cada sitio de la Biblia hoy.

## Lo que no se hizo, y por qué

- **La Reina-Valera 1995 entera.** Hace falta un permiso de sus dueños: [cómo pedirlo](reina-valera-1995.md).
- **El Himnario Adventista entero.** La edición de 2009 tiene dueño: vienen 38 himnos que ya son libres (decisión [0014](adr/0014-ahora.md)). Las tonadas son las que dice el índice público de ese himnario; el 16, el 96 y el 394 traían otra y se rehicieron. [NO VERIFICADO] contra el himnario impreso.
- **El logo adventista.** Es una marca de la Iglesia: cada congregación autorizada carga el suyo.
- **YouTube.** Sus condiciones no permiten pasar los videos en público, tampoco con el reproductor oficial (decisión [0010](adr/0010-las-paginas-y-el-nucleo.md)). El material se baja de donde su dueño lo ofrece y se agrega como archivo.
- **La app de antes** (`crates/versebeam`) sigue en el repositorio y pasa sus pruebas, pero ya no va en el instalador. Conviene sacarla cuando la nueva haya pasado unos sábados.
- **Un PowerPoint en el programa.** Hay que guardarlo como PDF y agregar ese. La letra de un himno o una canción en PowerPoint sí se lee.

## Lo que falta probar en una iglesia

Nada de esto se puede hacer en la nube. Todo es **[NO VERIFICADO]**.

1. **Un proyector de verdad en Windows**, con el panel al 125 % o 150 %; sacar y volver a poner el cable en medio de un video.
2. **El sonido**, por HDMI y por la consola. «Probar sonido», en Ajustes, dice qué revisar. Y que alguien que conozca los himnos escuche el 16, el 96, el 159, el 316, el 374 y el 394.
3. **El himnario de la iglesia.** Elegir la carpeta y probar tres himnos, con letra y con música.
4. **El celular.** Encenderlo, aceptar el aviso del firewall de Windows (redes privadas), entrar con el PIN, mandar algo y apagar el wifi.
5. **El micrófono**, con «Escuchar».
6. **Canciones exportadas de verdad** de Holyrics, OpenLP y OpenSong. Se probó con archivos armados según su documentación.
7. **OBS**, con la dirección que da ☰, Celular.
8. **La rapidez** en la computadora de la iglesia: `versebeam --medir "C:\ruta\a\un video.mp4"`. Abre y cierra ventanas durante un minuto, así que no en medio de un culto. Deja la tabla en `medicion.txt`.
9. **Las plantillas**, leídas por alguien que arma cultos, y los nombres en francés, por alguien que lo hable.
