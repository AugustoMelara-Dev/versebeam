# Diseño

Versebeam tiene dos superficies: lo que ve la iglesia y el panel del operador. La
primera manda; el panel es una herramienta oscura y quieta que no compite con ella.

## Proyección

- Fondo `#05090d` y letra `#f3f1ec` (fondo Lámina y Oscuro); en Claro, fondo
  blanco y letra `#12171c`.
- Versículo en Source Serif 4 Subhead; cita y nombre de la Biblia en Source Sans 3,
  la cita en seminegrita. Sin cursiva, sin mayúsculas sostenidas.
- Letra: 7,8 % del alto en el tamaño 0; cada paso de «Letra» multiplica por 1,12
  (de −3 a +3). Interlineado 1,3.
- Columna: margen de 6,2 % a la izquierda; 60 % del ancho con lámina y 78 % sin
  ella. El bloque se centra en alto.
- Lámina: grabado del siglo XIX en gris cálido, pegado a la derecha y fundido
  hacia la izquierda. Se arma al compilar (`cargo xtask laminas`); la app solo
  dibuja la imagen. La letra tiene 7:1 o más contra el punto más claro que queda
  detrás, en todos los versículos (prueba `laminas`). En 4:3 la letra no toca
  ninguna cara.
- Dentro del mismo capítulo la lámina no cambia: solo se funde el texto.
- Portada: nombre de la iglesia abajo a la izquierda, en serifa seminegrita, y la
  ciudad debajo. El logo va arriba del nombre, sin recolorear ni recortar.

## Panel

| Token | Valor | Uso |
|---|---|---|
| Fondo | `#17191b` | barra y monitor |
| Página | `#1e2123` | el capítulo |
| Línea | `#303437` | separadores de 1 px |
| Tinta | `#eceae6` | texto |
| Tenue | `#a3a8ab` | atajos, nombre de la Biblia |
| Elegido | `#34373b` | lo que sigue, en la página (gris neutro, sin azul) |
| En vivo | `#e8483f` | punto de «En vivo» y número del versículo al aire |
| Rojo | `#b8322a` | «Terminar» |
| Aviso | `#e5a93d` | problemas: sin proyector, pantallas duplicadas, cita que no existe |

- Source Sans 3 para todo el panel salvo el capítulo y los títulos, que usan la
  serifa de la proyección: el operador lee el versículo como lo va a ver la iglesia.
- Botones de 38 px de alto, radio 7, sin píldoras. Iconos Lucide de trazo 1,75.
- Tres zonas: la página del capítulo a la izquierda (todos los versículos enteros,
  clic elige, Shift+clic extiende), el monitor «En vivo» a la derecha con
  Anterior, Siguiente y Negro, y debajo «Sigue» con «Mandar». Si no hay nada que
  seguir, esa zona no está.
- Cada versículo aparece una vez por zona. Los estados se dicen con una palabra en
  la cabeza del monitor, no con cajas.
