//! Pasa `laminas/laminas.toml` a una tabla de Rust con cada JPG incrustado.
//! Y comprime las Biblias: enteras ocuparían 22 MB del programa.
//! No valida nada: eso lo hace la prueba `laminas`, que dice qué falla.

use serde::Deserialize;
use std::fmt::Write;
use std::path::Path;

#[derive(Deserialize)]
struct Archivo {
    lamina: Vec<Lamina>,
}

#[derive(Deserialize)]
struct Lamina {
    id: String,
    titulo: String,
    autor: String,
    publicado: u16,
    fuente: String,
    licencia: String,
    caras_desde: f32,
    aureola: bool,
    usos: Vec<String>,
}

fn main() {
    comprimir_biblias();
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../laminas");
    let toml_ = raiz.join("laminas.toml");
    println!("cargo:rerun-if-changed={}", toml_.display());
    println!("cargo:rerun-if-changed={}", raiz.join("img").display());
    let texto = std::fs::read_to_string(&toml_).expect("falta laminas/laminas.toml");
    let archivo: Archivo = toml::from_str(&texto).expect("laminas/laminas.toml no se puede leer");
    let mut s = String::from("pub static LAMINAS: &[Lamina] = &[\n");
    for l in &archivo.lamina {
        let img = raiz.join("img").join(format!("{}.jpg", l.id));
        let img = img.canonicalize().unwrap_or(img);
        println!("cargo:rerun-if-changed={}", img.display());
        let jpg =
            if img.exists() { format!("include_bytes!({:?})", img.display().to_string()) } else { "&[]".to_string() };
        let _ = writeln!(
            s,
            "    Lamina {{ id: {:?}, titulo: {:?}, autor: {:?}, publicado: {}, fuente: {:?}, licencia: {:?}, \
             caras_desde: {:?}, aureola: {}, usos: &{:?}, jpg: {jpg} }},",
            l.id, l.titulo, l.autor, l.publicado, l.fuente, l.licencia, l.caras_desde, l.aureola, l.usos
        );
    }
    s.push_str("];\n");
    let salida = Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR")).join("laminas.rs");
    std::fs::write(salida, s).expect("no se pudo escribir la tabla de láminas");
}

fn comprimir_biblias() {
    let datos = Path::new(env!("CARGO_MANIFEST_DIR")).join("datos");
    let salida = std::env::var("OUT_DIR").expect("OUT_DIR");
    for id in ["rv1909", "gomez", "sencilla", "libre", "kjv"] {
        let de = datos.join(format!("{id}.txt"));
        println!("cargo:rerun-if-changed={}", de.display());
        let texto = std::fs::read(&de).expect("falta una Biblia en datos/");
        let z = miniz_oxide::deflate::compress_to_vec(&texto, 9);
        std::fs::write(Path::new(&salida).join(format!("{id}.z")), z).expect("no se pudo escribir la Biblia");
    }
}
