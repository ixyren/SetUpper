use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const DEFAULT_CATALOG_JSON: &str = include_str!("../assets/catalog.default.json");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Catalog {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub programs: Vec<Program>,
}

fn default_version() -> u32 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Program {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub repo_url: String,
    #[serde(default)]
    pub homepage: Option<String>,
    #[serde(default)]
    pub winget_id: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default = "default_true")]
    pub open_source: bool,
}

fn default_true() -> bool {
    true
}

impl Program {
    /// Devuelve `true` si el programa coincide con la consulta de búsqueda (insensible a mayúsculas).
    pub fn matches_query(&self, query: &str) -> bool {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return true;
        }
        self.name.to_lowercase().contains(&q)
            || self.description.to_lowercase().contains(&q)
            || self.category.to_lowercase().contains(&q)
            || self.tags.iter().any(|t| t.to_lowercase().contains(&q))
            || self
                .winget_id
                .as_deref()
                .map(|w| w.to_lowercase().contains(&q))
                .unwrap_or(false)
    }

    pub fn install_command(&self) -> Option<String> {
        self.winget_id.as_deref().map(|id| {
            format!(
                "winget install --id {id} -e --silent --accept-package-agreements --accept-source-agreements"
            )
        })
    }
}

impl Catalog {
    pub fn default_catalog() -> Catalog {
        serde_json::from_str(DEFAULT_CATALOG_JSON)
            .expect("assets/catalog.default.json debe ser JSON válido")
    }

    /// Devuelve los programas filtrados por categoría (None = todos) y búsqueda.
    pub fn filter(&self, category: Option<&str>, query: &str) -> Vec<&Program> {
        self.programs
            .iter()
            .filter(|p| {
                let cat_ok = match category {
                    Some(c) => p.category.eq_ignore_ascii_case(c),
                    None => true,
                };
                cat_ok && p.matches_query(query)
            })
            .collect()
    }

    /// Cuenta programas por categoría, ordenados alfabéticamente.
    pub fn category_counts(&self) -> Vec<(String, usize)> {
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for p in &self.programs {
            *counts.entry(p.category.clone()).or_insert(0) += 1;
        }
        counts.into_iter().collect()
    }
}

#[derive(Debug, Clone)]
pub struct LoadedCatalog {
    pub catalog: Catalog,
    pub path: PathBuf,
    /// Si el archivo de usuario era inválido, contiene el mensaje de aviso para mostrar en la UI.
    pub warning: Option<String>,
}

/// Ruta del archivo de catálogo: `%APPDATA%\SetUpper\catalog.json`.
pub fn catalog_file_path() -> Result<PathBuf> {
    let base = dirs::config_dir()
        .context("No se pudo localizar el directorio de configuración del usuario (%APPDATA%)")?;
    Ok(base.join("SetUpper").join("catalog.json"))
}

/// Crea el archivo por defecto si no existe y devuelve la ruta.
pub fn ensure_catalog_file(path: &Path) -> Result<()> {
    if !path.exists() {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("No se pudo crear {}", parent.display()))?;
        }
        fs::write(path, DEFAULT_CATALOG_JSON)
            .with_context(|| format!("No se pudo escribir {}", path.display()))?;
        log::info!("Catálogo inicial creado en {}", path.display());
    }
    Ok(())
}

/// Carga el catálogo desde `%APPDATA%\SetUpper\catalog.json`.
/// Si no existe, se crea desde el catálogo por defecto.
/// Si es inválido, devuelve el catálogo por defecto junto con un aviso.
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

    match read_catalog_from_path(&path) {
        Ok(catalog) => LoadedCatalog {
            catalog,
            path,
            warning: None,
        },
        Err(e) => {
            log::warn!("Catálogo inválido en {}: {e:#}", path.display());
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

pub fn read_catalog_from_path(path: &Path) -> Result<Catalog> {
    let raw = fs::read_to_string(path)
        .with_context(|| format!("Error al leer {}", path.display()))?;
    let catalog: Catalog =
        serde_json::from_str(&raw).with_context(|| "Formato JSON inválido".to_string())?;
    Ok(catalog)
}

#[allow(dead_code)]
pub fn save_catalog_to_path(path: &Path, catalog: &Catalog) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(catalog)?;
    fs::write(path, json)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_catalog_parses_and_has_entries() {
        let cat = Catalog::default_catalog();
        assert_eq!(cat.version, 1);
        assert!(cat.programs.len() >= 10);
        assert!(cat.programs.iter().any(|p| p.id == "rustyfiles"));
        assert!(cat.programs.iter().any(|p| p.winget_id.as_deref() == Some("Git.Git")));
    }

    #[test]
    fn filter_by_category_and_query_is_case_insensitive() {
        let cat = Catalog::default_catalog();
        let all = cat.filter(None, "");
        assert_eq!(all.len(), cat.programs.len());

        let by_tag = cat.filter(None, "RUST");
        assert!(by_tag.iter().any(|p| p.id == "rustup"));
        assert!(by_tag.iter().any(|p| p.id == "rustyfiles"));

        let by_cat = cat.filter(Some("archivos"), "");
        assert!(by_cat.iter().all(|p| p.category == "Archivos"));
        assert!(by_cat.iter().any(|p| p.id == "7zip"));

        let combined = cat.filter(Some("Multimedia"), "streaming");
        assert_eq!(combined.len(), 1);
        assert_eq!(combined[0].id, "obs-studio");

        let none = cat.filter(None, "no_existe_esta_app_xyz");
        assert!(none.is_empty());
    }

    #[test]
    fn install_command_only_when_winget_id_present() {
        let cat = Catalog::default_catalog();
        let git = cat.programs.iter().find(|p| p.id == "git").unwrap();
        assert!(git.install_command().unwrap().contains("Git.Git"));

        let rf = cat.programs.iter().find(|p| p.id == "rustyfiles").unwrap();
        assert!(rf.install_command().is_none());
    }
}
