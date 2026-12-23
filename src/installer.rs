use crate::downloader::{self, DirectInstaller};
use std::os::windows::process::CommandExt;
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallStatus {
    Idle,
    Queued,
    Installing,
    Installed,
    Failed(String),
}

#[derive(Debug, Clone)]
pub enum InstallOutcome {
    Success,
    Failed(String),
}

/// Instala un elemento vía `winget` o mediante un instalador directo (`DirectInstaller`).
/// Debe ejecutarse siempre en un hilo de fondo.
pub fn install_item(winget_id: Option<&str>, direct: Option<&DirectInstaller>) -> InstallOutcome {
    if let Some(id) = winget_id {
        install_with_winget(id)
    } else if let Some(spec) = direct {
        downloader::download_and_install(spec)
    } else {
        InstallOutcome::Failed("No hay método de instalación configurado".to_string())
    }
}

/// Instala un paquete usando `winget` sin ventana de consola.
/// Debe ejecutarse en un hilo de fondo.
pub fn install_with_winget(winget_id: &str) -> InstallOutcome {
    let winget_id = winget_id.trim();
    if winget_id.is_empty() {
        return InstallOutcome::Failed("ID de winget vacío".to_string());
    }

    log::info!("Instalando paquete con winget: {winget_id}");
    let output = Command::new("winget")
        .args([
            "install",
            "--id",
            winget_id,
            "-e",
            "--silent",
            "--accept-package-agreements",
            "--accept-source-agreements",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    match output {
        Ok(out) if out.status.success() => {
            log::info!("Instalación completada: {winget_id}");
            InstallOutcome::Success
        }
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let stderr = String::from_utf8_lossy(&out.stderr);
            let code = out
                .status
                .code()
                .map(|c| c.to_string())
                .unwrap_or_else(|| "desconocido".to_string());
            let details = summarize_output(&stderr, &stdout);
            let msg = if details.is_empty() {
                format!("winget salió con código {code}")
            } else {
                format!("Código {code}: {details}")
            };
            log::error!("Error instalando {winget_id}: {msg}");
            InstallOutcome::Failed(msg)
        }
        Err(e) => {
            let msg = if e.kind() == std::io::ErrorKind::NotFound {
                "No se encontró winget en el sistema".to_string()
            } else {
                format!("No se pudo ejecutar winget: {e}")
            };
            log::error!("Error ejecutando winget para {winget_id}: {msg}");
            InstallOutcome::Failed(msg)
        }
    }
}

fn summarize_output(stderr: &str, stdout: &str) -> String {
    let source = if !stderr.trim().is_empty() {
        stderr
    } else {
        stdout
    };
    let lines: Vec<&str> = source
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !is_spinner_line(l))
        .collect();
    let tail = if lines.len() > 3 {
        &lines[lines.len() - 3..]
    } else {
        &lines[..]
    };
    tail.join(" | ")
}

fn is_spinner_line(line: &str) -> bool {
    line.chars()
        .all(|c| matches!(c, '-' | '\\' | '|' | '/' | ' ' | '█' | '▒' | '░'))
}
