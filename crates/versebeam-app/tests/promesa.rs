//! La promesa, contra la app entera: lo que llega a la ventana de proyección
//! cambia solo cuando el operador lo manda. Acá se mira el mensaje que recibe
//! la página, con su fondo, su letra y su logo.

#[path = "../../versebeam-core/tests/comun/mod.rs"]
mod comun;

use comun::Azar;
use std::sync::Arc;
use versebeam_app::culto::{Culto, DeLejos, Escritura, Medida, Orden, Para, Tarea};
use versebeam_core::Biblia;
use versebeam_core::estado::{Pantalla, Pantallas};
use versebeam_core::programa::{Clase, Medio};

fn pantallas(n: usize) -> Pantallas {
    let p = |id, x, ancho, alto| Pantalla { id, x, y: 0, ancho, alto, escala: 1.0 };
    let lista = [p(1, 0, 1366, 768), p(2, 1366, 1920, 1080)];
    Pantallas { lista: lista[..n].to_vec(), duplicadas: false, panel: Some(1) }
}

/// Las dos páginas abiertas, y lo último que recibió cada parte.
struct Paginas {
    culto: Culto,
    proyectado: serde_json::Value,
    panel: std::collections::HashMap<&'static str, serde_json::Value>,
    lejos: std::collections::HashMap<(Para, &'static str), serde_json::Value>,
}

impl Paginas {
    fn new(biblia: &Arc<Biblia>, monitores: usize) -> Self {
        let mut culto = Culto::new(biblia.clone());
        culto.pantallas(pantallas(monitores));
        let mut p =
            Self { culto, proyectado: serde_json::Value::Null, panel: Default::default(), lejos: Default::default() };
        p.recibir();
        p
    }

    fn recibir(&mut self) {
        self.culto.tic();
        self.leer();
    }

    fn leer(&mut self) {
        for s in self.culto.novedades() {
            let v = serde_json::from_str(&s.json).expect(&s.json);
            match (s.para, s.parte) {
                (Para::Proyeccion, "cuadro") => {
                    let serde_json::Value::Array(mut par) = v else { panic!("{v}") };
                    self.proyectado = par.remove(1);
                }
                (Para::Proyeccion, _) => {}
                (Para::Plataforma | Para::Celular | Para::Transmision, parte) => {
                    self.lejos.insert((s.para, parte), v);
                }
                (Para::Panel, parte) => {
                    self.panel.insert(parte, v);
                }
            }
        }
    }

    fn pedir(&mut self, json: &str) -> &serde_json::Value {
        let o: Orden = serde_json::from_str(json).unwrap_or_else(|e| panic!("{json}: {e}"));
        self.con_escritura(o, Escritura(0, u64::MAX))
    }

    fn con_escritura(&mut self, o: Orden, e: Escritura) -> &serde_json::Value {
        self.culto.ordenar(o, e);
        self.recibir();
        &self.proyectado
    }

    fn en_negro(&self) -> bool {
        self.proyectado["tipo"] == "negro"
    }
}

fn biblia() -> Arc<Biblia> {
    Arc::new(Biblia::rv1909())
}

/// Escribir, elegir y hacer clic no cambian la proyección; Enter sí.
#[test]
fn solo_enter_llega_a_la_proyeccion() {
    let mut p = Paginas::new(&biblia(), 2);
    for o in [r#"{"tipo":"escribir","texto":"jn316"}"#, r#"{"tipo":"clic","versiculo":17,"extender":false}"#] {
        p.pedir(o);
        assert!(p.en_negro(), "{o}");
    }
    let mandado = p.pedir(r#"{"tipo":"enter"}"#).clone();
    assert!(mandado.to_string().contains("Juan 3:17"), "{mandado}");
    assert_eq!(*p.pedir(r#"{"tipo":"escribir","texto":"sal 23"}"#), mandado);
    p.pedir(r#"{"tipo":"apagar"}"#);
    assert!(p.en_negro());
    // El monitor del panel dice qué volvería.
    assert_eq!(p.panel["monitor"], mandado);
}

/// Lo tecleado antes de ver que el buscador se vació empieza de cero.
#[test]
fn lo_que_se_escribe_de_apuro_no_se_pega_a_lo_que_ya_se_borro() {
    let mut p = Paginas::new(&biblia(), 2);
    let orden = |p: &mut Paginas, json: &str, vistos| {
        p.con_escritura(serde_json::from_str(json).unwrap(), Escritura(0, vistos));
        p.panel["busca"][1]["consulta"].as_str().unwrap().to_owned()
    };
    let escribir =
        |p: &mut Paginas, campo: &str, vistos| orden(p, &format!(r#"{{"tipo":"escribir","texto":"{campo}"}}"#), vistos);
    assert_eq!(escribir(&mut p, "jn316", 0), "jn316");
    assert_eq!(orden(&mut p, r#"{"tipo":"enter"}"#, 0), "", "mandarlo borra el buscador");
    // La página todavía no se enteró: las letras llegan detrás de lo viejo.
    assert_eq!(escribir(&mut p, "jn316s", 0), "s");
    assert_eq!(escribir(&mut p, "jn316sal231", 0), "sal231");
    assert!(
        p.con_escritura(serde_json::from_str(r#"{"tipo":"enter"}"#).unwrap(), Escritura(0, 0))
            .to_string()
            .contains("Salmo")
    );
    assert_eq!(escribir(&mut p, "jn316sal231gn", 0), "gn", "dos veces seguidas");
    // Ya lo vio: el campo dice «gn» y sigue desde ahí.
    let vistos = p.panel["busca"][2].as_u64().unwrap();
    assert_eq!(escribir(&mut p, "gn1", vistos), "gn1");
    assert_eq!(orden(&mut p, r#"{"tipo":"escape"}"#, vistos), "");
    assert_eq!(escribir(&mut p, "gn1gn12", vistos), "gn12");
    // Y lo mismo escrito dos veces a propósito no se pierde.
    let vistos = p.panel["busca"][2].as_u64().unwrap();
    assert_eq!(escribir(&mut p, "gn12", vistos), "gn12");
}

/// En una computadora lenta la página puede enterarse de un cambio y no del
/// siguiente. Mandando citas de corrido, cada una sale igual.
#[test]
fn de_apuro_cada_cita_sale_aunque_la_pagina_se_entere_tarde() {
    let mut p = Paginas::new(&biblia(), 2);
    let orden = |p: &mut Paginas, json: &str, vistos| {
        p.con_escritura(serde_json::from_str(json).unwrap(), Escritura(0, vistos));
        p.panel["busca"][1]["consulta"].as_str().unwrap().to_owned()
    };
    let escribir =
        |p: &mut Paginas, campo: &str, vistos| orden(p, &format!(r#"{{"tipo":"escribir","texto":"{campo}"}}"#), vistos);
    let enter = |p: &mut Paginas, vistos| orden(p, r#"{"tipo":"enter"}"#, vistos);
    escribir(&mut p, "jn316", 0);
    enter(&mut p, 0);
    assert_eq!(escribir(&mut p, "jn316sal231", 0), "sal231");
    // Recién ahora ve el primer cambio: pone «sal231» en el campo. Y no llega a
    // ver que ese Enter también lo borró.
    let vistos = p.panel["busca"][2].as_u64().unwrap();
    enter(&mut p, 0);
    assert_eq!(escribir(&mut p, "sal231rom828", vistos), "rom828");
    enter(&mut p, vistos);
    assert!(p.proyectado.to_string().contains("Romanos 8:28"), "{}", p.proyectado);
    assert_eq!(escribir(&mut p, "sal231rom828ex208", vistos), "ex208", "y otra más");
    enter(&mut p, vistos);
    assert!(p.proyectado.to_string().contains("xodo 20:8"), "{}", p.proyectado);
    // Borrando para atrás hasta lo ya mandado, vale lo que se ve en el campo.
    assert_eq!(escribir(&mut p, "sal23", vistos), "sal23");
    enter(&mut p, vistos);
    assert_eq!(escribir(&mut p, "sal23jn1", vistos), "jn1");
}

/// Recién abierta, la Biblia se está leyendo: se dice eso, y no que le faltan
/// libros. Cuando está, Enter manda.
#[test]
fn si_la_biblia_se_esta_abriendo_se_dice() {
    let mut p = Paginas::new(&Arc::new(Biblia::vacia("Reina-Valera 1909")), 2);
    p.pedir(r#"{"tipo":"escribir","texto":"rom828"}"#);
    p.pedir(r#"{"tipo":"enter"}"#);
    assert_eq!(p.panel["estado"]["aviso"]["texto"], "Cargando la Biblia…");
    assert!(p.en_negro());
    // El capítulo que quedó abierto tampoco «falta».
    p.pedir(r#"{"tipo":"verCanciones"}"#);
    p.pedir(r#"{"tipo":"verCanciones"}"#);
    assert_eq!(p.panel["pagina"]["falta"], "Cargando la Biblia…", "{}", p.panel["pagina"]);
    p.culto.mesa.biblia_leida(Ok(biblia()));
    p.recibir();
    assert!(p.en_negro(), "no sale sola");
    assert!(p.pedir(r#"{"tipo":"enter"}"#).to_string().contains("Romanos 8:28"));
}

/// Lo pegado de otra versión aparece en la lista cuando ya sale al mandarlo, no
/// antes: si no, en una computadora lenta sale el texto de siempre.
#[test]
fn lo_pegado_se_ve_en_la_lista_cuando_ya_se_puede_mandar() {
    let mut p = Paginas::new(&biblia(), 2);
    let pegar = r#"{"tipo":"pegarVersiculos","version":"RVR 95","texto":"Juan 14:1\nLa barca azul espera."}"#;
    let tareas = p.culto.ordenar(serde_json::from_str(pegar).unwrap(), Escritura(0, u64::MAX));
    p.recibir();
    let lista = |p: &Paginas| p.panel["pegados"].to_string();
    assert!(!lista(&p).contains("Juan 14:1"), "{}", lista(&p));
    for t in tareas {
        if let Tarea::EnHilo(f) = t {
            f()(&mut p.culto);
        }
    }
    p.recibir();
    assert!(lista(&p).contains("Juan 14:1"), "{}", lista(&p));
    p.pedir(r#"{"tipo":"escribir","texto":"jn14:1"}"#);
    let sale = p.pedir(r#"{"tipo":"enter"}"#).to_string();
    assert!(sale.contains("barca azul") && sale.contains("RVR 95"), "{sale}");
}

/// Un himno que se buscó y después se agregó también se ve en vivo en el
/// programa, y lo que sigue no se corre hasta ahí.
#[test]
fn lo_agregado_despues_de_buscarlo_se_marca_en_el_programa() {
    let mut p = Paginas::new(&biblia(), 2);
    for o in [
        r#"{"tipo":"pegarCitas","texto":"Romanos 8:28, Mateo 5:3","seccion":0}"#,
        r#"{"tipo":"escribir","texto":"jn316"}"#,
        r#"{"tipo":"agregar","seccion":null}"#,
    ] {
        p.pedir(o);
    }
    let fila = p.panel["programa"][0]["filas"][2]["id"].clone();
    assert!(fila.is_number());
    assert_eq!(p.panel["estado"]["listo"]["fila"], fila);
    p.pedir(r#"{"tipo":"enter"}"#);
    assert_eq!(p.panel["estado"]["vivo"]["fila"], fila);
    p.pedir(r#"{"tipo":"delPrograma","paso":1}"#);
    assert_eq!(p.panel["estado"]["listo"]["cosa"]["titulo"], "Romanos 8:28");
}

/// Los renglones van en partes del ancho y con las palabras enteras.
#[test]
fn el_cuadro_lleva_los_renglones_medidos() {
    let mut p = Paginas::new(&biblia(), 2);
    p.pedir(r#"{"tipo":"escribir","texto":"ex208"}"#);
    let v = p.pedir(r#"{"tipo":"enter"}"#);
    assert_eq!((v["tipo"].as_str(), v["fondo"]["lamina"].as_str()), (Some("texto"), Some("tablas")));
    let r = v["renglones"].as_array().expect("renglones");
    let todo: Vec<_> = r.iter().filter_map(|x| x["texto"].as_str()).collect();
    assert_eq!(todo.join(" "), "Acordarte has del día del reposo, para santificarlo: Éxodo 20:8 Reina-Valera 1909");
    for x in r {
        let (izq, arriba) = (x["x"].as_f64().expect("x"), x["y"].as_f64().expect("y"));
        assert!((0.0..1.0).contains(&izq) && (0.0..0.5625).contains(&arriba), "{x}");
    }
}

/// Se suelta el cable: la ventana queda en negro.
#[test]
fn sin_ventana_es_negro() {
    let mut p = Paginas::new(&biblia(), 2);
    p.pedir(r#"{"tipo":"escribir","texto":"jn316"}"#);
    p.pedir(r#"{"tipo":"enter"}"#);
    assert!(!p.en_negro());
    p.culto.pantallas(pantallas(1));
    p.recibir();
    assert!(p.en_negro());
}

/// El panel recibe lo encontrado por palabras, y nada queda listo solo.
#[test]
fn la_vista_dice_lo_encontrado() {
    let mut p = Paginas::new(&biblia(), 2);
    p.pedir(r#"{"tipo":"escribir","texto":"no se turbe vuestro corazon"}"#);
    let busca = &p.panel["busca"][1];
    assert_eq!(busca["hallados"][0]["cosa"]["titulo"], "Juan 14:1");
    assert_eq!(busca["consulta"], "no se turbe vuestro corazon");
}

/// Con una sola pantalla no hay dónde proyectar: no se dice «en vivo» de algo
/// que la iglesia no ve.
#[test]
fn con_una_pantalla_no_dice_en_vivo() {
    let mut p = Paginas::new(&biblia(), 1);
    p.pedir(r#"{"tipo":"escribir","texto":"jn316"}"#);
    p.pedir(r#"{"tipo":"enter"}"#);
    assert!(p.en_negro());
    assert_eq!((&p.panel["estado"]["alAire"], &p.panel["estado"]["vivo"]), (&false.into(), &serde_json::Value::Null));
}

/// Cambiar el logo, el fondo o la letra en Ajustes no toca lo que está en vivo.
#[test]
fn ajustes_no_cambia_lo_que_esta_en_vivo() {
    let mut p = Paginas::new(&biblia(), 2);
    p.pedir(r#"{"tipo":"escribir","texto":"jn316"}"#);
    let antes = p.pedir(r#"{"tipo":"enter"}"#).clone();
    for o in [
        r##"{"tipo":"color","hex":"#1a2b3c"}"##,
        r#"{"tipo":"esquina","si":true}"#,
        r#"{"tipo":"apariencia","moderna":true,"centro":true}"#,
        r#"{"tipo":"iglesia","nombre":"Iglesia de prueba","ciudad":"Acá"}"#,
        r#"{"tipo":"quitarFondo"}"#,
        r#"{"tipo":"quitarLogo"}"#,
        r#"{"tipo":"elegirFondo","fondo":"claro"}"#,
    ] {
        assert_eq!(*p.pedir(o), antes, "{o}");
    }
}

/// La página que se recarga recibe otra vez lo que tiene que mostrar.
#[test]
fn al_recargar_vuelve_lo_mismo() {
    let mut p = Paginas::new(&biblia(), 2);
    p.pedir(r#"{"tipo":"escribir","texto":"jn316"}"#);
    let antes = p.pedir(r#"{"tipo":"enter"}"#).clone();
    p.proyectado = serde_json::Value::Null;
    p.culto.conectar(Para::Proyeccion);
    p.recibir();
    assert_eq!(p.proyectado, antes);
}

/// Se cae el proceso que dibuja esa página y se carga de nuevo.
fn caer(p: &mut Paginas, para: Para) -> std::time::Duration {
    let t = p.culto.se_cayo(para);
    p.culto.conectar(para);
    p.recibir();
    let [Tarea::Recargar(cual, espera)] = t[..] else { panic!("no se recarga") };
    assert_eq!(cual, para);
    espera
}

/// Vuelve lo que estaba en vivo; si se cae otra vez enseguida, negro.
#[test]
fn si_se_cae_la_proyeccion_vuelve_sola() {
    let mut p = Paginas::new(&biblia(), 2);
    caer(&mut p, Para::Proyeccion);
    assert!(p.en_negro(), "sin nada mandado no aparece nada");
    let mut p = Paginas::new(&biblia(), 2);
    p.pedir(r#"{"tipo":"escribir","texto":"jn316"}"#);
    let antes = p.pedir(r#"{"tipo":"enter"}"#).clone();
    assert!(caer(&mut p, Para::Proyeccion).is_zero(), "la primera, enseguida");
    assert_eq!(p.proyectado, antes);
    assert_eq!(p.panel["estado"]["aviso"]["problema"], true, "el panel lo dice");
    // Mucho después es otra primera vez.
    let ya = p.culto.mesa.ahora();
    p.culto.mesa.tic(ya + 61_000);
    p.culto.se_cayo(Para::Proyeccion);
    p.recibir();
    assert_eq!(p.proyectado, antes);
    assert!(!caer(&mut p, Para::Proyeccion).is_zero());
    assert!(p.en_negro(), "dos seguidas: {}", p.proyectado);
    assert!(!p.pedir(r#"{"tipo":"volver"}"#).is_null() && !p.en_negro(), "y el operador la trae de vuelta");
}

#[test]
fn un_video_sigue_por_donde_iba_si_se_cae_la_proyeccion() {
    let video = |p: &mut Paginas| {
        let v = Medio { clase: Clase::Video, titulo: "v".into(), ruta: "/v.mp4".into(), segundos: Some(90) };
        p.culto.mesa.agregar_medios(vec![v], Some(0));
        p.pedir(r#"{"tipo":"delPrograma","paso":1}"#);
        let envio = p.pedir(r#"{"tipo":"mandar"}"#)["envio"].as_u64().unwrap();
        p.culto.medir(Medida::Avance { envio, segundos: 42.0, total: 90.0 }, Para::Proyeccion);
        envio
    };
    let mut p = Paginas::new(&biblia(), 2);
    let envio = video(&mut p);
    caer(&mut p, Para::Proyeccion);
    assert_eq!((&p.proyectado["desde"], &p.proyectado["corre"]), (&42.0.into(), &true.into()), "{}", p.proyectado);
    // En negro sigue en negro, y «Volver» lo retoma ahí.
    let mut p = Paginas::new(&biblia(), 2);
    video(&mut p);
    p.pedir(r#"{"tipo":"apagar"}"#);
    caer(&mut p, Para::Proyeccion);
    assert!(p.en_negro());
    assert_eq!(p.pedir(r#"{"tipo":"volver"}"#)["desde"], 42.0);
    // Si es el video el que la tira, no se carga más.
    caer(&mut p, Para::Proyeccion);
    assert!(p.en_negro() && !p.proyectado.to_string().contains("video"), "{}", p.proyectado);
    // Terminado, no se repite.
    let mut p = Paginas::new(&biblia(), 2);
    let otro = video(&mut p);
    p.culto.medir(Medida::Termino { envio: otro }, Para::Proyeccion);
    caer(&mut p, Para::Proyeccion);
    assert!(p.en_negro());
    let _ = envio;
}

/// La música suena en el panel: no vuelve a empezar, y el teclado queda libre
/// aunque hubiera un formulario abierto.
#[test]
fn si_se_cae_el_panel_el_culto_sigue() {
    let mut p = Paginas::new(&biblia(), 2);
    p.pedir(r#"{"tipo":"escribir","texto":"jn316"}"#);
    let antes = p.pedir(r#"{"tipo":"enter"}"#).clone();
    let audio = Medio { clase: Clase::Audio, titulo: "Llamado".into(), ruta: "/a.mp3".into(), segundos: Some(90) };
    p.culto.mesa.agregar_medios(vec![audio], Some(0));
    p.pedir(r#"{"tipo":"delPrograma","paso":1}"#);
    p.pedir(r#"{"tipo":"mandar"}"#);
    let envio = p.panel["tiempos"]["musica"]["envio"].as_u64().unwrap();
    p.culto.medir(Medida::Avance { envio, segundos: 30.0, total: 90.0 }, Para::Panel);
    p.pedir(r#"{"tipo":"formulario","cual":3}"#);
    caer(&mut p, Para::Panel);
    assert_eq!(p.proyectado, antes);
    let m = &p.panel["tiempos"]["musica"];
    assert_eq!((&m["desde"], &m["corre"]), (&30.0.into(), &true.into()), "{m}");
    assert_eq!(p.panel["estado"]["aviso"]["problema"], true);
    p.pedir(r#"{"tipo":"escribir","texto":"jn317"}"#);
    assert!(p.pedir(r#"{"tipo":"enter"}"#).to_string().contains("Juan 3:17"), "Enter anda");
}

/// Lo que ve la iglesia. Pausar o bajar el volumen no cambia qué es.
fn visto(v: &serde_json::Value) -> serde_json::Value {
    if v["tipo"] == "negro" {
        return "negro".into();
    }
    let mut v = v.clone();
    // Marcar una frase se pide tocando el monitor en vivo: el texto es el mismo.
    if let Some(r) = v["renglones"].as_array() {
        let todo: Vec<&str> = r.iter().filter(|r| r["peso"] == 400).filter_map(|r| r["texto"].as_str()).collect();
        let mut letras: Vec<char> = todo.concat().chars().filter(|c| !c.is_whitespace()).collect();
        letras.sort_unstable();
        v["renglones"] = letras.into_iter().collect::<String>().into();
    }
    for c in ["corre", "volumen", "saltos", "desde", "fin", "falta"] {
        v[c] = serde_json::Value::Null;
    }
    v
}

const ORDENES: [&str; 58] = [
    r#"{"tipo":"escribir","texto":"jn316"}"#,
    r#"{"tipo":"escribir","texto":"sal 23"}"#,
    r#"{"tipo":"escribir","texto":"video"}"#,
    r#"{"tipo":"escribir","texto":"foto"}"#,
    r#"{"tipo":"escribir","texto":"est 8:9"}"#,
    r#"{"tipo":"escribir","texto":""}"#,
    r#"{"tipo":"marcar","paso":1}"#,
    r#"{"tipo":"delPrograma","paso":1}"#,
    r#"{"tipo":"delPrograma","paso":-1}"#,
    r#"{"tipo":"tocarFila","id":2}"#,
    r#"{"tipo":"prepararPortada"}"#,
    r#"{"tipo":"clic","versiculo":4,"extender":true}"#,
    r#"{"tipo":"agregar","seccion":null}"#,
    r#"{"tipo":"agregarCuenta","seccion":0,"titulo":"","minutos":3,"hora":null}"#,
    r#"{"tipo":"agregarAviso","seccion":1,"titulo":"Bienvenida","texto":"Feliz sábado"}"#,
    r#"{"tipo":"quitar","id":2}"#,
    r#"{"tipo":"deshacer"}"#,
    r#"{"tipo":"rehacer"}"#,
    r#"{"tipo":"otroFondo"}"#,
    r#"{"tipo":"elegirFondo","fondo":"claro"}"#,
    r#"{"tipo":"pausa"}"#,
    r#"{"tipo":"ir","segundos":3.5}"#,
    r#"{"tipo":"volumen","volumen":20}"#,
    r#"{"tipo":"iglesia","nombre":"Iglesia de prueba","ciudad":"Acá"}"#,
    r#"{"tipo":"iglesia","nombre":"","ciudad":""}"#,
    r##"{"tipo":"color","hex":"#8a2b3c"}"##,
    r#"{"tipo":"color","hex":"zzz"}"#,
    r#"{"tipo":"quitarFondo"}"#,
    r#"{"tipo":"esquina","si":true}"#,
    r#"{"tipo":"quitarLogo"}"#,
    r#"{"tipo":"apariencia","moderna":true,"centro":false}"#,
    r#"{"tipo":"apariencia","moderna":false,"centro":true}"#,
    r#"{"tipo":"verAjustes","si":true}"#,
    r#"{"tipo":"abrirGuia"}"#,
    r#"{"tipo":"practicar","accion":{"tipo":"escribir","texto":"jn316"}}"#,
    r#"{"tipo":"practicar","accion":{"tipo":"enter"}}"#,
    r#"{"tipo":"practicar","accion":{"tipo":"paso","paso":1}}"#,
    r#"{"tipo":"cerrarGuia"}"#,
    r#"{"tipo":"resaltarEn","desde":[0.2,0.4],"hasta":[0.4,0.5]}"#,
    r#"{"tipo":"microfono"}"#,
    r#"{"tipo":"actualizar"}"#,
    r#"{"tipo":"exportar"}"#,
    r#"{"tipo":"importar"}"#,
    r#"{"tipo":"cerrar"}"#,
    r#"{"tipo":"cancelar"}"#,
    r#"{"tipo":"loDeAntes"}"#,
    r#"{"tipo":"empezar","paso":1}"#,
    r#"{"tipo":"agregarArchivos","seccion":0}"#,
    r#"{"tipo":"enterEnFila","id":1}"#,
    r#"{"tipo":"celular","si":true}"#,
    r#"{"tipo":"celular","si":false}"#,
    r#"{"tipo":"echarCelulares"}"#,
    r#"{"tipo":"otraDireccion","ip":"192.168.0.9"}"#,
    r#"{"tipo":"plataforma","id":2}"#,
    r#"{"tipo":"plataforma","id":null}"#,
    r#"{"tipo":"mensaje","texto":"Cinco minutos"}"#,
    r#"{"tipo":"tiempoDeHablar","minutos":20}"#,
    r#"{"tipo":"tiempoDeHablar","minutos":null}"#,
];

/// Órdenes del celular que no valen: viejas, de otra cosa o que llegan tarde.
fn de_lejos_sin_valor(r: &mut Azar, p: &Paginas) -> (DeLejos, i64) {
    let ahora = p.culto.mesa.ahora() as i64;
    let este = p.lejos.get(&(Para::Celular, "celular")).and_then(|c| c["cuadro"].as_u64()).unwrap_or(0);
    let paso = *r.de(&[1, -1]);
    match r.hasta(6) {
        0 => (DeLejos::Paso { paso, cuadro: este + 1 + r.n() % 3 }, ahora),
        1 => (DeLejos::Paso { paso, cuadro: este }, ahora - 3_001),
        2 => (DeLejos::Volver { cuadro: este.wrapping_sub(1) }, ahora),
        3 => (DeLejos::Fila { id: r.hasta(4) as u32, huella: "0123456789abcdef".into() }, ahora),
        4 => (DeLejos::Hallado { consulta: "jn316".into(), cual: 0, huella: String::new() }, ahora),
        _ => (DeLejos::Pausa { cuadro: este + 1 }, ahora),
    }
}

/// Las que pueden mostrar algo: mandar y avanzar.
const MUESTRAN: [&str; 4] =
    [r#"{"tipo":"enter"}"#, r#"{"tipo":"mandar"}"#, r#"{"tipo":"paso","paso":1}"#, r#"{"tipo":"paso","paso":-1}"#];

#[test]
fn nada_sale_por_error_de_la_app() {
    let biblia = biblia();
    let medio = |clase, t: &str| Medio { clase, titulo: t.into(), ruta: format!("/{t}"), segundos: Some(30) };
    let mut salieron = 0;
    for n in 0..1500_u64 {
        let mut r = Azar(0x9E37_79B9_7F4A_7C15 ^ (n + 1).wrapping_mul(0x2545_F491));
        let mut p = Paginas::new(&biblia, 2);
        p.culto.mesa.agregar_medios(vec![medio(Clase::Video, "video uno"), medio(Clase::Imagen, "foto")], Some(0));
        p.recibir();
        let mut historia = Vec::new();
        for _ in 0..30 {
            let antes = visto(&p.proyectado);
            let que = match r.hasta(10) {
                0 | 1 => {
                    let o = *r.de(&MUESTRAN);
                    p.pedir(o);
                    salieron += usize::from(visto(&p.proyectado) != antes);
                    historia.push(o.to_owned());
                    continue;
                }
                2 => {
                    let o = *r.de(&[r#"{"tipo":"apagar"}"#, r#"{"tipo":"escape"}"#, r#"{"tipo":"confirmar"}"#]);
                    p.pedir(o);
                    o.to_owned()
                }
                // Lo que cuentan las páginas, también mintiendo.
                3 => {
                    let envio = r.n() % 4;
                    let de = *r.de(&[Para::Panel, Para::Proyeccion]);
                    let m = (r.de(&[
                        Medida::Pintado { cuadro: envio },
                        Medida::Avance { envio, segundos: f64::NAN, total: 9.0 },
                        Medida::Termino { envio },
                        Medida::Fallo { envio },
                        Medida::Paginas { id: "a1".into(), cuantas: 0 },
                        Medida::Duracion { id: "a1".into(), segundos: -1.0 },
                        Medida::Tecla { tecla: "x".into() },
                        Medida::Tecla { tecla: "F8".into() },
                        Medida::Roto { id: "a1".into() },
                        Medida::Tecla { tecla: "b".into() },
                    ]))
                    .clone();
                    let que = format!("{m:?}");
                    let vuelve = p.culto.mesa.negro() && que.contains("\"b\"");
                    p.culto.medir(m, de);
                    p.recibir();
                    if vuelve {
                        historia.push(que);
                        continue;
                    }
                    que
                }
                // El celular, con algo que ya no es lo que hay.
                4 if r.hasta(2) == 0 => {
                    let (o, cuando) = de_lejos_sin_valor(&mut r, &p);
                    let que = format!("{o:?} a las {cuando}");
                    assert!(p.culto.de_lejos(o, cuando).is_err(), "{que}");
                    p.recibir();
                    que
                }
                4 if r.hasta(4) == 0 => {
                    let para = *r.de(&[Para::Panel, Para::Proyeccion]);
                    caer(&mut p, para);
                    format!("se cae {para:?}")
                }
                4 if r.hasta(3) == 0 => {
                    p.culto.pantallas(pantallas(1 + r.hasta(2)));
                    p.recibir();
                    "pantallas".to_owned()
                }
                _ => {
                    let o = *r.de(&ORDENES);
                    p.pedir(o);
                    o.to_owned()
                }
            };
            historia.push(que);
            let ahora = visto(&p.proyectado);
            assert!(ahora == antes || ahora == "negro", "secuencia {n}: {antes}\npasó a {ahora}\n{historia:#?}");
        }
    }
    assert!(salieron > 1000, "salieron {salieron}: la prueba no probaría nada");
}

/// El celular manda lo que se apretó; con el control apagado, nada.
#[test]
fn el_celular_manda_solo_lo_que_se_aprieta() {
    let mut p = Paginas::new(&biblia(), 2);
    p.pedir(r#"{"tipo":"pegarCitas","texto":"Juan 3:16\nSalmos 23:1","seccion":0}"#);
    // El operador está preparando otra cosa.
    p.pedir(r#"{"tipo":"escribir","texto":"ro 8:28"}"#);
    let ahora = |p: &Paginas| p.culto.mesa.ahora() as i64;
    let negro = DeLejos::Negro;
    assert!(p.culto.de_lejos(negro.clone(), ahora(&p)).is_err(), "apagado");
    p.pedir(r#"{"tipo":"celular","si":true}"#);
    assert!(p.en_negro(), "encenderlo no muestra nada");

    let una = p.lejos[&(Para::Celular, "ofrecidas")][0][1][0].clone();
    let fila = |una: &serde_json::Value| DeLejos::Fila {
        id: una["id"].as_u64().unwrap() as u32,
        huella: una["huella"].as_str().unwrap().into(),
    };
    p.culto.de_lejos(fila(&una), ahora(&p)).unwrap();
    p.recibir();
    assert!(p.proyectado.to_string().contains("Juan 3:16"), "{}", p.proyectado);
    // Lo del operador sigue como estaba, y su Enter manda lo suyo.
    assert_eq!(p.panel["estado"]["listo"]["cosa"]["titulo"], "Romanos 8:28");
    assert_eq!(p.panel["busca"][1]["consulta"], "ro 8:28");
    assert!(p.pedir(r#"{"tipo":"enter"}"#).to_string().contains("Romanos 8:28"));

    // La fila cambió mientras apretaban: no sale ni la vieja ni la nueva.
    let id = una["id"].as_u64().unwrap();
    p.pedir(&format!(r#"{{"tipo":"quitar","id":{id}}}"#));
    let antes = p.proyectado.clone();
    assert!(p.culto.de_lejos(fila(&una), ahora(&p)).is_err());
    p.recibir();
    assert_eq!(p.proyectado, antes);
    p.culto.de_lejos(negro, ahora(&p)).unwrap();
    p.recibir();
    assert!(p.en_negro());
}

/// El control remoto tiene un botón solo para el negro. Apretarlo dos veces sin
/// querer no muestra lo que se acababa de sacar; F8 no lo muestra nunca.
#[test]
fn apretar_de_mas_el_negro_no_muestra_nada() {
    let mut p = Paginas::new(&biblia(), 2);
    p.pedir(r#"{"tipo":"escribir","texto":"jn316"}"#);
    p.pedir(r#"{"tipo":"enter"}"#);
    assert!(!p.en_negro());
    let tecla = |p: &mut Paginas, t: &str, ms: u64| {
        let ya = p.culto.mesa.ahora();
        p.culto.mesa.tic(ya + ms);
        p.culto.medir(Medida::Tecla { tecla: t.into() }, Para::Proyeccion);
        p.recibir();
        p.en_negro()
    };
    for t in ["b", "b", "F8", "F8"] {
        assert!(tecla(&mut p, t, 700), "{t}");
    }
    assert!(tecla(&mut p, "F8", 5000));
    assert!(!tecla(&mut p, "b", 5000), "a propósito, vuelve");
}

/// Un audio largado desde el celular se calla desde el celular.
#[test]
fn el_celular_calla_la_musica() {
    let mut p = Paginas::new(&biblia(), 2);
    let audio = Medio { clase: Clase::Audio, titulo: "Llamado".into(), ruta: "/a.mp3".into(), segundos: Some(30) };
    p.culto.mesa.agregar_medios(vec![audio], Some(0));
    p.pedir(r#"{"tipo":"celular","si":true}"#);
    p.pedir(r#"{"tipo":"delPrograma","paso":1}"#);
    p.pedir(r#"{"tipo":"mandar"}"#);
    let suena = |p: &Paginas| p.lejos[&(Para::Celular, "tiempos")]["musica"]["corre"].as_bool();
    assert_eq!(suena(&p), Some(true));
    let ahora = p.culto.mesa.ahora() as i64;
    // Pausar es del video: sin uno, no toca la música.
    let cuadro = p.lejos[&(Para::Celular, "celular")]["cuadro"].as_u64().unwrap();
    assert!(p.culto.de_lejos(DeLejos::Pausa { cuadro }, ahora).is_err());
    p.culto.de_lejos(DeLejos::PararMusica, ahora).unwrap();
    p.recibir();
    assert_eq!(suena(&p), None);
    assert!(p.en_negro());
}

/// Con el wifi lento, lo apretado en el celular llega después de algo que hizo
/// el operador: gana el operador.
#[test]
fn lo_que_llega_tarde_del_celular_no_pisa_al_operador() {
    let mut p = Paginas::new(&biblia(), 2);
    p.pedir(r#"{"tipo":"pegarCitas","texto":"Juan 3:16\nSalmos 23:1","seccion":0}"#);
    p.pedir(r#"{"tipo":"celular","si":true}"#);
    let filas = p.lejos[&(Para::Celular, "ofrecidas")][0][1].clone();
    let fila = |n: usize| DeLejos::Fila {
        id: filas[n]["id"].as_u64().unwrap() as u32,
        huella: filas[n]["huella"].as_str().unwrap().into(),
    };
    let hallado = |p: &Paginas| DeLejos::Hallado {
        consulta: "ex208".into(),
        cual: 0,
        huella: serde_json::to_value(p.culto.buscar_de_lejos("ex208").unwrap()).unwrap()[0]["huella"]
            .as_str()
            .unwrap()
            .into(),
    };
    let ahora = |p: &Paginas| p.culto.mesa.ahora() as i64;
    let pasa = |p: &mut Paginas, ms: u64| p.culto.mesa.tic(p.culto.mesa.ahora() + ms);
    p.culto.de_lejos(fila(0), ahora(&p)).unwrap();
    p.recibir();
    assert!(p.proyectado.to_string().contains("Juan 3:16"));

    let gestos: [(&str, &[&str]); 4] = [
        ("negro", &[r#"{"tipo":"apagar"}"#]),
        ("volver", &[r#"{"tipo":"volver"}"#]),
        ("otra cosa", &[r#"{"tipo":"escribir","texto":"gn 1:2"}"#, r#"{"tipo":"enter"}"#]),
        ("pasar", &[r#"{"tipo":"paso","paso":1}"#]),
    ];
    for (que, ordenes) in gestos {
        let apretado = ahora(&p);
        pasa(&mut p, 150);
        ordenes.iter().for_each(|o| drop(p.pedir(o).clone()));
        let antes = p.proyectado.clone();
        pasa(&mut p, 700);
        for o in [fila(1), hallado(&p)] {
            assert!(p.culto.de_lejos(o, apretado).is_err(), "{que}");
        }
        p.recibir();
        assert_eq!(p.proyectado, antes, "{que}");
    }
    // El control remoto también es del operador.
    let apretado = ahora(&p);
    pasa(&mut p, 150);
    p.culto.medir(Medida::Tecla { tecla: "F8".into() }, Para::Proyeccion);
    assert!(p.culto.de_lejos(fila(1), apretado).is_err());
    p.recibir();
    assert!(p.en_negro());

    // Preparar no es un gesto sobre la pared: lo del celular sale.
    let apretado = ahora(&p);
    pasa(&mut p, 150);
    p.pedir(r#"{"tipo":"escribir","texto":"ro 8:28"}"#);
    p.culto.de_lejos(fila(1), apretado).unwrap();
    p.recibir();
    assert!(p.proyectado.to_string().contains("Salmos 23:1"), "{}", p.proyectado);
    // El navegador repite solo un pedido que se cortó: no saca un negro que
    // otro celular puso después.
    pasa(&mut p, 100);
    p.culto.de_lejos(DeLejos::Negro, ahora(&p)).unwrap();
    assert!(p.culto.de_lejos(fila(1), apretado).is_err());
    p.recibir();
    assert!(p.en_negro());
}

/// La página para OBS lleva el texto que la iglesia ya ve, y nada más.
#[test]
fn la_transmision_lleva_solo_el_texto_en_vivo() {
    let mut p = Paginas::new(&biblia(), 2);
    let va = |p: &Paginas| p.lejos.get(&(Para::Transmision, "transmision")).cloned();
    p.pedir(r#"{"tipo":"escribir","texto":"jn316"}"#);
    p.pedir(r#"{"tipo":"enter"}"#);
    assert_eq!(va(&p), None, "apagado no sale nada");
    p.pedir(r#"{"tipo":"celular","si":true}"#);
    let juan = va(&p).unwrap();
    assert_eq!(juan["renglones"].as_array().unwrap().len(), 1, "seguido: {juan}");
    assert!(juan["renglones"][0].as_str().unwrap().contains("de tal manera"), "{juan}");
    assert!(juan["pie"].as_str().unwrap().starts_with("Juan 3:16"), "{juan}");
    // Lo que se prepara, los mensajes y el tiempo de quien habla, no.
    for o in [
        r#"{"tipo":"escribir","texto":"sal 23"}"#,
        r#"{"tipo":"mensaje","texto":"Acercá el micrófono"}"#,
        r#"{"tipo":"tiempoDeHablar","minutos":5}"#,
    ] {
        p.pedir(o);
        assert_eq!(va(&p).unwrap(), juan, "{o}");
    }
    p.pedir(r#"{"tipo":"apagar"}"#);
    assert!(va(&p).unwrap().is_null());
    p.pedir(r#"{"tipo":"volver"}"#);
    assert_eq!(va(&p).unwrap(), juan);
    // Un canto, por renglones.
    p.pedir(r#"{"tipo":"escribir","texto":"h61"}"#);
    p.pedir(r#"{"tipo":"enter"}"#);
    let himno = va(&p).unwrap();
    assert!(himno["renglones"].as_array().unwrap().len() > 1, "{himno}");
    // Un video no: la cámara sigue limpia.
    let video = Medio { clase: Clase::Video, titulo: "v".into(), ruta: "/v".into(), segundos: Some(30) };
    p.culto.mesa.agregar_medios(vec![video], Some(0));
    p.pedir(r#"{"tipo":"delPrograma","paso":1}"#);
    assert_eq!(va(&p).unwrap(), himno, "listo todavía no es en vivo");
    p.pedir(r#"{"tipo":"mandar"}"#);
    assert_eq!(p.proyectado["tipo"], "medio");
    assert!(va(&p).unwrap().is_null());
}

/// Poner música no cambia la imagen: el video sigue, callado.
#[test]
fn mientras_suena_la_musica_el_video_va_callado() {
    let mut p = Paginas::new(&biblia(), 2);
    let medio = |clase, t: &str| Medio { clase, titulo: t.into(), ruta: format!("/{t}"), segundos: Some(30) };
    p.culto.mesa.agregar_medios(vec![medio(Clase::Video, "video"), medio(Clase::Audio, "audio")], Some(0));
    for o in [r#"{"tipo":"delPrograma","paso":1}"#, r#"{"tipo":"mandar"}"#] {
        p.pedir(o);
    }
    let como = |p: &Paginas| (p.proyectado["corre"].clone(), p.proyectado["volumen"].clone());
    assert_eq!(como(&p), (true.into(), 100.into()));
    for o in [r#"{"tipo":"delPrograma","paso":1}"#, r#"{"tipo":"mandar"}"#] {
        p.pedir(o);
    }
    assert_eq!(p.panel["tiempos"]["musica"]["corre"], true);
    assert_eq!(como(&p), (true.into(), 0.into()));
    p.pedir(r#"{"tipo":"pausaMusica"}"#);
    assert_eq!(como(&p), (true.into(), 100.into()));
}

/// Se saca la memoria USB con el video en vivo: se dice eso, y no que está
/// dañado. El disco se mira en otro hilo.
#[test]
fn si_se_saca_la_memoria_se_dice_eso() {
    let dir = std::env::temp_dir().join(format!("versebeam-memoria-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let ruta = dir.join("video.mp4");
    std::fs::write(&ruta, b"no es un video").unwrap();
    let medio = Medio {
        clase: Clase::Video,
        titulo: "Informativo".into(),
        ruta: ruta.to_string_lossy().into_owned(),
        segundos: Some(30),
    };
    let falla = |saca: bool| {
        let mut p = Paginas::new(&biblia(), 2);
        p.culto.mesa.agregar_medios(vec![medio.clone()], Some(0));
        p.pedir(r#"{"tipo":"delPrograma","paso":1}"#);
        let envio = p.pedir(r#"{"tipo":"mandar"}"#)["envio"].as_u64().unwrap();
        if saca {
            std::fs::remove_file(&ruta).unwrap();
        }
        let tareas = p.culto.medir(Medida::Fallo { envio }, Para::Proyeccion);
        p.recibir();
        assert!(p.en_negro(), "enseguida, sin esperar al disco");
        assert!(p.panel["estado"]["aviso"]["problema"].as_bool().unwrap(), "y ya se dice algo");
        for t in tareas {
            if let Tarea::EnHilo(f) = t {
                f()(&mut p.culto);
            }
        }
        p.recibir();
        let fila = &p.panel["programa"][0]["filas"][0];
        (p.panel["estado"]["aviso"]["texto"].as_str().unwrap().to_owned(), fila["roto"].as_bool().unwrap())
    };
    let (dice, roto) = falla(false);
    assert!(dice.contains("dañado") && roto, "{dice}");
    let (dice, roto) = falla(true);
    assert!(dice.contains("memoria USB") && !roto, "{dice}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A quien habla le queda lo mismo aunque la computadora corrija su hora.
#[test]
fn el_tiempo_de_hablar_aguanta_que_se_corrija_el_reloj() {
    let mut p = Paginas::new(&biblia(), 2);
    let hoy = 1_800_000_000_000;
    let pasa = |p: &mut Paginas, ms: u64, ahora: i64| {
        p.culto.poner_en_hora(ms, ahora, 9 * 3_600_000);
        p.leer();
    };
    pasa(&mut p, 10_000, hoy);
    p.culto.ordenar(serde_json::from_str(r#"{"tipo":"tiempoDeHablar","minutos":30}"#).unwrap(), Escritura(0, 0));
    p.leer();
    let queda = |p: &Paginas, ahora: i64| (p.panel["lejos"]["fin"].as_i64().unwrap() - ahora + 500) / 1000;
    for (ms, corre) in [(10_000, 0), (70_000, 600_000), (130_000, -3_600_000)] {
        let ahora = hoy + ms as i64 - 10_000 + corre;
        pasa(&mut p, ms, ahora);
        assert_eq!(queda(&p, ahora), 1800 - (ms as i64 - 10_000) / 1000, "a los {ms}");
    }
    // Un milisegundo de más o de menos al leer el reloj no manda nada.
    p.culto.poner_en_hora(130_200, hoy + 120_201 - 3_600_000, 9 * 3_600_000);
    assert!(!p.culto.novedades().iter().any(|s| s.parte == "lejos"));
}

/// La ventana de la plataforma nunca va a la pantalla de la iglesia, y lo que
/// se le dice a quien habla no llega al proyector.
#[test]
fn la_plataforma_no_toca_el_proyector() {
    let mut p = Paginas::new(&biblia(), 2);
    p.pedir(r#"{"tipo":"escribir","texto":"jn316"}"#);
    let antes = p.pedir(r#"{"tipo":"enter"}"#).clone();
    let abre = |p: &mut Paginas| p.culto.despues().into_iter().any(|t| matches!(t, Tarea::Plataforma(Some(_))));
    abre(&mut p);
    for id in [1, 2] {
        p.pedir(&format!(r#"{{"tipo":"plataforma","id":{id}}}"#));
        assert!(!abre(&mut p), "la {id} es del panel o de la iglesia");
    }
    let otra = Pantalla { id: 3, x: 3286, y: 0, ancho: 1280, alto: 800, escala: 1.0 };
    let mut tres = pantallas(2);
    tres.lista.push(otra);
    p.culto.pantallas(tres);
    p.pedir(r#"{"tipo":"plataforma","id":3}"#);
    assert!(abre(&mut p));
    p.pedir(r#"{"tipo":"mensaje","texto":"Cinco minutos"}"#);
    p.pedir(r#"{"tipo":"tiempoDeHablar","minutos":5}"#);
    assert_eq!(p.proyectado, antes);
    assert_eq!(p.lejos[&(Para::Plataforma, "plataforma")]["mensaje"], "Cinco minutos");
    // Se desenchufa el proyector: la iglesia queda sin pantalla, no con esa.
    p.culto.pantallas(Pantallas { lista: vec![pantallas(1).lista[0].clone()], duplicadas: false, panel: Some(1) });
    p.recibir();
    assert!(p.en_negro());
}

/// Si la estrofa no entra en una pantalla, lo que viene es su otra mitad.
#[test]
fn la_plataforma_dice_el_renglon_que_sale_con_la_flecha() {
    let mut p = Paginas::new(&biblia(), 2);
    p.pedir(r#"{"tipo":"celular","si":true}"#);
    p.pedir(r#"{"tipo":"conMusica","si":false}"#);
    p.pedir(r#"{"tipo":"escribir","texto":"h302"}"#);
    let mut pared = p.pedir(r#"{"tipo":"ya","cual":null}"#).to_string();
    assert!(pared.contains("Grato es contar la historia"), "{pared}");
    for sigue in ["me agrada referirla", "¡Cuán bella es esa historia!"] {
        let dice = p.lejos[&(Para::Plataforma, "plataforma")]["despues"].as_str().unwrap().to_owned();
        assert!(dice.contains(sigue), "{dice}");
        assert!(!pared.contains(&dice), "{pared}");
        pared = p.pedir(r#"{"tipo":"paso","paso":1}"#).to_string();
        assert!(pared.contains(&dice), "{dice}: {pared}");
    }
}

/// La oración se ve en el panel, en la plataforma y en el celular. En el
/// proyector, nada: ni pasando por ella ni pidiéndola desde el celular.
#[test]
fn un_momento_se_ve_en_todos_lados_menos_en_el_proyector() {
    let mut p = Paginas::new(&biblia(), 2);
    p.pedir(r#"{"tipo":"celular","si":true}"#);
    p.pedir(r#"{"tipo":"escribir","texto":"jn316"}"#);
    p.pedir(r#"{"tipo":"agregar","seccion":0}"#);
    p.pedir(r#"{"tipo":"agregarMomento","seccion":0,"nombre":"Oración","quien":"Ana","minutos":3}"#);
    p.pedir(r#"{"tipo":"delPrograma","paso":1}"#);
    let vivo = p.pedir(r#"{"tipo":"enter"}"#).clone();
    assert_eq!(p.lejos[&(Para::Plataforma, "plataforma")]["sigue"]["titulo"], "Oración");
    assert_eq!(*p.pedir(r#"{"tipo":"delPrograma","paso":1}"#), vivo);
    let id = p.panel["programa"][0]["filas"][1]["id"].clone();
    for momento in [&p.panel["estado"]["momento"], &p.lejos[&(Para::Plataforma, "plataforma")]["momento"]] {
        assert_eq!((&momento["clase"], &momento["titulo"]), (&"momento".into(), &"Oración".into()), "{momento}");
        assert_eq!((&momento["detalle"], &momento["minutos"]), (&"Ana".into(), &3.into()), "{momento}");
    }
    assert_eq!(p.lejos[&(Para::Celular, "celular")]["momento"], id);
    let huella = p.lejos[&(Para::Celular, "ofrecidas")][0][1][1]["huella"].as_str().unwrap().to_owned();
    let orden = DeLejos::Fila { id: id.as_u64().unwrap() as u32, huella };
    let ahora = i64::try_from(p.culto.mesa.ahora()).unwrap();
    assert!(p.culto.de_lejos(orden, ahora).is_err());
    p.recibir();
    assert_eq!(p.proyectado, vivo);
}

/// Por turnos: a quién le toca llega a la página, arriba y con otra letra,
/// también con la letra sin remates.
#[test]
fn por_turnos_la_pagina_recibe_a_quien_le_toca() {
    for moderna in [false, true] {
        let mut p = Paginas::new(&biblia(), 2);
        p.pedir(&format!(r#"{{"tipo":"apariencia","moderna":{moderna},"centro":false}}"#));
        p.pedir(r#"{"tipo":"escribir","texto":"sal 23:1-2"}"#);
        p.pedir(r#"{"tipo":"porTurnos","id":null}"#);
        let uno = p.pedir(r#"{"tipo":"enter"}"#).clone();
        let dos = p.pedir(r#"{"tipo":"paso","paso":1}"#).clone();
        let peso = |v: &serde_json::Value| v["renglones"][0]["peso"].as_u64().unwrap();
        assert_eq!((peso(&uno), peso(&dos)), (400, 600));
        for (v, quien) in [(&uno, "Lector"), (&dos, "Todos")] {
            let r = v["renglones"].as_array().unwrap();
            let rotulo = r.iter().find(|x| x["texto"] == quien).unwrap_or_else(|| panic!("{quien}: {v}"));
            assert!(r.iter().all(|x| x["y"].as_f64() >= rotulo["y"].as_f64()), "{quien} va arriba");
        }
        assert_eq!(p.panel["estado"]["vivo"]["lugar"], "Salmos 23:2 · Todos");
    }
}

/// Los libros se nombran en el idioma de la Biblia que se lee: en el proyector,
/// en el programa ya dibujado, en la lista de libros y en el celular.
#[test]
fn los_libros_se_nombran_en_el_idioma_de_la_biblia() {
    let mut p = Paginas::new(&biblia(), 2);
    p.pedir(r#"{"tipo":"pegarCitas","texto":"Santiago 1:5","seccion":0}"#);
    assert!(p.panel["programa"].to_string().contains("Santiago 1:5"));
    let kjv = Arc::new(Biblia::incluida("kjv").unwrap());
    p.culto.mesa.leer_con(kjv, None, false);
    p.pedir(r#"{"tipo":"escribir","texto":"jn316"}"#);
    assert!(p.panel["programa"].to_string().contains("James 1:5"), "{}", p.panel["programa"]);
    assert!(p.panel["libros"].to_string().contains("Revelation"), "{}", p.panel["libros"]);
    assert_eq!(p.panel["pagina"]["titulo"], "John 3");
    assert_eq!(p.panel["estado"]["listo"]["cosa"]["titulo"], "John 3:16");
    let mandado = p.pedir(r#"{"tipo":"enter"}"#).to_string();
    assert!(mandado.contains("John 3:16") && !mandado.contains("Juan"), "{mandado}");
    // Otra Biblia no cambia lo que se ve, ni cómo lo nombra el panel.
    p.culto.mesa.leer_con(biblia(), None, false);
    assert!(p.pedir(r#"{"tipo":"escribir","texto":""}"#).to_string().contains("John 3:16"));
    assert_eq!(p.panel["estado"]["vivo"]["lugar"], "John 3:16");
    assert!(p.panel["programa"].to_string().contains("Santiago 1:5"), "{}", p.panel["programa"]);
}
