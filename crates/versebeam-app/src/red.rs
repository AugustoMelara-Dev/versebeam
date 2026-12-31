//! El servidor para el celular y la tablet de la plataforma. Está apagado hasta
//! que el operador lo enciende, y escucha solo en la red de la iglesia. Vive en
//! su propio hilo: si el wifi se corta o alguien lo llena de pedidos, el culto
//! ni se entera (`docs/adr/0011-la-red-local.md`).

use crate::central::Central;
use crate::culto::{self, DeLejos, Para, PedidoRed, Salida};
use crate::puerta::{Entrada, Puerta};
use axum::body::Bytes;
use axum::extract::{ConnectInfo, DefaultBodyLimit, Path, Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, Uri, header};
use axum::middleware::{self, Next};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use std::collections::HashMap;
use std::convert::Infallible;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use tokio::net::TcpListener;
use tokio::sync::{mpsc, oneshot};
use versebeam_core::textos::t;

/// El primero libre desde acá. Siempre el mismo: el cortafuegos pregunta una
/// vez, y el celular puede guardar la dirección.
const PUERTO: u16 = 8316;
/// Cuánto puede atrasarse un aparato antes de cortarle: vuelve a entrar solo y
/// recibe lo de ahora, no lo de antes.
const MAX_ATRASO: usize = 256;
const GALLETA: &str = "versebeam";
/// Las páginas que se dan afuera. Las del operador, no.
const PAGINAS: [(&str, &str); 2] = [("/", "celular.html"), ("/plataforma", "plataforma.html")];
const POLITICA: &str = "default-src 'self'; img-src 'self' data: blob:; font-src 'self' data: blob:; \
     style-src 'self' 'unsafe-inline'; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self' blob:; \
     object-src 'none'; frame-src 'none'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'";

/// Un archivo de las páginas: su contenido y qué es.
pub type Paginas = Box<dyn Fn(&str) -> Option<(Vec<u8>, String)> + Send + Sync>;

struct Oyente {
    para: Para,
    clave: String,
    cola: mpsc::Sender<Event>,
}

pub struct Servidor {
    paginas: Paginas,
    /// Solo para probar: escucha acá y no en la red.
    fija: Option<Ipv4Addr>,
    puerta: Mutex<Puerta>,
    oyentes: Mutex<Vec<Oyente>>,
    /// Cambió algo que el panel muestra.
    cambio: tokio::sync::Notify,
    /// Soltarlo apaga el que está andando.
    andando: Mutex<Option<oneshot::Sender<()>>>,
}

fn tomar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Lo que cada pedido necesita saber.
#[derive(Clone)]
struct Mostrador {
    servidor: Arc<Servidor>,
    central: Arc<Central>,
    /// La dirección escrita en el navegador tiene que ser esta.
    direccion: Arc<str>,
    /// Lo que cambia y hay que contarle al panel.
    contar: Arc<dyn Fn() + Send + Sync>,
}

impl Servidor {
    pub fn new(paginas: Paginas, fija: Option<Ipv4Addr>) -> Arc<Self> {
        Arc::new(Self {
            paginas,
            fija,
            puerta: Mutex::default(),
            oyentes: Mutex::default(),
            cambio: tokio::sync::Notify::new(),
            andando: Mutex::default(),
        })
    }

    pub fn hacer(self: &Arc<Self>, p: PedidoRed, central: &Arc<Central>) {
        match p {
            PedidoRed::Encender(ip) => {
                self.apagar();
                let (tx, rx) = oneshot::channel();
                *tomar(&self.andando) = Some(tx);
                let (yo, central) = (self.clone(), central.clone());
                let ip = ip.and_then(|ip| ip.parse().ok());
                std::thread::spawn(move || yo.vivir(&central, ip, rx));
            }
            PedidoRed::Apagar => {
                self.apagar();
                tomar(&self.puerta).echar();
            }
            PedidoRed::Echar => {
                tomar(&self.puerta).echar();
                tomar(&self.oyentes).clear();
                self.cambio.notify_one();
            }
        }
    }

    fn apagar(&self) {
        *tomar(&self.andando) = None;
        tomar(&self.oyentes).clear();
    }

    /// Le manda una parte a los aparatos que la escuchan. No espera a nadie: al
    /// que no la recibe se le corta.
    pub fn mandar(&self, s: &Salida) {
        if matches!(s.para, Para::Plataforma | Para::Celular) {
            let e = Event::default().event(s.parte).data(&s.json);
            tomar(&self.oyentes).retain(|o| o.para != s.para || o.cola.try_send(e.clone()).is_ok());
        }
    }

    fn vivir(self: &Arc<Self>, central: &Arc<Central>, elegida: Option<Ipv4Addr>, mut fin: oneshot::Receiver<()>) {
        let Ok(rt) = tokio::runtime::Builder::new_current_thread().enable_all().build() else { return };
        rt.block_on(async {
            tokio::select! {
                _ = &mut fin => {}
                () = self.escuchar(central, elegida) => {}
            }
        });
        // Con esto se cortan todas las conexiones que quedaban.
        rt.shutdown_background();
    }

    async fn escuchar(self: &Arc<Self>, central: &Arc<Central>, elegida: Option<Ipv4Addr>) {
        loop {
            let hay = self.fija.map_or_else(direcciones, |ip| vec![ip]);
            let ip = elegida.filter(|ip| hay.contains(ip)).or(hay.first().copied());
            let contar = self.cuenta(central, ip, hay);
            let Some(ip) = ip else {
                contar(None, Some(t("celular.sin_red")));
                tokio::time::sleep(Duration::from_secs(2)).await;
                continue;
            };
            let Some((oye, donde)) = ocupar(ip).await else {
                contar(None, Some(t("celular.sin_puerto")));
                tokio::time::sleep(Duration::from_secs(5)).await;
                continue;
            };
            let direccion: Arc<str> = donde.to_string().into();
            let d = direccion.clone();
            let contar: Arc<dyn Fn() + Send + Sync> = Arc::new(move || contar(Some(&d), None));
            contar();
            let m = Mostrador { servidor: self.clone(), central: central.clone(), direccion, contar };
            let app = rutas(m.clone()).into_make_service_with_connect_info::<SocketAddr>();
            tokio::select! {
                _ = async { axum::serve(oye, app).await } => {}
                () = self.se_fue(ip, &m) => {}
            }
            tomar(&self.oyentes).clear();
        }
    }

    /// Termina cuando esta computadora ya no tiene esa dirección: se cortó el
    /// wifi o cambió de red. De paso, cuenta cuando se puede volver a entrar.
    async fn se_fue(&self, ip: Ipv4Addr, m: &Mostrador) {
        loop {
            let _ = tokio::time::timeout(Duration::from_secs(3), self.cambio.notified()).await;
            (m.contar)();
            if self.fija.is_none() && !direcciones().contains(&ip) {
                return;
            }
        }
    }

    /// Le cuenta al panel cómo está todo, si cambió.
    fn cuenta(
        self: &Arc<Self>,
        central: &Arc<Central>,
        ip: Option<Ipv4Addr>,
        hay: Vec<Ipv4Addr>,
    ) -> impl Fn(Option<&str>, Option<&str>) + Send + Sync + use<> {
        let (yo, central, ultima) = (self.clone(), central.clone(), Mutex::new(None));
        let otras: Vec<String> = hay.iter().filter(|x| Some(**x) != ip).map(ToString::to_string).collect();
        move |direccion, problema| {
            let r = {
                let p = tomar(&yo.puerta);
                culto::Red {
                    direccion: direccion.map(str::to_owned),
                    otras: otras.clone(),
                    pin: p.pin().to_owned(),
                    aparatos: p.conectados(),
                    espera: p.espera(Instant::now()),
                    problema: problema.map(str::to_owned),
                }
            };
            let mut u = tomar(&ultima);
            if u.as_ref() != Some(&r) {
                *u = Some(r.clone());
                central.con(move |c| c.red(r));
            }
        }
    }
}

/// Las direcciones de esta computadora en redes de casa, primero la que se usa
/// para salir. Las de afuera, las VPN y las apagadas no.
fn direcciones() -> Vec<Ipv4Addr> {
    let mut v: Vec<Ipv4Addr> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .iter()
        .filter(|i| i.is_oper_up() && !i.is_p2p())
        .filter_map(|i| match i.ip() {
            IpAddr::V4(ip) if ip.is_private() => Some(ip),
            _ => None,
        })
        .collect();
    let principal = principal();
    v.sort_by_key(|ip| (Some(*ip) != principal, *ip));
    v.dedup();
    v
}

/// «Conectar» un UDP no manda nada: solo dice por dónde se saldría.
fn principal() -> Option<Ipv4Addr> {
    let s = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    s.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
    match s.local_addr().ok()?.ip() {
        IpAddr::V4(ip) => Some(ip),
        IpAddr::V6(_) => None,
    }
}

async fn ocupar(ip: Ipv4Addr) -> Option<(TcpListener, SocketAddr)> {
    // Al apagar y encender seguido, el de antes tarda un momento en soltarlo.
    let puertos = std::iter::repeat_n(PUERTO, 10).chain(PUERTO + 1..PUERTO + 40);
    for p in puertos {
        if let Ok(l) = TcpListener::bind((ip, p)).await {
            let donde = l.local_addr().ok()?;
            return Some((l, donde));
        }
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
    None
}

// ---- Los pedidos ----

fn rutas(m: Mostrador) -> Router {
    let con_clave = Router::new()
        .route("/eventos/{para}", get(eventos))
        .route("/orden", post(orden))
        .route("/buscar", get(buscar))
        .route("/medio/{id}", get(medio))
        .route_layer(middleware::from_fn_with_state(m.clone(), con_clave));
    Router::new()
        .route("/entrar", post(entrar))
        .merge(con_clave)
        .fallback(pagina)
        .layer(DefaultBodyLimit::max(4096))
        .layer(middleware::from_fn_with_state(m.clone(), de_esta_red))
        .with_state(m)
}

fn no(estado: StatusCode, texto: &str) -> Response {
    (estado, [(header::CONTENT_TYPE, "text/plain; charset=utf-8")], texto.to_owned()).into_response()
}

/// Lo primero: viene de esta red, escribió esta dirección y, si pide un cambio,
/// lo pide esta misma página y no otra abierta en el mismo celular.
async fn de_esta_red(
    State(m): State<Mostrador>,
    ConnectInfo(de): ConnectInfo<SocketAddr>,
    pedido: Request,
    sigue: Next,
) -> Response {
    let cerca = match de.ip() {
        IpAddr::V4(ip) => ip.is_private() || (ip.is_loopback() && m.servidor.fija.is_some()),
        IpAddr::V6(_) => false,
    };
    let h = pedido.headers();
    let dice = |c| h.get(c).and_then(|v: &HeaderValue| v.to_str().ok());
    let anfitrion = dice(header::HOST) == Some(&*m.direccion);
    let de_aca = dice(header::ORIGIN).and_then(|o| o.strip_prefix("http://")) == Some(&*m.direccion);
    if !cerca || !anfitrion || !(pedido.method().is_safe() || de_aca) {
        return no(StatusCode::FORBIDDEN, "");
    }
    let mut r = sigue.run(pedido).await;
    let h = r.headers_mut();
    for (k, v) in [
        (header::CONTENT_SECURITY_POLICY, POLITICA),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::REFERRER_POLICY, "no-referrer"),
    ] {
        h.insert(k, HeaderValue::from_static(v));
    }
    h.entry(header::CACHE_CONTROL).or_insert(HeaderValue::from_static("no-store"));
    r
}

fn clave(h: &HeaderMap) -> Option<&str> {
    let todas = h.get_all(header::COOKIE).iter().filter_map(|v| v.to_str().ok()).flat_map(|v| v.split(';'));
    todas.filter_map(|g| g.trim().split_once('=')).find(|(k, _)| *k == GALLETA).map(|(_, v)| v)
}

async fn con_clave(State(m): State<Mostrador>, pedido: Request, sigue: Next) -> Response {
    let pasa = clave(pedido.headers()).is_some_and(|c| tomar(&m.servidor.puerta).conoce(c));
    if pasa { sigue.run(pedido).await } else { no(StatusCode::UNAUTHORIZED, "") }
}

#[derive(Deserialize)]
struct Pin {
    pin: String,
}

async fn entrar(State(m): State<Mostrador>, Json(p): Json<Pin>) -> Response {
    let r = tomar(&m.servidor.puerta).entrar(&p.pin, Instant::now());
    (m.contar)();
    match r {
        Entrada::Pasa(c) => {
            let g = format!("{GALLETA}={c}; Path=/; HttpOnly; SameSite=Strict; Max-Age=43200");
            (StatusCode::OK, [(header::SET_COOKIE, g)], "").into_response()
        }
        Entrada::Mal => no(StatusCode::FORBIDDEN, "mal"),
        Entrada::Espera(s) => no(StatusCode::TOO_MANY_REQUESTS, &s.to_string()),
        Entrada::Llena => no(StatusCode::CONFLICT, "llena"),
    }
}

/// Al soltarse, ese aparato ya no está escuchando.
struct Escucha {
    m: Mostrador,
    clave: String,
}

impl Drop for Escucha {
    fn drop(&mut self) {
        tomar(&self.m.servidor.puerta).escucha(&self.clave, false);
        (self.m.contar)();
    }
}

async fn eventos(State(m): State<Mostrador>, Path(para): Path<String>, h: HeaderMap) -> Response {
    let para = Para::de(&para).filter(|p| matches!(p, Para::Plataforma | Para::Celular));
    let (Some(para), Some(clave)) = (para, clave(&h)) else { return no(StatusCode::NOT_FOUND, "") };
    let (cola, rx) = mpsc::channel(MAX_ATRASO);
    {
        let mut o = tomar(&m.servidor.oyentes);
        // Una pestaña vieja que quedó colgada deja su lugar.
        o.retain(|o| !o.cola.is_closed());
        if o.iter().filter(|o| o.clave == clave).count() >= 4
            && let Some(i) = o.iter().position(|o| o.clave == clave)
        {
            o.remove(i);
        }
        o.push(Oyente { para, clave: clave.to_owned(), cola });
    }
    tomar(&m.servidor.puerta).escucha(clave, true);
    (m.contar)();
    m.central.con(move |c| c.conectar(para));
    let escucha = Escucha { clave: clave.to_owned(), m };
    let s = futures_util::stream::unfold((rx, escucha), |(mut rx, e)| async move {
        rx.recv().await.map(|x| (Ok::<_, Infallible>(x), (rx, e)))
    });
    Sse::new(s).keep_alive(KeepAlive::new().interval(Duration::from_secs(10))).into_response()
}

#[derive(Deserialize)]
struct Carta {
    cuando: i64,
    orden: DeLejos,
}

async fn orden(State(m): State<Mostrador>, cuerpo: Bytes) -> Response {
    let Ok(c) = serde_json::from_slice::<Carta>(&cuerpo) else { return no(StatusCode::BAD_REQUEST, "") };
    match culto::preguntar(&m.central, move |x| x.de_lejos(c.orden, c.cuando)).await {
        Ok(Ok(())) => StatusCode::NO_CONTENT.into_response(),
        Ok(Err(e)) => no(StatusCode::CONFLICT, &e),
        Err(_) => no(StatusCode::INTERNAL_SERVER_ERROR, ""),
    }
}

async fn buscar(State(m): State<Mostrador>, Query(q): Query<HashMap<String, String>>) -> Response {
    let q = q.get("q").cloned().unwrap_or_default();
    match culto::preguntar(&m.central, move |x| x.buscar_de_lejos(&q)).await {
        Ok(Ok(hay)) => Json(hay).into_response(),
        Ok(Err(e)) => no(StatusCode::NOT_FOUND, &e),
        Err(_) => no(StatusCode::INTERNAL_SERVER_ERROR, ""),
    }
}

/// Las imágenes de lo que se ve. Los videos no viajan por el wifi: de esos va
/// la foto chica que ya manda la proyección.
async fn medio(State(m): State<Mostrador>, Path(id): Path<String>) -> Response {
    let Ok(p) = culto::preguntar(&m.central, move |x| x.fuente(&id)).await else {
        return no(StatusCode::INTERNAL_SERVER_ERROR, "");
    };
    if p.es_largo() {
        return no(StatusCode::NOT_FOUND, "");
    }
    match tokio::task::spawn_blocking(move || p.responder(None)).await {
        Ok(r) => {
            let estado = StatusCode::from_u16(r.estado).unwrap_or(StatusCode::NOT_FOUND);
            (estado, [(header::CONTENT_TYPE, r.tipo)], r.cuerpo).into_response()
        }
        Err(_) => no(StatusCode::INTERNAL_SERVER_ERROR, ""),
    }
}

async fn pagina(State(m): State<Mostrador>, uri: Uri) -> Response {
    let r = uri.path();
    let archivo = PAGINAS.iter().find(|(p, _)| *p == r).map(|(_, a)| *a);
    let suelto = r.strip_prefix('/').filter(|r| r.starts_with("assets/") || r.starts_with("pdf/"));
    let archivo = archivo.or(suelto).filter(|a| !a.contains(".."));
    match archivo.and_then(|a| (m.servidor.paginas)(a)) {
        Some((datos, tipo)) => {
            // El nombre de los de `assets` cambia con su contenido.
            let guarda = if r.starts_with("/assets/") { "public, max-age=31536000, immutable" } else { "no-store" };
            ([(header::CONTENT_TYPE, tipo.as_str()), (header::CACHE_CONTROL, guarda)], datos).into_response()
        }
        None => no(StatusCode::NOT_FOUND, ""),
    }
}
