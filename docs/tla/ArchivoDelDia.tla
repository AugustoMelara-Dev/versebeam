--------------------------- MODULE ArchivoDelDia ---------------------------
(* En qué archivo se guarda solo el programa que ya se usó hoy.              *)
(* m = crates/versebeam-core/src/mesa.rs                                     *)
(* g = crates/versebeam-app/src/culto/guardar.rs                             *)
(*                                                                           *)
(* Garantiza, con cambios, programas nuevos, los de hoy abiertos otra vez y  *)
(* «Deshacer» y «Rehacer» en cualquier orden: el de la tarde no pisa al de la mañana, y  *)
(* uno que ya tenía archivo no se muda.                                      *)
(* NO mira: el disco que falla (GuardarDisco), ni qué dice cada programa.    *)
EXTENDS Naturals, Sequences
CONSTANTS
  Programas,   \* cuántos se llegan a abrir
  Cambios,     \* cuántos cambios al mismo
  \* TRUE es el código; FALSE vuelve a poner una falla.
  ConDuenio,   \* el nombre es de cada programa (g:seguir_al_programa)
  OtroEsOtro   \* una plantilla o vaciarlo es empezar otro (m:es_otro_programa)
VARIABLES
  cual,        \* Mesa::cual
  abiertos,    \* Mesa::programas
  historia,    \* Mesa::historia: cuál era antes de cada cambio
  deshecho,    \* Mesa::deshecho: cuál era antes de deshacer cada uno
  delDia,      \* Opciones::del_dia; 0: todavía no tiene
  deOtros,     \* Guardado::del_dia
  quedan,
  viene,       \* de qué culto es cada programa: el que se abre es el mismo culto
  disco        \* de qué culto es cada archivo; 0: no está
vars == <<cual, abiertos, historia, deshecho, delDia, deOtros, quedan, viene, disco>>
P == 0..Programas
A == 1..(Programas + 1)
Init ==
  /\ cual = 0 /\ abiertos = 0 /\ historia = <<>> /\ deshecho = <<>> /\ delDia = 0
  /\ deOtros = [p \in P |-> 0] /\ quedan = Cambios
  /\ viene = [p \in P |-> p + 1] /\ disco = [a \in A |-> 0]

\* g:seguir_al_programa
Seguir(c) ==
  /\ cual' = c
  /\ IF ConDuenio /\ c # cual
     THEN deOtros' = [deOtros EXCEPT ![cual] = delDia] /\ delDia' = deOtros[c]
     ELSE UNCHANGED <<delDia, deOtros>>
\* m:anotar_cambio. Un cambio nuevo olvida lo deshecho.
Anota == historia' = Append(historia, cual) /\ deshecho' = <<>>
\* m:cambiar_programa
Cambia ==
  /\ quedan > 0 /\ quedan' = quedan - 1 /\ Anota
  /\ UNCHANGED <<cual, abiertos, delDia, deOtros, viene, disco>>
\* m:poner_plantilla, y m:cambiar_programa cuando queda vacío
Empieza ==
  /\ abiertos < Programas /\ abiertos' = abiertos + 1 /\ Anota
  /\ IF OtroEsOtro THEN Seguir(abiertos + 1) /\ UNCHANGED viene
     \* Para la persona es otro culto, aunque la app crea que no.
     ELSE viene' = [viene EXCEPT ![cual] = abiertos + 2] /\ UNCHANGED <<cual, delDia, deOtros>>
  /\ UNCHANGED <<quedan, disco>>
\* culto/orden.rs, AbrirPrograma: uno de los de hoy
Abre(a) ==
  /\ abiertos < Programas /\ disco[a] # 0 /\ abiertos' = abiertos + 1
  /\ Anota /\ cual' = abiertos + 1
  /\ deOtros' = [deOtros EXCEPT ![cual] = delDia] /\ delDia' = a
  /\ viene' = [viene EXCEPT ![abiertos + 1] = disco[a]]
  /\ UNCHANGED <<quedan, disco>>
\* m:deshacer
Deshace ==
  /\ historia # <<>>
  /\ Seguir(historia[Len(historia)]) /\ historia' = SubSeq(historia, 1, Len(historia) - 1)
  /\ deshecho' = Append(deshecho, cual) /\ UNCHANGED <<abiertos, quedan, viene, disco>>
\* m:rehacer
Rehace ==
  /\ deshecho # <<>>
  /\ Seguir(deshecho[Len(deshecho)]) /\ deshecho' = SubSeq(deshecho, 1, Len(deshecho) - 1)
  /\ historia' = Append(historia, cual) /\ UNCHANGED <<abiertos, quedan, viene, disco>>
\* Se manda algo suyo: g:nombrar_el_de_hoy, y se escribe. El nombre libre no es
\* el de otro que todavía no llegó al disco (acá llega enseguida).
Libre == CHOOSE a \in A : disco[a] = 0 /\ \A b \in A : disco[b] = 0 => a <= b
Usa ==
  /\ delDia # 0 \/ \E a \in A : disco[a] = 0
  /\ LET a == IF delDia = 0 THEN Libre ELSE delDia IN
     delDia' = a /\ disco' = [disco EXCEPT ![a] = viene[cual]]
  /\ UNCHANGED <<cual, abiertos, historia, deshecho, deOtros, quedan, viene>>

Next == Cambia \/ Empieza \/ (\E a \in A : Abre(a)) \/ Deshace \/ Rehace \/ Usa
Spec == Init /\ [][Next]_vars

TipoBien == cual \in P /\ delDia \in {0} \cup A
\* Lo de un culto no lo pisa otro.
NadiePisaAOtro == [][\A a \in A : disco[a] # 0 => disco'[a] = disco[a]]_vars
\* Un culto está en un solo archivo.
UnoSolo == \A a, b \in A : (disco[a] # 0 /\ disco[a] = disco[b]) => a = b
=============================================================================
