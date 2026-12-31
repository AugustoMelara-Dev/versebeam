//! Cada texto que pide este crate está en la tabla: el que falta sale vacío,
//! y el operador vería un aviso en blanco.

use versebeam_core::textos::t;

#[test]
fn cada_clave_que_usa_el_codigo_existe() {
    let mut usadas = 0;
    let src = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    for f in std::fs::read_dir(src).expect("src").flatten() {
        let codigo = std::fs::read_to_string(f.path()).expect("código");
        for pre in ["t(\"", "tf(\""] {
            let trozos: Vec<&str> = codigo.split(pre).collect();
            for (antes, trozo) in trozos.iter().zip(trozos.iter().skip(1)) {
                // `t(` suelto, no la cola de otra palabra (`expect(`).
                if antes.ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                    continue;
                }
                let clave = trozo.split('"').next().unwrap_or("");
                assert!(!t(clave).is_empty(), "falta la clave {clave} en es.toml ({})", f.path().display());
                usadas += 1;
            }
        }
    }
    assert!(usadas > 40, "solo {usadas} textos usan la tabla");
}
