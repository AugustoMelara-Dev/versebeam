---------------------------- MODULE GuardarDisco ----------------------------
(* Cómo se guardan solos las canciones y el programa.                         *)
(* g = crates/versebeam-app/src/culto/guardar.rs                              *)
(* a = crates/versebeam-sistema/src/archivos.rs                               *)
(*                                                                            *)
(* Garantiza, con pocos cambios y una falla del disco, en cualquier orden:    *)
(* - tras un corte de luz cada archivo está entero, y lo anotado no retrocede;*)
(* - lo preparado antes de abrir no se pisa, tampoco si se toca algo mientras *)
(*   se lee, ni si no se pudo leer;                                           *)
(* - la X no pierde nada sin decirlo, ni avisa de más;                        *)
(* - un archivo trabado no frena al otro, se ve mientras falte, y se escribe  *)
(*   solo cuando se destraba.                                                 *)
(* NO garantiza: que el cambio de nombre quede firme en el acto (un corte     *)
(* puede dejar la versión anterior, entera); lo que se deshace mientras se    *)
(* escribe y se cierra enseguida; que el aviso «sin guardar» se vaya en el    *)
(* acto (si el hilo escribió y la X falló con lo mismo, dura hasta el próximo *)
(* intento); preferencias, Biblias, portada e importar, que no están acá.     *)
EXTENDS Integers, FiniteSets, TLC
CONSTANTS
  Cambios,      \* cuántos cambios hace el operador
  Fallas,       \* cuántas veces falla el disco
  \* TRUE es el código; FALSE vuelve a poner una falla.
  Suma,         \* lo leído se suma a lo que ya se tocó
  ConCandado,   \* el hilo y la X escriben uno por vez
  ConNumero,    \* lo más viejo que lo último escrito no se escribe
  CadaUno,      \* un archivo que falla no corta a los demás
  Reintenta     \* lo que falló se prueba de nuevo solo
Archivos == <<"canciones", "programa">>
F == {"canciones", "programa"}
Nada == [c |-> {}, n |-> -1]
Vacia == [f \in F |-> Nada]
Viernes == 0                     \* lo que ya estaba en el disco al abrir
Roto == {-1}                     \* a medio escribir
Inodos == 1..5
VARIABLES
  leido, ilegible,   \* se terminó de leer; qué no se pudo leer
  mem, cuenta,       \* lo del panel; Mesa::cambios
  guardado,          \* Guardado: hasta qué cambio está escrito, -1 no se escribe
  nombre, nuevo,     \* a qué inodo apunta cada archivo y su ".nuevo" (0: no está)
  ino,               \* contenido de cada inodo, y si está firme en el disco
  hilo, cierre,      \* los dos que escriben
  enCurso, fallo, escrituras, anotada,      \* Guardado
  candado, ultima,                          \* Guardado::ultima
  insistio, alLeer,                         \* Guardado::insistio, cierra_al_leer
  avisoCierre, forzo,                       \* se dijo «falta guardar»; cerró igual
  vida, quedan, fallas
culto == <<leido, ilegible, mem, cuenta, guardado, enCurso, fallo, escrituras, anotada,
           insistio, alLeer, avisoCierre, forzo, vida, quedan>>
disco_ == <<nombre, nuevo, ino>>
vars == <<culto, disco_, hilo, cierre, candado, ultima, fallas>>
Quieto == [paso |-> "no", n |-> 0, i |-> 0, x |-> Vacia, fd |-> 0, bien |-> {}, mal |-> {}, sobra |-> FALSE]
disco(f) == IF nombre[f] = 0 THEN {} ELSE ino[nombre[f]].c

Init ==
  /\ leido = FALSE /\ ilegible = {}
  /\ mem = [f \in F |-> {}] /\ cuenta = [f \in F |-> 0] /\ guardado = [f \in F |-> -1]
  /\ nombre = [f \in F |-> IF f = "canciones" THEN 1 ELSE 2] /\ nuevo = [f \in F |-> 0]
  /\ ino = [k \in Inodos |-> [c |-> IF k < 3 THEN {Viernes} ELSE {}, firme |-> TRUE]]
  /\ hilo = Quieto /\ cierre = Quieto /\ candado = "libre" /\ ultima = 0
  /\ enCurso = FALSE /\ fallo = Vacia /\ escrituras = 0 /\ anotada = 0
  /\ insistio = FALSE /\ alLeer = FALSE /\ avisoCierre = FALSE /\ forzo = FALSE
  /\ vida = "abierta" /\ quedan = Cambios /\ fallas = Fallas

(* ---- El hilo del culto ---- *)
\* g:leido. Si se tocó la X antes, al terminar se cierra.
Leer(mal) ==
  /\ vida = "abierta" /\ ~leido /\ leido' = TRUE /\ ilegible' = mal
  /\ mem' = [f \in F |-> IF f \in mal \/ (~Suma /\ cuenta[f] > 0) THEN mem[f] ELSE mem[f] \cup disco(f)]
  /\ guardado' = [f \in F |-> IF f \in mal THEN -1 ELSE IF Suma THEN 0 ELSE cuenta[f]]
  /\ vida' = IF alLeer THEN "cierra" ELSE vida
  /\ alLeer' = FALSE /\ insistio' = FALSE
  /\ UNCHANGED <<cuenta, enCurso, fallo, escrituras, anotada, avisoCierre, forzo, quedan,
                 disco_, hilo, cierre, candado, ultima, fallas>>

\* Una canción o algo del programa, también mientras se lee.
\* g:sigue_trabajando: ya no quiere cerrar.
Cambiar(f) ==
  /\ vida = "abierta" /\ quedan > 0 /\ quedan' = quedan - 1
  /\ mem' = [mem EXCEPT ![f] = @ \cup {Cambios - quedan + 1}]
  /\ cuenta' = [cuenta EXCEPT ![f] = @ + 1]
  /\ insistio' = FALSE /\ alLeer' = FALSE
  /\ UNCHANGED <<leido, ilegible, guardado, enCurso, fallo, escrituras, anotada, avisoCierre,
                 forzo, vida, disco_, hilo, cierre, candado, ultima, fallas>>

\* g:pendiente
Pendiente == [f \in F |->
  IF guardado[f] # -1 /\ guardado[f] # cuenta[f] THEN [c |-> mem[f], n |-> cuenta[f]] ELSE Nada]
Nueva == [Quieto EXCEPT !.paso = "esperar", !.n = escrituras + 1, !.i = 1, !.x = Pendiente]
\* g:guardar. Lo mismo que ya falló espera unos segundos: acá, cualquier rato.
Lanzar ==
  /\ vida = "abierta" /\ ~enCurso /\ Pendiente # Vacia /\ (Pendiente = fallo => Reintenta)
  /\ enCurso' = TRUE /\ hilo' = Nueva /\ escrituras' = escrituras + 1
  /\ UNCHANGED <<leido, ilegible, mem, cuenta, guardado, fallo, anotada, insistio, alLeer,
                 avisoCierre, forzo, vida, quedan, disco_, cierre, candado, ultima, fallas>>

\* g:anotar_escrita. De una más vieja que la última anotada, nada.
Anotar(w) ==
  IF w.n < anotada THEN UNCHANGED <<guardado, fallo, anotada>>
  ELSE /\ anotada' = w.n
       /\ guardado' = [f \in F |-> IF f \in w.bien THEN w.x[f].n ELSE guardado[f]]
       /\ fallo' = IF w.mal = {} THEN Vacia ELSE [f \in F |-> IF f \in w.bien THEN Nada ELSE w.x[f]]
Volvio ==
  /\ vida = "abierta" /\ hilo.paso = "listo" /\ enCurso' = FALSE /\ Anotar(hilo) /\ hilo' = Quieto
  /\ UNCHANGED <<leido, ilegible, mem, cuenta, escrituras, insistio, alLeer, avisoCierre, forzo,
                 vida, quedan, disco_, cierre, candado, ultima, fallas>>

\* La X: culto/orden.rs:de_la_mesa. Sin terminar de leer, espera; otra vez, cierra.
Equis ==
  /\ vida = "abierta"
  /\ IF leido THEN vida' = "cierra" /\ UNCHANGED <<insistio, alLeer, forzo>>
     ELSE IF insistio THEN vida' = "saliendo" /\ forzo' = TRUE /\ UNCHANGED <<insistio, alLeer>>
     ELSE insistio' = TRUE /\ alLeer' = TRUE /\ UNCHANGED <<vida, forzo>>
  /\ UNCHANGED <<leido, ilegible, mem, cuenta, guardado, enCurso, fallo, escrituras, anotada,
                 avisoCierre, quedan, disco_, hilo, cierre, candado, ultima, fallas>>
\* g:se_puede_cerrar y g:guardar_ya: escribe en el hilo del culto, que espera.
Cerrar ==
  /\ vida = "cierra"
  /\ IF Pendiente = Vacia THEN vida' = "saliendo" /\ UNCHANGED <<cierre, escrituras>>
     ELSE vida' = "cerrando" /\ cierre' = Nueva /\ escrituras' = escrituras + 1
  /\ UNCHANGED <<leido, ilegible, mem, cuenta, guardado, enCurso, fallo, anotada, insistio, alLeer,
                 avisoCierre, forzo, quedan, disco_, hilo, candado, ultima, fallas>>
FinCierre ==
  /\ vida = "cerrando" /\ cierre.paso = "listo" /\ Anotar(cierre) /\ cierre' = Quieto
  /\ IF cierre.mal = {} THEN vida' = "saliendo" /\ UNCHANGED <<insistio, avisoCierre, forzo>>
     ELSE IF insistio THEN vida' = "saliendo" /\ forzo' = TRUE /\ UNCHANGED <<insistio, avisoCierre>>
     ELSE vida' = "abierta" /\ insistio' = TRUE /\ avisoCierre' = TRUE /\ UNCHANGED forzo
  /\ UNCHANGED <<leido, ilegible, mem, cuenta, enCurso, escrituras, alLeer, quedan,
                 disco_, hilo, candado, ultima, fallas>>
\* Hasta acá el otro hilo todavía corre.
Salir ==
  /\ vida = "saliendo" /\ vida' = "cerrada" /\ hilo' = Quieto
  /\ UNCHANGED <<leido, ilegible, mem, cuenta, guardado, enCurso, fallo, escrituras, anotada,
                 insistio, alLeer, avisoCierre, forzo, quedan, disco_, cierre, candado, ultima, fallas>>

(* ---- Escribir: g:en_su_turno, g:escribir y a:escribir ---- *)
Libre == CHOOSE k \in Inodos : /\ \A f \in F : nombre[f] # k /\ nuevo[f] # k
                               /\ hilo.fd # k /\ cierre.fd # k
Quien(q) == IF q = "hilo" THEN hilo ELSE cierre
Poner(q, w) == IF q = "hilo" THEN hilo' = w /\ UNCHANGED cierre ELSE cierre' = w /\ UNCHANGED hilo
Corre(q) == IF q = "hilo" THEN vida \in {"abierta", "cierra", "cerrando", "saliendo"} ELSE vida = "cerrando"
Entrar(q) == LET w == Quien(q) IN
  /\ Corre(q) /\ w.paso = "esperar" /\ (ConCandado => candado = "libre")
  /\ IF ConNumero /\ w.n < ultima
       THEN Poner(q, [w EXCEPT !.paso = "listo", !.sobra = TRUE]) /\ UNCHANGED <<candado, ultima>>
       ELSE Poner(q, [w EXCEPT !.paso = "crear"]) /\ candado' = q /\ ultima' = w.n
  /\ UNCHANGED <<culto, disco_, fallas>>
Sigue(w) == [w EXCEPT !.i = @ + 1, !.fd = 0, !.paso = "crear"]
Saltar(q) == LET w == Quien(q) IN      \* ese archivo no cambió, o ya están todos
  /\ Corre(q) /\ w.paso = "crear"
  /\ \/ w.i > 2 /\ Poner(q, [w EXCEPT !.paso = "listo"]) /\ candado' = "libre"
     \/ w.i <= 2 /\ w.x[Archivos[w.i]] = Nada /\ Poner(q, Sigue(w)) /\ UNCHANGED candado
  /\ UNCHANGED <<culto, disco_, ultima, fallas>>
\* File::create vacía el ".nuevo" si ya está.
Crear(q) == LET w == Quien(q) IN
  /\ Corre(q) /\ w.paso = "crear" /\ w.i <= 2 /\ w.x[Archivos[w.i]] # Nada
  /\ LET f == Archivos[w.i] k == IF nuevo[f] # 0 THEN nuevo[f] ELSE Libre IN
     /\ ino' = [ino EXCEPT ![k] = [c |-> Roto, firme |-> FALSE]]
     /\ nuevo' = [nuevo EXCEPT ![f] = k]
     /\ Poner(q, [w EXCEPT !.fd = k, !.paso = "escribir"])
  /\ UNCHANGED <<culto, nombre, candado, ultima, fallas>>
Escribir(q) == LET w == Quien(q) IN
  /\ Corre(q) /\ w.paso = "escribir"
  /\ ino' = [ino EXCEPT ![w.fd] = [c |-> w.x[Archivos[w.i]].c, firme |-> FALSE]]
  /\ Poner(q, [w EXCEPT !.paso = "sync"])
  /\ UNCHANGED <<culto, nombre, nuevo, candado, ultima, fallas>>
Sync(q) == LET w == Quien(q) IN
  /\ Corre(q) /\ w.paso = "sync"
  /\ ino' = [ino EXCEPT ![w.fd].firme = TRUE]
  /\ Poner(q, [w EXCEPT !.paso = "renombrar"])
  /\ UNCHANGED <<culto, nombre, nuevo, candado, ultima, fallas>>
\* No se pudo: se borra el ".nuevo" y se sigue con el otro archivo.
Mal(q, w, f) ==
  IF CadaUno THEN Poner(q, Sigue([w EXCEPT !.mal = @ \cup {f}])) /\ UNCHANGED candado
  ELSE Poner(q, [w EXCEPT !.mal = @ \cup {f}, !.paso = "listo", !.fd = 0]) /\ candado' = "libre"
\* Sin candado, el ".nuevo" se lo pudo llevar el otro.
Renombrar(q) == LET w == Quien(q) IN
  /\ Corre(q) /\ w.paso = "renombrar"
  /\ LET f == Archivos[w.i] IN
     IF nuevo[f] = 0 THEN Mal(q, w, f) /\ UNCHANGED <<nombre, nuevo>>
     ELSE /\ nombre' = [nombre EXCEPT ![f] = nuevo[f]] /\ nuevo' = [nuevo EXCEPT ![f] = 0]
          /\ Poner(q, Sigue([w EXCEPT !.bien = @ \cup {f}])) /\ UNCHANGED candado
  /\ UNCHANGED <<culto, ino, ultima, fallas>>
\* Sin lugar, sin permiso, o lo tiene abierto otro programa.
Falla(q) == LET w == Quien(q) IN
  /\ Corre(q) /\ fallas > 0 /\ w.paso \in {"escribir", "sync", "renombrar"} /\ fallas' = fallas - 1
  /\ LET f == Archivos[w.i] IN nuevo' = [nuevo EXCEPT ![f] = 0] /\ Mal(q, w, f)
  /\ UNCHANGED <<culto, nombre, ino, ultima>>

\* Se corta la luz: de lo que no estaba firme no queda nada entero.
Corte ==
  /\ vida \notin {"cerrada", "corte"} /\ vida' = "corte"
  /\ ino' = [k \in Inodos |-> IF ino[k].firme THEN ino[k] ELSE [c |-> Roto, firme |-> TRUE]]
  /\ hilo' = Quieto /\ cierre' = Quieto
  /\ UNCHANGED <<leido, ilegible, mem, cuenta, guardado, enCurso, fallo, escrituras, anotada,
                 insistio, alLeer, avisoCierre, forzo, quedan, nombre, nuevo, candado, ultima, fallas>>
Fin == vida \in {"cerrada", "corte"} /\ UNCHANGED vars

SeLee == \E mal \in SUBSET F : Leer(mal)
UnCambio == \E f \in F : Cambiar(f)
Paso(q) == Entrar(q) \/ Saltar(q) \/ Crear(q) \/ Escribir(q) \/ Sync(q) \/ Renombrar(q) \/ Falla(q)
Next == SeLee \/ UnCambio \/ Lanzar \/ Volvio \/ Equis \/ Cerrar \/ FinCierre \/ Salir
        \/ Paso("hilo") \/ Paso("cierre") \/ Corte \/ Fin
Spec == Init /\ [][Next]_vars
        /\ WF_vars(SeLee) /\ WF_vars(Lanzar) /\ WF_vars(Volvio) /\ WF_vars(Cerrar)
        /\ WF_vars(FinCierre) /\ WF_vars(Salir) /\ WF_vars(Paso("hilo")) /\ WF_vars(Paso("cierre"))

(* ---- Lo que le importa a la iglesia ---- *)
TipoBien == /\ vida \in {"abierta", "cierra", "cerrando", "saliendo", "cerrada", "corte"}
            /\ candado \in {"libre", "hilo", "cierre"}
            /\ \A f \in F : nombre[f] \in Inodos /\ nuevo[f] \in 0..5
\* Tras un corte, o al cerrar, cada archivo es una versión entera.
VersionEntera == vida \in {"corte", "cerrada"} => \A f \in F : disco(f) # Roto
\* Lo preparado antes sigue en el disco o a la vista.
NoSePisaLoPreparado == \A f \in F : disco(f) # Roto => Viernes \in (disco(f) \cup mem[f])
LoIlegibleNoSeToca == \A f \in ilegible : disco(f) = {Viernes}
\* Si cerró sin insistir después del aviso, todo lo de la pantalla está en el disco.
CerrarNoPierde == (vida = "cerrada" /\ ~forzo) => \A f \in F \ ilegible : mem[f] \subseteq disco(f)
LoAnotadoEsta == \A f \in F : (vida = "corte" /\ guardado[f] = cuenta[f]) => mem[f] \subseteq disco(f)
\* «Falta guardar» solo si el disco falló de verdad.
SinFalsaAlarma == avisoCierre => fallas < Fallas
\* Cada archivo que se mandó a escribir se escribió, o falló él.
UnoNoFrenaAlOtro == \A w \in {hilo, cierre} :
  (w.paso = "listo" /\ ~w.sobra) => \A f \in F : w.x[f] # Nada => f \in w.bien \cup w.mal
\* g:sin_guardar: nada que escribiendo, y falta algo que ya se probó: se ve en el panel.
SeVeLoQueFalta == (vida = "abierta" /\ ~enCurso /\ anotada > 0 /\ quedan = 0 /\ Pendiente = fallo) =>
  (fallo = Vacia => \A f \in F \ ilegible : ~leido \/ mem[f] \subseteq disco(f))
\* Tarde o temprano todo llega al disco y el aviso se va, o la app se cerró.
TodoLlega == []<>(vida # "abierta" \/ (leido /\ fallo = Vacia /\ \A f \in F \ ilegible : mem[f] \subseteq disco(f)))
=============================================================================
