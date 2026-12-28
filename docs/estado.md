# Estado de Versebeam 1.0

Qué está hecho, qué falta y qué no se pudo comprobar. Se actualiza al cerrar cada etapa. Las decisiones están en [`docs/adr`](adr).

## Etapas

| Etapa | Qué | Estado |
|---|---|---|
| 0 | Tres propuestas del panel y esqueleto de Tauri | Hecha. **Falta que el dueño elija A, B o C** |
| 1 | Igualar la 0.5.0 en la interfaz nueva | Sin empezar |
| 2 | Programa del culto e himnario | Sin empezar |
| 3 | Video, audio, PDF y material de la semana | Sin empezar |
| 4 | Plataforma y celular | Sin empezar |
| 5 | Guía, prueba de 90 minutos e instalador | Sin empezar |

## Etapa 0

- Propuestas: `interfaz/src/propuestas`. Se arman con `pnpm propuestas` y se usan con teclado y mouse en Chrome. Capturas en [`docs/capturas/propuestas`](capturas/propuestas).
  - **A · Mesa**: programa, texto y proyector en tres columnas fijas.
  - **B · Dos pantallas**: lo listo a la izquierda, lo que ve la iglesia a la derecha y «Mandar» en el medio.
  - **C · Guion**: el sábado es una hoja que se despliega; el proyector va abajo.
- Un revisor que no vio el trabajo las usó como un voluntario apurado y encontró 12 clases de falla. Están corregidas y quedaron como prueba (`pnpm probar-propuestas`). Lo que enseñaron vale para la etapa 1, con cualquier diseño:
  - Esc y F8 solo ponen negro, aunque se repitan. Volver es otro gesto (Shift F8 o el botón).
  - Un segundo Enter apurado no manda lo que recién quedó listo.
  - El fondo elegido sale con lo próximo que se manda, no cambia lo que está en vivo.
  - Todo cambio del programa se deshace, paso por paso.
- Esqueleto: `crates/versebeam-app`. Abre el panel y la proyección, busca con el núcleo y manda con Enter.

### Lo que el esqueleto todavía no hace

- Mira las pantallas solo al abrir: conectar o sacar el proyector después no se nota.
- Con un solo monitor no presenta (la 0.5.0 sí, tapando el panel).
- Cambia sin fundido, y no guarda nada.
- No detecta pantallas duplicadas.
- Esc es el de la 0.5.0: apretado dos veces, vuelve a mostrar.
- El CI no arma las páginas ni revisa sus tipos: hace falta sumar Node y pnpm.

Todo eso es de la etapa 1.

### Sin verificar

Se probó en Linux, con dos monitores simulados. Falta en Windows:

1. Que `cargo run -p versebeam-app` abra el panel en la computadora y la proyección en el proyector, tapando la barra de tareas.
2. Lo mismo con el panel al 125 % o 150 % y el proyector al 100 %.
3. Cuánto tarda en abrir y en mandar.
