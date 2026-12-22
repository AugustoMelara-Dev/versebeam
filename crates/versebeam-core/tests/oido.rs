//! Lo que entiende la app de lo que un reconocedor de verdad oyó, con sus
//! errores. Peor que no entender es preparar otro versículo.

use versebeam_core::{Biblia, voz::entender};

const OIDO: &str = include_str!("datos/oido.txt");
/// El modelo no tiene estas palabras: oye otra cosa.
const SIN_PALABRA: [&str; 4] = ["Miqueas", "Nahúm", "Sofonías", "Hageo"];

#[test]
fn de_lo_que_oyo_el_reconocedor() {
    let b = Biblia::rv1909();
    let (mut bien, mut citas, mut mal) = (0, 0, Vec::new());
    for l in OIDO.lines().filter(|l| !l.starts_with('#')) {
        let [cita, como, voz, texto] = l.split('\t').collect::<Vec<_>>()[..] else { panic!("{l}") };
        // Antes se hablaba de Juan 14: lo que no se entiende no puede caer ahí.
        let mut tema = Some((42, 14));
        let entendio = entender(texto, &mut tema, &b).map_or("-".into(), |p| p.titulo());
        // «Salmos 91» en vez de «Salmos 91:1» está incompleto, no equivocado.
        let a_medias = cita.starts_with(&format!("{entendio}:"));
        if entendio != "-" && entendio != cita && !a_medias {
            mal.push(format!("{como} {voz} «{texto}»: {entendio}, era {cita}"));
        }
        if cita != "-" && !SIN_PALABRA.iter().any(|l| cita.starts_with(l)) {
            citas += 1;
            bien += usize::from(entendio == cita);
            if entendio != cita {
                println!("no entendió {cita} ({como}): «{texto}»");
            }
        }
    }
    println!("{bien} de {citas} citas entendidas, {} equivocadas", mal.len());
    assert!(mal.is_empty(), "preparó otro versículo:\n{}", mal.join("\n"));
    assert!(bien * 100 >= citas * 90, "{bien} de {citas}");
}
