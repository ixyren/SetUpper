use velopack::{UpdateCheck, UpdateInfo, UpdateManager, sources::GithubSource};

pub const REPO_URL: &str = "https://github.com/ixyren/SetUpper";

#[derive(Clone)]
pub struct AvailableUpdate {
    pub version: String,
    pub info: Box<UpdateInfo>,
}

fn create_manager() -> Result<UpdateManager, velopack::Error> {
    let source = GithubSource::new(REPO_URL, None, false);
    UpdateManager::new(source, None, None)
}

/// Comprueba en segundo plano si existe una nueva versión publicada en GitHub Releases.
/// Si la aplicación no está instalada vía Velopack (p. ej. `cargo run`), devuelve `None` sin error.
pub fn check_for_updates() -> Option<AvailableUpdate> {
    let manager = match create_manager() {
        Ok(m) => m,
        Err(e) => {
            log::debug!("Velopack deshabilitado (app no instalada vía instalador): {e}");
            return None;
        }
    };

    match manager.check_for_updates() {
        Ok(UpdateCheck::UpdateAvailable(info)) => {
            let version = info.TargetFullRelease.Version.clone();
            log::info!("Actualización disponible: v{version}");
            Some(AvailableUpdate { version, info })
        }
        Ok(UpdateCheck::NoUpdateAvailable) => {
            log::info!("SetUpper está actualizado.");
            None
        }
        Ok(UpdateCheck::RemoteIsEmpty) => {
            log::debug!("El feed remoto de actualizaciones está vacío.");
            None
        }
        Err(e) => {
            log::warn!("No se pudo comprobar actualizaciones: {e}");
            None
        }
    }
}

/// Descarga y aplica una actualización y reinicia la aplicación.
pub fn download_and_restart(update: AvailableUpdate) -> Result<(), String> {
    let manager = create_manager().map_err(|e| format!("Error iniciando Velopack: {e}"))?;
    manager
        .download_updates(&update.info, None)
        .map_err(|e| format!("Error descargando v{}: {e}", update.version))?;
    manager
        .apply_updates_and_restart(&*update.info)
        .map_err(|e| format!("Error aplicando v{}: {e}", update.version))?;
    Ok(())
}
