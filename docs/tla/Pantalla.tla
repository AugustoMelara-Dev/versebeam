------------------------------ MODULE Pantalla ------------------------------
(* Lo que llega al proyector, como lo hace el código.

   Garantiza, con todo esto mezclado en cualquier orden: nada aparece sin una
   orden; sale lo que estaba listo, con su texto de ahora; dos clics mandan lo
   que eligió el primero, una vez; y lo que se corrige o se borra mientras se
   busca no vuelve viejo.

   NO mira: qué renglón queda debajo del mouse (lo prueba app-clics.cjs con un
   navegador), el tercer clic, los tiempos exactos, las letras ni el fondo, ni
   que Windows muestre la ventana donde se le pidió.

   Pantalla.cfg deja afuera el celular, la voz y el video para tardar poco. Con
   ConCelular = TRUE también se cumple todo (149 360 estados, unos minutos), y
   con ConVoz = TRUE y "pasaje" en lugar de "canto".

   Archivos: mesa = crates/versebeam-core/src/mesa.rs; estado, directo, cantos,
   buscador, medios y cantar, los de al lado (estado/ y mesa/); lejos y culto =
   crates/versebeam-app/src/culto/lejos.rs y culto.rs; clics =
   interfaz/src/panel/clics.ts. Un solo hilo atiende las órdenes de a una
   (central.rs:atender): cada acción es atómica.

   Cosas: "canto" (dos estrofas; se corrige y se borra; la mesa la guarda por
   su título), "pasaje" (dos versículos; su texto depende de la Biblia),
   "aviso" (un anuncio del programa: lleva el texto adentro) y "video". *)
EXTENDS Naturals

CONSTANTS
  Cosas,            \* cuáles entran en esta corrida
  Pantallas,        \* "dos", "otro" (otro proyector), "una", "dup"
  ConVoz, ConCelular, ConEdicion, ConDoble, ConMusica,
  \* Las guardas: TRUE como el código, FALSE como si faltara. Las tres primeras
  \* faltaban antes de la 1.0.
  G_Antes,          \* lo guardado al escribir también se corrige
  G_Doble,          \* el segundo clic manda lo que eligió el primero
  G_YaNoEsta,       \* elegir lo que se acaba de borrar no deja listo lo de antes
  G_Cierre,         \* un Enter de más al guardar un cuadro o contestar no manda
  G_Apurado, G_Voz, G_Negro, G_Formulario, G_Vigente, G_Copia, G_Pausa, G_Tapar, G_Foto

VARIABLES
  listo,    \* lo que saldría con Enter
  antes,    \* lo listo antes de empezar a escribir (mesa.antes)
  campo,    \* el buscador: "" | "exacta" | "varios"
  apuro,    \* elegido_en hace menos de 500 ms
  cerro,    \* cerrado_en (guardó un cuadro o contestó) hace menos de 500 ms
  voz,      \* por_voz: "no" | "mira" (600 ms) | "lista"
  form,     \* hay un formulario abierto
  ses,      \* "no" | "aparte" | "encima" (una pantalla: superpuesta)
  tapa,     \* superpuesta_visible
  negro,
  cont,     \* lo que está en vivo, se vea o no: una copia
  corre, corria,  \* el video
  suena,    \* la música del himno en vivo
  pant, suelta, preg,
  edCanto,  \* 0, 1 (corregida) o 2 (borrada)
  txAviso,  \* el texto de la fila del programa: 0 o 1
  biblia,   \* 0 o 1
  cel,      \* una orden del celular en camino
  clic,     \* el primer clic de un doble clic: a qué apuntó la persona
  enter     \* el último paso fue un Enter que mandó (solo para las propiedades)

vars == <<listo, antes, campo, apuro, cerro, voz, form, ses, tapa, negro, cont, corre,
          corria, suena, pant, suelta, preg, edCanto, txAviso, biblia, cel, clic>>
mesaV == <<listo, antes, campo, apuro, cerro, voz>>
buscaV == <<listo, antes, campo, apuro, voz>>
salaV == <<ses, tapa, negro, cont, corre, corria, suena>>
cableV == <<pant, suelta, preg>>
textoV == <<edCanto, txAviso, biblia>>

Nada == [c |-> "nada", i |-> 0, t |-> 0]
Cosa(c, i, t) == [c |-> c, i |-> i, t |-> t]
Largo(c) == IF c \in {"canto", "pasaje"} THEN 2 ELSE 1

\* Lo que se puede elegir hoy. Solo el aviso lleva su texto consigo.
Elegibles == {Cosa(c, i, IF c = "aviso" THEN txAviso ELSE 0) : c \in Cosas, i \in 1..2}
             \ {Cosa(c, 2, t) : c \in {"aviso", "video"}, t \in 0..1}
Falta(l) == l.c = "canto" /\ edCanto = 2                         \* mesa:falta
\* La copia que sale: el texto de ahora (estado:mandar, cantos:mandar_canto)
Foto(l) == CASE l.c = "canto"  -> Cosa("canto", l.i, edCanto)
             [] l.c = "pasaje" -> Cosa("pasaje", l.i, biblia)
             [] OTHER          -> l

Hay(p) == p \in {"dos", "otro"}                                  \* estado:hay_proyector
\* Dónde está la ventana de proyección (estado:destino)
DestinoEn(s, tp, p) ==
  CASE s = "no" -> "ninguna"
    [] s = "encima" -> IF tp THEN "panel" ELSE "ninguna"
    [] OTHER -> IF Hay(p) THEN p ELSE "ninguna"
Destino == DestinoEn(ses, tapa, pant)

\* Lo que ve la iglesia (mesa:visible)
Visible == IF Destino = "ninguna" THEN Cosa("sinventana", 0, 0)
           ELSE IF negro \/ cont = Nada THEN Cosa("negro", 0, 0) ELSE cont
SinNada == {Cosa("sinventana", 0, 0), Cosa("negro", 0, 0)}
AlAire == Visible \notin SinNada

Init ==
  /\ listo = Nada /\ antes = Nada /\ campo = "" /\ apuro = FALSE /\ voz = "no"
  /\ cerro = FALSE
  /\ form = FALSE
  /\ pant \in Pantallas
  /\ ses = (IF Hay(pant) THEN "aparte" ELSE "no") /\ tapa = FALSE /\ negro = FALSE
  /\ cont = Nada /\ corre = FALSE /\ corria = FALSE /\ suena = FALSE
  /\ suelta = FALSE /\ preg = "no"
  /\ edCanto = 0 /\ txAviso = 0 /\ biblia = 0
  /\ cel = [que |-> "no", vig |-> FALSE, t |-> 0] /\ clic = Nada
  /\ enter = FALSE

----------------------------------------------------------------------------
\* Piezas

\* mesa:preparar (limpia la búsqueda, buscador:limpiar_busqueda)
Preparar(l, ap) ==
  /\ campo' = "" /\ antes' = Nada /\ voz' = "no" /\ apuro' = ap /\ cerro' = FALSE
  /\ listo' = IF Falta(l) THEN Nada ELSE l

\* mesa:poner + directo:poner_pasaje: saca el negro y muestra la copia
PonerEnSala(l) ==
  /\ cont' = (IF G_Foto THEN Foto(l) ELSE l) /\ negro' = FALSE
  /\ tapa' = (ses = "encima") /\ ses' = ses
  /\ corre' = (l.c = "video") /\ corria' = FALSE
  /\ suena' = (ConMusica /\ l.c = "canto")                       \* cantar:musica_de_lo_mandado

\* mesa:mandar: `l` es lo listo en ese momento
Mandar1(l) ==
  /\ ~G_Formulario \/ ~form                                      \* mesa:mandar
  /\ ~G_Voz \/ voz # "mira"                                      \* mesa:mandar
  /\ l # Nada /\ ~Falta(l) /\ ses # "no"                         \* mesa:mandar, poner
  /\ PonerEnSala(l)
  /\ listo' = Nada /\ campo' = "" /\ antes' = Nada               \* mesa:despues_de_mandar
  /\ voz' = "no" /\ apuro' = FALSE /\ UNCHANGED cerro

Pausar(cambia) ==                                                 \* medios:pausar_por_negro
  IF cambia /\ corre /\ G_Pausa THEN corre' = FALSE /\ corria' = TRUE
  ELSE UNCHANGED <<corre, corria>>
Reanudar == corre' = (corre \/ corria) /\ corria' = FALSE         \* medios:volver_del_negro

\* mesa:tapar
Tapar ==
  /\ tapa' = (ses = "encima")
  /\ IF ses = "encima" /\ ~tapa /\ ~negro THEN Reanudar ELSE UNCHANGED <<corre, corria>>

\* mesa:apagar
Apagar1 ==
  IF cont # Nada /\ ses # "no" /\ ~negro
  THEN negro' = TRUE /\ Pausar(TRUE) ELSE UNCHANGED <<negro, corre, corria>>

\* mesa:volver
Volver1 ==
  IF ses = "encima" /\ ~tapa THEN Tapar /\ UNCHANGED negro
  ELSE /\ UNCHANGED tapa
       /\ IF negro /\ cont # Nada /\ ses # "no" THEN negro' = FALSE /\ Reanudar
          ELSE UNCHANGED <<negro, corre, corria>>

\* mesa:paso + directo:avanzar + estado:mover
Paso1(d) ==
  /\ ~G_Negro \/ ~negro
  /\ cont # Nada /\ ses # "no" /\ cont.c # "video"
  /\ tapa' = (ses = "encima")                                    \* directo:avanzar
  /\ LET j == IF d = 1 THEN cont.i + 1 ELSE cont.i - 1 IN
     cont' = IF j \in 1..Largo(cont.c)
             \* otro versículo se lee de la Biblia de ahora (estado:mover);
             \* otra estrofa sale de la copia (cantos:mover_canto)
             THEN Cosa(cont.c, j, IF cont.c = "pasaje" THEN biblia ELSE cont.t)
             ELSE cont
  /\ negro' = FALSE

\* Una sola mano: entre los dos clics no hay otra orden del operador.
Mano == clic = Nada
\* El celular ve otro cuadro: lo suyo ya no vale (lejos:de_lejos, culto:novedades)
CuadroDe(e) == /\ enter' = e
               /\ IF Visible' # Visible THEN cel' = [cel EXCEPT !.vig = FALSE] ELSE cel' = cel
Cuadro == CuadroDe(FALSE)

----------------------------------------------------------------------------
\* El operador

\* buscador:escribir y rebuscar
Escribir(q, l) ==
  /\ Mano /\ q \in {"exacta", "varios"} /\ (q # campo \/ q = "exacta")
  /\ antes' = (IF campo = "" THEN listo ELSE antes)
  /\ campo' = q /\ voz' = "no" /\ apuro' = FALSE /\ cerro' = FALSE
  /\ listo' = IF q = "exacta" THEN l ELSE IF campo = "" THEN listo ELSE antes
  /\ UNCHANGED <<form, salaV, cableV, textoV, clic>> /\ Cuadro
Escribe == \/ \E l \in {x \in Elegibles : x.i = 1 /\ x.c \in {"pasaje", "canto"} /\ ~Falta(x)} : Escribir("exacta", l)
           \/ Escribir("varios", Nada)

\* Borrar lo escrito (buscador:rebuscar); con Esc, mesa:escape
Borra ==
  /\ Mano /\ campo # ""
  /\ campo' = "" /\ listo' = antes /\ antes' = Nada /\ voz' = "no" /\ apuro' = FALSE
  /\ cerro' \in {FALSE, cerro}                                     \* con Esc, sigue
  /\ UNCHANGED <<form, salaV, cableV, textoV, clic>> /\ Cuadro

\* Clic en una fila, una estrofa o un versículo; Ctrl abajo; F6; lo de antes
\* (mesa:hacer, preparar_si_esta, clic)
Elige ==
  /\ Mano /\ \E l \in Elegibles : Preparar(l, FALSE)
  /\ UNCHANGED <<form, salaV, cableV, textoV, clic>> /\ Cuadro
\* Enter sobre una fila del programa (mesa:hacer, EnterEnFila)
EnterEnFila ==
  /\ Mano /\ \E l \in {x \in Elegibles : x.i = 1} : Preparar(l, TRUE)
  /\ UNCHANGED <<form, salaV, cableV, textoV, clic>> /\ Cuadro

\* mesa:enter
EnterPasa == (~G_Formulario \/ ~form) /\ (~G_Apurado \/ ~apuro) /\ (~G_Cierre \/ ~cerro)
EnterManda ==
  /\ Mano /\ EnterPasa /\ campo \in {"", "exacta"} /\ Mandar1(listo)
  /\ UNCHANGED <<form, cableV, textoV, clic>> /\ CuadroDe(TRUE)
EnterElige ==
  /\ Mano /\ EnterPasa /\ campo = "varios"
  /\ \E l \in Elegibles : Preparar(l, TRUE)
  /\ UNCHANGED <<form, salaV, cableV, textoV, clic>> /\ Cuadro
\* El botón blanco (mesa:mandar)
Mandar ==
  /\ Mano /\ Mandar1(listo)
  /\ UNCHANGED <<form, cableV, textoV, clic>> /\ Cuadro
\* Ctrl Enter y el botón «Proyectar» de lo encontrado (mesa:ya). Acá, el botón:
\* la tecla además espera lo mismo que Enter después de cerrar un cuadro.
YaEncontrado(l) ==
  /\ Mano /\ campo = "varios" /\ ~form /\ ses # "no" /\ ~Falta(l)
  /\ PonerEnSala(l)
  /\ listo' = Nada /\ campo' = "" /\ antes' = Nada /\ voz' = "no" /\ apuro' = FALSE
  /\ UNCHANGED cerro
  /\ UNCHANGED <<form, cableV, textoV, clic>> /\ Cuadro
Ya == \/ \E l \in Elegibles : YaEncontrado(l)
      \/ campo # "varios" /\ ~form /\ Mandar

Flecha == /\ Mano /\ \E d \in {1, 2} : Paso1(d)
          /\ UNCHANGED <<mesaV, form, ses, corre, corria, suena, cableV, textoV, clic>> /\ Cuadro
Apagar == /\ Mano /\ Apagar1
          /\ UNCHANGED <<mesaV, form, ses, tapa, cont, suena, cableV, textoV, clic>> /\ Cuadro
Volver == /\ Mano /\ Volver1
          /\ UNCHANGED <<mesaV, form, ses, cont, suena, cableV, textoV, clic>> /\ Cuadro
\* mesa:escape, sin nada escrito
Escape ==
  /\ Mano
  /\ IF preg # "no" THEN preg' = "no" /\ Tapar /\ UNCHANGED negro
     ELSE /\ ~form /\ campo = "" /\ UNCHANGED preg
          /\ IF ses = "encima" /\ pant # "dup"
             THEN /\ UNCHANGED negro
                  /\ IF tapa THEN tapa' = FALSE /\ Pausar(TRUE) ELSE Tapar
             ELSE Apagar1 /\ UNCHANGED tapa
  /\ UNCHANGED <<mesaV, form, ses, cont, suena, pant, suelta, textoV, clic>> /\ Cuadro

\* mesa:abrir
Abrir(p) ==
  /\ cont' = Nada /\ corre' = FALSE /\ corria' = FALSE /\ negro' = FALSE
  /\ ses' = (IF Hay(p) THEN "aparte" ELSE "encima") /\ tapa' = ~Hay(p)   \* estado:empezar
  /\ suelta' = FALSE
\* mesa:terminar
Terminar ==
  /\ cont' = Nada /\ corre' = FALSE /\ corria' = FALSE /\ negro' = FALSE
  /\ ses' = "no" /\ tapa' = FALSE /\ suelta' = TRUE /\ preg' = "no"
\* F5, mesa:presentar
Presentar ==
  /\ Mano
  /\ IF ses # "no"
     THEN IF AlAire
          THEN IF ses = "encima" /\ pant = "dup"
               THEN Apagar1 /\ UNCHANGED <<ses, tapa, cont, suelta, preg>>
               ELSE /\ preg' = "terminar"
                    /\ IF ses = "encima" THEN tapa' = FALSE /\ Pausar(TRUE)
                       ELSE UNCHANGED <<tapa, corre, corria>>
                    /\ UNCHANGED <<ses, negro, cont, suelta>>
          ELSE Terminar
     ELSE IF pant = "dup" THEN preg' = "dup" /\ UNCHANGED <<ses, tapa, negro, cont, corre, corria, suelta>>
          ELSE Abrir(pant) /\ UNCHANGED preg
  /\ UNCHANGED <<mesaV, form, suena, pant, textoV, clic>> /\ Cuadro
\* mesa:hacer, Confirmar
Confirma ==
  /\ Mano /\ preg # "no"
  /\ IF preg = "terminar" THEN Terminar ELSE Abrir(pant) /\ preg' = "no"
  /\ cerro' = TRUE
  /\ UNCHANGED <<buscaV, form, suena, pant, textoV, clic>> /\ Cuadro
Cancela == /\ Mano /\ preg # "no" /\ preg' = "no" /\ cerro' = TRUE  \* mesa:hacer, Cancelar
           /\ UNCHANGED <<buscaV, form, salaV, pant, suelta, textoV, clic>> /\ Cuadro

\* Dos clics en una lista o en el programa. El primero lo deja listo y puede
\* abrir su página ahí mismo; con el segundo el navegador no elige nada más:
\* manda lo listo (clics:clic). Antes caía en el renglón que había quedado
\* debajo del mouse, que se elegía y se mandaba. Lo tocado puede haberse
\* borrado recién (mesa:preparar_si_esta).
Clic1 ==
  /\ ConDoble /\ Mano /\ ~form
  /\ \E l \in Elegibles :
       /\ clic' = l /\ campo' = "" /\ antes' = Nada /\ voz' = "no" /\ apuro' = FALSE
       /\ listo' = IF ~Falta(l) THEN l ELSE IF G_YaNoEsta THEN Nada ELSE listo
  /\ cerro' = FALSE /\ UNCHANGED <<form, salaV, cableV, textoV>> /\ Cuadro
Clic2 ==
  /\ ~Mano /\ clic' = Nada
  /\ \/ IF G_Doble THEN Mandar1(listo)
        ELSE \E j \in 1..Largo(clic.c) : Mandar1(Cosa(clic.c, j, clic.t))
     \/ UNCHANGED <<mesaV, salaV>>      \* fue un solo clic, o no hay sesión
  /\ UNCHANGED <<form, cableV, textoV>> /\ Cuadro

----------------------------------------------------------------------------
\* Editar y mirar: no mandan

AbreForm == /\ ConEdicion /\ Mano /\ ~form /\ form' = TRUE
            /\ UNCHANGED <<mesaV, salaV, cableV, textoV, clic>> /\ Cuadro
\* mesa:listo_el_formulario, si guardó; con Esc no hay nada que esperar
CierraForm == /\ form /\ form' = FALSE /\ cerro' \in {TRUE, cerro}
              /\ UNCHANGED <<buscaV, salaV, cableV, textoV, clic>> /\ Cuadro
NoCopia(c, t) == IF ~G_Copia /\ cont.c = c THEN cont' = [cont EXCEPT !.t = t] ELSE cont' = cont
\* Lo listo después de `rebuscar` (buscador:rebuscar): con varios, vuelve `antes`
Releido(l, a) == IF campo = "varios" THEN a ELSE l
\* mesa:corregir un anuncio: cambia lo listo de esa fila, y `antes`
Corrige ==
  /\ form /\ "aviso" \in Cosas /\ txAviso = 0 /\ txAviso' = 1 /\ form' = FALSE /\ cerro' = TRUE
  /\ listo' = (IF listo.c = "aviso" THEN Cosa("aviso", 1, 1) ELSE listo)
  /\ antes' = (IF G_Antes /\ antes.c = "aviso" THEN Cosa("aviso", 1, 1) ELSE antes)
  /\ NoCopia("aviso", 1)
  /\ UNCHANGED <<campo, apuro, voz, ses, tapa, negro, corre, corria, suena, cableV, edCanto, biblia, clic>> /\ Cuadro
\* mesa:guardar_cancion: lo que está en vivo es una copia
GuardaCanto ==
  /\ form /\ "canto" \in Cosas /\ edCanto = 0 /\ edCanto' = 1 /\ form' = FALSE /\ cerro' = TRUE
  /\ listo' = Releido(listo, antes)
  /\ NoCopia("canto", 1)
  /\ UNCHANGED <<antes, campo, apuro, voz, ses, tapa, negro, corre, corria, suena, cableV, txAviso, biblia, clic>> /\ Cuadro
\* mesa:borrar_cancion: quita lo listo, y `antes`
BorraCanto ==
  /\ form /\ "canto" \in Cosas /\ edCanto # 2 /\ edCanto' = 2 /\ form' = FALSE /\ cerro' = TRUE
  /\ LET a == IF G_Antes /\ antes.c = "canto" THEN Nada ELSE antes IN
     antes' = a /\ listo' = Releido(IF listo.c = "canto" THEN Nada ELSE listo, a)
  /\ campo' = (IF campo = "exacta" /\ listo.c = "canto" THEN "varios" ELSE campo)
  /\ UNCHANGED <<apuro, voz, salaV, cableV, txAviso, biblia, clic>> /\ Cuadro
\* mesa:leer_con; estado:actualizar, Intercambiar
CambiaBiblia ==
  /\ ConEdicion /\ "pasaje" \in Cosas /\ biblia' = 1 - biblia
  /\ listo' = Releido(listo, antes)
  /\ NoCopia("pasaje", 1 - biblia)
  /\ UNCHANGED <<antes, campo, apuro, cerro, voz, form, ses, tapa, negro, corre, corria, suena, cableV, edCanto, txAviso, clic>> /\ Cuadro
\* mesa:hacer, Ver: las pestañas limpian el buscador y nada más
Pestana ==
  /\ Mano /\ (campo # "" \/ apuro) /\ campo' = "" /\ antes' = Nada /\ apuro' = FALSE
  /\ UNCHANGED <<listo, cerro, voz, form, salaV, cableV, textoV, clic>> /\ Cuadro

----------------------------------------------------------------------------
\* Lo que llega solo

\* mesa:oido
Oye ==
  /\ ConVoz /\ "pasaje" \in Cosas /\ ~form
  /\ (campo = "" /\ listo = Nada) \/ voz # "no"
  /\ \E i \in 1..2 : LET l == Cosa("pasaje", i, 0) IN
       /\ listo # l /\ ~(cont.c = "pasaje" /\ cont.i = i)
       /\ listo' = l /\ campo' = "" /\ antes' = Nada /\ apuro' = FALSE /\ voz' = "mira"
  /\ UNCHANGED <<cerro, form, salaV, cableV, textoV, clic>> /\ Cuadro
\* Pasó el rato: 500 ms del Enter o del cuadro, 600 de la voz
Tic ==
  /\ apuro \/ cerro \/ voz = "mira"
  /\ apuro' = FALSE /\ cerro' = FALSE /\ voz' = (IF voz = "mira" THEN "lista" ELSE voz)
  /\ UNCHANGED <<listo, antes, campo, form, salaV, cableV, textoV, clic>> /\ Cuadro

\* mesa:pantallas + estado:actualizar
Cable(p) ==
  /\ p # pant /\ pant' = p
  /\ preg' = (IF preg = "dup" /\ p # "dup" THEN "no" ELSE preg)
  /\ LET cierra == cont = Nada /\ ses # "encima" /\ ~Hay(p)
         s0 == IF cierra THEN "no" ELSE ses
         t0 == IF cierra THEN FALSE ELSE tapa
         s1 == IF s0 # "no" /\ p = "dup" /\ G_Tapar THEN "encima" ELSE s0
         t1 == IF s0 # "no" /\ p = "dup" /\ G_Tapar THEN TRUE ELSE t0
         s2 == IF s1 = "encima" /\ Hay(p) THEN "aparte" ELSE s1
         t2 == IF s1 = "encima" /\ Hay(p) THEN FALSE ELSE t1
         otra == DestinoEn(s2, t2, p) # DestinoEn(s0, t0, pant)
     IN IF s2 = "no" /\ ~suelta /\ Hay(p)
        THEN Abrir(p)                                            \* mesa:pantallas
        ELSE /\ ses' = s2 /\ tapa' = t2 /\ cont' = cont /\ suelta' = suelta
             /\ negro' = (IF s2 = "no" THEN FALSE ELSE negro \/ (otra /\ G_Negro))
             /\ Pausar(otra)
  /\ UNCHANGED <<mesaV, form, suena, textoV, clic>> /\ Cuadro
Cables == \E p \in Pantallas : Cable(p)

\* medios:termino y fallo
Termina ==
  /\ cont.c = "video" /\ corre
  /\ negro' = TRUE /\ corre' = FALSE /\ corria' = FALSE
  /\ UNCHANGED <<mesaV, form, ses, tapa, cont, suena, cableV, textoV, clic>> /\ Cuadro
Falla ==
  /\ cont.c = "video"
  /\ cont' = Nada /\ corre' = FALSE /\ corria' = FALSE
  /\ UNCHANGED <<mesaV, form, ses, tapa, negro, suena, cableV, textoV, clic>> /\ Cuadro
\* cantar:seguir_la_musica: la letra pasa con la música del himno que se mandó
Musica ==
  /\ suena /\ cont.c = "canto" /\ cont.i = 1 /\ ~negro /\ ses # "no"
  /\ cont' = [cont EXCEPT !.i = 2]
  /\ UNCHANGED <<mesaV, form, ses, tapa, negro, corre, corria, suena, cableV, textoV, clic>> /\ Cuadro

----------------------------------------------------------------------------
\* El celular: aprieta mirando un cuadro; la orden llega después

CelAprieta ==
  /\ ConCelular /\ cel.que = "no"
  /\ \E q \in {"paso", "volver", "negro", "fila"} :
       cel' = [que |-> q, vig |-> TRUE, t |-> IF q = "fila" THEN txAviso ELSE 0]
  /\ enter' = FALSE
  /\ UNCHANGED <<mesaV, form, salaV, cableV, textoV, clic>>
Vale == ~G_Vigente \/ cel.vig                                     \* lejos:de_lejos
NoCel == cel' = [que |-> "no", vig |-> FALSE, t |-> 0] /\ enter' = FALSE
CelHace ==
  CASE cel.que = "paso"   -> Vale /\ Paso1(1) /\ UNCHANGED <<ses, corre, corria, suena>>
    [] cel.que = "volver" -> Vale /\ Volver1 /\ UNCHANGED <<ses, cont, suena>>
    [] cel.que = "negro"  -> Apagar1 /\ UNCHANGED <<ses, tapa, cont, suena>>
    \* la huella es la del anuncio que se vio (lejos:mandar_de_lejos)
    [] cel.que = "fila"   -> /\ "aviso" \in Cosas /\ (~G_Vigente \/ cel.t = txAviso) /\ ses # "no"
                             /\ PonerEnSala(Cosa("aviso", 1, txAviso))
    [] OTHER -> FALSE
CelLlega == /\ cel.que # "no" /\ CelHace /\ NoCel
            /\ UNCHANGED <<mesaV, form, cableV, textoV, clic>>
CelSePierde == /\ cel.que # "no" /\ NoCel        \* tarde, sin wifi o rechazada
               /\ UNCHANGED <<mesaV, form, salaV, cableV, textoV, clic>>

----------------------------------------------------------------------------
Next ==
  \/ Escribe \/ Borra \/ Elige \/ EnterEnFila \/ EnterManda \/ EnterElige
  \/ Mandar \/ Ya \/ Flecha \/ Apagar \/ Volver \/ Escape \/ Presentar
  \/ Confirma \/ Cancela \/ Clic1 \/ Clic2                          \* el operador
  \/ AbreForm \/ CierraForm \/ Corrige \/ GuardaCanto \/ BorraCanto
  \/ CambiaBiblia \/ Pestana                                       \* editar y mirar
  \/ Oye \/ Tic \/ Cables \/ Termina \/ Falla \/ Musica             \* llega solo
  \/ CelAprieta \/ CelLlega \/ CelSePierde                         \* el celular

Spec == Init /\ [][Next]_<<vars, enter>>
\* El reloj anda, los formularios se cierran, lo del celular llega o se pierde,
\* y el operador insiste con «Mandar» mientras se pueda.
Justo == WF_vars(Tic) /\ WF_vars(CierraForm) /\ WF_vars(CelSePierde) /\ WF_vars(Clic2) /\ SF_vars(Mandar)
SpecJusta == Spec /\ Justo

----------------------------------------------------------------------------
\* Invariantes

Forma ==
  /\ campo \in {"", "exacta", "varios"} /\ voz \in {"no", "mira", "lista"}
  /\ ses \in {"no", "aparte", "encima"} /\ preg \in {"no", "terminar", "dup"}
  /\ {apuro, cerro, form, tapa, negro, corre, corria, suena, suelta} \subseteq BOOLEAN
  /\ (campo = "") => antes = Nada
  /\ (ses = "no") => (cont = Nada /\ ~negro /\ ~corre)
  /\ tapa => ses = "encima"
\* En negro el video no corre (ni se oye).
VideoCallado == negro => ~corre
\* Con proyector la ventana está abierta, salvo que el operador la cerró.
ProyectorTomado == (Hay(pant) /\ ~suelta) => ses = "aparte"
\* Con las pantallas duplicadas, la iglesia no ve el panel a mitad del culto.
PanelTapado == (pant = "dup" /\ ses # "no") => Visible.c # "sinventana"
\* Lo listo es lo que hoy dice el programa, y existe.
ListoAlDia == /\ (listo.c = "aviso") => listo.t = txAviso
              /\ (listo.c = "canto") => edCanto # 2

\* Propiedades de cada paso

Muestran == EnterManda \/ Mandar \/ Ya \/ Flecha \/ Volver \/ Escape \/ Clic2 \/ CelLlega
\* LA PRINCIPAL: nada aparece ni cambia sin una orden; solo puede irse a negro.
SoloPorOrden == [][Visible' # Visible => (Visible' \in SinNada \/ Muestran \/ Musica)]_vars
\* Y sale justo lo que estaba listo, con el texto de ese momento.
SaleLoListo == [][(cont' # cont /\ listo # Nada /\ listo' = Nada /\ campo # "varios" /\ Mano)
                   => cont' = Foto(listo)]_vars
\* Volver y la otra vuelta de Esc muestran lo que estaba, no otra cosa.
VolverEsLoMismo == [][(Volver \/ Escape) => cont' = cont]_vars
\* En negro solo lo sacan mandar, volver o Esc (que lo tapa de nuevo).
NegroFirme == [][(negro /\ ~negro' /\ ses' # "no") =>
                   (EnterManda \/ Mandar \/ Ya \/ Volver \/ Clic2 \/ Cables \/ Presentar
                    \/ (CelLlega /\ cel.que \in {"volver", "fila"}))]_vars
\* Al cambiar los cables nunca aparece nada.
CableNoMuestra == [][pant' # pant => (Visible' \in SinNada \/ Visible' = Visible)]_vars
\* El segundo Enter de los nervios no manda; tampoco lo que la voz recién puso.
ApuradoNoManda == [][enter' => ~apuro]_<<vars, enter>>
\* El Enter que era de un cuadro no manda lo que estaba listo detrás.
CierreNoManda == [][enter' => ~cerro]_<<vars, enter>>
VozSeMira == [][(voz = "mira" /\ listo # Nada /\ listo' = Nada) => cont' = cont]_vars
\* Escribir, elegir, editar, cambiar de Biblia o de pestaña no tocan lo vivo.
NoTocaLoVivo == [][(edCanto' # edCanto \/ txAviso' # txAviso \/ biblia' # biblia \/ form' # form
                    \/ Escribe \/ Borra \/ Elige \/ EnterElige \/ EnterEnFila \/ Pestana \/ Oye)
                   => (cont' = cont /\ Visible' = Visible)]_vars
FormularioQuieto == [][(form /\ listo # Nada /\ listo' = Nada /\ cont' # cont) => FALSE]_vars
\* El celular no toca lo del operador, y lo suyo vale solo si mira lo que hay.
CelularAparte == [][CelLlega => UNCHANGED mesaV]_vars
CelularAlDia == [][(CelLlega /\ ~CelSePierde /\ Visible' \notin SinNada) =>
                     IF cel.que = "fila" THEN cont'.t = cel.t ELSE cel.vig]_vars
\* Dos clics muestran eso mismo.
DobleClicFiel == [][(~Mano /\ clic' = Nada /\ cont' # cont) => (cont'.c = clic.c /\ cont'.i = clic.i)]_vars

\* Propiedades en el tiempo (con SpecJusta)
ElApuroPasa == apuro ~> ~apuro
LaVozSeSuelta == (voz = "mira") ~> (voz # "mira")
Sale == (listo # Nada /\ ses = "aparte") ~> (listo = Nada \/ ses # "aparte" \/ Falta(listo))
=============================================================================
