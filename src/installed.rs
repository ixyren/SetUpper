use serde::Deserialize;
use std::collections::HashSet;
use std::fs;
use std::os::windows::process::CommandExt;
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Deserialize)]
struct WingetExport {
    #[serde(default, rename = "Sources")]
    sources: Vec<WingetSource>,
}

#[derive(Deserialize)]
struct WingetSource {
    #[serde(default, rename = "Packages")]
    packages: Vec<WingetPackage>,
}

#[derive(Deserialize)]
struct WingetPackage {
    #[serde(rename = "PackageIdentifier")]
    package_identifier: String,
}

/// Extrae los `PackageIdentifier` en minúsculas desde el JSON generado por `winget export`.
pub fn parse_export(json: &str) -> HashSet<String> {
    let Ok(parsed) = serde_json::from_str::<WingetExport>(json) else {
        return HashSet::new();
    };
    parsed
        .sources
        .into_iter()
        .flat_map(|s| s.packages)
        .map(|p| p.package_identifier.trim().to_ascii_lowercase())
        .filter(|id| !id.is_empty())
        .collect()
}

/// Ejecuta `winget export` en segundo plano y devuelve los IDs instalados (en minúsculas).
/// Si algo falla, devuelve un conjunto vacío sin interrumpir la aplicación.
pub fn detect_installed_winget_ids() -> HashSet<String> {
    let out_path = std::env::temp_dir().join("setupper-installed.json");
    let _ = fs::remove_file(&out_path);

    let result = Command::new("winget")
        .args([
            "export",
            "-o",
            &out_path.to_string_lossy(),
            "--accept-source-agreements",
            "--disable-interactivity",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    let ids = match result {
        Ok(out) if out.status.success() => match fs::read_to_string(&out_path) {
            Ok(json) => {
                let set = parse_export(&json);
                log::info!("Paquetes winget instalados detectados: {}", set.len());
                set
            }
            Err(e) => {
                log::warn!("No se pudo leer la exportación de winget: {e}");
                HashSet::new()
            }
        },
        Ok(out) => {
            log::warn!(
                "winget export salió con código {:?}; se omite detección inicial",
                out.status.code()
            );
            HashSet::new()
        }
        Err(e) => {
            log::warn!("No se pudo ejecutar winget export: {e}");
            HashSet::new()
        }
    };

    let _ = fs::remove_file(&out_path);
    ids
}

/// Detecta aplicaciones instaladas directamente (fuera de winget) devolviendo sus IDs de catálogo.
pub fn detect_local_installed_item_ids() -> HashSet<String> {
    let mut ids = HashSet::new();

    if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
        let rusty_dir = std::path::PathBuf::from(local_app_data)
            .join("rustyfiles")
            .join("current");
        if rusty_dir.exists() {
            ids.insert("rustyfiles-app".to_string());
        }
    }

    let nvidia_app_exe =
        std::path::Path::new(r"C:\Program Files\NVIDIA Corporation\NVIDIA app\CEF\NVIDIA App.exe");
    if nvidia_app_exe.exists() {
        ids.insert("nvidia-app".to_string());
    }

    if !ids.is_empty() {
        log::info!("Instalaciones locales detectadas: {:?}", ids);
    }
    ids
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_winget_export_json() {
        let sample = r#"{
            "Sources": [
                {
                    "Packages": [
                        { "PackageIdentifier": "Git.Git" },
                        { "PackageIdentifier": "Mozilla.Firefox" },
                        { "PackageIdentifier": "  " }
                    ]
                }
            ]
        }"#;
        let ids = parse_export(sample);
        assert_eq!(ids.len(), 2);
        assert!(ids.contains("git.git"));
        assert!(ids.contains("mozilla.firefox"));
    }

    #[test]
    fn invalid_json_returns_empty() {
        assert!(parse_export("not json").is_empty());
    }
}
