# Diseño

Versebeam tiene dos superficies: lo que ve la iglesia y el panel del operador. La
primera manda; el panel es una herramienta oscura y quieta que no compite con ella.

## Proyección

- Fondo `#05090d` y letra `#f3f1ec` (fondo Lámina y Oscuro); en Claro, fondo
  blanco y letra `#12171c`.
- Versículo en Source Serif 4 Subhead; cita y nombre de la Biblia en Source Sans 3,
  la cita en seminegrita. Sin cursiva, sin mayúsculas sostenidas.
- Cada iglesia elige la letra: la serifa de arriba o Source Sans 3 seminegrita, a la
  izquierda o al centro. Son esas dos y no una lista de fuentes: las dos están
  medidas en los 31.102 versículos, y así ninguna combinación queda mal.
- Una canción se reparte como la escribieron: cada estrofa es una pantalla y cada
  renglón, un renglón. Va sin lámina; el título y el autor, chicos, donde va la cita.
- Letra: 7,8 % del alto en el tamaño 0; cada paso de «Letra» multiplica por 1,12
  (de −3 a +3). Interlineado 1,3.
- Columna: margen de 6,2 % a la izquierda; 60 % del ancho con lámina y 78 % sin
  ella. El bloque se centra en alto.
- Los fondos lisos llevan luz arriba a la derecha (`color::degradado`): los dos
  extremos dan 7:1. Una foto se apaga hacia la izquierda, como los grabados.
- Fondo propio: un color se corrige lo mínimo y una imagen se oscurece píxel por
  píxel hasta dar 7:1 con la letra (`versebeam_core::color`).
- Lámina: grabado del siglo XIX en gris cálido, pegado a la derecha y fundido
  hacia la izquierda. Se arma al compilar (`cargo xtask laminas`); la app solo
  dibuja la imagen. La letra tiene 7:1 o más contra el punto más claro que queda
  detrás, en todos los versículos (prueba `laminas`). En 4:3 la letra no toca
  ninguna cara.
- Resaltador: franja de 1,24 veces la letra, que no pisa el renglón de al lado;
  amarillo suave en los fondos oscuros y `#ffc107` en los claros.
- Más grande que 2560×1600, el cambio va directo: dibujar un cuadro en 4K tarda
  más de la mitad del fundido.
- Dentro del mismo capítulo la lámina no cambia: solo se funde el texto.
- Portada: nombre de la iglesia abajo a la izquierda, en serifa seminegrita, y la
  ciudad debajo. El logo va arriba del nombre, sin recolorear; solo se le
  quita el margen vacío. Lleva una placa detrás si parte de él se confunde con el
  fondo.

## Panel

Los valores están en `interfaz/src/estilo.css` y son los de `web/index.html`; las
piezas, en `interfaz/src/components/ui`. `componentes.html` las muestra todas
juntas, con cada estado (`pnpm dev`).

- Fondo `#0b0b0d`, cajas `#121215` y `#18181b`, líneas `#27272a`. Los grises son los
  zinc del ícono: el panel y el ícono son de la misma familia.
- El color dice una sola cosa: blanco, la acción; celeste, el foco y lo elegido;
  verde, listo; rojo, en vivo; ámbar, un problema. Siempre va también la palabra.
- Todo lo que se lee tiene 7 a 1 (prueba `app-contraste`). Sobre una caja clara el
  gris sube, y la palabra «En vivo» usa un rojo más claro que su raya. Lo apagado
  no cuenta: que se vea menos es el mensaje.
- Source Sans 3 para el panel; la serifa de la proyección para el texto bíblico, las
  letras y los títulos: el operador lee el versículo como lo va a ver la iglesia.
  Mono para lo que se teclea.
- Tres columnas fijas: el programa, lo que se está mirando y el proyector. Arriba
  del proyector, lo que ve la iglesia; abajo, lo que está listo y «Mandar al
  proyector», la única acción blanca. Nada se corre de lugar cuando cambia el estado.
- Un botón de solo ícono dice qué hace al pasar el mouse. F1 abre todas las teclas.
- Iconos Lucide de trazo 1,75. Sin sombras, brillos ni degradados.
- Transiciones de hasta 150 ms, solo de opacidad o de lugar. Negro es inmediato.
- Todo entra en 1366×768. En una ventana más baja se corre cada columna, no la página.
- En el celular, mandar es mantener apretado: el bolsillo no aprieta tan parejo.

La app de antes (`crates/versebeam`) sigue sus propias reglas, escritas en el módulo
`p` de `src/vista.rs`.

## Ícono y marca

- Un proyector hecho de cuadritos: el cuerpo `#d4d4d8` a la izquierda, los haces
  `#52525b` abriéndose a la derecha y tres cuadritos de luz `#1ec8f0` en el medio,
  sobre un cuadrado `#0b0b0d` de borde `#27272a` y radio 28 en 128.
- Cuadritos de 5 en una grilla de 6, desde (19, 25). Hasta 24 px cada cuadrito es
  un píxel entero, para que se lea nítido en la barra de tareas.
- El logotipo es el ícono seguido de «versebeam» en letras de cuadritos
  (`docs/lockup.svg`; `docs/lockup-claro.svg` para fondos claros).
- El celeste es de la marca. En el panel marca solo el foco, lo elegido en un
  campo y las casillas: lo que está en vivo sigue en rojo, como en cualquier
  consola de transmisión.
- La guía de la primera vez lleva el ícono arriba. A la izquierda se elige y a la
  derecha se ve, siempre, lo que vería la iglesia.
- El instalador muestra el logotipo (`crates/versebeam/assets/instalador.png`,
  sacado de `docs/lockup.svg`) con la barra de progreso en celeste.
