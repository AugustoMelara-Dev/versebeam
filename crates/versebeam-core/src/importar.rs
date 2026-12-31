//! Las Biblias en XML que circulan, además de USFX: OSIS, Zefania, OpenSong y
//! `<bible><testament><book number="1">`. Las cuatro dicen lo mismo con otros
//! nombres: libro, capítulo y versículo, uno adentro del otro.

use crate::biblia::{Biblia, atributo, entidades, limpiar, numero_inicial};
use crate::libros::{self, LIBROS};

/// Los libros como los llama OSIS, en el orden de `LIBROS`.
const OSIS: &str = "Gen Exod Lev Num Deut Josh Judg Ruth 1Sam 2Sam 1Kgs 2Kgs 1Chr 2Chr Ezra Neh Esth Job Ps Prov \
     Eccl Song Isa Jer Lam Ezek Dan Hos Joel Amos Obad Jonah Mic Nah Hab Zeph Hag Zech Mal Matt Mark Luke John Acts \
     Rom 1Cor 2Cor Gal Eph Phil Col 1Thess 2Thess 1Tim 2Tim Titus Phlm Heb Jas 1Pet 2Pet 1John 2John 3John Jude Rev";

/// Lo que va adentro de estas no es el texto del versículo.
const AFUERA: [&str; 8] = ["note", "title", "caption", "remark", "xref", "prolog", "information", "header"];

fn libro(quien: &str) -> Option<usize> {
    if let Ok(n) = quien.trim().parse::<usize>() {
        return n.checked_sub(1).filter(|l| *l < LIBROS.len());
    }
    OSIS.split_whitespace()
        .position(|o| o.eq_ignore_ascii_case(quien))
        .or_else(|| libros::exacto(&libros::clave(quien)))
        .or_else(|| libros::por_codigo(quien))
}

/// La raíz del documento: con qué etiqueta empieza.
pub(crate) fn raiz(xml: &str) -> Option<&str> {
    xml.split('<').skip(1).find(|e| !e.starts_with(['?', '!']))?.split([' ', '>', '/', '\t', '\r', '\n']).next()
}

pub(crate) fn leer_xml(xml: &str) -> Result<Biblia, String> {
    let raiz = raiz(xml).unwrap_or_default();
    let mut b = Biblia::vacia("Biblia");
    let mut aca = (None::<usize>, 0u16, 0u16);
    let (mut texto, mut titulo) = (String::new(), None::<String>);
    let (mut afuera, mut completo) = (0usize, false);
    let mut resto = xml;
    while let Some(i) = resto.find('<') {
        if afuera == 0 && aca.2 > 0 {
            texto.push_str(&entidades(&resto[..i]));
        } else if let Some(t) = &mut titulo {
            t.push_str(&entidades(&resto[..i]));
        }
        resto = &resto[i..];
        if resto.starts_with("<!--") {
            resto = &resto[resto.find("-->").ok_or("Comentario sin cerrar.")? + 3..];
            continue;
        }
        let fin = resto.find('>').ok_or("Etiqueta sin cerrar.")?;
        let etiqueta = &resto[1..fin];
        resto = &resto[fin + 1..];
        if etiqueta.starts_with(['?', '!']) {
            continue;
        }
        let (cierre, sola) = (etiqueta.starts_with('/'), etiqueta.ends_with('/'));
        let nombre = etiqueta.trim_start_matches('/').split([' ', '/', '\t', '\n', '\r']).next().unwrap_or("");
        completo |= cierre && nombre == raiz;
        let nombre = nombre.to_lowercase();
        let dato = |cuales: &[&str]| cuales.iter().find_map(|c| atributo(etiqueta, c)).map(|x| entidades(&x));

        if nombre == "title" && b.nombre == "Biblia" && aca.0.is_none() {
            // OSIS y Zefania lo tienen en el encabezado.
            match titulo.take() {
                Some(t) if cierre && !limpiar(&t).is_empty() => b.nombre = limpiar(&t),
                _ if !cierre && !sola => titulo = Some(String::new()),
                _ => {}
            }
        }
        if AFUERA.contains(&nombre.as_str()) {
            if cierre {
                afuera = afuera.saturating_sub(1);
            } else if !sola {
                afuera += 1;
            }
            continue;
        }
        let que = match nombre.as_str() {
            "b" | "book" | "biblebook" => 'b',
            "div" if atributo(etiqueta, "type").as_deref() == Some("book") => 'b',
            "c" | "chapter" => 'c',
            "v" | "vers" | "verse" => 'v',
            _ if nombre == raiz.to_lowercase() && !cierre => {
                if let Some(n) = dato(&["biblename", "translation", "name"]) {
                    b.nombre = limpiar(&n);
                }
                continue;
            }
            // Un renglón de poesía o un párrafo separa palabras.
            "l" | "lb" | "p" | "br" => {
                texto.push(' ');
                continue;
            }
            _ => continue,
        };
        // Cualquiera de las tres termina el versículo que estaba abierto.
        if let (Some(l), c, v @ 1..) = aca {
            let t = limpiar(&texto);
            if !t.is_empty() {
                b.poner(l, c, v, t)?;
            }
        }
        texto.clear();
        aca.2 = 0;
        if cierre || atributo(etiqueta, "eID").is_some() {
            continue;
        }
        // OSIS dice todo en uno: «John.3.16».
        let osis = dato(&["osisID", "sID"]);
        let mut partes = osis.as_deref().unwrap_or_default().split([' ', '.']);
        let entero = (partes.next(), partes.next(), partes.next());
        let numero = |cuales: &[&str]| dato(cuales).and_then(|n| numero_inicial(n.trim())).unwrap_or(0);
        match que {
            'b' => {
                let quien = dato(&["bnumber", "number", "n", "name", "bname"]).or(entero.0.map(str::to_owned));
                aca = (quien.as_deref().and_then(libro), 0, 0);
            }
            'c' if osis.is_some() => aca.1 = entero.1.and_then(numero_inicial).unwrap_or(0),
            'c' => aca.1 = numero(&["cnumber", "number", "n"]),
            _ if osis.is_some() => {
                let n = |x: Option<&str>| x.and_then(numero_inicial).unwrap_or(0);
                aca = (entero.0.and_then(libro), n(entero.1), n(entero.2));
            }
            _ => aca.2 = numero(&["vnumber", "number", "n"]),
        }
    }
    if !completo {
        return Err(format!("El archivo está incompleto: falta «</{}>» al final.", crate::textos::visible(raiz)));
    }
    b.terminar()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// El mismo texto inventado en los cuatro.
    #[test]
    fn las_cuatro_dicen_lo_mismo() {
        let zefania = r#"<?xml version="1.0"?><XMLBIBLE biblename="De prueba" type="x-bible"><INFORMATION><title>Otra</title></INFORMATION>
            <BIBLEBOOK bnumber="43" bname="Juan"><CHAPTER cnumber="3"><CAPTION vref="16">Un título</CAPTION>
            <VERS vnumber="16">Uno <gr str="1">con</gr> calma<NOTE>nota</NOTE>.</VERS><VERS vnumber="17">Dos &amp; tres.</VERS></CHAPTER></BIBLEBOOK></XMLBIBLE>"#;
        let opensong = r#"<bible name="De prueba"><b n="Juan"><c n="3"><v n="16">Uno con calma.</v><v n="17">Dos &amp; tres.</v></c></b></bible>"#;
        let testamentos = r#"<bible translation="De prueba"><testament name="New"><book number="43"><chapter number="3">
            <verse number="16">Uno con calma.</verse><verse number="17">Dos &amp; tres.</verse></chapter></book></testament></bible>"#;
        let osis = r#"<osis><osisText osisIDWork="X"><header><work><title>De prueba</title></work></header><div type="book" osisID="John">
            <title>San Juan</title><chapter osisID="John.3"><verse osisID="John.3.16">Uno<note>n</note> con<lb/>calma.</verse>
            <verse osisID="John.3.17" sID="John.3.17"/>Dos &amp;<!-- <v> --> tres.<verse eID="John.3.17"/> Suelto.</chapter></div></osisText></osis>"#;
        for xml in [zefania, opensong, testamentos, osis] {
            let b = Biblia::leer(xml.as_bytes()).unwrap_or_else(|e| panic!("{e}\n{xml}"));
            assert_eq!(b.nombre, "De prueba", "{xml}");
            assert_eq!(b.versiculo(42, 3, 16), Some("Uno con calma."), "{xml}");
            assert_eq!(b.versiculo(42, 3, 17), Some("Dos & tres."), "{xml}");
            assert_eq!(b.total_versiculos(), 2, "{xml}");
            // Cortado a la mitad se dice: no queda media Biblia.
            let corte = xml.rfind("</").unwrap();
            assert!(Biblia::leer(&xml.as_bytes()[..corte]).unwrap_err().contains("incompleto"), "{xml}");
        }
    }

    #[test]
    fn todos_los_libros_de_osis_tienen_su_lugar() {
        let todos: Vec<_> = OSIS.split_whitespace().map(libro).collect();
        assert_eq!(todos, (0..66).map(Some).collect::<Vec<_>>());
        assert_eq!((libro("66"), libro("67"), libro("0"), libro("Tob")), (Some(65), None, None, None));
    }
}
