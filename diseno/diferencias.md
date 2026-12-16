# Diferencias con `diseno/referencia-2.html`

Cada captura de la app (`crates/versebeam/tests/capturas/`, dibujada con iced_test y tiny-skia) se miró junto a su referencia de `refs/`, que sale de Chrome sin pantalla con `scripts/refs.ps1`. [EJECUTADO] el 15/12/2026.

Estado de cada diferencia: **arreglada** (se cambió la app), **explicada** (queda, con su razón) o **igual**. Ninguna queda pendiente.

## Proyección

| Vista | Referencia | App | Estado |
|---|---|---|---|
| Juan 3:16, oscuro, 1920×1080 | `proyeccion-oscuro-1920x1080-jn316.png` | `proyeccion-oscuro-1920x1080-jn316.png` | igual en grilla, colores, letra, márgenes, cita y columna |
| Juan 11:35, oscuro y claro | `proyeccion-*-1920x1080-jn1135.png` | íd. | igual |
| Apocalipsis 14:7, oscuro y claro | `proyeccion-*-1920x1080-ap147.png` | íd. | igual; los cortes de línea difieren (ver 2) |
| Juan 3:16 en 1366×768 y 1024×768 | `proyeccion-*-{1366x768,1024x768}-jn316.png` | íd. | igual |
| Negro | (la referencia no tiene vista de negro) | `proyeccion-negro.png` | negro puro, sin columna, como pide el encargo |
| Transición | (no tiene) | `transicion-75ms.png`, `transicion-190ms.png` | solo cambia el texto; la columna queda quieta |

1. **Columna en el lugar equivocado — arreglada.** El primer dibujo la ponía a la izquierda y sin recortar: `Frame::with_clip` de iced no movía ni recortaba con tiny-skia. Ahora cada arco es un círculo cuyos puntos se apoyan en el borde de la columna.
2. **Cortes de línea — explicada.** La referencia usa `text-wrap: balance` de Chrome. La app equilibra con su propio reparto (`equilibrar` en `maqueta.rs`). Las dos dejan las líneas parejas, pero no siempre cortan en la misma palabra (en 3:16, «á» queda arriba o abajo). Copiar el algoritmo de Chrome no vale la pena.
3. **Espaciado entre letras −0,012 em — explicada.** iced 0.14 no tiene espaciado entre letras. Las líneas quedan ≈1 % más anchas que en la referencia. La meta 3 mide con la fuente real y nada toca la séptima columna (653.142 casos, 0 fallas).
4. **Esquina de abajo a la derecha en `proyeccion-oscuro-1920x1080-ap147` de la referencia — explicada.** Ahí la referencia trae un rectángulo oscuro: es un error de dibujo de Chrome sin pantalla, no del diseño. La app dibuja la columna entera.

## Portada

| Vista | Referencia | App | Estado |
|---|---|---|---|
| Oscuro y claro, 1920×1080 y 1024×768 | `portada-*.png` | `portada-*.png` | igual: columna LUZ, nombre en Noto Serif abajo a la izquierda, ciudad en Inter tenue |

5. **Texto de ejemplo — explicada.** La referencia dice «Nombre de tu iglesia / Tu ciudad». La captura usa un ejemplo inventado («Iglesia de la Esperanza / San Pedro Sula»), para que se vea un nombre largo. La app no trae ningún nombre ni logo: los escribe cada iglesia.

## Panel

| Vista | Referencia | App | Estado |
|---|---|---|---|
| En vivo, 1366×768 | `panel-1366x768.png` | `panel-1366x768-en-vivo.png` | igual en estructura, tamaños y colores |
| Vacío, opciones, error, sin presentar, negro, portada, formulario, duplicadas | (no tiene) | `panel-1366x768-*.png` | diseñados con las mismas reglas |
| En vivo y los demás estados, 1920×1080 | (no tiene) | `panel-1920x1080-*.png` | igual, con miniaturas más grandes |

6. **La lista no bajaba hasta el versículo en las capturas — arreglada (ola 5, D41).** La referencia muestra los versículos 12 a 19. Antes, las capturas sin pantalla no movían la lista y empezaba en el 1. Ahora una operación lleva la lista al comienzo exacto de la fila, dos versículos antes de lo que está en Listo. Es la misma operación en la ventana real y en las capturas: `panel-1366x768-en-vivo.png` empieza en el 15, con el 16 en rojo y el 17 resaltado.
7. **Barra de abajo floja — arreglada.** El primer dibujo separaba «Letra − +» en botones sueltos. Ahora es «Letra Ctrl − +» como en la referencia, y el − y el + se pueden tocar igual.
8. **Miniaturas vacías como cajas en blanco — arreglada.** Ahora dicen «Nada listo», «Elegí una lectura» o «Apagada».
9. **Teclas apagadas con color pleno — arreglada.** Si el botón está apagado, su tecla también se ve apagada.
10. **Panel grande con huecos a 1920×1080 — arreglada.** La miniatura quedaba fija en 448 px. Ahora crece con la ventana: es 448×252 en 1366×768, como la referencia, y 725×408 en 1920×1080.
11. **Formulario de portada sin etiquetas — arreglada.** Con los campos llenos no se sabía cuál era cuál. Ahora cada campo tiene su etiqueta.
12. **Cursor en el buscador — explicada.** La referencia dibuja un cursor fijo después de «jn316». En la app parpadea, y en las capturas sin pantalla no se dibuja.

## Ícono

| Vista | Referencia | App | Estado |
|---|---|---|---|
| 512 px | `icono-512.png` | `assets/versebeam.ico` (256) | igual: siete arcos desde abajo al medio, esquinas redondeadas |

13. **16 px — explicada, como pide el encargo.** A 16 px seis arcos no se distinguen. Quedan tres (y el centro claro), con los colores 2, 4 y 6 de LUZ.
