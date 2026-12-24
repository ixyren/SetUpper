use crate::downloader::DirectInstaller;
use crate::gpu::GpuVendor;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

pub const CATALOG_VERSION: u32 = 8;
pub const DEFAULT_CATALOG_JSON: &str = include_str!("../assets/catalog.default.json");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Catalog {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub steps: Vec<Step>,
}

fn default_version() -> u32 {
    CATALOG_VERSION
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Step {
    pub id: String,
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub repo_url: Option<String>,
    #[serde(default)]
    pub homepage: Option<String>,
    #[serde(default)]
    pub winget_id: Option<String>,
    #[serde(default)]
    pub download_url: Option<String>,
    #[serde(default)]
    pub gpu_vendor: Option<String>,
    #[serde(default)]
    pub installer: Option<DirectInstaller>,
    #[serde(default)]
    pub detect_paths: Vec<String>,
    #[serde(default)]
    pub detect_display_name: Option<String>,
    #[serde(default)]
    pub confirm_message: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub accent_color: Option<String>,
    #[serde(default)]
    pub open_source: bool,
}

impl Item {
    pub fn needs_confirmation(&self) -> Option<&str> {
        self.confirm_message
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }

    pub fn is_installable(&self) -> bool {
        self.winget_id.is_some() || self.installer.is_some()
    }

    #[allow(dead_code)]
    pub fn install_command(&self) -> Option<String> {
        self.winget_id.as_deref().map(|id| {
            format!(
                "winget install --id {id} -e --silent --accept-package-agreements --accept-source-agreements"
            )
        })
    }

    /// Devuelve el enlace principal para descargar o abrir el proyecto:
    /// `download_url` → `homepage` → `repo_url`.
    pub fn primary_link(&self) -> Option<&str> {
        self.download_url
            .as_deref()
            .or(self.homepage.as_deref())
            .or(self.repo_url.as_deref())
    }

    pub fn matches_gpu(&self, gpu: GpuVendor) -> bool {
        let Some(vendor) = self.gpu_vendor.as_deref() else {
            return true;
        };
        match gpu {
            GpuVendor::Nvidia => vendor.eq_ignore_ascii_case("nvidia"),
            GpuVendor::Amd => vendor.eq_ignore_ascii_case("amd"),
            GpuVendor::Intel | GpuVendor::Unknown => true,
        }
    }

    pub fn is_detected_gpu(&self, gpu: GpuVendor) -> bool {
        let Some(vendor) = self.gpu_vendor.as_deref() else {
            return false;
        };
        matches!(
            (gpu, vendor.to_ascii_lowercase().as_str()),
            (GpuVendor::Nvidia, "nvidia") | (GpuVendor::Amd, "amd")
        )
    }
}

impl Catalog {
    pub fn default_catalog() -> Catalog {
        serde_json::from_str(DEFAULT_CATALOG_JSON)
            .expect("assets/catalog.default.json debe ser JSON válido v2")
    }

    /// Devuelve los items visibles de un paso sin ocultar fabricantes de GPU.
    /// Si se detectó NVIDIA o AMD, ordena primero el driver correspondiente
    /// manteniendo en su sitio el resto de los programas.
    pub fn visible_items(step: &Step, gpu: GpuVendor) -> Vec<&Item> {
        let mut items: Vec<&Item> = step.items.iter().collect();
        if matches!(gpu, GpuVendor::Nvidia | GpuVendor::Amd) {
            let gpu_positions: Vec<usize> = items
                .iter()
                .enumerate()
                .filter_map(|(idx, it)| it.gpu_vendor.is_some().then_some(idx))
                .collect();
            if gpu_positions.len() > 1 {
                let mut gpu_items: Vec<&Item> = gpu_positions.iter().map(|&i| items[i]).collect();
                gpu_items.sort_by_key(|it| !it.is_detected_gpu(gpu));
                for (pos, item) in gpu_positions.into_iter().zip(gpu_items) {
                    items[pos] = item;
                }
            }
        }
        items
    }

    pub fn find_item(&self, id: &str) -> Option<&Item> {
        self.steps
            .iter()
            .flat_map(|s| s.items.iter())
            .find(|it| it.id == id)
    }
}

#[derive(Debug, Clone)]
pub struct LoadedCatalog {
    pub catalog: Catalog,
    pub path: PathBuf,
    /// Aviso informativo o de error para mostrar en la UI.
    pub warning: Option<String>,
}

/// Ruta del archivo de catálogo: `%APPDATA%\SetUpper\catalog.json`.
pub fn catalog_file_path() -> Result<PathBuf> {
    let base = dirs::config_dir()
        .context("No se pudo localizar el directorio de configuración del usuario (%APPDATA%)")?;
    Ok(base.join("SetUpper").join("catalog.json"))
}

/// Crea el archivo por defecto si no existe.
pub fn ensure_catalog_file(path: &Path) -> Result<()> {
    if !path.exists() {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("No se pudo crear {}", parent.display()))?;
        }
        fs::write(path, DEFAULT_CATALOG_JSON)
            .with_context(|| format!("No se pudo escribir {}", path.display()))?;
        log::info!("Catálogo inicial v2 creado en {}", path.display());
    }
    Ok(())
}

/// Determina si un JSON de catálogo pertenece a un formato anterior (v1 con `programs` o `version < 2`).
pub fn needs_migration(value: &Value) -> bool {
    let Some(obj) = value.as_object() else {
        return false;
    };
    if obj.contains_key("programs") {
        return true;
    }
    if let Some(ver) = obj.get("version").and_then(Value::as_u64) {
        return ver < CATALOG_VERSION as u64;
    }
    false
}

/// Carga el catálogo desde `%APPDATA%\SetUpper\catalog.json`.
/// Si es v1, respalda en `catalog.v1.bak.json` y actualiza al formato por pasos v2.
/// Si es v2 inválido, devuelve el catálogo por defecto con aviso sin sobrescribir el archivo.
pub fn load_catalog() -> LoadedCatalog {
    let path = match catalog_file_path() {
        Ok(p) => p,
        Err(e) => {
            log::error!("{e:#}");
            return LoadedCatalog {
                catalog: Catalog::default_catalog(),
                path: PathBuf::from("catalog.json"),
                warning: Some(format!("No se pudo resolver la ruta del catálogo: {e}")),
            };
        }
    };

    if let Err(e) = ensure_catalog_file(&path) {
        log::error!("{e:#}");
        return LoadedCatalog {
            catalog: Catalog::default_catalog(),
            path,
            warning: Some(format!("No se pudo crear el catálogo local: {e}")),
        };
    }

    let raw = match fs::read_to_string(&path) {
        Ok(r) => r,
        Err(e) => {
            log::warn!("Error al leer {}: {e}", path.display());
            return LoadedCatalog {
                catalog: Catalog::default_catalog(),
                path,
                warning: Some(format!("No se pudo leer catalog.json ({e}).")),
            };
        }
    };

    let value: Value = match serde_json::from_str(&raw) {
        Ok(v) => v,
        Err(e) => {
            log::warn!("Catálogo inválido en {}: {e}", path.display());
            return LoadedCatalog {
                catalog: Catalog::default_catalog(),
                path,
                warning: Some(format!(
                    "catalog.json contiene errores ({e}). Mostrando catálogo por defecto."
                )),
            };
        }
    };

    if needs_migration(&value) {
        let old_ver = value
            .get("version")
            .and_then(Value::as_u64)
            .unwrap_or(1);
        let backup_name = format!("catalog.v{old_ver}.bak.json");
        let backup_path = path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(&backup_name);
        let _ = fs::remove_file(&backup_path);
        match fs::rename(&path, &backup_path).and_then(|_| fs::write(&path, DEFAULT_CATALOG_JSON)) {
            Ok(()) => {
                log::info!(
                    "Catálogo migrado de v{old_ver} a v{CATALOG_VERSION}; copia guardada en {}",
                    backup_path.display()
                );
                return LoadedCatalog {
                    catalog: Catalog::default_catalog(),
                    path,
                    warning: Some(format!(
                        "Se actualizó el catálogo a la versión {CATALOG_VERSION}; tu catálogo anterior se guardó en {backup_name}."
                    )),
                };
            }
            Err(e) => {
                log::error!("Error migrando catálogo v1 → v2: {e}");
                return LoadedCatalog {
                    catalog: Catalog::default_catalog(),
                    path,
                    warning: Some(format!(
                        "No se pudo migrar el catálogo antiguo ({e}). Mostrando catálogo por defecto."
                    )),
                };
            }
        }
    }

    match serde_json::from_value::<Catalog>(value) {
        Ok(catalog) => LoadedCatalog {
            catalog,
            path,
            warning: None,
        },
        Err(e) => {
            log::warn!("Catálogo v2 inválido en {}: {e}", path.display());
            LoadedCatalog {
                catalog: Catalog::default_catalog(),
                path,
                warning: Some(format!(
                    "catalog.json contiene errores ({e}). Mostrando catálogo por defecto."
                )),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_catalog_has_ten_ordered_steps_and_all_vcredist() {
        let cat = Catalog::default_catalog();
        assert_eq!(cat.version, 8);

        let ids: Vec<&str> = cat.steps.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(
            ids,
            vec![
                "seguridad",
                "runtimes",
                "drivers",
                "desarrollo",
                "sistema",
                "mis-apps",
                "internet",
                "gaming",
                "multimedia",
                "artcraft"
            ]
        );

        let runtimes = cat.steps.iter().find(|s| s.id == "runtimes").unwrap();
        let expected_vc = [
            "Microsoft.VCRedist.2005.x86",
            "Microsoft.VCRedist.2005.x64",
            "Microsoft.VCRedist.2008.x86",
            "Microsoft.VCRedist.2008.x64",
            "Microsoft.VCRedist.2010.x86",
            "Microsoft.VCRedist.2010.x64",
            "Microsoft.VCRedist.2012.x86",
            "Microsoft.VCRedist.2012.x64",
            "Microsoft.VCRedist.2013.x86",
            "Microsoft.VCRedist.2013.x64",
            "Microsoft.VCRedist.2015+.x86",
            "Microsoft.VCRedist.2015+.x64",
            "Microsoft.DirectX",
            "Microsoft.DotNet.DesktopRuntime.8",
            "Microsoft.DotNet.DesktopRuntime.9",
            "Microsoft.DotNet.DesktopRuntime.10",
            "Microsoft.DotNet.AspNetCore.8",
            "Microsoft.DotNet.AspNetCore.9",
            "Microsoft.DotNet.AspNetCore.10",
            "Microsoft.EdgeWebView2Runtime",
        ];
        for id in expected_vc {
            assert!(
                runtimes
                    .items
                    .iter()
                    .any(|i| i.winget_id.as_deref() == Some(id)),
                "Falta {id}"
            );
        }
    }

    #[test]
    fn removed_programs_are_absent_from_default() {
        let cat = Catalog::default_catalog();
        let forbidden = [
            "Microsoft.PowerToys",
            "Rustlang.Rustup",
            "Microsoft.VisualStudioCode",
            "Microsoft.WindowsTerminal",
        ];
        for step in &cat.steps {
            for item in &step.items {
                if let Some(wid) = item.winget_id.as_deref() {
                    assert!(
                        !forbidden.contains(&wid),
                        "El programa eliminado {wid} no debe estar en el catálogo"
                    );
                }
            }
        }
    }

    #[test]
    fn gpu_filtering_works_for_nvidia_and_unknown() {
        let cat = Catalog::default_catalog();
        let gpu_step = cat.steps.iter().find(|s| s.id == "drivers").unwrap();

        let nvidia = Catalog::visible_items(gpu_step, GpuVendor::Nvidia);
        let nv_idx = nvidia.iter().position(|i| i.id == "nvidia-app").unwrap();
        let amd_idx = nvidia.iter().position(|i| i.id == "amd-adrenalin").unwrap();
        assert!(nv_idx < amd_idx);
        assert!(nvidia[nv_idx].is_detected_gpu(GpuVendor::Nvidia));
        assert!(!nvidia[amd_idx].is_detected_gpu(GpuVendor::Nvidia));
        assert!(nvidia[nv_idx].matches_gpu(GpuVendor::Nvidia));
        assert!(!nvidia[amd_idx].matches_gpu(GpuVendor::Nvidia));

        let amd = Catalog::visible_items(gpu_step, GpuVendor::Amd);
        let amd_pos = amd.iter().position(|i| i.id == "amd-adrenalin").unwrap();
        let nv_pos = amd.iter().position(|i| i.id == "nvidia-app").unwrap();
        assert!(amd_pos < nv_pos);

        let unknown = Catalog::visible_items(gpu_step, GpuVendor::Unknown);
        assert!(unknown.iter().any(|i| i.id == "nvidia-app"));
        assert!(unknown.iter().any(|i| i.id == "amd-adrenalin"));
    }

    #[test]
    fn migration_detects_older_formats() {
        let v1: Value = serde_json::from_str(r#"{"version": 1, "programs": []}"#).unwrap();
        assert!(needs_migration(&v1));

        let v1_no_ver: Value = serde_json::from_str(r#"{"programs": []}"#).unwrap();
        assert!(needs_migration(&v1_no_ver));

        let v2: Value = serde_json::from_str(r#"{"version": 2, "steps": []}"#).unwrap();
        assert!(needs_migration(&v2));

        let v3: Value = serde_json::from_str(r#"{"version": 3, "steps": []}"#).unwrap();
        assert!(needs_migration(&v3));

        let v4: Value = serde_json::from_str(r#"{"version": 4, "steps": []}"#).unwrap();
        assert!(needs_migration(&v4));

        let v5: Value = serde_json::from_str(r#"{"version": 5, "steps": []}"#).unwrap();
        assert!(needs_migration(&v5));

        let v6: Value = serde_json::from_str(r#"{"version": 6, "steps": []}"#).unwrap();
        assert!(needs_migration(&v6));

        let v7: Value = serde_json::from_str(r#"{"version": 7, "steps": []}"#).unwrap();
        assert!(needs_migration(&v7));

        let v8: Value = serde_json::from_str(r#"{"version": 8, "steps": []}"#).unwrap();
        assert!(!needs_migration(&v8));
    }

    #[test]
    fn catalog_includes_new_requested_apps() {
        let cat = Catalog::default_catalog();
        assert_eq!(cat.find_item("upscayl").unwrap().winget_id.as_deref(), Some("Upscayl.Upscayl"));
        assert_eq!(cat.find_item("logitech-ghub").unwrap().winget_id.as_deref(), Some("Logitech.GHUB"));
        assert_eq!(cat.find_item("bitwarden").unwrap().winget_id.as_deref(), Some("Bitwarden.Bitwarden"));
        assert_eq!(cat.find_item("steam").unwrap().winget_id.as_deref(), Some("Valve.Steam"));
        assert_eq!(cat.find_item("rockstar-launcher").unwrap().winget_id.as_deref(), Some("RockstarGames.Launcher"));
        assert_eq!(cat.find_item("namida").unwrap().winget_id.as_deref(), Some("namidaco.Namida"));
        assert_eq!(cat.find_item("parabolic").unwrap().winget_id.as_deref(), Some("Nickvision.Parabolic"));
        assert_eq!(cat.find_item("qbittorrent").unwrap().winget_id.as_deref(), Some("qBittorrent.qBittorrent"));
        assert_eq!(cat.find_item("quick-share").unwrap().winget_id.as_deref(), Some("Google.QuickShare"));
        assert_eq!(cat.find_item("shutter-encoder").unwrap().winget_id.as_deref(), Some("PaulPacifico.ShutterEncoder"));
        assert_eq!(cat.find_item("telegram").unwrap().winget_id.as_deref(), Some("Telegram.TelegramDesktop"));
        assert_eq!(cat.find_item("webview2").unwrap().winget_id.as_deref(), Some("Microsoft.EdgeWebView2Runtime"));
        assert_eq!(cat.find_item("7zip").unwrap().winget_id.as_deref(), Some("7zip.7zip"));
        assert!(cat.find_item("intel-wifi").unwrap().download_url.is_some());
        assert!(cat.find_item("intel-bluetooth").unwrap().download_url.is_some());
        assert!(cat.find_item("davinci-resolve-studio").unwrap().download_url.is_some());

        // Supp ahora pertenece al paso mis-apps (iXyren)
        let mis_apps = cat.steps.iter().find(|s| s.id == "mis-apps").unwrap();
        assert!(mis_apps.items.iter().any(|i| i.id == "supp"));
        assert!(mis_apps.items.iter().any(|i| i.id == "archetype"));
        assert!(mis_apps.items.iter().any(|i| i.id == "superduperf4"));

        for id in [
            "serein",
            "supp",
            "upscreen",
            "clipgen-studio",
            "displayfixed",
            "archetype",
            "superduperf4",
            "argus",
        ] {
            let item = cat.find_item(id).unwrap();
            assert!(item.is_installable(), "{id} debe ser instalable");
            assert!(matches!(
                item.installer,
                Some(DirectInstaller::GithubRelease { .. })
            ));
        }

        for id in [
            "atk-hub",
            "epic-games-preview",
            "im-magic-partition",
            "iobit-unlocker",
            "voicegen",
        ] {
            let item = cat.find_item(id).unwrap();
            assert!(item.download_url.is_some(), "{id} debe tener download_url");
        }

        // Todos los ítems del catálogo tienen icono y color personalizado
        for step in &cat.steps {
            for item in &step.items {
                assert!(item.icon.is_some(), "{} no tiene icon", item.id);
                assert!(item.accent_color.is_some(), "{} no tiene accent_color", item.id);
            }
        }
    }

    #[test]
    fn utilidades_includes_klite_mega() {
        let cat = Catalog::default_catalog();
        let media = cat.steps.iter().find(|s| s.id == "multimedia").unwrap();
        assert!(
            media.items.iter().any(|i| i.id == "klite-mega"
                && i.winget_id.as_deref() == Some("CodecGuide.K-LiteCodecPack.Mega"))
        );
    }

    #[test]
    fn artcraft_step_lists_eighteen_individual_apps() {
        let cat = Catalog::default_catalog();
        let art = cat.steps.iter().find(|s| s.id == "artcraft").unwrap();
        assert_eq!(art.items.len(), 18);
        assert!(art.items.iter().any(|i| i.winget_id.as_deref() == Some("ArtCraft.ArtCraft")));
        assert!(art.items.iter().any(|i| i.winget_id.as_deref() == Some("ArtCraft.PhotoCraft")));
        assert!(art.items.iter().any(|i| i.winget_id.as_deref() == Some("ArtCraft.FigCraft")));
        assert!(art.items.iter().any(|i| i.winget_id.as_deref() == Some("ArtCraft.CraftLauncher")));
    }

    #[test]
    fn direct_installers_are_configured_for_nvidia_and_rustyfiles() {
        let cat = Catalog::default_catalog();
        let rf = cat.find_item("rustyfiles-app").unwrap();
        assert!(rf.is_installable());
        assert!(rf.install_command().is_none());
        assert!(matches!(
            rf.installer,
            Some(DirectInstaller::GithubRelease { .. })
        ));

        let nv = cat.find_item("nvidia-app").unwrap();
        assert!(nv.is_installable());
        assert!(matches!(nv.installer, Some(DirectInstaller::NvidiaApp { .. })));

        let amd = cat.find_item("amd-adrenalin").unwrap();
        assert!(!amd.is_installable());
    }

    #[test]
    fn confirm_message_deserializes_optionally() {
        let with_msg: Item = serde_json::from_str(
            r#"{
                "id": "demo",
                "name": "Demo",
                "description": "Prueba",
                "confirm_message": "Revisa antes de instalar."
            }"#,
        )
        .unwrap();
        assert_eq!(
            with_msg.needs_confirmation(),
            Some("Revisa antes de instalar.")
        );

        let without_msg: Item = serde_json::from_str(
            r#"{
                "id": "demo2",
                "name": "Demo 2",
                "description": "Prueba"
            }"#,
        )
        .unwrap();
        assert!(without_msg.confirm_message.is_none());
        assert!(without_msg.needs_confirmation().is_none());
    }

    #[test]
    fn install_command_only_when_winget_id_present() {
        let cat = Catalog::default_catalog();
        let git = cat.find_item("git").unwrap();
        assert!(git.install_command().unwrap().contains("Git.Git"));

        let rf = cat.find_item("rustyfiles-app").unwrap();
        assert!(rf.install_command().is_none());
        assert_eq!(
            rf.primary_link(),
            Some("https://github.com/gelenmedya/rustyfiles/releases/latest")
        );
    }
}
