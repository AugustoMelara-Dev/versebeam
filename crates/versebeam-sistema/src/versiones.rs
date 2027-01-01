//! Versiones nuevas.
//!
//! La única conexión a internet de la app: al abrir, si el operador no la
//! apagó y no se está presentando, pregunta a las Releases de GitHub si hay
//! una versión nueva. No manda nada sobre quién la usa.

use versebeam_core::textos::t;

/// Dónde están las versiones publicadas.
pub const REPOSITORIO: &str = "https://github.com/AugustoMelara-Dev/versebeam";

/// Con `VERSEBEAM_ACTUALIZAR_DE=carpeta` se usa una carpeta local (para probar
/// el ciclo sin internet).
fn administrador() -> Option<velopack::UpdateManager> {
    let r = match std::env::var_os("VERSEBEAM_ACTUALIZAR_DE") {
        Some(dir) => velopack::UpdateManager::new(velopack::sources::FileSource::new(dir), None, None),
        None => {
            velopack::UpdateManager::new(velopack::sources::GithubSource::new(REPOSITORIO, None, false), None, None)
        }
    };
    // Falla si la app no está instalada (portable o compilada a mano): nada.
    r.ok()
}

/// Busca una versión nueva. Tarda: va en otro hilo. Sin internet, sin
/// instalación o al día: `None`.
pub fn buscar() -> Option<String> {
    administrador().and_then(|m| match m.check_for_updates() {
        Ok(velopack::UpdateCheck::UpdateAvailable(u)) => Some(u.TargetFullRelease.Version.clone()),
        _ => None,
    })
}

/// Una versión nueva en el disco, lista para instalar.
#[derive(Clone)]
pub struct Bajada(velopack::VelopackAsset);

impl std::fmt::Debug for Bajada {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Bajada({})", self.0.Version)
    }
}

/// Deja al instalador esperando que esta copia se cierre, para poner lo bajado
/// y abrirla de nuevo. Cerrarla es de quien llama: `apply_updates_and_restart`
/// la corta con `exit`, que se puede trabar.
pub fn instalar(b: &Bajada) -> Result<(), String> {
    let m = administrador().ok_or(t("error.no_instalada"))?;
    m.wait_exit_then_apply_updates(&b.0, false, true, Vec::<String>::new()).map_err(|e| e.to_string())
}

/// Baja la versión nueva, sin instalarla. Tarda: va en otro hilo. Si algo
/// falla, avisa y sigue todo como estaba.
pub fn bajar() -> Result<Bajada, String> {
    let m = administrador().ok_or(t("error.no_instalada"))?;
    let velopack::UpdateCheck::UpdateAvailable(u) = m.check_for_updates().map_err(|e| e.to_string())? else {
        return Err(t("error.sin_version").to_owned());
    };
    m.download_updates(&u, None).map_err(|e| e.to_string())?;
    Ok(Bajada(u.TargetFullRelease))
}

/// `versebeam --actualizar`: busca, baja e instala la versión nueva sin abrir
/// el panel ni reiniciar. La instalación termina cuando este proceso sale.
pub fn actualizar_sin_abrir() -> Result<Option<String>, String> {
    let m = administrador().ok_or(t("error.no_instalada"))?;
    match m.check_for_updates().map_err(|e| e.to_string())? {
        velopack::UpdateCheck::UpdateAvailable(u) => {
            m.download_updates(&u, None).map_err(|e| e.to_string())?;
            m.wait_exit_then_apply_updates(&u.TargetFullRelease, true, false, Vec::<String>::new())
                .map_err(|e| e.to_string())?;
            Ok(Some(u.TargetFullRelease.Version.clone()))
        }
        _ => Ok(None),
    }
}
