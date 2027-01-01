------------------------------- MODULE Abrir -------------------------------
(* La ventana de la proyección se crea cuando el panel ya se ve, y mientras   *)
(* tanto el operador ya puede mandar y el cable se puede mover.               *)
(* a = crates/versebeam-app/src/casa.rs, c = culto.rs                         *)
(*                                                                            *)
(* Garantiza: pase lo que pase mientras se crea, la ventana termina donde va  *)
(* y mostrando lo que está en vivo, sin que nadie toque nada más.             *)
(* NO mira: que la ventana no se pueda crear (a:no_se_abrio), ni que se caiga *)
(* después (a:se_cayo).                                                       *)
EXTENDS Integers, Sequences, TLC
CONSTANTS
  Cables, Mandados,  \* cuántas veces cambia la pantalla, y cuántas se manda
  \* TRUE es el código; FALSE vuelve a poner una falla.
  UbicaAlCrear,      \* a:abrir_proyeccion termina en a:ubicar
  TodoAlConectar     \* c:conectar olvida lo que esa página ya recibió
Ninguna == 0   \* sin proyector: escondida
Pantallas == {Ninguna, 1, 2}
VARIABLES
  lugar,             \* a:Ventanas.proyeccion, el candado
  ventana,           \* "no", "creada"
  esta,              \* en qué pantalla está
  principal,         \* lo que espera al hilo principal
  vivo, enviado,     \* c: lo que está en vivo, y lo último que se mandó a esa página
  camino,            \* avisos en camino a la página
  pagina, muestra,   \* la página ya escucha, y lo que se ve
  avisada,           \* la página pidió lo suyo y todavía no se atendió
  cables, mandados
vars == <<lugar, ventana, esta, principal, vivo, enviado, camino, pagina, muestra, avisada, cables, mandados>>

Init ==
  /\ lugar = Ninguna /\ ventana = "no" /\ esta = Ninguna /\ principal = <<>>
  /\ vivo = 0 /\ enviado = 0 /\ camino = <<>> /\ pagina = FALSE /\ muestra = 0
  /\ avisada = FALSE /\ cables = 0 /\ mandados = 0

\* a:proyectar
Cable(p) ==
  /\ cables < Cables /\ p # lugar /\ cables' = cables + 1
  /\ lugar' = p /\ principal' = Append(principal, p)
  /\ UNCHANGED <<ventana, esta, vivo, enviado, camino, pagina, muestra, avisada, mandados>>
\* Lo que se manda a una página que no escucha se pierde.
Mandar ==
  /\ mandados < Mandados /\ mandados' = mandados + 1
  /\ vivo' = vivo + 1 /\ enviado' = vivo + 1
  /\ camino' = IF pagina THEN Append(camino, vivo + 1) ELSE camino
  /\ UNCHANGED <<lugar, ventana, esta, principal, pagina, muestra, avisada, cables>>
Crear ==
  /\ ventana = "no" /\ ventana' = "creada"
  /\ principal' = IF UbicaAlCrear THEN Append(principal, lugar) ELSE principal
  /\ UNCHANGED <<lugar, esta, vivo, enviado, camino, pagina, muestra, avisada, cables, mandados>>
\* a:ubicar, en el hilo principal: lee el lugar al moverla. Sin ventana no hace nada.
Ubicar ==
  /\ principal # <<>> /\ principal' = Tail(principal)
  /\ esta' = IF ventana = "no" THEN esta ELSE lugar
  /\ UNCHANGED <<lugar, ventana, vivo, enviado, camino, pagina, muestra, avisada, cables, mandados>>
\* La página primero escucha y después avisa.
Cargar ==
  /\ ventana = "creada" /\ ~pagina /\ pagina' = TRUE /\ avisada' = TRUE
  /\ UNCHANGED <<lugar, ventana, esta, principal, vivo, enviado, camino, muestra, cables, mandados>>
Conectar ==
  /\ avisada /\ avisada' = FALSE
  /\ camino' = IF TodoAlConectar \/ enviado # vivo THEN Append(camino, vivo) ELSE camino
  /\ enviado' = vivo
  /\ UNCHANGED <<lugar, ventana, esta, principal, vivo, pagina, muestra, cables, mandados>>
Dibujar ==
  /\ camino # <<>> /\ muestra' = Head(camino) /\ camino' = Tail(camino)
  /\ UNCHANGED <<lugar, ventana, esta, principal, vivo, enviado, pagina, avisada, cables, mandados>>

Next == (\E p \in Pantallas : Cable(p)) \/ Mandar \/ Crear \/ Ubicar \/ Cargar \/ Conectar \/ Dibujar
Spec == Init /\ [][Next]_vars /\ WF_vars(Crear) /\ WF_vars(Ubicar) /\ WF_vars(Cargar) /\ WF_vars(Conectar) /\ WF_vars(Dibujar)

(* ---- Lo que se promete ---- *)
Quieto == ventana = "creada" /\ principal = <<>> /\ pagina /\ ~avisada /\ camino = <<>>
TerminaDondeVa == Quieto => esta = lugar
MuestraLoQueEstaEnVivo == Quieto => muestra = vivo
\* Nunca se ve algo que no se mandó, ni se vuelve a uno anterior.
NuncaOtraCosa == muestra <= vivo
LlegaAlFinal == <>[]Quieto
=============================================================================
