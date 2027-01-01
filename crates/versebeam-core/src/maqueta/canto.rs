//! Reparto de una canción. No es como un versículo: cada renglón de la letra
//! es un renglón de la pantalla, y la letra tiene el mismo tamaño en toda la
//! canción, para que no salte de una estrofa a otra.

use super::*;
use crate::cancion::Cancion;

/// Hasta cuánto se achica la letra para que el renglón más largo entre entero.
/// Más chica no se lee de lejos: el renglón se dobla.
const ACHICAR: f32 = 0.75;

/// Un renglón de la pantalla, y si con él termina un renglón de la letra.
struct Fila {
    texto: String,
    ancho: f32,
    termina: bool,
}

impl Medidor {
    /// Las pantallas de una estrofa. Sin lámina: una canción no es de ningún
    /// libro de la Biblia y usa todo el ancho.
    pub fn maquetar_canto(
        &mut self,
        c: &Cancion,
        estrofa: usize,
        ancho: u32,
        alto: u32,
        tamano: i8,
    ) -> Vec<Diapositiva> {
        let Some(estrofa) = c.estrofas().get(estrofa) else { return Vec::new() };
        let e = self.estilo;
        let Apariencia { sans, centro } = self.apariencia;
        let (_, peso) = self.apariencia.letra(e.peso);
        let (w, h) = (ancho.max(64) as f32, alto.max(48) as f32);
        let (izq, der, arriba_caja, abajo_caja) = e.caja_de(w, h, false, centro);
        let limite = (der - izq) * SEGURIDAD;
        let paso = e.paso.powi(i32::from(tamano.clamp(*TAMANOS.start(), *TAMANOS.end())));
        let normal = (e.letra_normal(w, h) * paso).round();
        let minimo = (normal * ACHICAR).round().max(8.0);
        let espacio = self.palabra("a a", e.peso) - 2.0 * self.palabra("a", e.peso);
        let mut mas_largo = 0.0f32;
        for r in c.estrofas().iter().flat_map(|x| &x.renglones) {
            let ps: Vec<f32> = r.split(' ').map(|p| self.palabra(p, e.peso)).collect();
            mas_largo = mas_largo.max(ps.iter().sum::<f32>() + espacio * (ps.len() - 1) as f32);
        }
        let tam =
            if mas_largo > 0.0 { (limite * REF / mas_largo).floor().clamp(minimo, normal.max(minimo)) } else { normal };
        let alto_linea = (tam * e.interlineado).round();
        let cita_tam = (h * e.cita).min(w * e.cita_ancho).round();
        let cita_alto = (cita_tam * 1.25).round();
        let separacion = (h * e.separacion).round();

        // El título y el autor abajo: juntos si entran, si no en dos renglones.
        let (mut cita, mut biblia) = (Linea { texto: String::new(), x: izq.round(), y: 0.0, ancho: 0.0 }, Vec::new());
        let mut pie = 0.0;
        if c.pie() {
            cita.texto = self.acortar(c.titulo(), cita_tam, fuentes::PANEL, 600, der - izq);
            cita.ancho = self.ancho_rotulo(&cita.texto.clone(), cita_tam, 600);
            pie = cita_alto;
            if !c.autor().is_empty() {
                let texto = self.acortar(c.autor(), cita_tam, fuentes::PANEL, 400, der - izq);
                let ancho = self.ancho_rotulo(&texto, cita_tam, 400);
                let x = (izq + cita.ancho + cita_tam * 0.6).round();
                let al_lado = x + ancho <= der;
                biblia.push(if al_lado {
                    Linea { texto, x, y: 0.0, ancho }
                } else {
                    pie += cita_alto;
                    Linea { texto, x: izq.round(), y: cita_alto, ancho }
                });
            }
        }
        let separacion = if pie > 0.0 { separacion } else { 0.0 };

        let mut filas = Vec::new();
        for r in &estrofa.renglones {
            let ps = self.cortar_largas(pegar_cortas(r), limite * REF / tam * 0.95, e.peso);
            let anchos: Vec<f32> = ps.iter().map(|p| self.palabra(p, e.peso) * tam / REF).collect();
            let cortes = equilibrar(&anchos, espacio * tam / REF, limite);
            let ultimo = cortes.len().saturating_sub(1);
            filas.extend(cortes.iter().enumerate().map(|(k, &(a, b, ancho))| Fila {
                texto: ps[a..b].join(" "),
                ancho,
                termina: k == ultimo,
            }));
        }
        let util_y = abajo_caja - arriba_caja - separacion - pie;
        let entran = ((util_y / alto_linea).floor() as usize).max(1);
        let cortes = en_partes(&filas, entran);
        let partes = cortes.len() - 1;
        (0..partes)
            .map(|k| {
                let filas = &filas[cortes[k]..cortes[k + 1]];
                let bloque = filas.len() as f32 * alto_linea + separacion + pie;
                let arriba = (arriba_caja + (abajo_caja - arriba_caja - bloque) / 2.0).max(arriba_caja).round();
                let lineas = (filas.iter().enumerate())
                    .map(|(n, f)| Linea {
                        texto: f.texto.clone(),
                        x: izq.round(),
                        y: arriba + n as f32 * alto_linea,
                        ancho: f.ancho,
                    })
                    .collect();
                let cita_y = arriba + filas.len() as f32 * alto_linea + separacion;
                let mut d = Diapositiva {
                    ancho,
                    alto,
                    tam,
                    alto_linea,
                    peso,
                    sans,
                    lineas,
                    cita: Linea { y: cita_y, ..cita.clone() },
                    cita_tam,
                    cita_alto_linea: cita_alto,
                    biblia: biblia.iter().map(|l: &Linea| Linea { y: cita_y + l.y, ..l.clone() }).collect(),
                    biblia_tam: cita_tam,
                    parte: k,
                    partes,
                    lugar: None,
                    otra: None,
                    primera: 0,
                    marcas: Vec::new(),
                    turno: None,
                };
                if centro {
                    d.centrar(izq, der);
                }
                d
            })
            .collect()
    }
}

/// Los bordes de la menor cantidad de pantallas de `entran` filas, parejas y
/// sin partir un renglón de la letra (salvo que solo él no entre).
fn en_partes(filas: &[Fila], entran: usize) -> Vec<usize> {
    let n = filas.len();
    // Para las primeras `j` filas: renglones partidos, pantallas, qué tan
    // disparejas y desde dónde. Partir un renglón es peor que una pantalla más.
    let mut costo = vec![(0usize, 0usize, 0usize, 0usize); n + 1];
    for j in 1..=n {
        let corte = usize::from(j < n && !filas[j - 1].termina);
        costo[j] = (j.saturating_sub(entran)..j)
            .map(|i| {
                let (cortes, partes, cuadrados, _) = costo[i];
                (cortes + corte, partes + 1, cuadrados + (j - i) * (j - i), i)
            })
            .min()
            .unwrap_or_default();
    }
    let mut bordes = vec![n];
    let mut j = n;
    while j > 0 {
        j = costo[j].3;
        bordes.push(j);
    }
    if n == 0 {
        bordes.push(0);
    }
    bordes.reverse();
    bordes
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn canto(letra: &str) -> Cancion {
        Cancion::new("Himno de prueba", "Anónimo", letra, true).unwrap()
    }

    #[test]
    fn cada_renglon_es_un_renglon() {
        let mut m = Medidor::default();
        let c = canto("Uno, dos y tres\ncuatro, cinco\nseis\n\nOtra");
        let d = m.maquetar_canto(&c, 0, 1920, 1080, 0);
        assert_eq!(d.len(), 1);
        let ver: Vec<&str> = d[0].lineas.iter().map(|l| l.texto.as_str()).collect();
        assert_eq!(ver, ["Uno, dos y tres", "cuatro, cinco", "seis"]);
        assert_eq!((d[0].cita.texto.as_str(), d[0].biblia[0].texto.as_str()), ("Himno de prueba", "Anónimo"));
        assert!(m.maquetar_canto(&c, 9, 1920, 1080, 0).is_empty());
    }

    #[test]
    fn la_letra_no_cambia_de_tamano_entre_estrofas() {
        let mut m = Medidor::default();
        let c = canto("Corta\n\nUn renglón bastante más largo que los otros, que no entra a tamaño normal");
        let t = |m: &mut Medidor, i| m.maquetar_canto(&c, i, 1920, 1080, 0).iter().map(|d| d.tam).collect::<Vec<_>>();
        assert_eq!(t(&mut m, 0)[0], t(&mut m, 1)[0]);
        assert!(t(&mut m, 0)[0] < 1080.0 * 0.078);
    }

    #[test]
    fn una_estrofa_larga_se_parte_pareja_y_entre_renglones() {
        let mut m = Medidor::default();
        let diez: Vec<String> = (0..10).map(|i| format!("Renglón número {i}")).collect();
        let d = m.maquetar_canto(&canto(&diez.join("\n")), 0, 1920, 1080, 0);
        assert_eq!(d.iter().map(|x| x.lineas.len()).collect::<Vec<_>>(), [5, 5]);
        // Renglones que se doblan: ninguna pantalla empieza en la mitad de uno.
        let largo = "palabra ".repeat(16);
        let d = m.maquetar_canto(&canto(&[largo.trim(); 6].join("\n")), 0, 1024, 768, 2);
        assert!(d.len() > 1);
        assert!(
            d.iter().all(|x| x.texto().split(' ').count() % 16 == 0),
            "{:?}",
            d.iter().map(Diapositiva::texto).collect::<Vec<_>>()
        );
    }

    #[test]
    fn un_anuncio_va_sin_pie_y_centrado() {
        let mut m = Medidor { apariencia: Apariencia { sans: true, centro: true }, ..Medidor::default() };
        let c = Cancion::new("Aviso", "x", "Reunión de jóvenes\nsábado, 19 h", false).unwrap();
        let d = m.maquetar_canto(&c, 0, 1920, 1080, 0).remove(0);
        assert!(d.cita.texto.is_empty() && d.biblia.is_empty() && d.sans);
        for l in &d.lineas {
            assert!((l.x + l.ancho / 2.0 - 960.0).abs() <= 1.0, "{l:?}");
        }
        let (arriba, abajo) = (d.lineas[0].y, d.lineas[1].y + d.alto_linea);
        assert!((arriba - (1080.0 - abajo)).abs() <= 2.0, "no quedó en el medio: {arriba} {abajo}");
    }

    /// En cualquier pantalla y con cualquier letra, nada se sale ni se pisa.
    #[test]
    fn todo_cabe_en_cualquier_pantalla() {
        let mut m = Medidor::default();
        let raras = [
            "W".repeat(300),
            "Señor, ten piedad de nosotros y de todos los que hoy cantan juntos en esta casa ".repeat(6),
            ["Aleluya"; 40].join("\n"),
            "á y o á y o".into(),
        ];
        for letra in raras.iter().map(String::as_str) {
            let titulo = "Título larguísimo de ochenta letras para ver si también entra en la pantalla ok";
            let c = Cancion::new(titulo, &"Autor ".repeat(12), letra, true).unwrap();
            for sans in [false, true] {
                for centro in [false, true] {
                    m.apariencia = Apariencia { sans, centro };
                    for (w, h) in [(1920, 1080), (1024, 768), (1280, 1024), (800, 600), (1080, 1920), (3840, 1080)] {
                        for tam in [-3, 0, 3] {
                            let ds = m.maquetar_canto(&c, 0, w, h, tam);
                            let junto = ds.iter().map(Diapositiva::texto).collect::<Vec<_>>().join(" ");
                            let sin = |t: &str| t.split_whitespace().collect::<String>();
                            assert_eq!(sin(&junto), sin(letra), "se perdió letra en {w}×{h}");
                            for d in &ds {
                                let mut piso = 0.0;
                                for l in &d.lineas {
                                    let real = m.ancho_en(d, &l.texto);
                                    assert!(l.x >= 0.0 && l.x + real <= w as f32 * 0.96, "{w}×{h} {tam} {l:?} {real}");
                                    assert!(l.y >= piso, "{l:?}");
                                    piso = l.y + d.alto_linea;
                                }
                                for l in [&d.cita].into_iter().chain(&d.biblia) {
                                    assert!(l.y >= piso && l.x + l.ancho <= w as f32 * 0.96, "{w}×{h} {l:?}");
                                    assert!(l.y + d.cita_alto_linea <= h as f32, "{w}×{h} {tam} {l:?}");
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
