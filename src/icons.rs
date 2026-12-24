use gpui_kit::{Image, ImageFormat};
use rust_embed::RustEmbed;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

#[derive(RustEmbed)]
#[folder = "assets/app_icons/"]
struct AppIconAssets;

static ICON_CACHE: OnceLock<Mutex<HashMap<String, Option<Arc<Image>>>>> = OnceLock::new();

fn resolve_asset_name(item_id: &str) -> Vec<String> {
    let mut candidates = vec![format!("{item_id}.png")];
    if item_id.starts_with("vcredist-") {
        candidates.push("vcredist.png".to_string());
    } else if item_id.starts_with("dotnet-") || item_id.starts_with("aspnet-") {
        candidates.push("dotnet.png".to_string());
    } else if item_id.starts_with("artcraft-") {
        candidates.push("artcraft-app.png".to_string());
    }
    candidates
}

/// Devuelve el icono PNG embebido de una aplicación (cacheado en memoria).
pub fn get_app_icon(item_id: &str) -> Option<Arc<Image>> {
    let cache = ICON_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock()
        && let Some(cached) = guard.get(item_id)
    {
        return cached.clone();
    }

    let mut found = None;
    for candidate in resolve_asset_name(item_id) {
        if let Some(asset) = AppIconAssets::get(&candidate) {
            found = Some(Arc::new(Image::from_bytes(
                ImageFormat::Png,
                asset.data.into_owned(),
            )));
            break;
        }
    }

    if let Ok(mut guard) = cache.lock() {
        guard.insert(item_id.to_string(), found.clone());
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_shared_and_direct_icons() {
        assert!(get_app_icon("voicegen").is_some());
        assert!(get_app_icon("supp").is_some());
        assert!(get_app_icon("vcredist-2015-x64").is_some());
        assert!(get_app_icon("dotnet-desktop-10").is_some());
        assert!(get_app_icon("artcraft-cadcraft").is_some());
        assert!(get_app_icon("app-que-no-existe-xyz").is_none());
    }
}
