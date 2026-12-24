use crate::downloader::DirectInstaller;
use crate::gpu::GpuVendor;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

pub const CATALOG_VERSION: u32 = 6;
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

    /// Devuelve los items visibles de un paso filtrando por fabricante de GPU.
    /// Si la GPU es `Unknown` o `Intel`, muestra todos los items.
    pub fn visible_items(step: &Step, gpu: GpuVendor) -> Vec<&Item> {
        step.items.iter().filter(|it| it.matches_gpu(gpu)).collect()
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
    fn default_catalog_has_nine_ordered_steps_and_all_vcredist() {
        let cat = Catalog::default_catalog();
        assert_eq!(cat.version, 6);

        let ids: Vec<&str> = cat.steps.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(
            ids,
            vec![
                "vcredist",
                "directx",
                "gpu",
                "antigravity",
                "rustyfiles",
                "artcraft",
                "navegador",
                "mis-apps",
                "utilidades"
            ]
        );

        let vc = cat.steps.iter().find(|s| s.id == "vcredist").unwrap();
        assert_eq!(vc.items.len(), 12);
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
        ];
        for id in expected_vc {
            assert!(
                vc.items.iter().any(|i| i.winget_id.as_deref() == Some(id)),
                "Falta {id}"
            );
        }
    }

    #[test]
    fn removed_programs_are_absent_from_default() {
        let cat = Catalog::default_catalog();
        let forbidden = [
            "Microsoft.PowerToys",
            "7zip.7zip",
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
        let gpu_step = cat.steps.iter().find(|s| s.id == "gpu").unwrap();

        let nvidia = Catalog::visible_items(gpu_step, GpuVendor::Nvidia);
        assert_eq!(nvidia.len(), 1);
        assert_eq!(nvidia[0].id, "nvidia-app");

        let amd = Catalog::visible_items(gpu_step, GpuVendor::Amd);
        assert_eq!(amd.len(), 1);
        assert_eq!(amd[0].id, "amd-adrenalin");

        let unknown = Catalog::visible_items(gpu_step, GpuVendor::Unknown);
        assert_eq!(unknown.len(), 2);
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
        assert!(!needs_migration(&v6));
    }

    #[test]
    fn catalog_includes_new_requested_apps() {
        let cat = Catalog::default_catalog();
        let upscayl = cat.find_item("upscayl").unwrap();
        assert_eq!(upscayl.winget_id.as_deref(), Some("Upscayl.Upscayl"));

        for id in ["serein", "supp", "upscreen", "clipgen-studio", "displayfixed"] {
            let item = cat.find_item(id).unwrap();
            assert!(item.is_installable(), "{id} debe ser instalable");
            assert!(matches!(
                item.installer,
                Some(DirectInstaller::GithubRelease { .. })
            ));
        }

        let voicegen = cat.find_item("voicegen").unwrap();
        assert!(!voicegen.is_installable());
        assert_eq!(
            voicegen.download_url.as_deref(),
            Some("https://github.com/ixyren/VoiceGen/releases")
        );
    }

    #[test]
    fn utilidades_includes_klite_mega() {
        let cat = Catalog::default_catalog();
        let util = cat.steps.iter().find(|s| s.id == "utilidades").unwrap();
        assert!(
            util.items.iter().any(|i| i.id == "klite-mega"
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
