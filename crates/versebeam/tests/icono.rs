//! El ícono del .exe tiene las cinco medidas y coincide con el dibujo del núcleo.

#[test]
fn icono_ico_con_cinco_medidas_al_dia() {
    let ico = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/versebeam.ico"))
        .expect("falta assets/versebeam.ico");
    assert_eq!(&ico[..4], &[0, 0, 1, 0]);
    let n = usize::from(ico[4]);
    let mut medidas = Vec::new();
    for i in 0..n {
        let e = &ico[6 + 16 * i..6 + 16 * (i + 1)];
        let lado = if e[0] == 0 { 256 } else { u32::from(e[0]) };
        let largo = u32::from_le_bytes(e[8..12].try_into().unwrap()) as usize;
        let desde = u32::from_le_bytes(e[12..16].try_into().unwrap()) as usize;
        let mut r = png::Decoder::new(std::io::Cursor::new(&ico[desde..desde + largo])).read_info().expect("png");
        let mut px = vec![0; r.output_buffer_size().unwrap()];
        r.next_frame(&mut px).unwrap();
        assert_eq!(
            px,
            versebeam_core::icono::pixeles(lado),
            "el ícono de {lado} px no está al día: correr --example icono"
        );
        medidas.push(lado);
    }
    assert_eq!(medidas, [16, 24, 32, 48, 256]);
}
