//! Qué cambió en una versión, sacado del CHANGELOG: se muestra una vez, al
//! abrir la versión nueva después de actualizar.

/// Los puntos de la sección `## [versión]` (o `## versión`), en una línea.
/// Hasta tres; si hay más, termina en «…». De cada uno, la primera frase y sin
/// las marcas de Markdown: se lee en un aviso.
pub fn notas(changelog: &str, version: &str) -> Option<String> {
    let mut dentro = false;
    let mut puntos = Vec::new();
    for linea in changelog.lines() {
        if let Some(titulo) = linea.strip_prefix("## ") {
            if dentro {
                break;
            }
            let nombre = titulo.trim_start_matches('[').split([']', ' ']).next().unwrap_or("");
            dentro = nombre == version;
        } else if dentro && let Some(p) = linea.trim_start().strip_prefix("- ") {
            let p = p.trim().replace("**", "").replace('`', "");
            puntos.push(p.split(". ").next().unwrap_or_default().trim_end_matches('.').to_owned());
        }
    }
    if puntos.is_empty() {
        return None;
    }
    let mas = puntos.len() > 3;
    let mut t = puntos.into_iter().take(3).collect::<Vec<_>>().join(". ");
    t.push_str(if mas { ". …" } else { "." });
    Some(t)
}

#[cfg(test)]
mod pruebas {
    use super::notas;

    const LOG: &str = "# Cambios\n\n## [0.3.0] - 2027-01-10\n\n### Nuevo\n- Láminas para los 66 libros.\n- Logo en la esquina\n\n## [0.2.0] - 2026-12-01\n- Primera versión pública.\n- Dos\n- Tres\n- Cuatro\n";

    #[test]
    fn toma_solo_la_seccion_de_esa_version() {
        assert_eq!(notas(LOG, "0.3.0").as_deref(), Some("Láminas para los 66 libros. Logo en la esquina."));
        assert_eq!(notas(LOG, "0.2.0").as_deref(), Some("Primera versión pública. Dos. Tres. …"));
        assert_eq!(notas(LOG, "0.9.9"), None);
        assert_eq!(notas("", "0.3.0"), None);
        // Tres puntos entran enteros, sin «…».
        let tres = "## [1.0.0]\n- Uno\n- Dos\n- Tres\n";
        assert_eq!(notas(tres, "1.0.0").as_deref(), Some("Uno. Dos. Tres."));
    }

    #[test]
    fn el_aviso_no_muestra_las_marcas_y_es_corto() {
        let log = "## [1.0.0]\n- **Plantillas** para `jn 3:16`. Otra frase. Otra más.\n- Dos\n";
        assert_eq!(notas(log, "1.0.0").as_deref(), Some("Plantillas para jn 3:16. Dos."));
        let de_verdad = notas(include_str!("../../../CHANGELOG.md"), env!("CARGO_PKG_VERSION")).unwrap();
        assert!(!de_verdad.contains("**") && !de_verdad.contains('`'), "{de_verdad}");
    }
}
