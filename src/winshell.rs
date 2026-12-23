use anyhow::{Result, bail};
use std::path::Path;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, w};

/// Abre una URL HTTPS en el navegador predeterminado usando `ShellExecuteW`.
pub fn open_url(url: &str) -> Result<()> {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://") && !trimmed.starts_with("http://") {
        bail!("Solo se permiten enlaces HTTP/HTTPS: {trimmed}");
    }
    shell_execute_open(trimmed)
}

/// Abre un archivo o carpeta local existente usando `ShellExecuteW`.
pub fn open_path(path: &Path) -> Result<()> {
    if !path.exists() {
        bail!("La ruta no existe: {}", path.display());
    }
    let s = path.to_string_lossy();
    shell_execute_open(&s)
}

fn shell_execute_open(target: &str) -> Result<()> {
    let wide = HSTRING::from(target);
    let result = unsafe { ShellExecuteW(None, w!("open"), &wide, None, None, SW_SHOWNORMAL) };
    // Según la documentación de Win32, valores <= 32 indican error.
    let code = result.0 as isize;
    if code <= 32 {
        bail!("ShellExecuteW falló (código {code}) al abrir {target}");
    }
    Ok(())
}
