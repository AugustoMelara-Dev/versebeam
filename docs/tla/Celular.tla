------------------------------ MODULE Celular -----------------------------
(* Las órdenes del celular por el wifi.

   Garantiza: nada cambia el proyector sin el PIN, apagado, tarde, ni después
   de «Desconectar a todos», aunque el pedido ya hubiera empezado; un «Siguiente»
   repetido pasa una sola vez; lo que se manda desde el celular no pisa algo
   hecho después de apretarlo, por el operador o por otro celular; y quien
   adivina el PIN espera.

   NO dice nada de: lo mandado dos veces porque el navegador repitió el pedido
   sin que nada cambiara en el medio (sale lo mismo), la clave copiada mirando
   el wifi, las conexiones colgadas (red.rs:Portero, en tests/red.rs), ni la
   página para OBS, que no manda nada.

   De dónde sale cada paso, desde crates/versebeam-app/src/: red.rs, puerta.rs,
   culto/lejos.rs, culto/orden.rs y central.rs. Hay dos hilos: el del servidor
   y el del culto, que atiende una cola en orden. Un pedido pasa por tres pasos:
   la cabeza (se mira la clave), el cuerpo (entra en la cola) y la orden.    *)
EXTENDS Integers, Sequences, FiniteSets

CONSTANTS
  MaxHora, Tarde,     \* el reloj, y cuánto vale una orden (lejos.rs:TARDE_MS)
  MaxPedidos,         \* cuántas órdenes se dan; las de otro celular son un gesto más (Panel)
  MaxEchar,           \* cuántas veces se echa o se apaga
  MaxErrores,         \* puerta.rs:MAX_ERRORES
  \* Guardas del código. En FALSE, la falla.
  ReMiraClave,        \* red.rs:orden mira la clave otra vez en el turno del culto
  MiraGesto,          \* lejos.rs:cumplir_de_lejos compara con el último gesto
  PideClave,          \* red.rs:con_clave
  MiraCuadro,         \* lejos.rs:cumplir_de_lejos, es_este
  EsperaPin           \* puerta.rs:entrar

Aparatos == {"amigo", "intruso"}   \* el intruso nunca vio el PIN: adivina mal
Tipos == {"paso", "fila", "negro"}

VARIABLES
  encendido,   \* lejos.celular
  servidor,    \* 0: no hay; n: el que escucha
  viejos,      \* servidores a los que se les dijo que terminen y todavía no murieron
  ultimoS,
  pin,         \* el número de PIN vigente
  sabe,        \* qué PIN leyó el amigo en el panel
  errores, espera,
  claves,      \* puerta.rs: aparatos que entraron: conjunto de [de, pin]
  galleta,     \* la clave que guarda cada aparato, o 0
  red,         \* pedidos en el aire
  cola,        \* central.rs: la cola del culto
  cuadro, pared, \* número de cuadro y qué hay: "negro" o el número de mandada
  hora, dados, echadas,
  gesto,       \* lejos.gesto: cuándo cambió la pared, o se pidió negro
  malas,       \* propiedades rotas por la última orden cumplida
  hechos       \* cuántas veces cambió el proyector cada pedido
vars == <<encendido, servidor, viejos, ultimoS, pin, sabe, errores, espera, claves, galleta, red, cola,
          cuadro, pared, hora, dados, echadas, gesto, malas, hechos>>

Max(a, b) == IF a > b THEN a ELSE b
Ids == 1..MaxPedidos
Init ==
  /\ encendido = FALSE /\ servidor = 0 /\ viejos = {} /\ ultimoS = 0
  /\ pin = 1 /\ sabe = 0 /\ errores = 0 /\ espera = 0 /\ claves = {}
  /\ galleta = [a \in Aparatos |-> 0] /\ red = {} /\ cola = <<>>
  /\ cuadro = 1 /\ pared = "texto" /\ hora = 0 /\ dados = 0 /\ echadas = 0 /\ gesto = 0
  /\ malas = {} /\ hechos = [i \in Ids |-> 0]

Puerta == <<pin, errores, espera, claves>>
Culto == <<cuadro, pared, gesto, malas, hechos>>
Servicio == <<encendido, servidor, viejos, ultimoS>>
---------------------------------------------------------------------------
\* El operador. lejos.rs:celular, red.rs:hacer: corre en el hilo del culto.
Encender ==
  /\ ~encendido /\ cola = <<>> /\ ultimoS < MaxEchar + 1
  /\ encendido' = TRUE /\ ultimoS' = ultimoS + 1 /\ servidor' = ultimoS + 1
  /\ malas' = {}
  /\ UNCHANGED <<viejos, Puerta, sabe, galleta, red, cola, cuadro, pared, gesto, hechos, hora, dados, echadas>>
\* red.rs:hacer, Apagar. El hilo viejo se entera cuando puede (red.rs:vivir).
Apagar ==
  /\ encendido /\ echadas < MaxEchar /\ echadas' = echadas + 1
  /\ encendido' = FALSE /\ viejos' = viejos \cup {servidor} /\ servidor' = 0
  /\ pin' = pin + 1 /\ errores' = 0 /\ claves' = {}   \* puerta.rs:echar
  /\ malas' = {}
  /\ UNCHANGED <<ultimoS, espera, sabe, galleta, red, cola, cuadro, pared, gesto, hechos, hora, dados>>
\* red.rs:hacer, Echar: las conexiones abiertas siguen, solo se cierran los oyentes
Echar ==
  /\ encendido /\ echadas < MaxEchar /\ echadas' = echadas + 1
  /\ pin' = pin + 1 /\ errores' = 0 /\ claves' = {}
  /\ malas' = {}
  /\ UNCHANGED <<Servicio, espera, sabe, galleta, red, cola, cuadro, pared, gesto, hechos, hora, dados>>
\* red.rs:vivir, shutdown_background: con el hilo mueren sus pedidos
Muere(s) ==
  /\ s \in viejos /\ viejos' = viejos \ {s} /\ red' = {p \in red : p.srv # s}
  /\ malas' = {}
  /\ UNCHANGED <<encendido, servidor, ultimoS, Puerta, sabe, galleta, cola, cuadro, pared, gesto, hechos, hora, dados, echadas>>
\* orden.rs:ordenar y medir, lejos.rs:del_operador
Panel(que) ==
  /\ cuadro < 4 /\ pared # que /\ pared' = que /\ cuadro' = cuadro + 1 /\ gesto' = hora /\ malas' = {}
  /\ UNCHANGED <<Servicio, Puerta, sabe, galleta, red, cola, hechos, hora, dados, echadas>>

\* El amigo lee el PIN en el panel cuando el operador se lo muestra
LeePin == /\ encendido /\ sabe # pin /\ sabe' = pin /\ malas' = {}
          /\ UNCHANGED <<Servicio, Puerta, galleta, red, cola, cuadro, pared, gesto, hechos, hora, dados, echadas>>
\* puerta.rs:entrar
Entrar(a) ==
  /\ servidor # 0 /\ espera <= hora \* esperando, ni el bueno entra
  /\ [de |-> a, pin |-> galleta[a]] \notin claves
  /\ IF a = "amigo" /\ sabe = pin
       THEN /\ claves' = claves \cup {[de |-> a, pin |-> pin]} /\ galleta' = [galleta EXCEPT ![a] = pin]
            /\ errores' = 0 /\ UNCHANGED <<pin, espera>>
       ELSE /\ UNCHANGED <<claves, galleta>>
            /\ IF errores + 1 < MaxErrores THEN errores' = errores + 1 /\ UNCHANGED <<pin, espera>>
               ELSE /\ errores' = 0 /\ pin' = pin + 1 /\ pin < 4
                    /\ espera' = IF EsperaPin THEN hora + 1 ELSE espera
  /\ malas' = {}
  /\ UNCHANGED <<Servicio, sabe, red, cola, cuadro, pared, gesto, hechos, hora, dados, echadas>>

\* interfaz/src/red.ts:pedir: una orden con su hora y el cuadro que se mira. El intruso
\* también puede armarla a mano.
Pedir(a, t) ==
  /\ servidor # 0 /\ dados < MaxPedidos /\ dados' = dados + 1
  /\ a = "amigo" => galleta[a] # 0 /\ (t = "paso" => pared # "negro")
  /\ red' = red \cup {[id |-> dados + 1, de |-> a, clave |-> galleta[a], tipo |-> t, cuadro |-> cuadro,
                       hora |-> hora, srv |-> servidor, copia |-> 1, paso |-> "cabeza"]}
  /\ malas' = {}
  /\ UNCHANGED <<Servicio, Puerta, sabe, galleta, cola, cuadro, pared, gesto, hechos, hora, echadas>>
\* El navegador repite un pedido si se cortó una conexión ya usada
Repetir(p) ==
  /\ p \in red /\ p.copia = 1 /\ servidor # 0   \* una sola vez por pedido (copia 3: ya repetido)
  /\ red' = (red \ {p}) \cup {[p EXCEPT !.copia = 3], [p EXCEPT !.copia = 2, !.paso = "cabeza", !.srv = servidor]}
  /\ malas' = {}
  /\ UNCHANGED <<Servicio, Puerta, sabe, galleta, cola, cuadro, pared, gesto, hechos, hora, dados, echadas>>
\* red.rs:con_clave: se mira con la cabeza, antes de leer el cuerpo
Cabeza(p) ==
  /\ p \in red /\ p.paso = "cabeza" /\ (p.srv = servidor \/ p.srv \in viejos)
  /\ red' = (red \ {p}) \cup
       IF ~PideClave \/ [de |-> p.de, pin |-> p.clave] \in claves THEN {[p EXCEPT !.paso = "cuerpo"]} ELSE {}
  /\ malas' = {}
  /\ UNCHANGED <<Servicio, Puerta, sabe, galleta, cola, cuadro, pared, gesto, hechos, hora, dados, echadas>>
\* red.rs:orden: con el cuerpo entero, a la cola
Cuerpo(p) ==
  /\ p \in red /\ p.paso = "cuerpo" /\ (p.srv = servidor \/ p.srv \in viejos) /\ Len(cola) < 2
  /\ red' = red \ {p} /\ cola' = Append(cola, p) /\ malas' = {}
  /\ UNCHANGED <<Servicio, Puerta, sabe, galleta, cuadro, pared, gesto, hechos, hora, dados, echadas>>

\* lejos.rs:cumplir_de_lejos
Vale(p) ==
  /\ encendido
  /\ hora - p.hora <= Tarde
  /\ (MiraCuadro /\ p.tipo = "paso") => p.cuadro = cuadro
  /\ (PideClave /\ ReMiraClave) => [de |-> p.de, pin |-> p.clave] \in claves
  /\ (MiraGesto /\ p.tipo = "fila") => p.hora >= gesto
Cumplir ==
  /\ cola # <<>> /\ cola' = Tail(cola)
  /\ LET p == Head(cola)
         nuevo == CASE p.tipo = "negro" -> "negro" [] p.tipo = "fila" -> "fila" [] OTHER -> "paso"
         cambia == Vale(p) /\ (p.tipo = "paso" => pared # "negro") /\ (p.tipo = "paso" \/ pared # nuevo)
     IN IF cambia
        THEN /\ pared' = nuevo /\ cuadro' = cuadro + 1
             /\ hechos' = [hechos EXCEPT ![p.id] = @ + 1]
             /\ gesto' = IF p.tipo = "negro" THEN hora ELSE Max(gesto, p.hora)
             /\ malas' = (IF p.clave = 0 THEN {"sin PIN"} ELSE {})
                  \cup (IF [de |-> p.de, pin |-> p.clave] \notin claves THEN {"echado"} ELSE {})
                  \cup (IF encendido THEN {} ELSE {"apagado"})
                  \cup (IF hora - p.hora > Tarde THEN {"tarde"} ELSE {})
                  \cup (IF p.tipo = "paso" /\ hechos[p.id] > 0 THEN {"repetido paso"} ELSE {})
                  \cup (IF p.tipo = "fila" /\ p.hora < gesto THEN {"pisa"} ELSE {})
        ELSE /\ UNCHANGED <<pared, cuadro, hechos>> /\ malas' = {}
             /\ gesto' = IF Vale(p) /\ p.tipo = "negro" THEN hora ELSE gesto
  /\ UNCHANGED <<Servicio, Puerta, sabe, galleta, red, hora, dados, echadas>>

Pasa == /\ hora < MaxHora /\ hora' = hora + 1 /\ malas' = {}
        /\ UNCHANGED <<Servicio, Puerta, sabe, galleta, red, cola, cuadro, pared, gesto, hechos, dados, echadas>>

Next ==
  \/ Encender \/ Apagar \/ Echar \/ LeePin \/ Panel("negro") \/ Panel("texto")
  \/ (\E a \in Aparatos : Entrar(a)) \/ (\E a \in Aparatos, t \in Tipos : Pedir(a, t))
  \/ (\E p \in red : Repetir(p))
  \/ (\E p \in red : Cabeza(p)) \/ (\E p \in red : Cuerpo(p))
  \/ \E s \in viejos : Muere(s)
  \/ Cumplir \/ Pasa
Spec == Init /\ [][Next]_vars

---------------------------------------------------------------------------
NadieSinPin == "sin PIN" \notin malas /\ \A k \in claves : k.de = "amigo"
Apagado == "apagado" \notin malas
Echado == "echado" \notin malas             \* lo de antes de echar no cambia nada
Atrasado == "tarde" \notin malas
PasoUnaVez == "repetido paso" \notin malas
ElUltimoGestoManda == "pisa" \notin malas   \* lo apretado antes de otro gesto no lo pisa
PinNuevo == [][(claves # {} /\ claves' = {}) => pin' # pin]_vars
\* Por más que se adivine, entre dos PIN hay una espera.
EsperaAlAdivinar == [][(pin' # pin /\ claves' = claves /\ echadas' = echadas) => espera' > hora]_vars
=============================================================================
