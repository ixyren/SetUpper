use anyhow::{Result, bail};
use std::path::Path;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject};
use windows::Win32::UI::Shell::{
    SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW, ShellExecuteW,
};
use windows::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOWNORMAL};
use windows::core::{HSTRING, PCWSTR, w};

/// Abre una URL HTTP/HTTPS en el navegador predeterminado usando `ShellExecuteW`.
/// IMPORTANTE: llamar siempre desde un hilo de fondo, nunca desde el hilo de UI de GPUI.
pub fn open_url(url: &str) -> Result<()> {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://") && !trimmed.starts_with("http://") {
        bail!("Solo se permiten enlaces HTTP/HTTPS: {trimmed}");
    }
    shell_execute_open(trimmed)
}

/// Abre un archivo o carpeta local existente usando `ShellExecuteW`.
/// IMPORTANTE: llamar siempre desde un hilo de fondo, nunca desde el hilo de UI de GPUI.
pub fn open_path(path: &Path) -> Result<()> {
    if !path.exists() {
        bail!("La ruta no existe: {}", path.display());
    }
    let s = path.to_string_lossy();
    shell_execute_open(&s)
}

/// Ejecuta un instalador con elevación UAC (`runas`) y espera a que termine, devolviendo su código de salida.
/// IMPORTANTE: llamar siempre desde un hilo de fondo.
pub fn run_elevated_and_wait(exe: &Path, args: &[String]) -> Result<u32> {
    if !exe.exists() {
        bail!("No se encontró el instalador en {}", exe.display());
    }

    let wide_exe = HSTRING::from(exe.as_os_str());
    let joined_args = args.join(" ");
    let wide_args = HSTRING::from(&joined_args);

    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(wide_exe.as_ptr()),
        lpParameters: if args.is_empty() {
            PCWSTR::null()
        } else {
            PCWSTR(wide_args.as_ptr())
        },
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };

    if let Err(e) = unsafe { ShellExecuteExW(&mut info) } {
        log::warn!("ShellExecuteExW falló para {}: {e}", exe.display());
        bail!("Instalación cancelada o sin permisos de administrador");
    }

    if info.hProcess.is_invalid() {
        bail!("No se obtuvo el identificador de proceso del instalador");
    }

    unsafe {
        WaitForSingleObject(info.hProcess, INFINITE);
    }

    let mut code = 0u32;
    let code_res = unsafe { GetExitCodeProcess(info.hProcess, &mut code) };
    let _ = unsafe { CloseHandle(info.hProcess) };
    code_res?;
    Ok(code)
}

/// Ejecuta un comando del sistema con elevación UAC (`runas`) y ventana oculta, esperando su código de salida.
/// IMPORTANTE: llamar siempre desde un hilo de fondo.
pub fn run_elevated_hidden_and_wait(exe: &str, args: &str) -> Result<u32> {
    let wide_exe = HSTRING::from(exe);
    let wide_args = HSTRING::from(args);

    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(wide_exe.as_ptr()),
        lpParameters: if args.is_empty() {
            PCWSTR::null()
        } else {
            PCWSTR(wide_args.as_ptr())
        },
        nShow: SW_HIDE.0,
        ..Default::default()
    };

    if let Err(e) = unsafe { ShellExecuteExW(&mut info) } {
        log::warn!("ShellExecuteExW elevado falló para {exe}: {e}");
        bail!("Acción cancelada o sin permisos de administrador");
    }

    if info.hProcess.is_invalid() {
        bail!("No se obtuvo el identificador de proceso");
    }

    unsafe {
        WaitForSingleObject(info.hProcess, INFINITE);
    }

    let mut code = 0u32;
    let code_res = unsafe { GetExitCodeProcess(info.hProcess, &mut code) };
    let _ = unsafe { CloseHandle(info.hProcess) };
    code_res?;
    Ok(code)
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
