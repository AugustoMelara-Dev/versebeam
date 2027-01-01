---------------------------- MODULE Encontrados ----------------------------
(* Tocar algo de la lista de encontrados mientras se escribe.                 *)
(* m = crates/versebeam-core/src/mesa.rs, b = mesa/buscador.rs                *)
(* p = interfaz/src/panel/buscador.tsx                                        *)
(*                                                                            *)
(* Garantiza, tarden lo que tarden las letras en llegar al programa y la      *)
(* lista en volver a la pantalla: queda listo lo que se tocó, o nada; nunca   *)
(* otra cosa. Y nada, solo si cambió lo que hay para encontrar o si esa lista *)
(* es de hace más letras que las que se recuerdan.                            *)
(* NO mira: la lista que cambia entre apretar y soltar el mouse; los dos      *)
(* clics (eso es Pantalla). Las órdenes y las vistas llegan en orden: es así  *)
(* en la app, que usa un solo canal para cada lado.                           *)
EXTENDS Integers, Sequences, TLC
CONSTANTS
  Letras, Toques,    \* cuántas se escriben, y cuántas veces se toca
  Recuerda,          \* b:MAX_ANTERIORES
  Borrados,          \* cuántas veces se borra una canción (o cambia la Biblia)
  \* TRUE es el código; FALSE vuelve a poner una falla.
  DiceLaLista,       \* p:tocado: con el lugar va el número de la lista
  OlvidaAlBorrar     \* b:releer: de las listas de antes ya no sale nada
Nada == <<>>
Lugares == {1, 2}
VARIABLES
  lista, hay,        \* m: el número de la de ahora, y lo que tiene
  anteriores,        \* m: [n, hay] de las últimas
  listo,             \* m
  ordenes, vistas,   \* los dos canales
  pantalla,          \* la lista que se ve: [n, hay]
  existe,            \* la canción todavía está
  \* Para comparar. No está en el código.
  tocada, letras, toques, borrados
vars == <<lista, hay, anteriores, listo, ordenes, vistas, pantalla, existe, tocada, letras, toques, borrados>>

\* Con cada letra, en cada lugar hay otra cosa. En las pares, la segunda es la canción.
Cancion == <<-1, -1>>
ListaDe(n, esta) == [k \in Lugares |-> IF k = 2 /\ n % 2 = 0 THEN IF esta THEN Cancion ELSE <<n, 3>> ELSE <<n, k>>]
Init ==
  /\ lista = 0 /\ hay = ListaDe(0, TRUE) /\ anteriores = <<>> /\ listo = Nada
  /\ ordenes = <<>> /\ vistas = <<>> /\ pantalla = [n |-> 0, hay |-> ListaDe(0, TRUE)]
  /\ existe = TRUE /\ tocada = Nada /\ letras = 0 /\ toques = 0 /\ borrados = 0

Escribir ==
  /\ letras < Letras /\ letras' = letras + 1
  /\ ordenes' = Append(ordenes, [que |-> "escribir", texto |-> letras + 1, n |-> 0, k |-> 0, era |-> Nada])
  /\ UNCHANGED <<lista, hay, anteriores, listo, vistas, pantalla, existe, tocada, toques, borrados>>
\* p:Hallado. `era` es lo que la persona ve ahí.
Tocar(k) ==
  /\ toques < Toques /\ toques' = toques + 1
  /\ ordenes' = Append(ordenes, [que |-> "tocar", texto |-> 0, n |-> pantalla.n, k |-> k, era |-> pantalla.hay[k]])
  /\ UNCHANGED <<lista, hay, anteriores, listo, vistas, pantalla, existe, tocada, letras, borrados>>
Dibujar ==
  /\ vistas # <<>> /\ pantalla' = Head(vistas) /\ vistas' = Tail(vistas)
  /\ UNCHANGED <<lista, hay, anteriores, listo, ordenes, existe, tocada, letras, toques, borrados>>

\* b:otra_lista
Otra(nueva) ==
  /\ lista' = lista + 1 /\ hay' = nueva
  /\ vistas' = Append(vistas, [n |-> lista + 1, hay |-> nueva])
ConLaDeAntes ==
  LET a == Append(anteriores, [n |-> lista, hay |-> hay])
  IN IF Len(a) > Recuerda THEN Tail(a) ELSE a
\* m:tocado
Tocado(o) ==
  IF ~DiceLaLista \/ o.n = lista THEN hay[o.k]
  ELSE LET ks == {i \in 1..Len(anteriores) : anteriores[i].n = o.n}
       IN IF ks = {} THEN Nada ELSE anteriores[CHOOSE i \in ks : TRUE].hay[o.k]
Atender ==
  /\ ordenes # <<>> /\ ordenes' = Tail(ordenes)
  /\ LET o == Head(ordenes) IN
     IF o.que = "escribir"
     THEN /\ Otra(ListaDe(o.texto, existe)) /\ anteriores' = ConLaDeAntes
          /\ listo' = Nada /\ tocada' = Nada
     ELSE /\ listo' = Tocado(o) /\ tocada' = o.era /\ UNCHANGED <<lista, hay, anteriores, vistas>>
  /\ UNCHANGED <<pantalla, existe, letras, toques, borrados>>
\* m:borrar_cancion y b:releer. Lo listo que se borró se suelta.
Borrar ==
  /\ borrados < Borrados /\ existe /\ existe' = FALSE /\ borrados' = borrados + 1
  /\ Otra([k \in Lugares |-> IF hay[k] = Cancion THEN <<0, 3>> ELSE hay[k]])
  /\ anteriores' = IF OlvidaAlBorrar THEN <<>> ELSE ConLaDeAntes
  /\ listo' = IF listo = Cancion THEN Nada ELSE listo
  /\ UNCHANGED <<ordenes, pantalla, tocada, letras, toques>>

Next == Escribir \/ (\E k \in Lugares : Tocar(k)) \/ Dibujar \/ Atender \/ Borrar
Spec == Init /\ [][Next]_vars /\ WF_vars(Atender) /\ WF_vars(Dibujar)

(* ---- Lo que se promete ---- *)
SaleLoQueSeTocoONada == listo \in {Nada, tocada}
\* Sin borrar nada y con las letras que se recuerdan, un toque no se pierde.
NingunToqueSePierde == (borrados = 0 /\ Letras <= Recuerda) => listo = tocada
LoBorradoNoVuelve == ~existe => listo # Cancion
SeVeLaUltima == []<>(vistas = <<>> /\ ordenes = <<>> /\ pantalla.n = lista)
=============================================================================
