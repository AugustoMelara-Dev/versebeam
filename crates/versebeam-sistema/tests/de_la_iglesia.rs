//! Las carpetas y los archivos como los tienen las iglesias: copiados con una
//! Mac, con copias viejas y traídos de otros programas. Todo inventado.

use std::path::{Path, PathBuf};
use versebeam_sistema::{archivos, himnario, medios, semana};

/// Una carpeta con esos archivos, que se borra al soltarla.
struct Carpeta(PathBuf);

impl Carpeta {
    fn con(nombre: &str, hay: &[(&str, &str)]) -> Self {
        let dir = std::env::temp_dir().join(format!("versebeam-{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (n, texto) in hay {
            let r = dir.join(n);
            std::fs::create_dir_all(r.parent().unwrap()).unwrap();
            std::fs::write(r, texto).unwrap();
        }
        Self(dir)
    }

    fn rutas(&self, nombres: &[&str]) -> Vec<PathBuf> {
        nombres.iter().map(|n| self.0.join(n)).collect()
    }
}

impl Drop for Carpeta {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn archivo(ruta: Option<&str>) -> String {
    ruta.map(|r| Path::new(r).file_name().unwrap().to_string_lossy().into_owned()).unwrap_or_default()
}

#[test]
fn lo_que_deja_una_mac_o_un_office_abierto_no_se_lee() {
    let c = Carpeta::con(
        "ocultos",
        &[
            ("005 Canto.txt", "Uno\ndos"),
            ("005.wav", "x"),
            ("._005.wav", "x"),
            ("._005 Canto.txt", "x"),
            ("~$005 Canto.pptx", "x"),
            (".Trashes/006.mp3", "x"),
        ],
    );
    let (h, i) = himnario::leer(&c.0).unwrap();
    assert_eq!(archivo(h.himno(5).unwrap().audio.as_deref()), "005.wav");
    assert_eq!(i.rotas, []);
    assert!(h.himno(6).is_none());
    // Tampoco al elegir videos ni al mirar lo que se bajó.
    assert_eq!(medios::medio(Path::new("/x/._Informativo.mp4")), None);
    let d = Carpeta::con("bajado", &[("._Informativo.mp4", "x"), ("Informativo.mp4", "x")]);
    for f in std::fs::read_dir(&d.0).unwrap().flatten() {
        let viejo = std::time::SystemTime::now() - std::time::Duration::from_secs(60);
        std::fs::File::options().write(true).open(f.path()).unwrap().set_modified(viejo).unwrap();
    }
    let hay: Vec<_> = semana::mirar(&d.0).into_iter().map(|b| b.medio.titulo).collect();
    assert_eq!(hay, ["Informativo"]);
}

#[test]
fn la_copia_vieja_no_gana() {
    let c = Carpeta::con(
        "copias",
        &[
            ("300 Canto - copia.txt", "copia"),
            ("300 Canto.txt", "buena"),
            ("300 instrumental.wav", "x"),
            ("300.wav", "x"),
            ("Copia/301 Otro.txt", "copia"),
            ("Letras/301 Otro.txt", "buena"),
            ("302 (copia).mp4", "x"),
            ("302.mp4", "x"),
        ],
    );
    let (h, _) = himnario::leer(&c.0).unwrap();
    for n in [300, 301] {
        assert_eq!(h.himno(n).unwrap().letra.as_ref().unwrap().letra(), "buena", "{n}");
    }
    assert_eq!(archivo(h.himno(300).unwrap().audio.as_deref()), "300.wav");
    assert_eq!(archivo(h.himno(302).unwrap().video.as_deref()), "302.mp4");
}

#[test]
fn los_himnos_se_encuentran_con_el_numero_como_lo_escriban_y_hondo() {
    let nombres = [
        "Himno Nº 2 Canto",
        "HIMNO N° 3 Canto",
        "No. 4 Canto",
        "Núm. 5 Canto",
        "Nu\u{301}m. 6 Canto",
        "(007) Canto",
        "[009] Canto",
        "Himno (10) Canto",
        "N.º 11 - Canto",
        "Himnario/Nuevo/Letras/Del 1 al 100/012 Canto",
    ];
    let hay: Vec<_> = nombres.iter().map(|n| (format!("{n}.txt"), "Uno\ndos")).collect();
    let c = Carpeta::con("numeros", &hay.iter().map(|(n, t)| (n.as_str(), *t)).collect::<Vec<_>>());
    let (h, _) = himnario::leer(&c.0).unwrap();
    let titulos: Vec<_> = h.himnos().iter().map(|h| (h.numero, h.nombre.as_str())).collect();
    assert_eq!(titulos, [2, 3, 4, 5, 6, 7, 9, 10, 11, 12].map(|n| (n, "Canto")));
}

/// De Holyrics sale un solo archivo con todas.
#[test]
fn un_archivo_trae_muchas_canciones_y_lo_que_no_entra_se_nombra() {
    let c = Carpeta::con(
        "canciones",
        &[
            (
                "todas.txt",
                "Título: Canto uno\nArtista: Ana\n\nUno\n\n[Coro]\nGloria\n\nTítulo: Canto dos\nArtista:\n\nDos\n",
            ),
            (
                "holy.json",
                r#"[{"title":"Canto tres","lyrics":{"paragraphs":[{"number":1,"text":"Tres"}]}},{"title":"Sin letra"}]"#,
            ),
            ("Canto cuatro", "<song><title>Canto cuatro</title><lyrics>[V1]\n.C  G\n Cuatro</lyrics></song>"),
            ("cinco.cho", "{title: Canto cinco}\n[C]Cin[G]co"),
            ("raro.json", "{"),
            ("raro.xml", "<html/>"),
            ("binario.pro", "\u{1}\u{2}\u{0}abc"),
            ("._cinco.cho", "x"),
        ],
    );
    let t = archivos::traer_canciones(&c.rutas(&[
        "todas.txt",
        "holy.json",
        "Canto cuatro",
        "cinco.cho",
        "raro.json",
        "raro.xml",
        "binario.pro",
        "._cinco.cho",
    ]));
    let hay: Vec<_> = t.canciones.iter().map(|c| (c.titulo(), c.autor(), c.estrofas().len())).collect();
    assert_eq!(
        hay,
        [
            ("Canto uno", "Ana", 2),
            ("Canto dos", "", 1),
            ("Canto tres", "", 1),
            ("Canto cuatro", "", 1),
            ("Canto cinco", "", 1)
        ]
    );
    let malas: Vec<_> = t.fallidas.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(malas, ["Sin letra", "raro.json", "raro.xml", "binario.pro"]);
}

/// Una carpeta con otro himnario: en el número que falta no sale uno nuestro.
#[test]
fn los_himnos_del_programa_no_se_mezclan_con_otro_himnario() {
    let otros = [("001 Made up one.txt", "One"), ("008 Made up two.txt", "Two"), ("016 Made up three.txt", "Three")];
    let c = Carpeta::con("otro", &otros);
    let (h, i) = himnario::leer(&c.0).unwrap();
    assert!(h.himno(61).is_none(), "«h61» no está en este himnario");
    assert_eq!(h.todos().len(), 3);
    assert!(i.sin_letra.iter().all(|n| *n < 16), "no se le piden los 613: {:?}", i.sin_letra);
    // El himnario en español, aunque la iglesia haya cambiado un canto.
    let c = Carpeta::con(
        "suyo",
        &[
            ("001 Cantad alegres al Señor.txt", "Uno"),
            ("008.mp3", "x"),
            ("016 Otro canto.txt", "Tres"),
            ("020 Otro más.txt", "Cuatro"),
            ("378 Oh, que amigo nos es Cristo.txt", "Cinco"),
        ],
    );
    let (h, i) = himnario::leer(&c.0).unwrap();
    assert!(h.himno(61).is_some() && i.sin_letra.contains(&613));
}
