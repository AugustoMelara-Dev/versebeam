//! Guardar y leer, con la app entera y un disco de verdad. Lo que tarda en otro
//! hilo lo termina la prueba cuando quiere: así se ve qué pasa si el operador
//! toca algo antes, o si dos lecturas llegan al revés.

use std::path::{Path, PathBuf};
use versebeam_app::culto::{Culto, Escritura, Luego, Orden, Para, Que, Tarea};
use versebeam_core::estado::{Pantalla, Pantallas};
use versebeam_sistema::reloj;

type Lectura = Box<dyn FnOnce() -> Luego + Send>;

/// La app abierta, con los hilos en la mano.
struct App {
    c: Culto,
    salio: bool,
    avisos: Vec<String>,
}

fn hilos(t: Vec<Tarea>) -> Vec<Lectura> {
    t.into_iter().filter_map(|t| if let Tarea::EnHilo(f) = t { Some(f) } else { None }).collect()
}

impl App {
    /// Abierta y sin terminar de leer.
    fn abriendo() -> (Self, Vec<Lectura>) {
        let (mut c, t) = Culto::abrir();
        let p = |id, x| Pantalla { id, x, y: 0, ancho: 1366, alto: 768, escala: 1.0 };
        c.pantallas(Pantallas { lista: vec![p(1, 0), p(2, 1366)], duplicadas: false, panel: Some(1) });
        (Self { c, salio: false, avisos: Vec::new() }, hilos(t))
    }

    fn abrir() -> Self {
        let (mut a, t) = Self::abriendo();
        a.terminar(t);
        a
    }

    fn anotar(&mut self, t: Vec<Tarea>) -> Vec<Lectura> {
        self.salio |= t.iter().any(|t| matches!(t, Tarea::Salir));
        self.avisos.extend(self.c.mesa.aviso().map(|a| a.texto.clone()));
        hilos(t)
    }

    /// Termina esas lecturas, en ese orden, y todo lo que venga detrás.
    fn terminar(&mut self, mut t: Vec<Lectura>) {
        loop {
            let d = self.c.despues();
            t.extend(self.anotar(d));
            if t.is_empty() {
                return;
            }
            let luego = t.remove(0)();
            let mas = luego(&mut self.c);
            t.extend(self.anotar(mas));
        }
    }

    /// Lo pide y no lo termina.
    fn empezar(&mut self, json: &str) -> Vec<Lectura> {
        let o: Orden = serde_json::from_str(json).unwrap_or_else(|e| panic!("{json}: {e}"));
        let t = self.c.ordenar(o, Escritura(0, u64::MAX));
        self.anotar(t)
    }

    fn pedir(&mut self, json: &str) {
        let t = self.empezar(json);
        self.terminar(t);
    }

    fn usar(&mut self, cual: &str, segunda: bool) -> Vec<Lectura> {
        self.empezar(&format!(r#"{{"tipo":"usarBiblia","cual":"{cual}","segunda":{segunda}}}"#))
    }

    fn elegir(&mut self, que: Que, ruta: &Path) -> Vec<Lectura> {
        let t = self.c.elegido(que, vec![ruta.to_path_buf()]);
        self.anotar(t)
    }

    /// Un anuncio al programa: no necesita la Biblia.
    fn anuncio(&mut self, titulo: &str) -> Vec<Lectura> {
        self.empezar(&format!(
            r#"{{"tipo":"agregarAviso","seccion":1,"titulo":"{titulo}","texto":"Texto de {titulo}"}}"#
        ))
    }

    fn mandar(&mut self, que: &str) -> Vec<Lectura> {
        self.pasar_el_tiempo(2_000);
        let mut t = self.empezar(&format!(r#"{{"tipo":"escribir","texto":"{que}"}}"#));
        t.extend(self.empezar(r#"{"tipo":"ya","cual":null}"#));
        assert!(self.c.mesa.al_aire(), "no se mandó {que}");
        t
    }

    fn pasar_el_tiempo(&mut self, ms: u64) {
        self.c.mesa.tic(self.c.mesa.ahora() + ms);
    }

    /// La X. Devuelve si cerró.
    fn cerrar(&mut self) -> bool {
        self.empezar(r#"{"tipo":"cerrar"}"#);
        self.salio
    }

    fn filas(&self) -> Vec<String> {
        self.c.mesa.programa.filas().map(|f| f.cosa.titulo()).collect()
    }

    /// Las dos Biblias, y si salen las dos.
    fn biblias(&self) -> (String, String, bool) {
        let e = self.c.mesa.estado();
        (e.biblia.nombre.clone(), e.segunda.as_ref().map_or_else(String::new, |b| b.nombre.clone()), e.doble)
    }

    fn proyector(&mut self) -> String {
        self.c.novedades();
        format!("{:?}", self.c.cuadro())
    }

    /// Lo que dice el panel de lo que no se pudo guardar.
    fn sin_guardar(&mut self) -> Option<String> {
        self.c.conectar(Para::Panel);
        let s = self.c.novedades().into_iter().find(|s| s.parte == "sinGuardar").expect("la parte sinGuardar");
        (s.json != "null").then_some(s.json)
    }
}

fn nombre(id: &str) -> String {
    let i = versebeam_core::biblia::INCLUIDAS.iter().find(|i| i.id == id).expect("incluida");
    i.nombre.to_owned()
}

fn lee(dir: &Path, r: &str) -> String {
    std::fs::read_to_string(dir.join(r)).unwrap_or_default()
}

fn biblia_de(dir: &Path, n: &str) -> PathBuf {
    let r = dir.join(format!("{n}.txt"));
    std::fs::write(&r, format!("#nombre: {n}\nJuan 3:16\tTexto de {n}.\n")).expect("biblia");
    r
}

/// Lo agrega y lo manda desde su fila: el programa de hoy ya se usó.
fn usar(a: &mut App, cita: &str) {
    a.pedir(&format!(r#"{{"tipo":"pegarCitas","texto":"{cita}","seccion":0}}"#));
    let id = a.c.mesa.programa.filas().next_back().expect("fila").id;
    a.pedir(&format!(r#"{{"tipo":"tocarFila","id":{id}}}"#));
    a.pasar_el_tiempo(2_000);
    a.pedir(r#"{"tipo":"enter"}"#);
    assert!(a.c.mesa.ultimo().is_some(), "no se usó");
}

/// Una carpeta en el lugar del archivo: escribirlo falla.
fn trabar(dir: &Path, r: &str) {
    let _ = std::fs::remove_file(dir.join(r));
    std::fs::create_dir_all(dir.join(r).join("x")).expect("trabar");
}

fn lo_tocado_mientras_se_lee_se_suma(dir: &Path) {
    let mut v = App::abrir();
    v.pedir(r#"{"tipo":"pegarCitas","texto":"Salmos 23:1\nJuan 3:16","seccion":0}"#);
    v.pedir(
        r#"{"tipo":"guardarCancion","antes":null,"titulo":"Canto","autor":"","letra":"la del viernes","pie":false}"#,
    );
    v.pedir(r#"{"tipo":"guardarCancion","antes":null,"titulo":"Otro","autor":"","letra":"otra","pie":false}"#);
    let viernes = v.filas();

    let (mut a, lectura) = App::abriendo();
    let mut t = a.anuncio("Bienvenida");
    t.extend(a.empezar(
        r#"{"tipo":"guardarCancion","antes":null,"titulo":"Canto","autor":"","letra":"la de hoy","pie":false}"#,
    ));
    t.extend(a.empezar(r#"{"tipo":"letra","paso":1}"#));
    t.extend(a.empezar(r#"{"tipo":"elegirFondo","fondo":"claro"}"#));
    // Algo en el proyector antes de terminar: leer no lo toca.
    t.extend(a.mandar("h61"));
    let (letra, se_ve) = (a.c.mesa.preferencias().tamano, a.proyector());
    t.extend(lectura);
    a.terminar(t);
    assert_eq!(a.proyector(), se_ve, "leer cambió el proyector");
    let todo = [&viernes[..], &["Bienvenida".to_owned()]].concat();
    assert_eq!(a.filas(), todo, "el programa preparado no está");
    assert_eq!(a.c.mesa.preferencias().tamano, letra, "la letra volvió a la de antes");
    assert!(lee(dir, "preferencias.txt").contains("fondo\tclaro"), "{}", lee(dir, "preferencias.txt"));
    let programa = lee(dir, "programa.txt");
    assert!(programa.contains("Bienvenida") && programa.contains("Salmos"), "{programa}");
    let canciones = lee(dir, "canciones.txt");
    assert!(canciones.contains("la de hoy") && canciones.contains("otra"), "{canciones}");
    assert!(!canciones.contains("la del viernes"), "la canción recién corregida volvió a la de antes");
    // Deshacer saca lo de hoy, no lo del viernes.
    a.pedir(r#"{"tipo":"deshacer"}"#);
    assert_eq!(a.filas(), viernes);
}

fn la_x_espera_a_que_se_lea(dir: &Path) {
    let (mut a, lectura) = App::abriendo();
    let t = a.anuncio("Despedida");
    assert!(!a.cerrar(), "cerró sin guardar lo de recién");
    a.terminar([t, lectura].into_iter().flatten().collect());
    assert!(a.salio, "después de leer no cerró");
    assert!(lee(dir, "programa.txt").contains("Despedida"));

    // Si siguió trabajando, ya no quiere cerrar.
    let (mut a, lectura) = App::abriendo();
    assert!(!a.cerrar());
    let t = a.anuncio("Otra");
    a.terminar([t, lectura].into_iter().flatten().collect());
    assert!(!a.salio, "cerró mientras se trabajaba");

    // Si no termina de leer, la segunda X cierra igual.
    let (mut a, _lectura) = App::abriendo();
    assert!(!a.cerrar() && a.cerrar());
}

fn la_guia_cerrada_mientras_se_lee_no_vuelve(dir: &Path) {
    std::fs::remove_file(dir.join("preferencias.txt")).expect("primera vez");
    let (mut a, mut t) = App::abriendo();
    t.truncate(1);
    t.extend(a.empezar(r#"{"tipo":"cerrarGuia"}"#));
    t.reverse();
    a.terminar(t);
    assert!(dir.join("preferencias.txt").exists(), "la guía volvería la próxima vez");
}

fn gana_la_ultima_biblia_elegida(dir: &Path) {
    let mut a = App::abrir();
    let libre = a.usar("libre", false);
    let base = a.usar("rv1909", false);
    a.terminar([base, libre].into_iter().flatten().collect());
    assert_eq!(a.biblias().0, "Reina-Valera 1909", "volvió la que se leyó tarde");

    let libre = a.usar("libre", false);
    let gomez = a.usar("gomez", false);
    a.terminar([gomez, libre].into_iter().flatten().collect());
    assert_eq!(a.biblias().0, nombre("gomez"));

    // Una de cada lado: valen las dos, en cualquier orden.
    for al_reves in [false, true] {
        let mut a = App::abrir();
        let mut t = [a.usar("libre", false), a.usar("kjv", true)];
        if al_reves {
            t.reverse();
        }
        a.terminar(t.into_iter().flatten().collect());
        assert_eq!(a.biblias(), (nombre("libre"), nombre("kjv"), true), "{al_reves}");
        // «Quitar» también es una elección: la que se está leyendo no vuelve.
        let t = a.usar("gomez", true);
        let q = a.empezar(r#"{"tipo":"quitarSegunda"}"#);
        a.terminar([q, t].into_iter().flatten().collect());
        assert_eq!(a.biblias(), (nombre("libre"), "Reina-Valera 1909".into(), false), "{al_reves}");
        a.pedir(r#"{"tipo":"usarBiblia","cual":"rv1909"}"#);
        a.pedir(r#"{"tipo":"quitarSegunda"}"#);
    }

    // Dos clics en la misma no la ponen de los dos lados.
    let mut a = App::abrir();
    let t = [a.usar("gomez", false), a.usar("gomez", false)];
    a.terminar(t.into_iter().flatten().collect());
    assert_eq!(a.biblias(), (nombre("gomez"), "Reina-Valera 1909".into(), false));
    // Un archivo con el nombre de la que ya está, tampoco.
    let x = biblia_de(dir, "Igual");
    for segunda in [false, true] {
        let t = a.elegir(Que::Biblia { segunda }, &x);
        a.terminar(t);
        let (p, s, _) = a.biblias();
        assert_ne!(p, s);
        assert_eq!(p, "Igual");
    }
}

fn gana_la_elegida_mientras_se_abre(_: &Path) {
    let mut v = App::abrir();
    v.pedir(r#"{"tipo":"usarBiblia","cual":"gomez"}"#);
    // Elegida antes de terminar de leer: ni la base ni la guardada la pisan.
    let (mut a, lectura) = App::abriendo();
    let libre = a.usar("libre", false);
    a.terminar([libre, lectura].into_iter().flatten().collect());
    assert_eq!(a.biblias(), (nombre("libre"), "Reina-Valera 1909".into(), false));
    assert!(!a.c.mesa.estado().segunda.as_ref().expect("la de siempre").esta_vacia(), "quedó la de arranque, vacía");
    assert_eq!(App::abrir().biblias().0, nombre("libre"));

    // La de siempre, pedida sin terminar de leerla, no se pone vacía.
    let (mut a, lectura) = App::abriendo();
    let t = a.usar("libre", false);
    a.terminar(t);
    let t = a.usar("rv1909", true);
    a.terminar(t);
    let t = a.usar("kjv", true);
    a.terminar(t);
    let t = a.usar("rv1909", false);
    a.terminar([lectura, t].into_iter().flatten().collect());
    let e = a.c.mesa.estado();
    assert!(!e.biblia.esta_vacia() && e.segunda.as_ref().is_none_or(|s| !s.esta_vacia()), "{:?}", a.biblias());
}

fn gana_el_ultimo_himnario_y_el_ultimo_fondo(dir: &Path) {
    let carpeta = |n: &str| {
        let d = dir.join(n);
        std::fs::create_dir_all(&d).expect("himnario");
        std::fs::write(d.join("901 Inventado.txt"), "letra inventada\n").expect("himno");
        d
    };
    let (usb, otra) = (carpeta("usb"), carpeta("otra"));
    let mut a = App::abrir();
    let t = [a.elegir(Que::Himnario, &usb), a.elegir(Que::Himnario, &otra)];
    a.terminar(t.into_iter().rev().flatten().collect());
    assert!(lee(dir, "opciones.txt").contains(&*otra.to_string_lossy()), "{}", lee(dir, "opciones.txt"));
    let t = a.empezar(r#"{"tipo":"leerHimnario"}"#);
    let q = a.empezar(r#"{"tipo":"quitarHimnario"}"#);
    a.terminar([q, t].into_iter().flatten().collect());
    assert!(!lee(dir, "opciones.txt").contains("himnario"), "volvió el que se quitó");
    // El de la última vez no le gana al que se eligió mientras abría.
    let t = a.elegir(Que::Himnario, &usb);
    a.terminar(t);
    let (mut b, lectura) = App::abriendo();
    let t = b.elegir(Que::Himnario, &otra);
    b.terminar([t, lectura].into_iter().flatten().collect());
    assert!(lee(dir, "opciones.txt").contains(&*otra.to_string_lossy()), "volvió el de la última vez");

    let foto = dir.join("foto.png");
    image::RgbImage::from_pixel(64, 36, image::Rgb([9, 90, 40])).save(&foto).expect("foto");
    let t = a.elegir(Que::Foto, &foto);
    let c = a.empezar(r##"{"tipo":"color","hex":"#103050"}"##);
    let color = a.c.propio();
    a.terminar([c, t].into_iter().flatten().collect());
    assert_eq!(a.c.propio(), color, "la foto pisó al color elegido después");
    let t = a.elegir(Que::Logo, &foto);
    let q = a.empezar(r#"{"tipo":"quitarLogo"}"#);
    a.terminar([q, t].into_iter().flatten().collect());
    assert!(!dir.join("logo.png").exists(), "volvió el logo que se quitó");
}

fn quitar_la_segunda_no_borra_la_de_la_iglesia(dir: &Path) {
    let x = biblia_de(dir, "De la iglesia");
    let mut a = App::abrir();
    let t = a.elegir(Que::Biblia { segunda: true }, &x);
    a.terminar(t);
    std::fs::remove_file(&x).expect("sin la memoria USB");
    a.pedir(r#"{"tipo":"quitarSegunda"}"#);
    assert!(!dir.join("segunda.txt").exists());
    let mut b = App::abrir();
    assert_eq!(b.biblias().1, "");
    b.pedir(r#"{"tipo":"usarBiblia","cual":"propia"}"#);
    assert_eq!(b.biblias().0, "De la iglesia");
}

fn dos_de_archivo_se_avisa(dir: &Path) {
    let (x, y) = (biblia_de(dir, "Una"), biblia_de(dir, "Dos"));
    let mut a = App::abrir();
    let t = a.elegir(Que::Biblia { segunda: false }, &x);
    a.terminar(t);
    assert!(!a.c.mesa.aviso().expect("aviso").problema);
    let t = a.elegir(Que::Biblia { segunda: true }, &y);
    a.terminar(t);
    let aviso = a.c.mesa.aviso().expect("aviso").clone();
    assert_eq!(a.biblias(), ("Una".into(), "Dos".into(), true));
    assert!(aviso.problema && aviso.texto.contains("«Una»"), "no dice cuál falta la próxima vez: {aviso:?}");
    assert_eq!(App::abrir().biblias().1, "Dos");

    // Abiertas de apuro, la copia es la de la última.
    let mut a = App::abrir();
    let t = [a.elegir(Que::Biblia { segunda: false }, &y), a.elegir(Que::Biblia { segunda: false }, &x)];
    a.terminar(t.into_iter().rev().flatten().collect());
    assert!(lee(dir, "segunda-biblia.txt").contains("Texto de Una"));
    assert_eq!(App::abrir().biblias().0, "Una");
}

fn cerrar_mientras_se_guarda(dir: &Path) {
    let mut a = App::abrir();
    // El hilo arranca tarde, cuando la X ya escribió algo más nuevo.
    a.terminar(Vec::new());
    let _ = a.anuncio("Primero");
    let t = a.c.despues();
    let viejo = a.anotar(t);
    let _ = a.anuncio("Segundo");
    assert!(a.cerrar());
    let t = viejo.into_iter().map(|f| ya_leido(f())).collect();
    assert!(lee(dir, "programa.txt").contains("Segundo"), "lo viejo pisó a lo nuevo");
    a.terminar(t);

    // Los dos a la vez: ninguno le saca el archivo al otro.
    let letra = "renglón inventado\\n".repeat(400);
    for i in 0..60 {
        a.salio = false;
        let _ = a.empezar(&format!(
            r#"{{"tipo":"guardarCancion","antes":null,"titulo":"Canto {i}","autor":"","letra":"{letra}","pie":false}}"#
        ));
        let _ = a.anuncio(&format!("Anuncio {i}"));
        let t = a.c.despues();
        let hilos: Vec<_> = a.anotar(t).into_iter().map(std::thread::spawn).collect();
        std::thread::sleep(std::time::Duration::from_micros(i * 40));
        assert!(a.cerrar(), "falsa alarma: {:?}", a.c.mesa.aviso());
        let t: Vec<Lectura> = hilos.into_iter().map(|h| h.join().expect("el hilo")).map(ya_leido).collect();
        assert!(lee(dir, "programa.txt").contains(&format!("Anuncio {i}")));
        a.terminar(t);
    }
}

/// Lo que ya terminó en su hilo, para que la app se entere.
fn ya_leido(l: Luego) -> Lectura {
    Box::new(move || l)
}

fn dos_programas_el_mismo_dia(dir: &Path) {
    let hoy = reloj::hoy();
    let (uno, dos) = (format!("programas/{hoy}.txt"), format!("programas/{hoy} (2).txt"));
    let usar = |a: &mut App, cita: &str| {
        a.pedir(&format!(r#"{{"tipo":"pegarCitas","texto":"{cita}","seccion":1}}"#));
        let id = a.c.mesa.programa.filas().next_back().expect("fila").id;
        a.pedir(&format!(r#"{{"tipo":"tocarFila","id":{id}}}"#));
        a.pasar_el_tiempo(2_000);
        a.pedir(r#"{"tipo":"enter"}"#);
        assert!(a.c.mesa.ultimo().is_some(), "no se usó");
    };
    let mut a = App::abrir();
    usar(&mut a, "Salmos 23:1");
    assert!(lee(dir, &uno).contains("Salmos"));
    // Lo que se le suma sigue en el mismo, también al reabrir.
    usar(&mut a, "Juan 3:16");
    let mut a = App::abrir();
    usar(&mut a, "Romanos 8:28");
    let manana = lee(dir, &uno);
    assert!(manana.contains("Salmos") && manana.contains("Romanos"), "{manana}");
    assert!(!dir.join(&dos).exists());
    // Vaciar y deshacer: es el mismo de antes.
    a.pedir(r#"{"tipo":"vaciarPrograma"}"#);
    a.pedir(r#"{"tipo":"deshacer"}"#);
    assert!(!dir.join(&dos).exists(), "quedó dos veces");
    // A la tarde, otro.
    a.pedir(r#"{"tipo":"vaciarPrograma"}"#);
    usar(&mut a, "Génesis 1:1");
    assert_eq!(lee(dir, &uno), manana, "el de la tarde pisó al de la mañana");
    assert!(lee(dir, &dos).contains("Génesis"));
    let mut a = App::abrir();
    usar(&mut a, "Génesis 1:2");
    assert_eq!(lee(dir, &uno), manana, "al reabrir, el de la tarde pisó al de la mañana");
    // Otra vez el de la mañana: sigue siendo ese.
    a.pedir(&format!(r#"{{"tipo":"abrirPrograma","nombre":"{hoy}"}}"#));
    usar(&mut a, "Judas 24");
    assert!(lee(dir, &uno).contains("Romanos") && lee(dir, &uno).contains("Judas"));
    assert!(!dir.join(format!("programas/{hoy} (3).txt")).exists());
}

/// El archivo del día es de un programa, no del que esté a la vista. Mirar el
/// de la mañana y volver, o poner una plantilla, no cambia de quién es.
fn cada_programa_del_dia_en_su_archivo(dir: &Path) {
    let hoy = reloj::hoy();
    let (uno, dos) = (format!("programas/{hoy}.txt"), format!("programas/{hoy} (2).txt"));
    let mirar_el_de_la_manana = format!(r#"{{"tipo":"abrirPrograma","nombre":"{hoy}"}}"#);
    let deshacer = r#"{"tipo":"deshacer"}"#;
    let mut a = App::abrir();
    usar(&mut a, "Salmos 23:1");
    let manana = lee(dir, &uno);
    assert!(manana.contains("Salmos"));

    // El de la tarde, sin usar todavía.
    a.pedir(r#"{"tipo":"vaciarPrograma"}"#);
    a.pedir(r#"{"tipo":"pegarCitas","texto":"Romanos 8:28","seccion":0}"#);
    a.pedir(&mirar_el_de_la_manana);
    a.pedir(deshacer);
    usar(&mut a, "Judas 24");
    assert_eq!(lee(dir, &uno), manana, "el de la tarde pisó al de la mañana");
    assert!(lee(dir, &dos).contains("Judas"));

    // Ya usado, y con un cambio en el medio.
    a.pedir(&mirar_el_de_la_manana);
    a.pedir(r#"{"tipo":"pegarCitas","texto":"Juan 3:16","seccion":0}"#);
    a.pedir(deshacer);
    a.pedir(deshacer);
    usar(&mut a, "Génesis 1:1");
    assert_eq!(lee(dir, &uno), manana, "con dos Ctrl Z, también");
    assert!(lee(dir, &dos).contains("Génesis"));

    // Una plantilla es otro programa: ni pasar por un momento toca el de antes.
    let tarde = lee(dir, &dos);
    a.pedir(r#"{"tipo":"usarPlantilla","cual":"breve"}"#);
    a.pedir(r#"{"tipo":"confirmar"}"#);
    a.pedir(r#"{"tipo":"delPrograma","paso":1}"#);
    assert_eq!((lee(dir, &uno), lee(dir, &dos)), (manana.clone(), tarde), "la plantilla pisó uno de hoy");
    let tres = format!("programas/{hoy} (3).txt");
    assert!(dir.join(&tres).exists());
    // Al deshacer, el de la tarde sigue en el suyo.
    a.pedir(deshacer);
    usar(&mut a, "Mateo 5:3");
    assert!(lee(dir, &dos).contains("Mateo") && !lee(dir, &tres).contains("Mateo"));

    // Vaciado fila por fila también es otro, y borrar sus canciones también.
    a.pedir(r#"{"tipo":"vaciarPrograma"}"#);
    a.pedir(r#"{"tipo":"guardarCancion","antes":null,"titulo":"Canto","autor":"","letra":"letra","pie":false}"#);
    a.pedir(r#"{"tipo":"prepararCancion","titulo":"Canto","estrofa":0}"#);
    a.pedir(r#"{"tipo":"agregar","seccion":0}"#);
    let id = a.c.mesa.programa.filas().next().expect("fila").id;
    a.pedir(&format!(r#"{{"tipo":"tocarFila","id":{id}}}"#));
    a.pasar_el_tiempo(2_000);
    a.pedir(r#"{"tipo":"enter"}"#);
    let cuatro = format!("programas/{hoy} (4).txt");
    assert!(lee(dir, &cuatro).contains("Canto"));
    a.pedir(r#"{"tipo":"borrarCancion","titulo":"Canto"}"#);
    usar(&mut a, "Marcos 1:1");
    assert!(!lee(dir, &cuatro).contains("Marcos"), "siguió en el archivo del que se vació");
    let id = a.c.mesa.programa.filas().next().expect("fila").id;
    a.pedir(&format!(r#"{{"tipo":"quitar","id":{id}}}"#));
    usar(&mut a, "Lucas 1:1");
    assert!(lee(dir, &format!("programas/{hoy} (5).txt")).contains("Marcos"));
    assert!(lee(dir, &format!("programas/{hoy} (6).txt")).contains("Lucas"));
}

/// Del apagón quedó vacío el programa, y el de la mañana está en su archivo:
/// lo que se arma mientras se lee es otro.
fn con_el_programa_vacio_no_se_pisa_el_de_hoy(dir: &Path) {
    let uno = format!("programas/{}.txt", reloj::hoy());
    let mut a = App::abrir();
    usar(&mut a, "Salmos 23:1");
    let manana = lee(dir, &uno);
    drop(a);
    std::fs::write(dir.join("programa.txt"), "").expect("vacío");
    let (mut a, lectura) = App::abriendo();
    let mut t = a.empezar(r#"{"tipo":"agregarAviso","seccion":0,"titulo":"Hola","texto":"Hola"}"#);
    let id = a.c.mesa.programa.filas().next().expect("fila").id;
    t.extend(a.empezar(&format!(r#"{{"tipo":"tocarFila","id":{id}}}"#)));
    t.extend(a.empezar(r#"{"tipo":"mandar"}"#));
    assert!(a.c.mesa.ultimo().is_some(), "no se usó");
    t.extend(lectura);
    a.terminar(t);
    usar(&mut a, "Judas 24");
    assert_eq!(lee(dir, &uno), manana, "pisó al de la mañana");
}

/// Se cerró todo en medio del culto: al abrir, sigue por donde iba. Otro día,
/// desde el principio.
fn al_reabrir_sigue_por_donde_iba(dir: &Path) {
    let sigue = |a: &mut App| {
        a.pedir(r#"{"tipo":"delPrograma","paso":1}"#);
        a.c.mesa.listo().map(|l| l.cosa.titulo()).unwrap_or_default()
    };
    let mut a = App::abrir();
    usar(&mut a, "Salmos 23:1");
    usar(&mut a, "Juan 3:16");
    a.pedir(r#"{"tipo":"pegarCitas","texto":"Romanos 8:28","seccion":0}"#);
    // Se cortó la luz: nadie la cerró.
    drop(a);
    let (mut a, lectura) = App::abriendo();
    // Lo que se agrega mientras se lee no corre el lugar.
    let mut t = a.empezar(r#"{"tipo":"agregarAviso","seccion":0,"titulo":"Hola","texto":"Hola"}"#);
    let d = a.c.despues();
    t.extend(a.anotar(d));
    t.extend(lectura);
    a.terminar(t);
    assert_eq!(a.proyector(), "Negro { detras: None }");
    assert_eq!(sigue(&mut a), "Romanos 8:28");
    drop(a);

    let opciones = lee(dir, "opciones.txt");
    std::fs::write(dir.join("opciones.txt"), opciones.replace(&reloj::hoy(), "2020-01-04")).expect("otro día");
    assert_eq!(sigue(&mut App::abrir()), "Salmos 23:1", "el sábado siguiente empieza de nuevo");
}

/// Con «/», «:» o un punto al final el archivo se llama distinto: igual se
/// pregunta antes de reemplazarlo.
fn guardar_con_el_mismo_nombre_pregunta(dir: &Path) {
    let guardar = |a: &mut App, n: &str, si: bool| {
        a.pedir(&format!(r#"{{"tipo":"guardarPrograma","nombre":"{n}","reemplazar":{si}}}"#));
    };
    // Lo que se le dice al panel; `None`: nada nuevo.
    let ya_hay = |a: &mut App| a.c.novedades().into_iter().find(|s| s.parte == "yaHay").map(|s| s.json);
    for (nombre, archivo) in [("Jóvenes 9/1", "Jóvenes 9 1"), ("Culto 9:30", "Culto 9 30"), ("Sábado.", "Sábado")] {
        let ruta = format!("programas/{archivo}.txt");
        let mut a = App::abrir();
        a.pedir(r#"{"tipo":"vaciarPrograma"}"#);
        a.pedir(r#"{"tipo":"pegarCitas","texto":"Salmos 23:1","seccion":0}"#);
        guardar(&mut a, nombre, false);
        assert_eq!(ya_hay(&mut a).as_deref(), Some("null"));
        let antes = lee(dir, &ruta);
        assert!(antes.contains("Salmos"), "{nombre}");
        a.pedir(r#"{"tipo":"pegarCitas","texto":"Mateo 5:3","seccion":0}"#);
        a.pedir(r#"{"tipo":"formulario","cual":3}"#);
        guardar(&mut a, nombre, false);
        assert_eq!(lee(dir, &ruta), antes, "{nombre}: lo reemplazó sin preguntar");
        assert_eq!(ya_hay(&mut a), Some(format!(r#"["{nombre}","{archivo}"]"#)));
        assert_eq!(a.c.mesa.formulario(), 3, "el cuadro sigue abierto");
        // El segundo Enter de los nervios no es un sí.
        a.pasar_el_tiempo(150);
        guardar(&mut a, nombre, true);
        assert_eq!(lee(dir, &ruta), antes, "{nombre}: con dos Enter");
        a.pasar_el_tiempo(600);
        guardar(&mut a, nombre, true);
        assert!(lee(dir, &ruta).contains("Mateo"), "{nombre}");
        assert_eq!((ya_hay(&mut a).as_deref(), a.c.mesa.formulario()), (Some("null"), 0));
    }
}

/// Junto con una letra se soltaron archivos que no sirven: se dicen las dos
/// cosas, y lo agregado se puede deshacer.
fn las_letras_no_tapan_lo_que_no_entro(dir: &Path) {
    let foto = dir.join("foto.png");
    image::RgbImage::from_pixel(64, 36, image::Rgb([9, 90, 40])).save(&foto).expect("foto");
    let rutas = ["predica.docx", "clip.avi", "Barca.txt"].map(|n| {
        std::fs::write(dir.join(n), "letra inventada\n").expect("archivo");
        dir.join(n)
    });
    let mut a = App::abrir();
    let t = a.c.elegido(Que::Archivos(None), [&rutas[..], &[foto]].concat());
    let t = a.anotar(t);
    a.terminar(t);
    let x = a.c.mesa.aviso().expect("aviso").clone();
    for dice in ["predica.docx", "clip.avi", "1 canción"] {
        assert!(x.texto.contains(dice), "no dice «{dice}»: {}", x.texto);
    }
    assert!(x.problema && x.deshace, "{x:?}");
}

/// Dos cosas salieron mal al abrir: se dicen las dos.
fn al_abrir_un_problema_no_tapa_a_otro(dir: &Path) {
    let mut a = App::abrir();
    a.pedir(r#"{"tipo":"pegarCitas","texto":"Salmos 23:1","seccion":0}"#);
    assert!(a.cerrar());
    std::fs::write(dir.join("programa.txt"), lee(dir, "programa.txt") + "zzz\n").expect("roto");
    std::fs::write(dir.join("opciones.txt"), format!("himnario\t{}\n", dir.join("usb").display())).expect("usb");
    std::fs::write(dir.join("segunda.txt"), "/no/esta/Perdida.txt\n\n").expect("segunda");
    let a = App::abrir();
    let x = a.c.mesa.aviso().expect("aviso").clone();
    for dice in ["programa-con-errores.txt", "himnario", "Perdida.txt"] {
        assert!(x.problema && x.texto.contains(dice), "no dice «{dice}»: {}", x.texto);
    }
}

/// Un archivo vacío, en ceros o guardado en ANSI no deja sin guardar para
/// siempre. Uno que no se entiende no se toca, y se dice cuál es.
fn de_un_archivo_danado_se_sale(dir: &Path) {
    let cancion = r#"{"tipo":"guardarCancion","antes":null,"titulo":"Nueva","autor":"","letra":"letra","pie":false}"#;
    for vacio in [&b""[..], &[0; 64], b"\xEF\xBB\xBF\r\n", &[0xFF, 0xFE]] {
        for n in ["programa.txt", "canciones.txt"] {
            std::fs::write(dir.join(n), vacio).expect("vacío");
        }
        let mut a = App::abrir();
        assert_eq!(a.c.mesa.aviso(), None);
        let t = a.anuncio("Bienvenida");
        a.terminar(t);
        a.pedir(cancion);
        assert_eq!(a.sin_guardar(), None);
        assert!(lee(dir, "programa.txt").contains("Bienvenida") && lee(dir, "canciones.txt").contains("Nueva"));
    }
    // Del Bloc de notas, en ANSI.
    let ansi = |t: &str| t.chars().map(|c| c as u8).collect::<Vec<u8>>();
    let programa = ansi(&lee(dir, "programa.txt").replace("Bienvenida", "Oración"));
    let canciones = ansi("versebeam-canciones 1\ntitulo\tCanción\n\tSeñor\n");
    std::fs::write(dir.join("programa.txt"), &programa).expect("ansi");
    std::fs::write(dir.join("canciones.txt"), &canciones).expect("ansi");
    let mut a = App::abrir();
    assert_eq!(a.filas(), ["Oración"]);
    a.pedir(cancion);
    let t = a.anuncio("Otro");
    a.terminar(t);
    assert!(lee(dir, "canciones.txt").contains("Señor") && lee(dir, "canciones.txt").contains("Nueva"));
    assert!(lee(dir, "programa.txt").contains("Oración") && lee(dir, "programa.txt").contains("Otro"));
    for (n, habia) in [("programa", programa), ("canciones", canciones)] {
        assert_eq!(std::fs::read(dir.join(format!("{n}-sin-leer-1.txt"))).expect("copia"), habia);
    }

    for n in ["programa.txt", "canciones.txt"] {
        std::fs::write(dir.join(n), "otra cosa\n").expect("otra cosa");
    }
    let mut a = App::abrir();
    let x = a.c.mesa.aviso().expect("aviso").texto.clone();
    for n in ["programa.txt", "canciones.txt"] {
        assert!(x.contains(&*dir.join(n).to_string_lossy()), "no dice dónde está {n}: {x}");
    }
    a.pedir(cancion);
    let x = a.c.mesa.aviso().expect("aviso").clone();
    assert!(x.problema && !x.texto.contains("está guardada"), "{x:?}");
    assert_eq!(lee(dir, "canciones.txt"), "otra cosa\n");
}

/// Con lo guardado sin leer, la plantilla quedaría pegada detrás.
fn la_plantilla_espera_a_que_se_lea(_: &Path) {
    let mut v = App::abrir();
    v.pedir(r#"{"tipo":"pegarCitas","texto":"Salmos 23:1","seccion":0}"#);
    let (mut a, lectura) = App::abriendo();
    let t = a.empezar(r#"{"tipo":"usarPlantilla","cual":"breve"}"#);
    assert!(a.c.mesa.aviso().is_some_and(|x| x.problema));
    a.terminar([t, lectura].into_iter().flatten().collect());
    assert_eq!(a.filas(), ["Salmos 23:1"]);
}

fn un_archivo_trabado_no_frena_a_los_demas(dir: &Path) {
    let mut a = App::abrir();
    assert_eq!(a.sin_guardar(), None);
    trabar(dir, "preferencias.txt");
    a.pedir(r#"{"tipo":"letra","paso":1}"#);
    a.pedir(r#"{"tipo":"guardarCancion","antes":null,"titulo":"Uno","autor":"","letra":"letra","pie":false}"#);
    let t = a.anuncio("Bienvenida");
    a.terminar(t);
    assert!(lee(dir, "canciones.txt").contains("Uno"), "las preferencias frenaron a las canciones");
    assert!(lee(dir, "programa.txt").contains("Bienvenida"));
    // La señal queda aunque salgan otros avisos, y dice qué falta.
    let s = a.sin_guardar().expect("la señal");
    assert!(s.contains("preferencias"), "{s}");
    // Vuelve a probar solo, sin que nadie toque nada, y la señal se va.
    std::fs::remove_dir_all(dir.join("preferencias.txt")).expect("destrabar");
    a.terminar(Vec::new());
    assert!(a.sin_guardar().is_some(), "probó sin esperar");
    a.pasar_el_tiempo(10_000);
    a.terminar(Vec::new());
    assert!(lee(dir, "preferencias.txt").contains("letra\t1"), "no volvió a probar");
    assert_eq!(a.sin_guardar(), None);

    // Una canción que no llegó al disco no queda como «guardada», cada vez.
    trabar(dir, "canciones.txt");
    for titulo in ["Dos", "Tres"] {
        a.pedir(&format!(
            r#"{{"tipo":"guardarCancion","antes":null,"titulo":"{titulo}","autor":"","letra":"letra","pie":false}}"#
        ));
        assert!(a.c.mesa.aviso().is_some_and(|x| x.problema), "{titulo}: {:?}", a.c.mesa.aviso());
    }
    assert!(!a.cerrar(), "cerró con una canción sin guardar");

    // Lo que no se pudo leer no se escribe: también es estar sin guardar.
    std::fs::remove_dir_all(dir.join("canciones.txt")).expect("destrabar");
    std::fs::write(dir.join("canciones.txt"), [0xFF, 0xFE, 0x4A]).expect("ilegible");
    let mut a = App::abrir();
    assert_eq!(a.sin_guardar(), None, "todavía no hay nada que guardar");
    a.pedir(r#"{"tipo":"guardarCancion","antes":null,"titulo":"Uno","autor":"","letra":"letra","pie":false}"#);
    assert!(a.sin_guardar().is_some());
    assert_eq!(std::fs::read(dir.join("canciones.txt")).expect("leer"), [0xFF, 0xFE, 0x4A]);
}

fn la_biblia_de_la_ultima_vez_vuelve_con_algo_en_vivo(_: &Path) {
    for (id, segunda) in [("gomez", false), ("kjv", true)] {
        let mut v = App::abrir();
        let t = v.usar(id, segunda);
        v.terminar(t);
        let antes = v.biblias();
        let (mut a, mut t) = App::abriendo();
        let luego = t.remove(0)();
        t.extend(hilos(luego(&mut a.c)));
        let m = a.mandar("jn316");
        let se_ve = a.proyector();
        t.extend(m);
        a.terminar(t);
        assert_eq!(a.biblias(), antes);
        assert_eq!(a.proyector(), se_ve, "el proyector cambió solo");
        v.pedir(r#"{"tipo":"quitarSegunda"}"#);
    }
}

/// Con dos elegidas de antes, apenas termina lo primero que se lee ya están
/// las dos: con una sola a medias salía al proyector la que no era.
fn las_dos_de_la_ultima_vez_llegan_juntas(_: &Path) {
    let mut v = App::abrir();
    v.pedir(r#"{"tipo":"usarBiblia","cual":"gomez"}"#);
    let t = v.usar("kjv", true);
    v.terminar(t);
    let (mut a, mut lectura) = App::abriendo();
    lectura.remove(0)()(&mut a.c);
    assert_eq!(a.biblias(), (nombre("gomez"), nombre("kjv"), true));
}

// Una sola prueba en este archivo: cambia una variable del proceso.
#[test]
fn guardar_y_leer() {
    let base = std::env::temp_dir().join(format!("versebeam-guardar-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    type Caso = (&'static str, fn(&Path));
    let casos: [Caso; 21] = [
        ("tocado mientras se lee", lo_tocado_mientras_se_lee_se_suma),
        ("la X espera", la_x_espera_a_que_se_lea),
        ("la guía", la_guia_cerrada_mientras_se_lee_no_vuelve),
        ("la última Biblia", gana_la_ultima_biblia_elegida),
        ("la elegida mientras abre", gana_la_elegida_mientras_se_abre),
        ("las dos juntas", las_dos_de_la_ultima_vez_llegan_juntas),
        ("himnario y fondo", gana_el_ultimo_himnario_y_el_ultimo_fondo),
        ("quitar la segunda", quitar_la_segunda_no_borra_la_de_la_iglesia),
        ("dos de archivo", dos_de_archivo_se_avisa),
        ("cerrar mientras se guarda", cerrar_mientras_se_guarda),
        ("dos programas", dos_programas_el_mismo_dia),
        ("cada uno en su archivo", cada_programa_del_dia_en_su_archivo),
        ("el programa vacío", con_el_programa_vacio_no_se_pisa_el_de_hoy),
        ("al reabrir", al_reabrir_sigue_por_donde_iba),
        ("guardar con el mismo nombre", guardar_con_el_mismo_nombre_pregunta),
        ("letras y otros archivos", las_letras_no_tapan_lo_que_no_entro),
        ("dos problemas al abrir", al_abrir_un_problema_no_tapa_a_otro),
        ("archivos dañados", de_un_archivo_danado_se_sale),
        ("la plantilla mientras se lee", la_plantilla_espera_a_que_se_lea),
        ("un archivo trabado", un_archivo_trabado_no_frena_a_los_demas),
        ("con algo en vivo", la_biblia_de_la_ultima_vez_vuelve_con_algo_en_vivo),
    ];
    let mut mal = Vec::new();
    for (i, (nombre, caso)) in casos.into_iter().enumerate() {
        let dir = base.join(i.to_string());
        std::fs::create_dir_all(dir.join("descargas")).expect("carpeta");
        // Sin guía y sin buscar versiones nuevas: las pruebas no salen a la red.
        std::fs::write(dir.join("preferencias.txt"), "novedades\tno\n").expect("preferencias");
        // SAFETY: es la única prueba de este binario, y entre un caso y otro no
        // queda ningún hilo leyendo variables.
        unsafe {
            std::env::set_var("VERSEBEAM_CONFIG", &dir);
            std::env::set_var("VERSEBEAM_DESCARGAS", dir.join("descargas"));
        }
        if std::panic::catch_unwind(|| caso(&dir)).is_err() {
            mal.push(nombre);
        }
    }
    let _ = std::fs::remove_dir_all(&base);
    assert!(mal.is_empty(), "fallaron: {mal:?}");
}
