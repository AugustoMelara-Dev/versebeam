//! El navegador del sistema que dibuja las páginas: cuál es el más viejo que
//! sirve. Los estilos (Tailwind 4) piden Safari 16.4 o Chrome 111.

const WEBVIEW2: u32 = 111;
/// Safari 16.4 trae WebKit 615.
const WEBKIT: u32 = 615;

/// El texto que dice qué falta. Una versión que no se entiende se deja pasar.
pub fn falta(version: &str, sistema: &str) -> Option<&'static str> {
    let primero: u32 = version.split(['.', ' ']).next()?.parse().ok()?;
    match sistema {
        "windows" => (primero < WEBVIEW2).then_some("error.navegador_viejo.windows"),
        // `16615.3.12`: primero va la versión de macOS, pegada.
        "macos" => (primero % 1000 < WEBKIT).then_some("error.navegador_viejo.mac"),
        _ => None,
    }
}

#[cfg(test)]
mod pruebas {
    use super::falta;
    use versebeam_core::textos::t;

    #[test]
    fn uno_viejo_dice_que_actualizar() {
        for (v, s) in [("16610.4.3.1.7", "macos"), ("17613.3.9.1.16", "macos"), ("109.0.1518.140", "windows")] {
            let clave = falta(v, s).unwrap_or_else(|| panic!("{v} no alcanza"));
            assert_ne!(t(clave), clave);
        }
    }

    #[test]
    fn uno_al_dia_abre() {
        for (v, s) in [
            ("16615.3.12.11.3", "macos"),
            ("18615.1.26.110.1", "macos"),
            ("20622.1.22", "macos"),
            ("111.0.1661.41", "windows"),
            ("143.0.3650.80", "windows"),
            // Lo que no se entiende no frena a nadie.
            ("", "windows"),
            ("nuevo", "macos"),
            ("2.52.6", "linux"),
        ] {
            assert_eq!(falta(v, s), None, "{v} en {s}");
        }
    }
}
