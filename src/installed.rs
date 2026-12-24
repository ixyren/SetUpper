use crate::catalog::{Catalog, Item};
use serde::Deserialize;
use std::collections::HashSet;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE};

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

fn collect_display_names(root: &Key, sub_path: &str, out: &mut Vec<String>) {
    let Ok(uninstall_key) = root.open(sub_path) else {
        return;
    };
    let Ok(keys) = uninstall_key.keys() else {
        return;
    };
    for name in keys {
        if let Ok(entry) = uninstall_key.open(&name)
            && let Ok(display) = entry.get_string("DisplayName")
        {
            let trimmed = display.trim().to_ascii_lowercase();
            if !trimmed.is_empty() {
                out.push(trimmed);
            }
        }
    }
}

/// Lee los `DisplayName` de las claves `Uninstall` de Windows (HKCU, HKLM y WOW6432Node).
pub fn detect_uninstall_display_names() -> Vec<String> {
    let mut names = Vec::new();
    collect_display_names(
        CURRENT_USER,
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
        &mut names,
    );
    collect_display_names(
        LOCAL_MACHINE,
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
        &mut names,
    );
    collect_display_names(
        LOCAL_MACHINE,
        r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
        &mut names,
    );
    log::info!(
        "Entradas Uninstall en el registro de Windows leídas: {}",
        names.len()
    );
    names
}

/// Expande variables de entorno habituales de rutas de instalación en Windows.
pub fn expand_env_path(template: &str) -> PathBuf {
    let mut out = template.to_string();
    for var in ["LOCALAPPDATA", "PROGRAMFILES", "PROGRAMFILES(X86)", "APPDATA"] {
        let token = format!("%{var}%");
        if out.to_ascii_uppercase().contains(&token)
            && let Ok(val) = std::env::var(var)
        {
            out = replace_case_insensitive(&out, &token, &val);
        }
    }
    PathBuf::from(out)
}

fn replace_case_insensitive(input: &str, needle: &str, replacement: &str) -> String {
    let input_upper = input.to_ascii_uppercase();
    let needle_upper = needle.to_ascii_uppercase();
    let mut result = String::with_capacity(input.len());
    let mut start = 0;
    while let Some(rel) = input_upper[start..].find(&needle_upper) {
        let pos = start + rel;
        result.push_str(&input[start..pos]);
        result.push_str(replacement);
        start = pos + needle.len();
    }
    result.push_str(&input[start..]);
    result
}

/// Comprueba si un `DisplayName` coincide de forma exacta, con sufijo entre paréntesis
/// o seguido de una versión numérica (p. ej. `"ATK HUB3.2.16"` o `"DesignCraft (Craft Apps)"`),
/// sin generar falsos positivos como `"ArtCraft"` vs `"ArtCraft Launcher"`.
pub fn display_name_matches(display_name: &str, target: &str) -> bool {
    let name_lc = display_name.trim().to_ascii_lowercase();
    let target_lc = target.trim().to_ascii_lowercase();
    if target_lc.is_empty() {
        return false;
    }
    if name_lc == target_lc {
        return true;
    }
    if let Some(rest) = name_lc.strip_prefix(&target_lc) {
        if rest.starts_with(" (") {
            return true;
        }
        let rest_trimmed = rest.trim_start();
        if rest_trimmed.chars().next().is_some_and(|c| c.is_ascii_digit())
            && (rest.starts_with(' ') || rest.chars().next().is_some_and(|c| c.is_ascii_digit()))
        {
            return true;
        }
    }
    false
}

/// Comprueba si un elemento del catálogo está instalado localmente por rutas en disco o registro `Uninstall`.
pub fn match_local_item(item: &Item, uninstall_names: &[String]) -> bool {
    if item
        .detect_paths
        .iter()
        .any(|p| expand_env_path(p).exists())
    {
        return true;
    }
    if let Some(target) = item.detect_display_name.as_deref() {
        return uninstall_names
            .iter()
            .any(|name| display_name_matches(name, target));
    }
    false
}

/// Detecta todos los IDs del catálogo instalados mediante rutas locales y el registro `Uninstall`.
pub fn detect_local_installed_ids(catalog: &Catalog) -> HashSet<String> {
    let uninstall_names = detect_uninstall_display_names();
    let mut ids = HashSet::new();
    for step in &catalog.steps {
        for item in &step.items {
            if match_local_item(item, &uninstall_names) {
                ids.insert(item.id.clone());
            }
        }
    }
    if !ids.is_empty() {
        log::info!("Instalaciones locales/registro detectadas: {:?}", ids);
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

    #[test]
    fn display_name_matching_avoids_launcher_false_positive() {
        assert!(display_name_matches("DesignCraft (Craft Apps)", "DesignCraft"));
        assert!(display_name_matches("PhotoCraft", "photocraft"));
        assert!(display_name_matches("ArtCraft Launcher", "ArtCraft Launcher"));
        assert!(display_name_matches("ATK HUB3.2.16", "ATK HUB"));
        assert!(display_name_matches("Upscayl 2.15.0", "Upscayl"));
        assert!(display_name_matches("Nickvision Parabolic 2026.5.0", "Nickvision Parabolic"));
        assert!(!display_name_matches("ArtCraft Launcher", "ArtCraft"));
        assert!(!display_name_matches("ArtCraft", "ArtCraft Launcher"));
    }

    #[test]
    fn expand_env_path_replaces_known_variables() {
        let expanded = expand_env_path(r"%PROGRAMFILES%\ArtCraft");
        if let Ok(pf) = std::env::var("PROGRAMFILES") {
            assert_eq!(expanded, PathBuf::from(format!(r"{pf}\ArtCraft")));
        }
    }
}
