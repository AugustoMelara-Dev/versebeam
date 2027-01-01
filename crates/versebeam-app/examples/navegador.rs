//! La app de verdad servida a un Chrome, para usarla y sacarle capturas sin
//! abrir ventanas: el mismo culto, las mismas páginas y el mismo disco. Solo
//! cambia el transporte, y solo escucha en esta computadora. No va en el programa.
//!
//!   VERSEBEAM_CONFIG=/tmp/x cargo run -p versebeam-app --example navegador -- 4180 interfaz/dist-navegador

use std::collections::HashMap;
use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use versebeam_app::central::{Casa, Central};
use versebeam_app::culto::{Culto, Escritura, Medicion, Medida, Orden, Para, Que, Salida, Tarea};
use versebeam_app::red;
use versebeam_core::estado::{Pantalla, Pantallas};
use versebeam_core::mesa::Accion;
use versebeam_sistema::{medicion, oido};

#[derive(Default)]
struct Afuera {
    paginas: Mutex<HashMap<Para, Vec<Sender<String>>>>,
    /// Lo que va a contestar cada diálogo, en orden.
    elegidas: Mutex<Vec<Vec<PathBuf>>>,
    /// Dónde está la ventana de proyección y si se cerró la app.
    hechos: Mutex<Vec<String>>,
    /// La tabla de `--medir`, cuando el panel terminó.
    medicion: Mutex<String>,
}

fn tomar<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

struct Servidor(Arc<Afuera>, Arc<red::Servidor>);

impl Casa for Servidor {
    fn mandar(&self, s: Salida) {
        self.1.mandar(&s);
        let texto = format!("event: {}\ndata: {}\n\n", s.parte, s.json);
        if let Some(p) = tomar(&self.0.paginas).get_mut(&s.para) {
            p.retain(|p| p.send(texto.clone()).is_ok());
        }
    }

    fn hacer(&self, t: Tarea, central: &Arc<Central>) {
        let hecho = match t {
            Tarea::Elegir(que) => {
                let mut e = tomar(&self.0.elegidas);
                let rutas = if e.is_empty() { Vec::new() } else { e.remove(0) };
                central.con(move |c| c.elegido(que, rutas));
                format!("elegir {que:?}")
            }
            Tarea::Proyeccion(p) => format!("proyeccion {:?}", p.map(|p| p.id)),
            Tarea::Plataforma(p) => format!("plataforma {:?}", p.map(|p| p.id)),
            Tarea::Red(p) => {
                let h = format!("red {p:?}");
                self.1.hacer(p, central);
                h
            }
            Tarea::Extender => "extender".into(),
            Tarea::BajarVoz(turno) => {
                for p in [10, 60] {
                    let turno = turno.clone();
                    central.con(move |c| c.oir(oido::Aviso::Bajado(p), &turno));
                }
                "bajar la voz".into()
            }
            Tarea::Escuchar(_) => "escuchar".into(),
            Tarea::Instalar(_) => "instalar".into(),
            Tarea::Recargar(p, espera) => format!("recargar {} {}", p.nombre(), espera.as_millis()),
            Tarea::Reabrir => "reabrir".into(),
            Tarea::Salir => "salir".into(),
            Tarea::EnHilo(_) => return,
        };
        tomar(&self.0.hechos).push(hecho);
    }
}

/// Uno o dos monitores, o Windows duplicando.
fn pantallas(como: &str) -> Pantallas {
    let una = |id, x, ancho, alto| Pantalla { id, x, y: 0, ancho, alto, escala: 1.0 };
    let mut lista = vec![una(1, 0, 1366, 768)];
    match como {
        "una" | "duplicadas" => {}
        "tres" => lista.extend([una(2, 1366, 1920, 1080), una(3, 3286, 1024, 768)]),
        _ => lista.push(una(2, 1366, 1920, 1080)),
    }
    Pantallas { lista, duplicadas: como == "duplicadas", panel: Some(1) }
}

fn contestar(c: &mut TcpStream, estado: u16, tipo: &str, mas: &str, cuerpo: &[u8]) {
    let n = cuerpo.len();
    let cabeza = format!(
        "HTTP/1.1 {estado} -\r\nContent-Type: {tipo}\r\nContent-Length: {n}\r\nCache-Control: no-store\r\n{mas}\r\n"
    );
    let _ = c.write_all(&[cabeza.as_bytes(), cuerpo].concat());
}

/// Un pedido atrás de otro por la misma conexión: con una por tecla, a Windows
/// se le acaban.
fn atender(mut c: TcpStream, central: &Arc<Central>, afuera: &Arc<Afuera>, paginas: &std::path::Path, csp: &str) {
    let Ok(copia) = c.try_clone() else { return };
    let _ = c.set_nodelay(true);
    let mut leer = BufReader::new(copia);
    while pedido(&mut c, &mut leer, central, afuera, paginas, csp).is_some() {}
}

/// `None`: no viene ninguno más.
fn pedido(
    c: &mut TcpStream,
    leer: &mut BufReader<TcpStream>,
    central: &Arc<Central>,
    afuera: &Arc<Afuera>,
    paginas: &std::path::Path,
    csp: &str,
) -> Option<()> {
    let mut primera = String::new();
    if leer.read_line(&mut primera).ok()? == 0 {
        return None;
    }
    let (mut largo, mut rango) = (0, None);
    loop {
        let mut l = String::new();
        if leer.read_line(&mut l).is_err() || l.trim().is_empty() {
            break;
        }
        let Some((k, v)) = l.split_once(':') else { continue };
        match &*k.to_ascii_lowercase() {
            "content-length" => largo = v.trim().parse().unwrap_or(0),
            "range" => rango = Some(v.trim().to_owned()),
            _ => {}
        }
    }
    let mut cuerpo = vec![0; largo];
    leer.read_exact(&mut cuerpo).ok()?;
    let ruta = primera.split_whitespace().nth(1).unwrap_or("/").to_owned();
    let partes: Vec<&str> = ruta.trim_start_matches('/').splitn(3, '/').collect();
    let texto = String::from_utf8_lossy(&cuerpo).into_owned();
    match partes[..] {
        ["eventos", para] => {
            let para = Para::de(para)?;
            let (tx, rx) = channel();
            tomar(&afuera.paginas).entry(para).or_default().push(tx);
            let _ =
                c.write_all(b"HTTP/1.1 200 -\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\n\r\n");
            central.con(move |c| c.conectar(para));
            while let Ok(t) = rx.recv() {
                c.write_all(t.as_bytes()).ok()?;
            }
            return None;
        }
        ["ordenar", n, v] => match serde_json::from_str::<Orden>(&texto) {
            Ok(o) => {
                let n = Escritura(n.parse().unwrap_or(0), v.parse().unwrap_or(0));
                central.con(move |c| c.ordenar(o, n));
                contestar(c, 200, "text/plain", "", b"");
            }
            Err(e) => contestar(c, 400, "text/plain", "", e.to_string().as_bytes()),
        },
        ["medir", de] => match (Para::de(de), serde_json::from_str::<Medida>(&texto)) {
            (Some(de), Ok(m)) => {
                if let Medida::Medicion { filas } = &m {
                    let uno = |f: &Medicion| medicion::Medido {
                        que: f.que.clone(),
                        unidad: f.unidad.clone(),
                        meta: f.meta,
                        valores: f.valores.clone(),
                    };
                    *tomar(&afuera.medicion) = medicion::tabla(&filas.iter().map(uno).collect::<Vec<_>>());
                }
                central.con(move |c| c.medir(m, de));
                contestar(c, 200, "text/plain", "", b"");
            }
            _ => contestar(c, 400, "text/plain", "", texto.as_bytes()),
        },
        ["medio", id] => {
            let (tx, rx) = channel();
            let id = id.to_owned();
            central.mirar(move |c| {
                let _ = tx.send(c.fuente(&id));
            });
            let p = rx.recv().ok()?;
            let r = p.responder(rango.as_deref());
            let mas = r.rango.map(|x| format!("Content-Range: {x}\r\n")).unwrap_or_default();
            contestar(c, r.estado, r.tipo, &format!("Accept-Ranges: bytes\r\n{mas}"), &r.cuerpo);
        }
        // De acá para abajo, lo que en la app hace Windows.
        ["prueba", "pantallas", como] => {
            let p = pantallas(como);
            central.con(move |c| c.pantallas(p));
            contestar(c, 200, "text/plain", "", b"");
        }
        // Se cayó el proceso de esa página.
        ["prueba", "caer", para] => {
            if let Some(para) = Para::de(para) {
                central.con(move |c| c.se_cayo(para));
            }
            contestar(c, 200, "text/plain", "", b"");
        }
        ["prueba", "elegir"] => {
            tomar(&afuera.elegidas).push(serde_json::from_str(&texto).unwrap_or_default());
            contestar(c, 200, "text/plain", "", b"");
        }
        // Archivos soltados sobre el panel, como en `main.rs`.
        ["prueba", "soltar"] => {
            let rutas: Vec<PathBuf> = serde_json::from_str(&texto).unwrap_or_default();
            central.con(move |c| c.elegido(Que::Archivos(None), rutas));
            contestar(c, 200, "text/plain", "", b"");
        }
        // Si ya se leyó la Biblia.
        ["prueba", "leida"] => {
            let (tx, rx) = channel();
            central.mirar(move |c| {
                let _ = tx.send(!c.mesa.estado().biblia.esta_vacia());
            });
            let si = rx.recv().unwrap_or_default();
            contestar(c, 200, "text/plain", "", si.to_string().as_bytes());
        }
        ["prueba", "cerrar"] => {
            central.con(|c| c.de_la_mesa(Accion::Cerrar));
            contestar(c, 200, "text/plain", "", b"");
        }
        ["prueba", "hechos"] => {
            let h = serde_json::to_vec(&*tomar(&afuera.hechos)).unwrap_or_default();
            contestar(c, 200, "application/json", "", &h);
        }
        ["prueba", "medicion"] => {
            let t = tomar(&afuera.medicion).clone();
            contestar(c, 200, "text/plain; charset=utf-8", "", t.as_bytes());
        }
        ["prueba", "tardanzas"] => {
            let (tx, rx) = channel();
            central.mirar(move |c| {
                let _ = tx.send(serde_json::to_vec(&c.tardanzas).unwrap_or_default());
            });
            contestar(c, 200, "application/json", "", &rx.recv().unwrap_or_default());
        }
        _ => {
            let r = ruta.split('?').next().unwrap_or("/").trim_start_matches('/');
            let r = if r.is_empty() { "index.html" } else { r };
            let tipo = tipo(r);
            let politica = format!("Content-Security-Policy: {csp}\r\n");
            match std::fs::read(paginas.join(r)) {
                Ok(d) if !r.contains("..") => contestar(c, 200, tipo, &politica, &d),
                _ => contestar(c, 404, "text/plain", "", b"no esta"),
            }
        }
    }
    Some(())
}

fn tipo(r: &str) -> &'static str {
    match r.rsplit('.').next() {
        Some("html") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "text/javascript",
        Some("css") => "text/css",
        Some("svg") => "image/svg+xml",
        Some("jpg") => "image/jpeg",
        Some("wasm") => "application/wasm",
        Some("ttf") => "font/ttf",
        _ => "application/octet-stream",
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let puerto: u16 = args.next().and_then(|p| p.parse().ok()).unwrap_or(4180);
    let paginas = PathBuf::from(args.next().unwrap_or_else(|| "interfaz/dist-navegador".into()));
    let como = args.next().unwrap_or_else(|| "dos".into());
    if std::env::var_os("VERSEBEAM_CONFIG").is_none() {
        eprintln!("Falta VERSEBEAM_CONFIG: no se toca la configuración de verdad.");
        std::process::exit(2);
    }
    // Las mismas reglas de la app: lo que acá no se puede, allá tampoco.
    let conf: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).expect("tauri.conf.json");
    let csp = conf["app"]["security"]["csp"].as_str().expect("csp").to_owned();
    let csp: String = csp
        .split(';')
        .map(|d| if d.contains("default-src") { d.to_owned() } else { d.replace("medio:", "'self'") })
        .collect::<Vec<_>>()
        .join(";");

    let afuera = Arc::new(Afuera::default());
    // El servidor del celular, de verdad, pero escuchando solo acá.
    let dir = paginas.clone();
    let de_disco = move |r: &str| std::fs::read(dir.join(r)).ok().map(|d| (d, tipo(r).to_owned()));
    // Cada prueba en su puerto: con el mismo, al apagar una contestaba otra.
    let suyo = puerto.checked_sub(10_000).unwrap_or(red::PUERTO);
    let celular = red::Servidor::new(Box::new(de_disco), Some((std::net::Ipv4Addr::LOCALHOST, suyo)));
    // `VERSEBEAM_PREPARAR=video` (o vacío): lo mismo que arma `--medir`.
    if let Some(v) = std::env::var_os("VERSEBEAM_PREPARAR") {
        let d = PathBuf::from(std::env::var_os("VERSEBEAM_CONFIG").unwrap_or_default());
        medicion::preparar(&d, (!v.is_empty()).then(|| std::path::Path::new(&v))).expect("preparar");
    }
    let (mut culto, tareas) = Culto::abrir();
    culto.midiendo = std::env::var_os("VERSEBEAM_PREPARAR").map(|_| Default::default());
    let central = Central::new(culto, Servidor(afuera.clone(), celular));
    central.con(move |_| tareas);
    central.con(move |c| c.pantallas(pantallas(&como)));
    central.latir();
    let oye = TcpListener::bind(("127.0.0.1", puerto)).expect("el puerto está ocupado");
    println!("http://127.0.0.1:{puerto}/");
    for c in oye.incoming().flatten() {
        let (central, afuera, paginas, csp) = (central.clone(), afuera.clone(), paginas.clone(), csp.clone());
        std::thread::spawn(move || atender(c, &central, &afuera, &paginas, &csp));
    }
}
