---------------------------- MODULE LeerYElegir ----------------------------
(* Lo que se elige y tarda en leerse: la Biblia, la que va al lado, y otra    *)
(* cosa sola (el himnario; el fondo y la portada son iguales).                *)
(* o = crates/versebeam-app/src/culto/orden.rs                                *)
(* g = crates/versebeam-app/src/culto/guardar.rs                              *)
(*                                                                            *)
(* Garantiza, lleguen las lecturas en el orden que lleguen:                   *)
(* - al quedar quieto sale lo último que se eligió, también si fue «Quitar» o *)
(*   si se eligió mientras se leía lo de la última vez;                       *)
(* - si no se eligió nada, vuelve lo de la última vez, aunque ya haya algo en *)
(*   vivo, y eso no cambia el proyector;                                      *)
(* - en la app queda la copia de la última Biblia de archivo que se abrió, y  *)
(*   «Quitar» no la borra; nunca sale la misma de los dos lados.              *)
(* NO garantiza: que vuelvan dos Biblias de archivo (se guarda una copia, y   *)
(* la app lo avisa); que la copia ya esté en el disco (eso es GuardarDisco);  *)
(* que una lectura que no termina nunca se note. Simplifica «Quitar»: con dos *)
(* que no son la del programa, el código deja esa al lado, sin mostrarla.     *)
EXTENDS Integers, FiniteSets, TLC
CONSTANTS
  Elecciones,    \* cuántas cosas elige el operador
  \* TRUE es el código; FALSE vuelve a poner una falla.
  ConTurno,      \* gana lo último elegido, no lo que se leyó más tarde
  MiraTurno,     \* la de la última vez se pierde si se eligió, no si hay algo en vivo
  GuardaCopia,   \* «Quitar» no borra la copia
  SinRepetir     \* la que ya está de un lado no va también del otro
Base == "base"                       \* la del programa
DeArchivo == {"una", "otra"}         \* las que abre la iglesia
Biblias == DeArchivo \cup {Base}
No == "no"
VARIABLES
  primera, segunda,      \* Estado::biblia, Estado::segunda
  himnario,
  turno,                 \* Elecciones: un número por cosa
  leyendo,               \* Culto::leyendo
  viajan,                \* lecturas en otros hilos
  copia,                 \* Guardado::copia, o la del disco
  vivo, enVivo,          \* qué Biblia se ve en el proyector; la que mandó el operador
  \* Lo que se pidió, para comparar. No está en el código.
  quiere, abrio, n
vars == <<primera, segunda, himnario, turno, leyendo, viajan, copia, vivo, enVivo, quiere, abrio, n>>
Cosas == {"biblia", "segunda", "himnario"}
Antes == [segunda |-> "una", himnario |-> "viejo"]      \* lo de la última vez

Init ==
  /\ primera = Base /\ segunda = No /\ himnario = No
  /\ turno = [c \in Cosas |-> 0] /\ leyendo = TRUE /\ viajan = {}
  /\ copia = "una" /\ vivo = No /\ enVivo = No
  /\ quiere = [c \in Cosas |-> No] /\ abrio = "una" /\ n = 0

Vale(v) == ~ConTurno \/ turno[v.de] = v.turno
Pedir(de, que) ==
  /\ turno' = [turno EXCEPT ![de] = @ + 1]
  /\ viajan' = viajan \cup {[de |-> de, que |-> que, turno |-> turno[de] + 1]}
  /\ quiere' = [quiere EXCEPT ![de] = que] /\ n' = n + 1

\* o:usar_biblia y o:elegido. La copia se cambia al llegar.
ElegirBiblia == n < Elecciones /\ \E de \in {"biblia", "segunda"}, b \in Biblias :
  /\ (b = Base => ~leyendo) /\ Pedir(de, b)
  /\ abrio' = IF b \in DeArchivo THEN b ELSE abrio
  /\ UNCHANGED <<primera, segunda, himnario, leyendo, copia, vivo, enVivo>>
\* o:hacer, Accion::QuitarSegunda.
Quitar ==
  /\ n < Elecciones /\ ~leyendo /\ segunda # No /\ n' = n + 1
  /\ turno' = [turno EXCEPT !["segunda"] = @ + 1] /\ segunda' = No
  /\ quiere' = [quiere EXCEPT !["segunda"] = "quitar"]
  /\ copia' = IF GuardaCopia THEN copia ELSE No
  /\ UNCHANGED <<primera, himnario, leyendo, viajan, vivo, enVivo, abrio>>
ElegirHimnario == n < Elecciones /\ \E h \in {"nuevo", "otro"} :
  Pedir("himnario", h) /\ UNCHANGED <<primera, segunda, himnario, leyendo, copia, vivo, enVivo, abrio>>
\* o:hacer, Orden::QuitarHimnario.
QuitarHimnario ==
  /\ n < Elecciones /\ n' = n + 1 /\ himnario' = No
  /\ turno' = [turno EXCEPT !["himnario"] = @ + 1]
  /\ quiere' = [quiere EXCEPT !["himnario"] = "quitar"]
  /\ UNCHANGED <<primera, segunda, leyendo, viajan, copia, vivo, enVivo, abrio>>
Mandar ==
  /\ vivo = No /\ vivo' = primera /\ enVivo' = primera
  /\ UNCHANGED <<primera, segunda, himnario, turno, leyendo, viajan, copia, quiere, abrio, n>>

\* o:poner_biblia
Poner(b, alLado) ==
  IF SinRepetir /\ b = primera THEN UNCHANGED <<primera, segunda>>
  ELSE IF alLado THEN segunda' = b /\ UNCHANGED primera
  ELSE primera' = b /\ segunda' = IF SinRepetir /\ b = segunda THEN primera ELSE segunda
\* Una lectura que terminó.
Llega(v) ==
  /\ viajan' = viajan \ {v}
  /\ IF ~Vale(v) THEN UNCHANGED <<primera, segunda, himnario, copia>>
     ELSE IF v.de = "himnario" THEN himnario' = v.que /\ UNCHANGED <<primera, segunda, copia>>
     ELSE /\ Poner(v.que, v.de = "segunda") /\ UNCHANGED himnario
          /\ copia' = IF v.que \in DeArchivo THEN v.que ELSE copia
  /\ UNCHANGED <<turno, leyendo, vivo, enVivo, quiere, abrio, n>>
\* g:leido y g:segunda_guardada. El himnario se pide recién ahora.
Leido ==
  /\ leyendo /\ leyendo' = FALSE
  /\ LET elegida == turno["biblia"] > 0 \/ turno["segunda"] > 0
         tarde == IF MiraTurno THEN elegida ELSE segunda # No \/ vivo # No
     IN segunda' = IF tarde THEN segunda ELSE Antes.segunda
  /\ viajan' = IF ConTurno /\ turno["himnario"] > 0 THEN viajan
               ELSE viajan \cup {[de |-> "himnario", que |-> Antes.himnario, turno |-> 0]}
  /\ UNCHANGED <<primera, himnario, turno, copia, vivo, enVivo, quiere, abrio, n>>
Fin == ~leyendo /\ viajan = {} /\ UNCHANGED vars

Next == ElegirBiblia \/ Quitar \/ ElegirHimnario \/ QuitarHimnario \/ Mandar \/ Leido
        \/ (\E v \in viajan : Llega(v)) \/ Fin
Spec == Init /\ [][Next]_vars /\ WF_vars(Leido) /\ WF_vars(\E v \in viajan : Llega(v))

(* ---- Lo que se promete ---- *)
TipoBien == primera \in Biblias /\ segunda \in Biblias \cup {No} /\ copia \in DeArchivo \cup {No}
Quieto == ~leyendo /\ viajan = {}
\* El himnario que quedó es el último que se eligió.
GanaLoUltimo == Quieto => himnario = CASE quiere["himnario"] = No -> Antes.himnario
                                       [] quiere["himnario"] = "quitar" -> No
                                       [] OTHER -> quiere["himnario"]
\* La Biblia que se eligió está puesta, de un lado o del otro si se pidió para los dos.
SaleLaElegida == (Quieto /\ quiere["biblia"] # No) =>
  (primera = quiere["biblia"] \/ quiere["biblia"] = quiere["segunda"])
\* Sin elegir nada, vuelve la de la última vez, con o sin algo en vivo.
VuelveLaDeAntes == (Quieto /\ quiere["biblia"] = No /\ quiere["segunda"] = No) => segunda = Antes.segunda
\* La Biblia de la iglesia que se abrió última está para elegirla de nuevo.
QuedaLaCopia == copia # No
NuncaRepetida == primera # segunda
\* Ninguna lectura que llega toca el proyector.
NadaSaleSolo == vivo = enVivo
TerminaDeLeer == <>[](~leyendo) /\ []<>(viajan = {})
=============================================================================
