//! Pasa archivos WAV (16 bits, un canal) por el reconocedor de la app, como si
//! llegaran del micrófono, y dice qué versículo quedaría listo.
//! `cargo run --release -p versebeam --example oir -- carpeta`

use std::time::Instant;
use versebeam::sistema::oido::{self, Oido};
use versebeam_core::{Biblia, voz};

fn main() -> Result<(), String> {
    let carpeta = std::env::args().nth(1).ok_or("Falta la carpeta con los WAV.")?;
    if !oido::instalada() {
        oido::bajar_todo(&mut |_| true)?;
    }
    let b = Biblia::rv1909();
    b.indice();
    let mut archivos: Vec<_> =
        std::fs::read_dir(carpeta).map_err(|e| e.to_string())?.flatten().map(|f| f.path()).collect();
    archivos.retain(|a| a.extension().is_some_and(|e| e == "wav"));
    archivos.sort();
    for a in archivos {
        let datos = std::fs::read(&a).map_err(|e| e.to_string())?;
        let frecuencia = u32::from_le_bytes([datos[24], datos[25], datos[26], datos[27]]);
        let sonido: Vec<i16> = datos[44..].as_chunks().0.iter().map(|x| i16::from_le_bytes(*x)).collect();
        let segundos = sonido.len() as f32 / frecuencia as f32;
        let t = Instant::now();
        let mut oido = Oido::nuevo(frecuencia)?;
        let (mut tema, mut hay, mut texto) = (None, Vec::new(), String::new());
        // De a 50 ms, como el micrófono.
        let trozos = sonido.chunks(frecuencia as usize / 20);
        for (i, r) in trozos.map(Some).chain([None]).enumerate() {
            let Some((dice, firme)) = (match r {
                Some(s) => oido.oir(s),
                None => oido.terminar(),
            }) else {
                continue;
            };
            texto = dice;
            if let Some(p) = firme.and_then(|f| voz::entender(&f, &mut tema, &b)).map(|p| p.titulo())
                && hay.last().is_none_or(|(_, q)| *q != p)
            {
                hay.push((i as f32 / 20.0, p));
            }
        }
        let calculo = t.elapsed().as_secs_f32();
        println!("{}\t{segundos:.1}\t{calculo:.1}\t{hay:?}\t{texto}", a.file_name().unwrap_or_default().display());
    }
    Ok(())
}
