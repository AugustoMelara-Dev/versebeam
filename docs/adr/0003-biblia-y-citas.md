# 3. La Biblia incluida y cómo se leen las citas

Estado: aceptada.

## Decisión

- Se incluye solo la Reina-Valera 1909, de dominio público, como texto plano (`Juan 3:16<TAB>texto`): el mismo formato que se puede importar. También se importa USFX con un lector propio.
- La fuente (open-bibles, USFX) juntaba o corría versículos en once capítulos. Se corrigieron contra Wikisource con operaciones explícitas en `examples/rv1909.rs`, sin tocar las palabras: 31.102 versículos. Ahí mismo se arreglan dos erratas de puntuación de la fuente, vistas contra otra copia pública: «Bucita,,» en Job 32:2 y el punto final de Job 16:11. Las versalitas de inicio de capítulo pasan a caja normal; la ortografía («á», «fué») queda.
- Citas: `jn316`, `juan 3 16`, `sal 23`, `1co 13:4-7`, `judas 5`. Un número suelto separado del libro es el capítulo. Si una forma pegada tiene dos lecturas válidas («sal23»), se muestran las dos y el operador elige: nunca se adivina.
- Al importar se rechazan con un error claro: versículos de más de 2.000 letras, letras que las fuentes de la app no tienen, nombres de versión enormes y caracteres invisibles que dan vuelta el texto.

## Cómo se prueba

Cada versículo de la Biblia se busca escrito de cuatro formas (`citas_en_cuatro_formas.rs`) y 100.000 textos al azar no pueden tumbar la app (`ninguna_entrada_tumba.rs`).
