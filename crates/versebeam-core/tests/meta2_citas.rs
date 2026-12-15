//! Meta 2: cada versículo de la Biblia incluida se encuentra escrito de
//! cuatro formas. La forma pegada puede tener más de una lectura válida;
//! entonces tiene que mostrar las opciones, nunca adivinar en silencio.

use versebeam_core::{
    Biblia,
    cita::{self, Lectura},
    libros::LIBROS,
};

#[test]
fn meta2_todos_los_versiculos_en_cuatro_formas() {
    let b = Biblia::rv1909();
    let (mut total, mut ambiguas) = (0usize, 0usize);
    let mut fallas = Vec::new();
    for (l, caps) in b.libros.iter().enumerate() {
        let nombre = LIBROS[l].nombre;
        let abr = LIBROS[l].abreviaturas[0];
        for (c, vs) in caps.iter().enumerate() {
            for v in 1..=vs.len() {
                let (c, v) = (c + 1, v as u16);
                total += 1;
                let es =
                    |p: &cita::Pasaje| p.libro == l && usize::from(p.capitulo) == c && p.desde == v && p.hasta == v;
                for forma in [format!("{nombre} {c}:{v}"), format!("{abr} {c} {v}"), format!("{abr}{c}.{v}")] {
                    match cita::leer(&forma, &b) {
                        Lectura::Pasaje(p) if es(&p) => {}
                        otra => fallas.push(format!("«{forma}» → {otra:?}")),
                    }
                }
                let pegada = format!("{abr}{c}{v}");
                match cita::leer(&pegada, &b) {
                    Lectura::Pasaje(p) if es(&p) => {}
                    Lectura::Opciones(o) if o.iter().any(es) => ambiguas += 1,
                    otra => fallas.push(format!("«{pegada}» → {otra:?}")),
                }
            }
        }
    }
    let pct = 100.0 * ambiguas as f64 / total as f64;
    let informe = format!(
        "meta2: {total} versículos, {} formas probadas, {} fallas; forma pegada ambigua en {ambiguas} ({pct:.1} %)\n",
        total * 4,
        fallas.len()
    );
    print!("{informe}");
    let _ = std::fs::create_dir_all("../../target/metas");
    let _ = std::fs::write("../../target/metas/meta2.txt", &informe);
    assert!(fallas.is_empty(), "{} fallas, primeras:\n{}", fallas.len(), fallas[..fallas.len().min(20)].join("\n"));
    assert_eq!(total, b.total_versiculos());
}
