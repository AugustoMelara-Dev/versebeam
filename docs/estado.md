# Estado de Versebeam 1.0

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
| 5 | Guía, prueba de 90 minutos e instalador | Hecha en la nube. **Falta Windows de verdad** |

## Las doce casillas

| | Qué | Cómo está |
|---|---|---|
| 1 | Todo lo de la 0.5.0, sin perder datos | [EJECUTADO] `app-culto`, `app-ajustes` y `crates/versebeam-app/tests`. Lee los mismos archivos de `%APPDATA%\Versebeam` |
| 2 | Un buscador para todo | [EJECUTADO] Biblia, himnos, canciones, archivos y programa |
| 3 | Programa por secciones | [EJECUTADO] `app-programa`: ordenar, guardar, abrir, deshacer |
| 4 | Himnario | [EJECUTADO] 38 himnos adentro, con letra y música, en `app-ahora`; desde una carpeta, con himnos inventados. [NO VERIFICADO] con la carpeta de una iglesia |
| 5 | Video, audio, imágenes, PDF, cuenta y llamado | [EJECUTADO] `app-medios`, con WebM. [NO VERIFICADO] MP4 y sonido por HDMI |
| 6 | Material de la semana | [EJECUTADO] `app-semana`: propone y nunca agrega solo |
| 7 | Pantalla de plataforma | [EJECUTADO] `app-plataforma`, con tres monitores simulados |
| 8 | Celular por wifi | [EJECUTADO] `app-celular`, con un celular simulado y el wifi cortado. [NO VERIFICADO] un celular real |
| 9 | Personalizar por iglesia | [EJECUTADO] Logo, nombre, fondo, letra y secciones |
| 10 | Metas de rapidez | Medidas acá, abajo. [NO VERIFICADO] en Windows: `versebeam --medir` |
| 11 | Interfaz revisada pantalla por pantalla | [EJECUTADO] Capturas en [`capturas/app`](capturas/app); contraste de 7 a 1 en `app-contraste` |
| 12 | Pruebas en verde y lista para Windows | [EJECUTADO] `cargo xtask check`: `TODO EN VERDE`, en Linux. La lista para Windows está al final |

## Rapidez

El programa de verdad, en Linux, con dos monitores simulados y dibujando sin placa de video, 5.000 canciones y 500 elementos. Son números de esta máquina, no de una con Windows. La medición entera se repitió siete veces.

| Qué | Meta | Programa en Linux, 95 de 100 | La misma app en Chrome |
|---|---|---|---|
| Abrir hasta poder escribir | < 1 s | 880 ms casi siempre; **2 de 35 veces pasó de 1 s** (la peor, 1407) | no aplica |
| Letra hasta ver los resultados | < 16 ms | **17 a 20 ms: no llega** | 12 ms |
| Enter hasta verlo | < 50 ms | 40 ms | 28 ms |
| ↓ hasta verlo | < 50 ms | 36 ms | 38 ms |
| Negro con un versículo | < 50 ms | 27 ms | 33 ms |
| Negro con un video | < 50 ms | no se puede: el motor de Linux no abre estos videos ([WebKit 146351](https://bugs.webkit.org/show_bug.cgi?id=146351)) | 34 ms |
| Fundidos y listas largas | 60 por segundo | 62 o más | 60 |

La búsqueda sola tarda menos de 2 ms. Lo demás es el mensaje entre la página y Rust, y esperar el próximo cuadro de la pantalla. En Windows el motor es el de Chrome (WebView2), así que debería parecerse más a la última columna: hay que medirlo.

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

## Mac y Reina-Valera 1995

- **Mac.** [EJECUTADO] En una Mac de GitHub (M1, macOS, una pantalla) se arma el `.dmg`, se instala, abre, proyecta y pasa un video. [NO VERIFICADO] un proyector de verdad, dos pantallas y el micrófono.

  | Qué, en esa Mac virtual sin placa de video | La mitad | 95 de 100 |
  |---|---|---|
  | Abrir hasta poder escribir | 4239 ms | 4922 ms |
  | Enter hasta verlo | 29 ms | 52 ms |
  | Negro con un versículo | 31 ms | 39 ms |
  | Negro con un video | 32 ms | 36 ms |

  Abrir tarda mucho más que en las otras. Puede ser la máquina virtual: hay que medirlo en una de verdad.
- **Versículos pegados.** [EJECUTADO] `app-iglesia`: pegar, proyectar, buscar y quitar, con textos inventados. [NO VERIFICADO] con lo que copia cada sitio de la Biblia hoy.

## Lo que no se hizo, y por qué

- **La Reina-Valera 1995 entera.** Hace falta un permiso de sus dueños: [cómo pedirlo](reina-valera-1995.md).
- **El Himnario Adventista entero.** La edición de 2009 tiene dueño: vienen 38 himnos que ya son libres (decisión [0014](adr/0014-ahora.md)). Las tonadas son las que dice el índice público de ese himnario; el 16, el 96 y el 394 traían otra y se rehicieron. [NO VERIFICADO] contra el himnario impreso.
- **El logo adventista.** Es una marca de la Iglesia: cada congregación autorizada carga el suyo.

- **YouTube.** Sus condiciones no permiten pasar los videos en público, tampoco con el reproductor oficial (decisión [0010](adr/0010-las-paginas-y-el-nucleo.md)). El material se baja de donde su dueño lo ofrece y se agrega como archivo.
- **La app de antes** (`crates/versebeam`) sigue en el repositorio y pasa sus pruebas, pero ya no va en el instalador. Conviene sacarla cuando la nueva haya pasado unos sábados.
- **El sitio** (`web/`) nombra Mac y la 1995; las capturas siguen siendo las de la 0.5.0.

## Lo que hay que probar en Windows

Nada de esto se pudo hacer en la nube. Todo es **[NO VERIFICADO]**.

1. **Las pruebas en Windows y Mac.** Un pull request las corre solo, y deja el programa armado para bajar.
2. **El instalador.** Instalarlo sobre la 0.5.0: tienen que estar las canciones, la portada y los ajustes. Después, en una computadora donde nunca estuvo.
3. **El proyector.** La proyección tapa la barra de tareas; con el panel al 125 % o 150 % y el proyector al 100 % cubre la pantalla entera (la corrección está probada sin ventanas; `probar-windows.ps1` la prueba con una sola pantalla); sacar y volver a poner el cable en medio de un video.
4. **Un video MP4 de verdad.** Se ve fluido, suena por donde tiene que sonar, y F8 lo calla en el acto.
5. **El himnario de la iglesia.** Elegir la carpeta y probar tres himnos, con letra y con música.
6. **El celular.** Encenderlo, aceptar el aviso del firewall de Windows (redes privadas), entrar con el PIN, mandar algo y apagar el wifi.
7. **El micrófono**, con «Escuchar».
8. **La rapidez.** `versebeam --medir "C:\ruta\a\un video.mp4"`. Abre y cierra ventanas durante un minuto, así que no en medio de un culto. Deja la tabla en `medicion.txt`.
