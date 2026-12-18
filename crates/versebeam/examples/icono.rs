//! Genera `assets/versebeam.ico` (16, 24, 32, 48 y 256 px) con el proyector de cuadritos.
//! Uso: cargo run -p versebeam --example icono

const MEDIDAS: [u32; 5] = [16, 24, 32, 48, 256];

fn png(n: u32) -> Vec<u8> {
    let mut out = Vec::new();
    let mut e = png::Encoder::new(&mut out, n, n);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    let mut w = e.write_header().expect("cabecera png");
    w.write_image_data(&versebeam_core::icono::pixeles(n)).expect("datos png");
    w.finish().expect("png");
    out
}

fn main() {
    let imagenes: Vec<Vec<u8>> = MEDIDAS.iter().map(|&n| png(n)).collect();
    let mut ico = vec![0, 0, 1, 0, MEDIDAS.len() as u8, 0];
    let mut desde = 6 + 16 * MEDIDAS.len() as u32;
    for (n, img) in MEDIDAS.iter().zip(&imagenes) {
        let lado = if *n >= 256 { 0 } else { *n as u8 };
        ico.extend([lado, lado, 0, 0, 1, 0, 32, 0]);
        ico.extend((img.len() as u32).to_le_bytes());
        ico.extend(desde.to_le_bytes());
        desde += img.len() as u32;
    }
    imagenes.iter().for_each(|i| ico.extend(i));
    let ruta = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/versebeam.ico");
    std::fs::write(ruta, ico).expect("escribir el ícono");
    println!("Ícono guardado en {ruta}");
}
