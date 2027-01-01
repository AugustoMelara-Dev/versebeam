//! El servidor del wifi, con pedidos como los puede mandar cualquiera: a medias,
//! de a muchos, o de quien ya no tiene permiso.

use std::collections::HashMap;
use std::io::{Read as _, Write as _};
use std::net::{Ipv4Addr, TcpStream};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use versebeam_app::central::{Casa, Central};
use versebeam_app::culto::{Culto, Escritura, Para, Que, Salida, Tarea};
use versebeam_app::red::{PUERTO, Servidor};
use versebeam_core::Biblia;
use versebeam_core::estado::{Pantalla, Pantallas};

type Partes = Arc<Mutex<HashMap<(Para, &'static str), serde_json::Value>>>;

struct App(Arc<Servidor>, Partes);

impl Casa for App {
    fn mandar(&self, s: Salida) {
        self.0.mandar(&s);
        self.1.lock().unwrap().insert((s.para, s.parte), serde_json::from_str(&s.json).unwrap());
    }

    fn hacer(&self, t: Tarea, central: &Arc<Central>) {
        if let Tarea::Red(p) = t {
            self.0.hacer(p, central);
        }
    }
}

/// De a una: al apagar un servidor, el de otra prueba tomaría su puerto y
/// contestaría por él.
static TURNO: Mutex<()> = Mutex::new(());

struct Prueba {
    central: Arc<Central>,
    partes: Partes,
    _turno: MutexGuard<'static, ()>,
}

impl Prueba {
    /// La app con un proyector, y el celular encendido.
    fn new() -> Self {
        let turno = TURNO.lock().unwrap_or_else(PoisonError::into_inner);
        let paginas = |r: &str| (!r.contains("falta")).then(|| (r.as_bytes().to_vec(), "text/html".to_owned()));
        let servidor = Servidor::new(Box::new(paginas), Some((Ipv4Addr::LOCALHOST, PUERTO)));
        let partes = Partes::default();
        let mut culto = Culto::new(Arc::new(Biblia::rv1909()));
        let p = |id, x| Pantalla { id, x, y: 0, ancho: 1920, alto: 1080, escala: 1.0 };
        culto.pantallas(Pantallas { lista: vec![p(1, 0), p(2, 1920)], duplicadas: false, panel: Some(1) });
        let central = Central::new(culto, App(servidor, partes.clone()));
        central.latir();
        let yo = Self { central, partes, _turno: turno };
        yo.pedir(r#"{"tipo":"celular","si":true}"#);
        yo.hasta("encendido", |p| p.red("direccion").is_string());
        yo
    }

    fn pedir(&self, json: &str) {
        let o = serde_json::from_str(json).unwrap();
        self.central.con(move |c| c.ordenar(o, Escritura(0, u64::MAX)));
    }

    fn parte(&self, para: Para, parte: &'static str) -> serde_json::Value {
        self.partes.lock().unwrap().get(&(para, parte)).cloned().unwrap_or_default()
    }

    fn red(&self, que: &str) -> serde_json::Value {
        self.parte(Para::Panel, "lejos")["red"][que].clone()
    }

    fn hasta(&self, que: &str, cierto: impl Fn(&Self) -> bool) {
        let fin = Instant::now() + Duration::from_secs(10);
        while !cierto(self) {
            assert!(Instant::now() < fin, "no pasó: {que}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn proyectado(&self) -> String {
        self.parte(Para::Proyeccion, "cuadro")[1].to_string()
    }

    fn anfitrion(&self) -> String {
        self.red("direccion").as_str().unwrap().to_owned()
    }

    /// Escribe el PIN; devuelve su galleta.
    fn entrar(&self) -> String {
        let (a, pin) = (self.anfitrion(), self.red("pin"));
        let cuerpo = format!(r#"{{"pin":{pin}}}"#);
        let r = pedido(&a, "POST /entrar", &format!("Origin: http://{a}\r\nContent-Type: application/json"), &cuerpo);
        let g = r.lines().find_map(|l| l.strip_prefix("set-cookie: ")).unwrap_or_else(|| panic!("{r}"));
        g.split(';').next().unwrap().to_owned()
    }
}

fn cabeza(a: &str, que: &str, mas: &str, largo: usize) -> String {
    let mas = if mas.is_empty() { String::new() } else { format!("{mas}\r\n") };
    format!("{que} HTTP/1.1\r\nHost: {a}\r\n{mas}Content-Length: {largo}\r\nConnection: close\r\n\r\n")
}

fn conectar(a: &str) -> TcpStream {
    let c = TcpStream::connect(a).unwrap();
    c.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
    c
}

/// Lo que contesta hasta que corta.
fn leer(mut c: TcpStream) -> String {
    let mut r = Vec::new();
    let _ = c.read_to_end(&mut r);
    String::from_utf8_lossy(&r).into_owned()
}

fn pedido(a: &str, que: &str, mas: &str, cuerpo: &str) -> String {
    let mut c = conectar(a);
    write!(c, "{}{cuerpo}", cabeza(a, que, mas, cuerpo.len())).unwrap();
    leer(c)
}

fn estado(r: &str) -> u16 {
    r.split(' ').nth(1).and_then(|n| n.parse().ok()).unwrap_or(0)
}

/// Desconectar a todos vale también para lo que ya había empezado a pedir.
#[test]
fn un_pedido_a_medias_no_sale_despues_de_echarlo() {
    let p = Prueba::new();
    let (a, galleta) = (p.anfitrion(), p.entrar());
    p.pedir(r#"{"tipo":"escribir","texto":"jn316"}"#);
    p.pedir(r#"{"tipo":"enter"}"#);
    p.hasta("sale", |p| p.proyectado().contains("Juan 3:16"));
    let mas = format!("Origin: http://{a}\r\nCookie: {galleta}");
    let hora = |p: &Prueba| p.parte(Para::Celular, "hora")[0].as_i64().unwrap();
    let orden = |hora: i64| format!(r#"{{"cuando":{hora},"orden":{{"tipo":"negro"}}}}"#);

    let cuerpo = orden(hora(&p));
    let mut c = conectar(&a);
    c.write_all(cabeza(&a, "POST /orden", &mas, cuerpo.len()).as_bytes()).unwrap();
    std::thread::sleep(Duration::from_millis(200));
    let pin = p.red("pin");
    p.pedir(r#"{"tipo":"echarCelulares"}"#);
    p.hasta("otro PIN", |p| p.red("pin") != pin);
    c.write_all(cuerpo.as_bytes()).unwrap();
    assert_eq!(estado(&leer(c)), 401);
    assert!(p.proyectado().contains("Juan 3:16"), "{}", p.proyectado());
    // El que vuelve a entrar sí puede.
    let mas = format!("Origin: http://{a}\r\nCookie: {}", p.entrar());
    assert_eq!(estado(&pedido(&a, "POST /orden", &mas, &orden(hora(&p)))), 204);
}

/// Lo que se bajó a esta computadora puede ser privado. El celular lo ve recién
/// cuando el operador lo pone en el programa, y lo baja solo si está en vivo.
#[test]
fn lo_de_descargas_que_nadie_eligio_no_sale_por_el_wifi() {
    let dir = std::env::temp_dir().join(format!("versebeam-red-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (nombre, datos) in [("recibo de sueldo.pdf", "%PDF-1.4 PRIVADO"), ("foto del documento.png", "PNG PRIVADO")] {
        let r = dir.join(nombre);
        std::fs::write(&r, datos).unwrap();
        let antes = std::time::SystemTime::now() - Duration::from_secs(60);
        std::fs::File::options().write(true).open(&r).unwrap().set_modified(antes).unwrap();
    }
    let p = Prueba::new();
    let (a, mas) = (p.anfitrion(), format!("Cookie: {}", p.entrar()));
    let carpeta = dir.clone();
    p.central.con(move |c| c.elegido(Que::Semana, vec![carpeta]));
    let propuestas = |p: &Prueba| p.parte(Para::Panel, "semana")["propuestas"].as_array().cloned().unwrap_or_default();
    p.hasta("se proponen", |p| propuestas(p).len() == 2);
    let numero = |titulo: &str| {
        let x = propuestas(&p).into_iter().find(|x| x["titulo"] == titulo).unwrap();
        x["id"].as_str().unwrap().to_owned()
    };
    let (recibo, foto) = (numero("recibo de sueldo"), numero("foto del documento"));
    let pide = |id: &str| pedido(&a, &format!("GET /medio/{id}"), &mas, "");
    let busca = |q: &str| pedido(&a, &format!("GET /buscar?q={q}"), &mas, "");
    for id in [&recibo, &foto] {
        assert_eq!(estado(&pide(id)), 404, "{id}");
    }
    for (q, titulo) in [("recibo", "recibo de sueldo"), ("documento", "foto del documento")] {
        assert!(!busca(q).contains(titulo), "{}", busca(q));
    }

    // En el programa se puede buscar y mandar; todavía no lo ve nadie.
    p.pedir(&format!(r#"{{"tipo":"agregarSemana","elegidas":[{{"id":"{foto}","seccion":0}}]}}"#));
    p.hasta("está en el programa", |p| p.parte(Para::Celular, "ofrecidas").to_string().contains("foto del documento"));
    assert!(busca("documento").contains("foto del documento"), "{}", busca("documento"));
    assert_eq!(estado(&pide(&foto)), 404);
    let o = p.parte(Para::Celular, "ofrecidas")[0][1][0].clone();
    let hora = p.parte(Para::Celular, "hora")[0].as_i64().unwrap();
    let orden = format!(r#"{{"cuando":{hora},"orden":{{"tipo":"fila","id":{},"huella":{}}}}}"#, o["id"], o["huella"]);
    let r = pedido(&a, "POST /orden", &format!("Origin: http://{a}\r\n{mas}"), &orden);
    assert_eq!(estado(&r), 204, "{r}");
    let r = pide(&foto);
    assert!(estado(&r) == 200 && r.contains("image/png") && r.ends_with("PNG PRIVADO"), "{r}");
    assert_eq!(estado(&pide(&recibo)), 404, "lo demás sigue sin darse");
    // En negro el celular lo sigue mostrando, apagado: es lo que trae «Volver».
    p.pedir(r#"{"tipo":"apagar"}"#);
    p.hasta("negro", |p| p.proyectado().contains("negro"));
    assert_eq!(estado(&pide(&foto)), 200);
    // Con otra cosa en vivo ya no.
    p.pedir(r#"{"tipo":"escribir","texto":"jn316"}"#);
    p.pedir(r#"{"tipo":"enter"}"#);
    p.hasta("sale otra cosa", |p| p.proyectado().contains("Juan 3:16"));
    assert_eq!(estado(&pide(&foto)), 404);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// El celular y la plataforma dibujan lo mismo que la pared: con su fondo y su logo.
#[test]
fn el_fondo_y_el_logo_de_lo_que_esta_en_vivo_se_dan() {
    let logo = std::env::temp_dir().join(format!("versebeam-red-{}.svg", std::process::id()));
    std::fs::write(
        &logo,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="9" height="9"><path d="M1 1h5v5z"/></svg>"#,
    )
    .unwrap();
    let p = Prueba::new();
    let (a, mas) = (p.anfitrion(), format!("Cookie: {}", p.entrar()));
    let pide = |id: &str| pedido(&a, &format!("GET /medio/{id}"), &mas, "");
    let ruta = logo.clone();
    p.central.con(move |c| c.elegido(Que::Logo, vec![ruta]));
    p.pedir(r#"{"tipo":"verAjustes","si":true}"#);
    p.hasta("el logo", |p| p.parte(Para::Panel, "ajustes")["logo"].is_array());
    let suyo = p.parte(Para::Panel, "ajustes")["logo"][0].as_str().unwrap().to_owned();
    assert_eq!(estado(&pide(&suyo)), 404, "todavía no lo ve nadie");
    for o in [
        r#"{"tipo":"esquina","si":true}"#,
        r#"{"tipo":"elegirFondo","fondo":"claro"}"#,
        r#"{"tipo":"escribir","texto":"jn316"}"#,
        r#"{"tipo":"enter"}"#,
    ] {
        p.pedir(o);
    }
    for para in [Para::Celular, Para::Plataforma] {
        p.hasta("sale", |p| p.parte(para, "monitor")["logo"]["id"] == suyo.as_str());
        let fondo = p.parte(para, "monitor")["fondo"]["imagen"].as_str().unwrap().to_owned();
        for (id, tipo) in [(&suyo, "image/png"), (&fondo, "image/bmp")] {
            let r = pide(id);
            assert!(estado(&r) == 200 && r.contains(tipo), "{id}");
        }
    }
    std::fs::remove_file(&logo).unwrap();
}

/// Quien sigue el culto desde su casa también sabe cuándo leer.
#[test]
fn la_transmision_dice_a_quien_le_toca() {
    let p = Prueba::new();
    let pie = |p: &Prueba| p.parte(Para::Transmision, "transmision")["pie"].as_str().unwrap_or_default().to_owned();
    for o in [r#"{"tipo":"escribir","texto":"sal 23:1-2"}"#, r#"{"tipo":"porTurnos","id":null}"#, r#"{"tipo":"enter"}"#]
    {
        p.pedir(o);
    }
    p.hasta("el lector", |p| pie(p).starts_with("Lector · Salmos 23:1 · "));
    p.pedir(r#"{"tipo":"paso","paso":1}"#);
    p.hasta("todos", |p| pie(p).starts_with("Todos · Salmos 23:2 · "));
}

/// Alguien en el wifi abre conexiones y no pide nada: no junta más de las que
/// entran, y a los pocos segundos se le cortan. La que escucha sigue.
#[test]
fn las_conexiones_colgadas_tienen_tope_y_se_cortan() {
    let p = Prueba::new();
    let (a, galleta) = (p.anfitrion(), p.entrar());
    let mut escucha = conectar(&a);
    write!(escucha, "GET /eventos/celular HTTP/1.1\r\nHost: {a}\r\nCookie: {galleta}\r\n\r\n").unwrap();
    p.hasta("escucha", |p| p.red("aparatos") == 1);
    let colgadas: Vec<TcpStream> = (0..100)
        .map(|_| {
            let mut c = conectar(&a);
            let _ = c.write_all(b"GET / HTTP/1.1\r\nHost: ");
            c
        })
        .collect();
    std::thread::sleep(Duration::from_secs(1));
    let abierta = |c: &TcpStream| {
        c.set_nonblocking(true).unwrap();
        matches!(c.peek(&mut [0]), Err(e) if e.kind() == std::io::ErrorKind::WouldBlock)
    };
    let quedan = colgadas.iter().filter(|c| abierta(c)).count();
    assert!(quedan > 0 && quedan < 20, "quedan {quedan}");
    std::thread::sleep(Duration::from_secs(12));
    assert_eq!(colgadas.iter().filter(|c| abierta(c)).count(), 0);
    assert_eq!(estado(&pedido(&a, "GET /", "", "")), 200, "los demás pueden entrar");
    assert_eq!(p.red("aparatos"), 1, "el que escucha no se corta");
    // Y le sigue llegando la hora.
    let mut r = [0; 65536];
    escucha.set_read_timeout(Some(Duration::from_millis(50))).unwrap();
    while escucha.read(&mut r).is_ok_and(|n| n > 0) {}
    escucha.set_read_timeout(Some(Duration::from_secs(4))).unwrap();
    assert!(escucha.read(&mut r).is_ok_and(|n| n > 0));
}

/// OBS, en la misma computadora, lee lo que ve la iglesia sin escribir el PIN.
/// Nadie más: ni otra página del navegador, ni otro nombre que apunte acá, ni
/// por el wifi. Y no hay nada que mandar.
#[test]
fn la_transmision_se_lee_solo_desde_esta_computadora() {
    let p = Prueba::new();
    let aca = p.red("local").as_str().unwrap().to_owned();
    let de = |que: &str, mas: &str| estado(&pedido(&aca, que, mas, ""));
    let pagina = pedido(&aca, "GET /transmision?entera", "Sec-Fetch-Site: none", "");
    assert!(estado(&pagina) == 200 && pagina.ends_with("transmision.html"), "{pagina}");
    assert!(pagina.contains("frame-ancestors 'none'"), "{pagina}");
    assert_eq!(de("GET /assets/letra.ttf", "Sec-Fetch-Site: same-origin"), 200);

    // Lo demás no está: ni las otras páginas ni nada que cambie algo.
    for que in
        ["GET /", "GET /plataforma", "GET /index.html", "GET /eventos/celular", "GET /eventos/panel", "GET /buscar?q="]
    {
        assert_eq!(de(que, ""), 404, "{que}");
    }
    for que in ["POST /orden", "POST /entrar", "POST /transmision", "PUT /transmision"] {
        assert_eq!(de(que, &format!("Origin: http://{aca}")), 403, "{que}");
    }
    // Otra página abierta en el navegador de esta computadora.
    for mas in
        ["Origin: http://otra.example", "Origin: null", "Sec-Fetch-Site: cross-site", "Sec-Fetch-Site: same-site"]
    {
        assert_eq!(de("GET /transmision", mas), 403, "{mas}");
        assert_eq!(de("GET /eventos/transmision", mas), 403, "{mas}");
    }
    // Un nombre de otro sitio que ahora apunta a esta computadora.
    let puerto = aca.split(':').nth(1).unwrap();
    for nombre in [format!("otra.example:{puerto}"), format!("localhost:{puerto}")] {
        let mut c = conectar(&aca);
        c.write_all(cabeza(&nombre, "GET /eventos/transmision", "", 0).as_bytes()).unwrap();
        assert_eq!(estado(&leer(c)), 403, "{nombre}");
    }
    // Por el wifi no se da, ni con el PIN.
    let (a, galleta) = (p.anfitrion(), p.entrar());
    for que in ["GET /transmision", "GET /eventos/transmision"] {
        assert_eq!(estado(&pedido(&a, que, &format!("Cookie: {galleta}"), "")), 404, "{que}");
    }

    // Llega lo que está en vivo, y «Desconectar a todos» no lo saca del aire.
    let mut c = conectar(&aca);
    c.set_read_timeout(Some(Duration::from_millis(100))).unwrap();
    write!(c, "GET /eventos/transmision HTTP/1.1\r\nHost: {aca}\r\n\r\n").unwrap();
    let todo = std::cell::RefCell::new(String::new());
    let lee = |c: &mut TcpStream, que: &str| {
        let (fin, mut b) = (Instant::now() + Duration::from_secs(5), [0; 65536]);
        while !todo.borrow().contains(que) {
            assert!(Instant::now() < fin, "no llegó {que}: {}", todo.borrow());
            if let Ok(n) = c.read(&mut b) {
                todo.borrow_mut().push_str(&String::from_utf8_lossy(&b[..n]));
            }
        }
    };
    lee(&mut c, "event: hora");
    let pin = p.red("pin");
    p.pedir(r#"{"tipo":"echarCelulares"}"#);
    p.hasta("otro PIN", |p| p.red("pin") != pin);
    p.pedir(r#"{"tipo":"escribir","texto":"jn316"}"#);
    p.pedir(r#"{"tipo":"enter"}"#);
    lee(&mut c, "Juan 3:16");
    assert_eq!(p.red("aparatos"), 0, "no cuenta como un celular");

    // Apagado, no contesta nadie.
    p.pedir(r#"{"tipo":"celular","si":false}"#);
    p.hasta("apagado", |_| TcpStream::connect(&aca).is_err());
}
