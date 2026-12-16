//! Meta 5: la entrada nunca tumba la app. 100.000 textos aleatorios por el
//! buscador y el estado, y 10.000 archivos rotos por el importador.

mod comun;

use comun::Azar;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use versebeam_core::{
    Biblia, cita,
    estado::{Estado, Mensaje},
};

const TEXTOS: u64 = 100_000;
const ARCHIVOS: u64 = 10_000;

const PIEZAS: [&str; 30] = [
    "jn",
    "juan",
    "1",
    "2",
    "3",
    "co",
    "sal",
    " ",
    ":",
    ".",
    "-",
    "–",
    ",",
    "al",
    "a",
    "v",
    "primera",
    "san ",
    "de ",
    "99999999999999999999",
    "0",
    "00",
    "16",
    "é",
    "ñ",
    "İ",
    "ß",
    "\u{301}",
    "🙏",
    "\t",
];

fn texto(r: &mut Azar) -> String {
    let mut s = String::new();
    let largo = if r.hasta(200) == 0 { 2000 } else { r.hasta(24) };
    for _ in 0..largo {
        match r.hasta(4) {
            0 => s.push(char::from_u32((r.n() % 0x11_0000) as u32).unwrap_or('?')),
            1 => s.push((b' ' + r.hasta(95) as u8) as char),
            _ => s.push_str(r.de::<&str>(&PIEZAS)),
        }
    }
    s
}

fn archivo(r: &mut Azar, base: &[u8]) -> Vec<u8> {
    let mut b: Vec<u8> = match r.hasta(3) {
        0 => (0..r.hasta(4000)).map(|_| r.n() as u8).collect(),
        1 => base[..r.hasta(base.len())].to_vec(),
        _ => {
            let mut b = base.to_vec();
            for _ in 0..1 + r.hasta(20) {
                let i = r.hasta(b.len());
                b[i] = r.n() as u8;
            }
            b
        }
    };
    if r.hasta(2) == 0 {
        b.splice(0..0, b"<usfx><book id=\"JHN\"><c id=\"3\"/><v id=\"16\"/>".iter().copied());
    }
    b
}

#[test]
fn meta5_ninguna_entrada_tumba_la_app() {
    let b = Arc::new(Biblia::rv1909());
    let mut r = Azar(0x5EED);
    let mut e = Estado::new(b.clone());
    e.actualizar(Mensaje::Pantallas(comun::pantallas(&mut Azar(2))));
    e.actualizar(Mensaje::Presentar);
    let mut panics = 0u64;
    for _ in 0..TEXTOS {
        let t = texto(&mut r);
        let ok = catch_unwind(AssertUnwindSafe(|| {
            let _ = cita::leer(&t, &b);
            e.actualizar(Mensaje::Escribir(t.clone()));
            e.actualizar(Mensaje::ElegirOpcion(0));
            let _ = e.vista_listo();
            e.actualizar(Mensaje::Enter);
            e.actualizar(Mensaje::Siguiente);
        }));
        if ok.is_err() {
            panics += 1;
            eprintln!("panic con «{}»", t.escape_debug());
            e = Estado::new(b.clone());
        }
    }
    let base =
        b"#nombre: X\nJuan 3:16\tPorque de tal manera.\nJuan 3:17\tPorque no envio.\nGenesis 1:1\tEn el principio.\n";
    let mut rotos = 0u64;
    for _ in 0..ARCHIVOS {
        let a = archivo(&mut r, base);
        match catch_unwind(|| Biblia::leer(&a)) {
            Ok(Ok(nueva)) => {
                e.actualizar(Mensaje::BibliaLeida(Ok(Arc::new(nueva))));
            }
            Ok(Err(m)) => {
                rotos += 1;
                e.actualizar(Mensaje::BibliaLeida(Err(m)));
            }
            Err(_) => {
                panics += 1;
                eprintln!("panic importando {} bytes", a.len());
            }
        }
    }
    let informe = format!(
        "meta5: {TEXTOS} textos aleatorios y {ARCHIVOS} archivos dañados ({rotos} rechazados con mensaje), {panics} panics\n"
    );
    print!("{informe}");
    let _ = std::fs::create_dir_all("../../target/metas");
    let _ = std::fs::write("../../target/metas/meta5.txt", &informe);
    assert_eq!(panics, 0);
}
