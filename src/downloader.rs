use crate::installer::InstallOutcome;
use crate::winshell;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const MAX_DOWNLOAD_BYTES: u64 = 2 * 1024 * 1024 * 1024;
const NVIDIA_CLIENT_PREFIX: &str = "https://us.download.nvidia.com/nvapp/client/";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DirectInstaller {
    NvidiaApp {
        page_url: String,
        fallback_url: String,
        #[serde(default)]
        silent_args: Vec<String>,
    },
    GithubRelease {
        repo: String,
        asset_suffix: String,
        #[serde(default)]
        exclude_substrings: Vec<String>,
        #[serde(default)]
        silent_args: Vec<String>,
        #[serde(default)]
        elevate: bool,
        #[serde(default)]
        include_prereleases: bool,
    },
}

#[derive(Deserialize)]
struct GithubReleaseResponse {
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

/// Extrae la primera URL directa del instalador x64 de NVIDIA App desde el HTML oficial.
pub fn extract_nvidia_x64_url(html: &str) -> Option<String> {
    let mut rest = html;
    while let Some(pos) = rest.find(NVIDIA_CLIENT_PREFIX) {
        let candidate = &rest[pos..];
        let end = candidate
            .find(|c: char| matches!(c, '"' | '\'' | '<' | '>' | '\\') || c.is_whitespace())
            .unwrap_or(candidate.len());
        let url = &candidate[..end];
        if url.ends_with("_x64.exe") {
            return Some(url.to_string());
        }
        rest = &candidate[NVIDIA_CLIENT_PREFIX.len()..];
    }
    None
}

/// Selecciona el primer asset de un release de GitHub cuyo nombre termine en `suffix`
/// y no contenga ninguno de los fragmentos en `exclude`.
pub fn select_github_asset(
    json: &str,
    suffix: &str,
    exclude: &[String],
) -> Option<(String, String)> {
    let parsed: GithubReleaseResponse = serde_json::from_str(json).ok()?;
    pick_asset_from_release(parsed, suffix, exclude)
}

/// Selecciona el primer asset válido recorriendo una lista de releases (útil para prereleases/nightly).
pub fn select_github_asset_from_list(
    json: &str,
    suffix: &str,
    exclude: &[String],
) -> Option<(String, String)> {
    let releases: Vec<GithubReleaseResponse> = serde_json::from_str(json).ok()?;
    for release in releases {
        if let Some(found) = pick_asset_from_release(release, suffix, exclude) {
            return Some(found);
        }
    }
    None
}

fn pick_asset_from_release(
    release: GithubReleaseResponse,
    suffix: &str,
    exclude: &[String],
) -> Option<(String, String)> {
    let suffix_lc = suffix.to_ascii_lowercase();
    let exclude_lc: Vec<String> = exclude.iter().map(|s| s.to_ascii_lowercase()).collect();

    release.assets.into_iter().find_map(|asset| {
        let name_lc = asset.name.to_ascii_lowercase();
        if name_lc.ends_with(&suffix_lc) && exclude_lc.iter().all(|ex| !name_lc.contains(ex)) {
            Some((asset.name, asset.browser_download_url))
        } else {
            None
        }
    })
}

fn http_agent() -> ureq::Agent {
    let config = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .build();
    config.into()
}

fn temp_download_dir() -> Result<PathBuf> {
    let dir = std::env::temp_dir().join("SetUpper");
    fs::create_dir_all(&dir)
        .with_context(|| format!("No se pudo crear el directorio temporal {}", dir.display()))?;
    Ok(dir)
}

fn download_to_file(agent: &ureq::Agent, url: &str, dest: &Path, user_agent: &str) -> Result<()> {
    log::info!("Descargando {url} -> {}", dest.display());
    let mut res = agent
        .get(url)
        .header("User-Agent", user_agent)
        .call()
        .with_context(|| format!("Error descargando {url}"))?;

    let mut reader = res.body_mut().with_config().limit(MAX_DOWNLOAD_BYTES).reader();
    let mut file =
        File::create(dest).with_context(|| format!("No se pudo crear {}", dest.display()))?;
    let bytes = io::copy(&mut reader, &mut file)
        .with_context(|| format!("Error guardando {}", dest.display()))?;
    if bytes == 0 {
        bail!("El archivo descargado está vacío");
    }
    log::info!("Descarga completada: {} bytes en {}", bytes, dest.display());
    Ok(())
}

fn run_installer_file(dest: &Path, silent_args: &[String], elevate: bool) -> Result<u32> {
    log::info!(
        "Ejecutando instalador {} {:?} (elevate={elevate})",
        dest.display(),
        silent_args
    );
    if elevate {
        winshell::run_elevated_and_wait(dest, silent_args)
    } else {
        let out = Command::new(dest)
            .args(silent_args)
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .with_context(|| format!("No se pudo ejecutar {}", dest.display()))?;
        Ok(out.status.code().unwrap_or(1) as u32)
    }
}

/// Descarga y ejecuta un instalador directo en hilo de fondo, limpiando el archivo temporal al terminar.
pub fn download_and_install(spec: &DirectInstaller) -> InstallOutcome {
    match run_direct_install(spec) {
        Ok(0) | Ok(3010) => InstallOutcome::Success,
        Ok(code) => InstallOutcome::Failed(format!("El instalador salió con código {code}")),
        Err(e) => {
            log::error!("Error en instalación directa: {e:#}");
            InstallOutcome::Failed(format!("{e}"))
        }
    }
}

fn run_direct_install(spec: &DirectInstaller) -> Result<u32> {
    let agent = http_agent();
    let dir = temp_download_dir()?;

    let (dest, silent_args, elevate) = match spec {
        DirectInstaller::NvidiaApp {
            page_url,
            fallback_url,
            silent_args,
        } => {
            let resolved = match agent
                .get(page_url)
                .header("User-Agent", "Mozilla/5.0")
                .call()
                .and_then(|mut r| r.body_mut().read_to_string())
            {
                Ok(html) => extract_nvidia_x64_url(&html).unwrap_or_else(|| {
                    log::warn!("No se encontró enlace dinámico de NVIDIA App; usando respaldo");
                    fallback_url.clone()
                }),
                Err(e) => {
                    log::warn!("No se pudo consultar {page_url}: {e}; usando respaldo");
                    fallback_url.clone()
                }
            };
            let dest = dir.join("NVIDIA_app_x64.exe");
            download_to_file(&agent, &resolved, &dest, "Mozilla/5.0")?;
            (dest, silent_args.as_slice(), true)
        }
        DirectInstaller::GithubRelease {
            repo,
            asset_suffix,
            exclude_substrings,
            silent_args,
            elevate,
            include_prereleases,
        } => {
            let api_url = if *include_prereleases {
                format!("https://api.github.com/repos/{repo}/releases?per_page=10")
            } else {
                format!("https://api.github.com/repos/{repo}/releases/latest")
            };
            let json = agent
                .get(&api_url)
                .header("User-Agent", "SetUpper")
                .header("Accept", "application/vnd.github+json")
                .call()
                .with_context(|| format!("No se pudo consultar el release de {repo}"))?
                .body_mut()
                .read_to_string()
                .context("Error leyendo la respuesta de GitHub Releases")?;

            let selected = if *include_prereleases {
                select_github_asset_from_list(&json, asset_suffix, exclude_substrings)
            } else {
                select_github_asset(&json, asset_suffix, exclude_substrings)
            };
            let (name, url) = selected.with_context(|| {
                format!("No se encontró instalador '*{asset_suffix}' en {repo}")
            })?;
            let safe_name: String = name
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                        c
                    } else {
                        '_'
                    }
                })
                .collect();
            let dest = dir.join(safe_name);
            download_to_file(&agent, &url, &dest, "SetUpper")?;
            (dest, silent_args.as_slice(), *elevate)
        }
    };

    let result = run_installer_file(&dest, silent_args, elevate);
    let _ = fs::remove_file(&dest);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_nvidia_x64_url_from_html() {
        let html = r#"
            <a href="https://us.download.nvidia.com/nvapp/client/11.0.9.603/arm64/NVIDIA_app_v11.0.9.603_arm64.exe">ARM</a>
            <a href="https://us.download.nvidia.com/nvapp/client/11.0.9.603/x64/NVIDIA_app_v11.0.9.603_x64.exe">x64</a>
        "#;
        assert_eq!(
            extract_nvidia_x64_url(html).as_deref(),
            Some("https://us.download.nvidia.com/nvapp/client/11.0.9.603/x64/NVIDIA_app_v11.0.9.603_x64.exe")
        );
        assert!(extract_nvidia_x64_url("<html>sin enlace</html>").is_none());
    }

    #[test]
    fn selects_x64_github_release_asset_excluding_arm64() {
        let json = r#"{
            "assets": [
                {
                    "name": "rustyfiles-win-arm64-Setup.exe",
                    "browser_download_url": "https://example.com/arm64.exe"
                },
                {
                    "name": "rustyfiles-win-Setup.exe",
                    "browser_download_url": "https://example.com/x64.exe"
                }
            ]
        }"#;
        let selected = select_github_asset(json, "win-Setup.exe", &["arm64".to_string()]);
        assert_eq!(
            selected,
            Some((
                "rustyfiles-win-Setup.exe".to_string(),
                "https://example.com/x64.exe".to_string()
            ))
        );
    }

    #[test]
    fn selects_serein_x64_setup_from_release_list() {
        let json = r#"[
            {
                "assets": [
                    {
                        "name": "serein-v1.0.0-nightly-Windows-ARM64-Setup.exe",
                        "browser_download_url": "https://example.com/serein-arm64.exe"
                    },
                    {
                        "name": "serein-v1.0.0-nightly-Windows-X64-Setup.exe",
                        "browser_download_url": "https://example.com/serein-x64.exe"
                    }
                ]
            }
        ]"#;
        let selected =
            select_github_asset_from_list(json, "Windows-X64-Setup.exe", &["arm64".to_string()]);
        assert_eq!(
            selected,
            Some((
                "serein-v1.0.0-nightly-Windows-X64-Setup.exe".to_string(),
                "https://example.com/serein-x64.exe".to_string()
            ))
        );
    }
}
