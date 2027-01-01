------------------------------ MODULE Musica ------------------------------
(* La música, la letra que la sigue y el video en vivo.

   Garantiza: con las páginas al día nunca suenan el video y la música a la
   vez; el video que empieza o vuelve se oye; la letra la mueve solo el audio
   del himno en vivo, nunca en negro ni contra lo que se pasó a mano; y al
   volver del negro sale ya la estrofa que se está cantando.

   NO dice nada de: los instantes en que una página todavía no recibió lo
   último (ahí pueden cruzarse dos sonidos un momento), una sola pantalla
   (`tapar` hace lo mismo que `volver`), el volumen, ni más de dos envíos.

   De dónde sale cada paso, desde crates/versebeam-core/src/:
     mesa.rs, mesa/medios.rs, mesa/cantar.rs. Las páginas son
     interfaz/src/panel/musica.tsx (la música suena en el panel) e
     interfaz/src/proyeccion/main.tsx (el video, en la proyección).
   El núcleo es un solo hilo (versebeam-app/src/central.rs:atender): cada acción
   es atómica. Los avisos de una misma página llegan en orden.               *)
EXTENDS Integers, Sequences, TLC

CONSTANTS
  MaxEnvios,   \* cuántos envíos con sonido, en total
  MaxAire,     \* avisos en camino a la vez, por página
  MaxSaltos,   \* cuántas veces se mueve la música a mano
  \* Guardas del código. En FALSE, la falla.
  VideoCalla,      \* medios.rs:callar_la_musica, al volver y al seguir el video
  Enmudece,        \* medios.rs:volumen_del_video, con música el video va callado
  SigueAlVolver,   \* mesa.rs:volver llama a seguir_la_musica
  MiraEnvio,       \* medios.rs:avance/termino/fallo comparan el envío
  MiraNegro        \* cantar.rs:seguir_la_musica no hace nada en negro

Himnos == {"A", "B"}
Estrofas == 0..2         \* la estrofa i empieza en el segundo i
Final == 3
Nadie == [envio |-> 0]
SinPanel == [envio |-> 0, saltos |-> 0]

VARIABLES
  vivo,     \* "nada", "texto", "video", "A", "B"
  estrofa,  \* la que se ve (o se vería, en negro)
  negro,
  video,    \* Rodando: [envio, corre, corria] o Nadie
  musica,   \* Musica: [envio, himno, sola, corre, seg, sigue, puesta, saltos, saltoA] o Nadie
  envios,
  panel,    \* el <audio> de verdad: [envio, himno, corre, pos, saltos] o Nadie
  pared,    \* lo que hace la proyección: [negro, vEnvio, vCorre, suena]
  aireP, aireV,  \* avisos en camino del panel y de la proyección
  \* Solo para decir las propiedades:
  malas,    \* propiedades rotas en el último movimiento de la letra
  tramo     \* la estrofa que había puesto la música cuando el operador pasó a
            \* mano, o -1
vars == <<vivo, estrofa, negro, video, musica, envios, panel, pared, aireP, aireV, malas, tramo>>

Hay(x) == x.envio # 0

Init ==
  /\ vivo = "nada" /\ estrofa = 0 /\ negro = FALSE
  /\ video = Nadie /\ musica = Nadie /\ envios = 0
  /\ panel = SinPanel /\ pared = [negro |-> FALSE, vEnvio |-> 0, vCorre |-> FALSE, suena |-> FALSE]
  /\ aireP = <<>> /\ aireV = <<>> /\ malas = {} /\ tramo = -1

Operador == malas' = {}
Pagina == UNCHANGED <<panel, pared, aireP, aireV>>

Nueva(e, h, sola, seg, puesta) ==
  [envio |-> e, himno |-> h, sola |-> sola, corre |-> TRUE, seg |-> seg, sigue |-> TRUE,
   puesta |-> puesta, saltos |-> IF seg > 0 THEN 1 ELSE 0, saltoA |-> seg]

Corre(x) == Hay(x) /\ x.corre
Callar(m, v) == IF Corre(m) /\ Corre(v) THEN [m EXCEPT !.corre = FALSE] ELSE m

\* cantar.rs:donde_va_la_musica
DondeVa(m) == IF ~Hay(m) \/ m.himno \notin Himnos \/ m.himno # vivo
              THEN -1 ELSE IF m.seg >= 2 THEN 2 ELSE m.seg

\* cantar.rs:seguir_la_musica, con la música ya puesta en `m`. `suena`: de qué
\* himno era de verdad el audio que dio el aviso. `osc`: si está en negro.
Seguir(m, suena, tr, osc) ==
  LET i == DondeVa(m) IN
  IF (MiraNegro /\ osc) \/ ~Corre(m) \/ ~m.sigue \/ i = -1 \/ m.puesta = i
  THEN musica' = m /\ UNCHANGED estrofa /\ malas' = {}
  ELSE /\ musica' = [m EXCEPT !.puesta = i] /\ estrofa' = i
       /\ malas' = (IF suena = vivo THEN {} ELSE {"otra pista"})
            \cup (IF osc THEN {"en negro"} ELSE {})
            \cup (IF tr = i THEN {"flecha"} ELSE {})

---------------------------------------------------------------------------
\* mesa.rs:poner + cantar.rs:musica_de_lo_mandado, cantar
MandarHimno(h, i) ==
  /\ vivo' = h /\ estrofa' = i /\ negro' = FALSE /\ video' = Nadie
  /\ IF Hay(musica) /\ musica.himno = h
       THEN \* ya suena: no vuelve a empezar, y la puesta es donde va
            /\ musica' = [musica EXCEPT !.corre = TRUE,
                            !.puesta = IF musica.seg \in Estrofas THEN musica.seg ELSE 2]
            /\ UNCHANGED envios
       ELSE /\ envios < MaxEnvios /\ envios' = envios + 1
            /\ musica' = Nueva(envios + 1, h, TRUE, i, i)
  /\ tramo' = -1 /\ Operador /\ Pagina

\* cantar.rs:musica_de_lo_mandado: lo que no es un himno corta la música que vino sola
MandarTexto ==
  /\ vivo' = "texto" /\ estrofa' = 0 /\ negro' = FALSE /\ video' = Nadie
  /\ musica' = IF Hay(musica) /\ musica.sola THEN Nadie ELSE musica
  /\ tramo' = -1 /\ Operador /\ Pagina /\ UNCHANGED envios

\* mesa.rs:poner: además pausa la que quedó
MandarVideo ==
  /\ envios < MaxEnvios /\ envios' = envios + 1
  /\ vivo' = "video" /\ estrofa' = 0 /\ negro' = FALSE
  /\ video' = [envio |-> envios + 1, corre |-> TRUE, corria |-> FALSE]
  /\ musica' = IF Hay(musica) /\ musica.sola THEN Nadie
               ELSE Callar(musica, video')
  /\ tramo' = -1 /\ Operador /\ Pagina

\* medios.rs:poner_musica: un audio suena sin tocar la pantalla
PonerAudio ==
  /\ envios < MaxEnvios /\ envios' = envios + 1
  /\ musica' = Nueva(envios + 1, "ninguno", FALSE, 0, -1)
  /\ tramo' = -1 /\ Operador /\ Pagina /\ UNCHANGED <<vivo, estrofa, negro, video>>

\* mesa.rs:hacer, MusicaDeHimno: el botón «Poner la música» de un himno
MusicaDeHimno(h) ==
  /\ envios < MaxEnvios /\ envios' = envios + 1
  /\ LET i == IF vivo = h THEN estrofa ELSE 0
     IN musica' = Nueva(envios + 1, h, FALSE, i, IF vivo = h THEN i ELSE -1)
  /\ tramo' = -1 /\ Operador /\ Pagina /\ UNCHANGED <<vivo, estrofa, negro, video>>

\* mesa.rs:paso: en negro no pasa nada
Paso(d) ==
  /\ ~negro /\ vivo \in Himnos /\ estrofa + d \in Estrofas
  /\ estrofa' = estrofa + d
  \* Recién movida la música, la página todavía cuenta de antes: no se exige.
  /\ tramo' = IF Hay(musica) /\ musica.himno = vivo /\ panel.envio = musica.envio
                 /\ panel.saltos = musica.saltos /\ \A k \in 1..Len(aireP) : aireP[k].saltos = musica.saltos
              THEN musica.puesta ELSE -1
  /\ Operador /\ Pagina /\ UNCHANGED <<vivo, negro, video, musica, envios>>

\* mesa.rs:apagar, medios.rs:pausar_por_negro
Negro ==
  /\ vivo # "nada" /\ ~negro /\ negro' = TRUE
  /\ video' = IF Hay(video) /\ video.corre THEN [video EXCEPT !.corre = FALSE, !.corria = TRUE] ELSE video
  /\ Operador /\ Pagina /\ UNCHANGED <<vivo, estrofa, musica, envios, tramo>>

\* mesa.rs:volver, medios.rs:seguir_el_video
Volver ==
  /\ negro /\ vivo # "nada" /\ negro' = FALSE
  /\ video' = IF Hay(video) /\ video.corria THEN [video EXCEPT !.corre = TRUE, !.corria = FALSE] ELSE video
  /\ LET m == IF VideoCalla THEN Callar(musica, video') ELSE musica IN
     IF SigueAlVolver THEN Seguir(m, vivo, tramo, FALSE)
     ELSE /\ musica' = m /\ UNCHANGED estrofa
          /\ malas' = IF Corre(m) /\ m.sigue /\ DondeVa(m) \notin {-1, m.puesta} THEN {"la que pasó"} ELSE {}
  /\ tramo' = IF Hay(musica') /\ musica'.puesta # musica.puesta THEN -1 ELSE tramo
  /\ Pagina /\ UNCHANGED <<vivo, envios>>

\* medios.rs:pausa (Ctrl Espacio): del video si se ve; si no, de la música
Pausa ==
  /\ IF Hay(video) /\ ~negro
       THEN /\ video' = [video EXCEPT !.corre = ~@]
            /\ musica' = IF VideoCalla THEN Callar(musica, video') ELSE musica
       ELSE /\ Hay(musica) /\ musica' = [musica EXCEPT !.corre = ~@]
            /\ UNCHANGED video
  /\ Operador /\ Pagina /\ UNCHANGED <<vivo, estrofa, negro, envios, tramo>>

\* mesa.rs:hacer, PausaMusica: el botón de la música
PausaMusica ==
  /\ Hay(musica) /\ musica' = [musica EXCEPT !.corre = ~@]
  /\ Operador /\ Pagina /\ UNCHANGED <<vivo, estrofa, negro, video, envios, tramo>>

\* mesa.rs:hacer, PararMusica
Parar ==
  /\ Hay(musica) /\ musica' = Nadie /\ tramo' = -1
  /\ Operador /\ Pagina /\ UNCHANGED <<vivo, estrofa, negro, video, envios>>

\* mesa.rs:hacer, IrMusica + medios.rs:ir. La letra espera el aviso siguiente
IrMusica(s) ==
  /\ Hay(musica) /\ musica.saltos < MaxSaltos
  /\ musica' = [musica EXCEPT !.seg = s, !.saltoA = s, !.saltos = @ + 1]
  /\ tramo' = -1
  /\ Operador /\ Pagina /\ UNCHANGED <<vivo, estrofa, negro, video, envios>>

\* cantar.rs:poner_a_seguir: es un gesto del operador, y la letra va ya
SeguirMusica ==
  /\ Hay(musica) /\ musica.himno \in Himnos /\ musica.himno = vivo
  /\ LET m == [musica EXCEPT !.sigue = ~@, !.puesta = -1] IN Seguir(m, m.himno, -1, negro)
  /\ tramo' = -1 /\ Pagina
  /\ UNCHANGED <<vivo, negro, video, envios>>

---------------------------------------------------------------------------
\* Las páginas reciben lo último (Tauri o el servidor de prueba)
PanelRecibe ==   \* musica.tsx: key = envío: otro envío es otro <audio>, el viejo se para
  /\ LET debe == IF Hay(musica) THEN [envio |-> musica.envio, himno |-> musica.himno, corre |-> musica.corre,
                       pos |-> IF panel.envio = musica.envio /\ panel.saltos = musica.saltos
                               THEN panel.pos ELSE musica.saltoA,
                       saltos |-> musica.saltos]
                 ELSE SinPanel
     IN panel # debe /\ panel' = debe
  /\ malas' = {}
  /\ UNCHANGED <<vivo, estrofa, negro, video, musica, envios, pared, aireP, aireV, tramo>>

ParedDebe == [negro |-> negro, vEnvio |-> video.envio,
              vCorre |-> Corre(video) /\ ~negro,
              suena |-> Corre(video) /\ ~negro /\ ~(Enmudece /\ Corre(musica))]
ParedRecibe ==   \* main.tsx: un cuadro atrasado no pisa a uno nuevo
  /\ pared # ParedDebe /\ pared' = ParedDebe
  /\ malas' = {}
  /\ UNCHANGED <<vivo, estrofa, negro, video, musica, envios, panel, aireP, aireV, tramo>>

Avisar(a) == Len(aireP) < MaxAire /\ aireP' = Append(aireP, a) /\ UNCHANGED aireV
AvisarV(a) == Len(aireV) < MaxAire /\ aireV' = Append(aireV, a) /\ UNCHANGED aireP
NadaMas == malas' = {} /\ UNCHANGED <<vivo, estrofa, negro, video, musica, envios, pared, tramo>>

AudioCorre ==    \* musica.tsx: onTimeUpdate
  /\ Hay(panel) /\ panel.corre /\ panel.pos < Final
  /\ panel' = [panel EXCEPT !.pos = @ + 1]
  /\ Avisar([tipo |-> "avance", envio |-> panel.envio, seg |-> panel.pos + 1, himno |-> panel.himno, saltos |-> panel.saltos])
  /\ NadaMas
AudioRepite ==   \* musica.tsx: onLoadedMetadata, onSeeked: dice dónde está
  /\ Hay(panel) /\ panel.pos < Final
  /\ Avisar([tipo |-> "avance", envio |-> panel.envio, seg |-> panel.pos, himno |-> panel.himno, saltos |-> panel.saltos])
  /\ NadaMas /\ UNCHANGED panel
AudioTermina ==  \* musica.tsx: onEnded
  /\ Hay(panel) /\ panel.corre /\ panel.pos = Final
  /\ panel' = [panel EXCEPT !.corre = FALSE]
  /\ Avisar([tipo |-> "termino", envio |-> panel.envio, seg |-> 0, himno |-> panel.himno, saltos |-> panel.saltos])
  /\ NadaMas
AudioFalla ==    \* musica.tsx: onError
  /\ Hay(panel) /\ panel.pos = 0
  /\ Avisar([tipo |-> "fallo", envio |-> panel.envio, seg |-> 0, himno |-> panel.himno, saltos |-> panel.saltos])
  /\ NadaMas /\ UNCHANGED panel
VideoAvisa(t) == \* main.tsx: onEnded, onError
  /\ pared.vEnvio # 0 /\ (t = "termino" => pared.vCorre)
  /\ AvisarV([tipo |-> t, envio |-> pared.vEnvio, seg |-> 0, himno |-> "ninguno", saltos |-> 0])
  /\ NadaMas /\ UNCHANGED panel

---------------------------------------------------------------------------
Es(x, a) == Hay(x) /\ (~MiraEnvio \/ x.envio = a.envio)
\* medios.rs:avance
LlegaAvance(a) ==
  /\ a.tipo = "avance"
  /\ IF Es(musica, a) THEN Seguir([musica EXCEPT !.seg = a.seg], a.himno, tramo, negro)
     ELSE UNCHANGED <<musica, estrofa>> /\ malas' = {}
  \* Lo pasado a mano vale hasta que la música llega a otra estrofa.
  /\ tramo' = IF Hay(musica') /\ Hay(musica) /\ musica'.puesta # musica.puesta THEN -1 ELSE tramo
  /\ UNCHANGED <<vivo, negro, video, envios, panel, pared>>
\* medios.rs:termino: un video deja negro; la música se va
LlegaTermino(a) ==
  /\ a.tipo = "termino"
  /\ IF Es(video, a) THEN video' = [video EXCEPT !.corre = FALSE, !.corria = FALSE] /\ negro' = TRUE
     ELSE UNCHANGED <<video, negro>>
  /\ musica' = IF Es(musica, a) THEN Nadie ELSE musica
  /\ malas' = {} /\ UNCHANGED <<vivo, estrofa, envios, panel, pared, tramo>>
\* medios.rs:fallo
LlegaFallo(a) ==
  /\ a.tipo = "fallo"
  /\ IF Es(video, a) THEN video' = Nadie /\ vivo' = "nada" /\ UNCHANGED musica
     ELSE /\ musica' = IF Es(musica, a) THEN Nadie ELSE musica
          /\ UNCHANGED <<video, vivo>>
  /\ malas' = {} /\ UNCHANGED <<estrofa, negro, envios, panel, pared, tramo>>

Llega(a) == LlegaAvance(a) \/ LlegaTermino(a) \/ LlegaFallo(a)
LlegaDelPanel == aireP # <<>> /\ aireP' = Tail(aireP) /\ UNCHANGED aireV /\ Llega(Head(aireP))
LlegaDeLaPared == aireV # <<>> /\ aireV' = Tail(aireV) /\ UNCHANGED aireP /\ Llega(Head(aireV))

Next ==
  \/ \E h \in Himnos, i \in {0, 1} : MandarHimno(h, i)
  \/ MandarTexto \/ MandarVideo \/ PonerAudio \/ MusicaDeHimno("A")
  \/ Paso(1) \/ Paso(-1) \/ Negro \/ Volver \/ Pausa \/ PausaMusica \/ Parar
  \/ \E s \in {0, 2} : IrMusica(s)
  \/ SeguirMusica
  \/ PanelRecibe \/ ParedRecibe \/ AudioCorre \/ AudioRepite \/ AudioTermina \/ AudioFalla
  \/ VideoAvisa("termino") \/ VideoAvisa("fallo")
  \/ LlegaDelPanel \/ LlegaDeLaPared

Spec == Init /\ [][Next]_vars

---------------------------------------------------------------------------
\* Lo que de verdad sale por los parlantes, cuando las dos páginas están al día.
NuncaDos == (~ENABLED PanelRecibe /\ ~ENABLED ParedRecibe) => ~(pared.suena /\ Corre(panel))
\* El último gesto gana: el video que empieza o vuelve no queda mudo.
ElVideoSeOye == [][(~Corre(video) /\ Corre(video')) => ~Corre(musica')]_vars
\* Al volver del negro no sale antes la estrofa que ya pasó.
AlVolverLaCorrecta == "la que pasó" \notin malas
\* La letra solo la mueve el audio del himno que está puesto.
LetraDeLaQueSuena == "otra pista" \notin malas
\* En negro la música no mueve la letra, y del negro solo saca el operador.
EnNegroQuieta == "en negro" \notin malas
SoloElOperadorMuestra ==
  [][(negro /\ ~negro') => (Volver \/ MandarTexto \/ MandarVideo \/ \E h \in Himnos, i \in {0, 1} : MandarHimno(h, i))]_vars
\* Lo que se pasó a mano queda mientras la música no cambia de estrofa.
LaFlechaManda == "flecha" \notin malas
\* Con las páginas al día, el panel suena solo si el núcleo lo dice.
PanelAlDia == (~ENABLED PanelRecibe) => (Corre(panel) => Corre(musica))
=============================================================================
