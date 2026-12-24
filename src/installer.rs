use crate::downloader::{self, DirectInstaller};
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Instant;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityPhase {
    Resolving,
    Downloading,
    Extracting,
    Installing,
}

impl ActivityPhase {
    pub fn verb_es(self) -> &'static str {
        match self {
            ActivityPhase::Resolving => "Preparando",
            ActivityPhase::Downloading => "Descargando",
            ActivityPhase::Extracting => "Extrayendo",
            ActivityPhase::Installing => "Instalando",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ActivityUpdate {
    pub item_name: String,
    pub phase: ActivityPhase,
    pub detail: Option<String>,
    pub progress: Option<f32>,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub speed_bps: Option<f64>,
}

pub type ActivitySlot = Arc<Mutex<Option<ActivityUpdate>>>;

pub fn publish_activity(slot: &ActivitySlot, update: ActivityUpdate) {
    if let Ok(mut guard) = slot.lock() {
        *guard = Some(update);
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

pub fn format_speed(bps: f64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    if bps >= MB {
        format!("{:.1} MB/s", bps / MB)
    } else if bps >= KB {
        format!("{:.0} KB/s", bps / KB)
    } else {
        format!("{:.0} B/s", bps.max(0.0))
    }
}

/// Instala un elemento vía `winget` o mediante un instalador directo (`DirectInstaller`),
/// publicando telemetría de progreso en `slot`.
/// Debe ejecutarse siempre en un hilo de fondo.
pub fn install_item(
    item_name: &str,
    winget_id: Option<&str>,
    direct: Option<&DirectInstaller>,
    slot: &ActivitySlot,
) -> InstallOutcome {
    if let Some(id) = winget_id {
        install_with_winget(item_name, id, slot)
    } else if let Some(spec) = direct {
        downloader::download_and_install(item_name, spec, |upd| publish_activity(slot, upd))
    } else {
        InstallOutcome::Failed("No hay método de instalación configurado".to_string())
    }
}

#[derive(Debug, Default)]
pub struct WingetProgress {
    pub phase: Option<ActivityPhase>,
    pub progress: Option<f32>,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub speed_bps: Option<f64>,
    pub last_bytes: u64,
    pub last_sample: Option<Instant>,
}

/// Parsea una línea de progreso de `winget` (español o inglés).
/// Devuelve `true` si hubo algún cambio relevante de estado o progreso.
pub fn parse_winget_line(line: &str, current: &mut WingetProgress, now: Instant) -> bool {
    let trimmed = line.trim();
    if trimmed.is_empty() || is_spinner_line(trimmed) {
        return false;
    }
    let lc = trimmed.to_ascii_lowercase();
    let mut changed = false;

    let new_phase = if lc.contains("descargando") || lc.contains("downloading") {
        Some(ActivityPhase::Downloading)
    } else if lc.contains("extrayendo")
        || lc.contains("extracting")
        || lc.contains("comprobando hash")
        || lc.contains("verificando")
        || lc.contains("verifying")
        || lc.contains("successfully verified")
    {
        Some(ActivityPhase::Extracting)
    } else if lc.contains("iniciando la instal")
        || lc.contains("starting package install")
        || lc.contains("instalando")
        || lc.contains("installing")
    {
        Some(ActivityPhase::Installing)
    } else {
        None
    };

    if let Some(phase) = new_phase
        && current.phase != Some(phase)
    {
        current.phase = Some(phase);
        if phase != ActivityPhase::Downloading {
            current.speed_bps = None;
            current.progress = None;
        }
        changed = true;
    }

    if let Some((dl, tot)) = parse_byte_pair(trimmed) {
        current.phase = Some(ActivityPhase::Downloading);
        if tot > 0 {
            current.progress = Some((dl as f32 / tot as f32).clamp(0.0, 1.0));
        }
        if let Some(prev_t) = current.last_sample {
            let dt = now.duration_since(prev_t).as_secs_f64();
            if dt >= 0.15 && dl >= current.last_bytes {
                let inst = (dl - current.last_bytes) as f64 / dt;
                current.speed_bps = Some(match current.speed_bps {
                    Some(prev) => prev * 0.65 + inst * 0.35,
                    None => inst,
                });
                current.last_bytes = dl;
                current.last_sample = Some(now);
            }
        } else {
            current.last_bytes = dl;
            current.last_sample = Some(now);
        }
        current.downloaded_bytes = dl;
        current.total_bytes = Some(tot);
        changed = true;
    } else if let Some(pct) = parse_percent(trimmed) {
        current.progress = Some((pct / 100.0).clamp(0.0, 1.0));
        changed = true;
    }

    changed
}

fn parse_size_token(token: &str) -> Option<u64> {
    let parts: Vec<&str> = token.split_whitespace().collect();
    if parts.len() != 2 {
        return None;
    }
    let num: f64 = parts[0].replace(',', ".").parse().ok()?;
    let mult = match parts[1].to_ascii_uppercase().as_str() {
        "B" => 1.0,
        "KB" | "KIB" => 1024.0,
        "MB" | "MIB" => 1024.0 * 1024.0,
        "GB" | "GIB" => 1024.0 * 1024.0 * 1024.0,
        _ => return None,
    };
    Some((num * mult).max(0.0) as u64)
}

fn parse_byte_pair(line: &str) -> Option<(u64, u64)> {
    let (left, right) = line.split_once('/')?;
    // Tomar el último par "<número> <unidad>" de la izquierda y el primero de la derecha
    let left_tokens: Vec<&str> = left.split_whitespace().collect();
    let right_tokens: Vec<&str> = right.split_whitespace().collect();
    if left_tokens.len() < 2 || right_tokens.len() < 2 {
        return None;
    }
    let l_str = format!(
        "{} {}",
        left_tokens[left_tokens.len() - 2],
        left_tokens[left_tokens.len() - 1]
    );
    let r_str = format!("{} {}", right_tokens[0], right_tokens[1]);
    let dl = parse_size_token(&l_str)?;
    let tot = parse_size_token(&r_str)?;
    (tot > 0).then_some((dl, tot))
}

fn parse_percent(line: &str) -> Option<f32> {
    for tok in line.split_whitespace() {
        if let Some(num) = tok.strip_suffix('%')
            && let Ok(val) = num.replace(',', ".").parse::<f32>()
            && (0.0..=100.0).contains(&val)
        {
            return Some(val);
        }
    }
    None
}

/// Instala un paquete usando `winget` sin ventana de consola y reportando progreso en vivo.
/// Debe ejecutarse en un hilo de fondo.
pub fn install_with_winget(item_name: &str, winget_id: &str, slot: &ActivitySlot) -> InstallOutcome {
    let winget_id = winget_id.trim();
    if winget_id.is_empty() {
        return InstallOutcome::Failed("ID de winget vacío".to_string());
    }

    publish_activity(
        slot,
        ActivityUpdate {
            item_name: item_name.to_string(),
            phase: ActivityPhase::Resolving,
            detail: Some(winget_id.to_string()),
            progress: None,
            downloaded_bytes: 0,
            total_bytes: None,
            speed_bps: None,
        },
    );

    log::info!("Instalando paquete con winget: {winget_id}");
    let mut child = match Command::new("winget")
        .args([
            "install",
            "--id",
            winget_id,
            "-e",
            "--silent",
            "--accept-package-agreements",
            "--accept-source-agreements",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            let msg = if e.kind() == std::io::ErrorKind::NotFound {
                "No se encontró winget en el sistema".to_string()
            } else {
                format!("No se pudo ejecutar winget: {e}")
            };
            log::error!("Error ejecutando winget para {winget_id}: {msg}");
            return InstallOutcome::Failed(msg);
        }
    };

    let mut progress = WingetProgress::default();
    let mut collected_out = Vec::<String>::new();

    if let Some(mut stdout) = child.stdout.take() {
        let mut buf = [0u8; 4096];
        let mut pending = Vec::<u8>::new();
        while let Ok(n) = stdout.read(&mut buf) {
            if n == 0 {
                break;
            }
            for &b in &buf[..n] {
                if b == b'\r' || b == b'\n' {
                    if !pending.is_empty() {
                        let line = String::from_utf8_lossy(&pending).to_string();
                        pending.clear();
                        let trimmed = line.trim();
                        if !trimmed.is_empty() && !is_spinner_line(trimmed) {
                            collected_out.push(trimmed.to_string());
                            if collected_out.len() > 24 {
                                collected_out.remove(0);
                            }
                        }
                        if parse_winget_line(&line, &mut progress, Instant::now()) {
                            publish_activity(
                                slot,
                                ActivityUpdate {
                                    item_name: item_name.to_string(),
                                    phase: progress.phase.unwrap_or(ActivityPhase::Installing),
                                    detail: Some(winget_id.to_string()),
                                    progress: progress.progress,
                                    downloaded_bytes: progress.downloaded_bytes,
                                    total_bytes: progress.total_bytes,
                                    speed_bps: progress.speed_bps,
                                },
                            );
                        }
                    }
                } else {
                    pending.push(b);
                }
            }
        }
        if !pending.is_empty() {
            let line = String::from_utf8_lossy(&pending).to_string();
            let trimmed = line.trim();
            if !trimmed.is_empty() && !is_spinner_line(trimmed) {
                collected_out.push(trimmed.to_string());
            }
        }
    }

    let mut stderr_str = String::new();
    if let Some(mut stderr) = child.stderr.take() {
        let _ = stderr.read_to_string(&mut stderr_str);
    }

    let status = match child.wait() {
        Ok(s) => s,
        Err(e) => return InstallOutcome::Failed(format!("Error esperando a winget: {e}")),
    };

    if status.success() {
        log::info!("Instalación completada: {winget_id}");
        InstallOutcome::Success
    } else {
        let code = status
            .code()
            .map(|c| c.to_string())
            .unwrap_or_else(|| "desconocido".to_string());
        let stdout_joined = collected_out.join("\n");
        let details = summarize_output(&stderr_str, &stdout_joined);
        let msg = if details.is_empty() {
            format!("winget salió con código {code}")
        } else {
            format!("Código {code}: {details}")
        };
        log::error!("Error instalando {winget_id}: {msg}");
        InstallOutcome::Failed(msg)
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
        .all(|c| matches!(c, '-' | '\\' | '|' | '/' | ' ' | '█' | '▒' | '░' | '▓'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_bytes_and_speed() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(15 * 1024), "15 KB");
        assert_eq!(format_bytes(12_582_912), "12.0 MB");
        assert_eq!(format_speed(2.5 * 1024.0 * 1024.0), "2.5 MB/s");
        assert_eq!(format_speed(420.0 * 1024.0), "420 KB/s");
    }

    #[test]
    fn parses_winget_progress_lines() {
        let mut p = WingetProgress::default();
        let now = Instant::now();

        assert!(parse_winget_line("Descargando https://example.com/app.exe", &mut p, now));
        assert_eq!(p.phase, Some(ActivityPhase::Downloading));

        assert!(parse_winget_line("  12.5 MB / 50.0 MB", &mut p, now));
        assert_eq!(p.total_bytes, Some(50 * 1024 * 1024));
        assert!((p.progress.unwrap() - 0.25).abs() < 0.01);

        assert!(parse_winget_line("Extrayendo archivo...", &mut p, now));
        assert_eq!(p.phase, Some(ActivityPhase::Extracting));

        assert!(parse_winget_line("Iniciando la instalación del paquete...", &mut p, now));
        assert_eq!(p.phase, Some(ActivityPhase::Installing));
    }
}
