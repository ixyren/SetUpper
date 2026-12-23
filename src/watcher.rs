use anyhow::Result;
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::sync::mpsc::{self, Receiver};

/// Observa el directorio que contiene `catalog.json` y avisa cada vez que el archivo cambia.
/// Debe mantenerse vivo mientras se quiera recibir eventos.
pub struct CatalogWatcher {
    _watcher: RecommendedWatcher,
    pub rx: Receiver<()>,
}

impl CatalogWatcher {
    pub fn watch(catalog_path: &Path) -> Result<Self> {
        let target_name = catalog_path
            .file_name()
            .map(|n| n.to_os_string())
            .unwrap_or_else(|| "catalog.json".into());
        let parent = catalog_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));

        let (tx, rx) = mpsc::channel();
        let mut watcher = notify::recommended_watcher(move |res: notify::Result<Event>| {
            if let Ok(event) = res {
                let is_relevant = matches!(
                    event.kind,
                    EventKind::Modify(_) | EventKind::Create(_) | EventKind::Remove(_)
                );
                if is_relevant
                    && event
                        .paths
                        .iter()
                        .any(|p| p.file_name() == Some(target_name.as_os_str()))
                {
                    let _ = tx.send(());
                }
            }
        })?;

        watcher.watch(parent, RecursiveMode::NonRecursive)?;
        log::info!("Observando cambios en {}", parent.display());
        Ok(Self {
            _watcher: watcher,
            rx,
        })
    }
}
