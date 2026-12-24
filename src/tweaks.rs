use crate::winshell;
use anyhow::{Context, Result, bail};
use std::collections::HashSet;
use std::os::windows::process::CommandExt;
use std::process::Command;
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_SETMOUSE, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SystemParametersInfoW,
};
use windows_registry::{CURRENT_USER, LOCAL_MACHINE};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const GUID_HIGH_PERF: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
const GUID_BALANCED: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PowerPlanKind {
    HighPerformance,
    Balanced,
    Other(String),
}

impl PowerPlanKind {
    pub fn label(&self) -> String {
        match self {
            PowerPlanKind::HighPerformance => "Alto rendimiento".to_string(),
            PowerPlanKind::Balanced => "Equilibrado".to_string(),
            PowerPlanKind::Other(name) if !name.is_empty() => name.clone(),
            PowerPlanKind::Other(_) => "Personalizado".to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct BloatwareApp {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub package_pattern: &'static str,
}

pub const BLOATWARE_APPS: &[BloatwareApp] = &[
    BloatwareApp {
        id: "bing-news",
        name: "Noticias (MSN News)",
        description: "Feed de noticias y widgets de MSN.",
        package_pattern: "Microsoft.BingNews",
    },
    BloatwareApp {
        id: "bing-weather",
        name: "El Tiempo",
        description: "Aplicación predeterminada de clima de Microsoft.",
        package_pattern: "Microsoft.BingWeather",
    },
    BloatwareApp {
        id: "bing-search",
        name: "Búsqueda Bing",
        description: "Integración de búsquedas Bing en el sistema.",
        package_pattern: "Microsoft.BingSearch",
    },
    BloatwareApp {
        id: "clipchamp",
        name: "Microsoft Clipchamp",
        description: "Editor de vídeo web preinstalado.",
        package_pattern: "Clipchamp.Clipchamp",
    },
    BloatwareApp {
        id: "solitaire",
        name: "Solitaire & Casual Games",
        description: "Colección de juegos de Microsoft con anuncios.",
        package_pattern: "Microsoft.MicrosoftSolitaireCollection",
    },
    BloatwareApp {
        id: "get-help",
        name: "Obtener ayuda",
        description: "Asistente de soporte preinstalado de Windows.",
        package_pattern: "Microsoft.GetHelp",
    },
    BloatwareApp {
        id: "get-started",
        name: "Sugerencias de Windows",
        description: "Consejos y bienvenida del sistema operativo.",
        package_pattern: "Microsoft.Getstarted",
    },
    BloatwareApp {
        id: "feedback-hub",
        name: "Centro de opiniones",
        description: "Herramienta para enviar informes a Microsoft.",
        package_pattern: "Microsoft.WindowsFeedbackHub",
    },
    BloatwareApp {
        id: "your-phone",
        name: "Enlace Móvil (Phone Link)",
        description: "Sincronización con teléfonos móviles.",
        package_pattern: "Microsoft.YourPhone",
    },
    BloatwareApp {
        id: "people",
        name: "Contactos",
        description: "Aplicación heredada de agenda y contactos.",
        package_pattern: "Microsoft.People",
    },
    BloatwareApp {
        id: "maps",
        name: "Mapas",
        description: "Aplicación de mapas de Microsoft.",
        package_pattern: "Microsoft.WindowsMaps",
    },
    BloatwareApp {
        id: "todos",
        name: "Microsoft To Do",
        description: "Lista de tareas preinstalada.",
        package_pattern: "Microsoft.Todos",
    },
    BloatwareApp {
        id: "office-hub",
        name: "Microsoft 365 Hub",
        description: "Lanzador promocional de Microsoft 365.",
        package_pattern: "Microsoft.MicrosoftOfficeHub",
    },
    BloatwareApp {
        id: "outlook",
        name: "Nuevo Outlook",
        description: "Cliente web de correo Outlook preinstalado.",
        package_pattern: "Microsoft.OutlookForWindows",
    },
    BloatwareApp {
        id: "copilot",
        name: "Microsoft Copilot",
        description: "Asistente de IA Copilot preinstalado.",
        package_pattern: "Microsoft.Copilot",
    },
    BloatwareApp {
        id: "zune-video",
        name: "Películas y TV",
        description: "Reproductor y tienda de vídeo heredada.",
        package_pattern: "Microsoft.ZuneVideo",
    },
    BloatwareApp {
        id: "power-automate",
        name: "Power Automate",
        description: "Automatización de flujos de escritorio de Microsoft.",
        package_pattern: "Microsoft.PowerAutomateDesktop",
    },
    BloatwareApp {
        id: "quick-assist",
        name: "Asistencia rápida",
        description: "Soporte remoto integrado de Windows.",
        package_pattern: "Microsoft.QuickAssist",
    },
    BloatwareApp {
        id: "cortana",
        name: "Cortana",
        description: "Antiguo asistente de voz de Windows.",
        package_pattern: "Microsoft.549981C3F5F10",
    },
    BloatwareApp {
        id: "gaming-app",
        name: "Xbox App",
        description: "Aplicación de juegos y tienda Xbox para PC.",
        package_pattern: "Microsoft.GamingApp",
    },
];

#[derive(Debug, Clone, Default)]
pub struct TweakSnapshot {
    pub active_power_plan: Option<PowerPlanKind>,
    pub hibernation_enabled: Option<bool>,
    pub standby_timeout_ac_min: Option<u32>,
    pub monitor_timeout_ac_min: Option<u32>,
    pub mouse_accel_disabled: bool,
    pub telemetry_disabled: bool,
    pub defender_realtime_disabled: bool,
    pub installed_bloatware: HashSet<String>,
}

impl TweakSnapshot {
    /// Cuenta cuántos ajustes de optimización están aplicados actualmente (sobre 5 base).
    pub fn applied_count(&self) -> usize {
        let mut count = 0usize;
        if matches!(self.active_power_plan, Some(PowerPlanKind::HighPerformance)) {
            count += 1;
        }
        if self.hibernation_enabled == Some(false) {
            count += 1;
        }
        if self.standby_timeout_ac_min == Some(0) {
            count += 1;
        }
        if self.mouse_accel_disabled {
            count += 1;
        }
        if self.telemetry_disabled {
            count += 1;
        }
        if self.defender_realtime_disabled {
            count += 1;
        }
        count
    }

    pub const TOTAL_BASE_TWEAKS: usize = 6;
}

fn run_hidden_output(program: &str, args: &[&str]) -> Result<String> {
    let output = Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .with_context(|| format!("No se pudo ejecutar {program}"))?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

pub fn parse_active_power_scheme(output: &str) -> PowerPlanKind {
    let lower = output.to_ascii_lowercase();
    if lower.contains(GUID_HIGH_PERF) {
        return PowerPlanKind::HighPerformance;
    }
    if lower.contains(GUID_BALANCED) {
        return PowerPlanKind::Balanced;
    }
    if let (Some(start), Some(end)) = (output.rfind('('), output.rfind(')'))
        && end > start + 1
    {
        return PowerPlanKind::Other(output[start + 1..end].trim().to_string());
    }
    PowerPlanKind::Other(String::new())
}

/// Extrae el índice actual de energía de CA (en segundos → minutos) de `powercfg /query`.
/// Funciona tanto en Windows en inglés ("Current AC Power Setting Index: 0x...") como en
/// español ("Índice de configuración de energía de CA actual: 0x...").
pub fn parse_powercfg_ac_minutes(output: &str) -> Option<u32> {
    let lines: Vec<&str> = output.lines().collect();
    // Busca la primera línea de valor de CA (antes de la línea de CC/DC).
    for line in &lines {
        let lower = line.to_ascii_lowercase();
        let is_ac = lower.contains("current ac power setting index")
            || lower.contains("ca actual")
            || (lower.contains(" de ca") && line.contains("0x"));
        if is_ac && let Some(secs) = extract_hex_u32(line) {
            return Some(secs / 60);
        }
    }
    // Respaldo: en powercfg /query, siempre aparecen dos índices hexadecimales al final: AC primero, DC segundo.
    let hex_vals: Vec<u32> = lines
        .iter()
        .rev()
        .filter_map(|l| extract_hex_u32(l))
        .take(2)
        .collect();
    if hex_vals.len() == 2 {
        return Some(hex_vals[1] / 60);
    }
    None
}

fn extract_hex_u32(line: &str) -> Option<u32> {
    line.split_whitespace()
        .rev()
        .find_map(|tok| {
            let clean = tok
                .trim_matches(|c: char| !c.is_ascii_alphanumeric())
                .strip_prefix("0x")
                .or_else(|| {
                    tok.trim_matches(|c: char| !c.is_ascii_alphanumeric())
                        .strip_prefix("0X")
                })?;
            u32::from_str_radix(clean, 16).ok()
        })
}

fn extract_guid(output: &str) -> Option<String> {
    output.split_whitespace().find_map(|tok| {
        let clean = tok.trim_matches(|c: char| c == '(' || c == ')' || c == ',');
        if clean.len() == 36
            && clean.chars().enumerate().all(|(i, c)| match i {
                8 | 13 | 18 | 23 => c == '-',
                _ => c.is_ascii_hexdigit(),
            })
        {
            Some(clean.to_ascii_lowercase())
        } else {
            None
        }
    })
}

pub fn is_allowed_bloatware_package(pkg: &str) -> bool {
    BLOATWARE_APPS.iter().any(|app| app.package_pattern == pkg)
}

fn read_hibernation_enabled() -> Option<bool> {
    let key = LOCAL_MACHINE
        .open(r"SYSTEM\CurrentControlSet\Control\Power")
        .ok()?;
    let val = key.get_u32("HibernateEnabled").ok()?;
    Some(val != 0)
}

fn read_mouse_accel_disabled() -> bool {
    let Ok(key) = CURRENT_USER.open(r"Control Panel\Mouse") else {
        return false;
    };
    let speed = key.get_string("MouseSpeed").unwrap_or_default();
    let t1 = key.get_string("MouseThreshold1").unwrap_or_default();
    let t2 = key.get_string("MouseThreshold2").unwrap_or_default();
    speed.trim() == "0" && t1.trim() == "0" && t2.trim() == "0"
}

fn read_telemetry_disabled() -> bool {
    let Ok(key) = LOCAL_MACHINE.open(r"SOFTWARE\Policies\Microsoft\Windows\DataCollection") else {
        return false;
    };
    key.get_u32("AllowTelemetry").ok() == Some(0)
}

/// Comprueba si la protección en tiempo real de Windows Defender está desactivada
/// (directiva DisableRealtimeMonitoring = 1 en HKLM).
fn read_defender_realtime_disabled() -> bool {
    let Ok(key) = LOCAL_MACHINE.open(r"SOFTWARE\Policies\Microsoft\Windows Defender") else {
        return false;
    };
    key.get_u32("DisableRealtimeMonitoring").ok() == Some(1)
}

/// Genera el script PowerShell que aplica o revierte la directiva de
/// protección en tiempo real de Windows Defender.
pub fn defender_realtime_script(disable: bool) -> &'static str {
    if disable {
        concat!(
            "New-Item -Path 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows Defender' -Force | Out-Null; ",
            "Set-ItemProperty -Path 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows Defender' -Name 'DisableRealtimeMonitoring' -Type DWord -Value 1; ",
            "if (Get-Command Set-MpPreference -ErrorAction SilentlyContinue) { Set-MpPreference -DisableRealtimeMonitoring $true -ErrorAction SilentlyContinue }"
        )
    } else {
        concat!(
            "Remove-ItemProperty -Path 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows Defender' -Name 'DisableRealtimeMonitoring' -ErrorAction SilentlyContinue; ",
            "if (Get-Command Set-MpPreference -ErrorAction SilentlyContinue) { Set-MpPreference -DisableRealtimeMonitoring $false -ErrorAction SilentlyContinue }"
        )
    }
}

fn read_installed_bloatware() -> HashSet<String> {
    let mut found = HashSet::new();
    let Ok(out) = run_hidden_output(
        "powershell.exe",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "Get-AppxPackage | Select-Object -ExpandProperty Name",
        ],
    ) else {
        return found;
    };
    let names: HashSet<String> = out
        .lines()
        .map(|l| l.trim().to_ascii_lowercase())
        .filter(|l| !l.is_empty())
        .collect();
    for app in BLOATWARE_APPS {
        if names.contains(&app.package_pattern.to_ascii_lowercase()) {
            found.insert(app.package_pattern.to_string());
        }
    }
    found
}

/// Escanea el estado actual de todos los tweaks y bloatware en segundo plano.
pub fn scan_tweaks() -> TweakSnapshot {
    let active_power_plan = run_hidden_output("powercfg.exe", &["/getactivescheme"])
        .ok()
        .map(|s| parse_active_power_scheme(&s));

    let standby_timeout_ac_min =
        run_hidden_output("powercfg.exe", &["/query", "SCHEME_CURRENT", "SUB_SLEEP", "STANDBYIDLE"])
            .ok()
            .and_then(|s| parse_powercfg_ac_minutes(&s));

    let monitor_timeout_ac_min =
        run_hidden_output("powercfg.exe", &["/query", "SCHEME_CURRENT", "SUB_VIDEO", "VIDEOIDLE"])
            .ok()
            .and_then(|s| parse_powercfg_ac_minutes(&s));

    let hibernation_enabled = read_hibernation_enabled();
    let mouse_accel_disabled = read_mouse_accel_disabled();
    let telemetry_disabled = read_telemetry_disabled();
    let defender_realtime_disabled = read_defender_realtime_disabled();
    let installed_bloatware = read_installed_bloatware();

    log::info!(
        "Tweaks detectados: plan={:?}, hib={:?}, sleep={:?}m, pantalla={:?}m, mouse_sin_acel={}, telemetria_off={}, defender_rt_off={}, bloatware={}",
        active_power_plan,
        hibernation_enabled,
        standby_timeout_ac_min,
        monitor_timeout_ac_min,
        mouse_accel_disabled,
        telemetry_disabled,
        defender_realtime_disabled,
        installed_bloatware.len()
    );

    TweakSnapshot {
        active_power_plan,
        hibernation_enabled,
        standby_timeout_ac_min,
        monitor_timeout_ac_min,
        mouse_accel_disabled,
        telemetry_disabled,
        defender_realtime_disabled,
        installed_bloatware,
    }
}

pub fn set_high_performance_plan() -> Result<String> {
    let status = Command::new("powercfg.exe")
        .args(["/setactive", GUID_HIGH_PERF])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .context("No se pudo ejecutar powercfg")?;
    if status.success() {
        return Ok("Plan de energía cambiado a Alto rendimiento.".to_string());
    }
    // En equipos con Modern Standby, el GUID clásico puede estar oculto: lo duplicamos y activamos.
    let dup_out = run_hidden_output("powercfg.exe", &["/duplicatescheme", GUID_HIGH_PERF])?;
    let Some(new_guid) = extract_guid(&dup_out) else {
        bail!("No se pudo habilitar el plan de Alto rendimiento en este equipo.");
    };
    let status2 = Command::new("powercfg.exe")
        .args(["/setactive", &new_guid])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .context("No se pudo activar el plan duplicado")?;
    if !status2.success() {
        bail!("powercfg falló al activar el plan de Alto rendimiento.");
    }
    Ok("Plan de energía cambiado a Alto rendimiento.".to_string())
}

pub fn set_balanced_plan() -> Result<String> {
    let status = Command::new("powercfg.exe")
        .args(["/setactive", GUID_BALANCED])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .context("No se pudo ejecutar powercfg")?;
    if !status.success() {
        bail!("No se pudo restaurar el plan Equilibrado.");
    }
    Ok("Plan de energía cambiado a Equilibrado.".to_string())
}

pub fn set_hibernation(enabled: bool) -> Result<String> {
    let arg = if enabled { "/h on" } else { "/h off" };
    let code = winshell::run_elevated_hidden_and_wait("powercfg.exe", arg)?;
    if code != 0 {
        bail!("powercfg devolvió código {code} al cambiar la hibernación.");
    }
    Ok(if enabled {
        "Hibernación reactivada.".to_string()
    } else {
        "Hibernación desactivada y archivo hiberfil.sys liberado.".to_string()
    })
}

pub fn set_standby_timeout_ac(minutes: u32) -> Result<String> {
    let min_str = minutes.to_string();
    let status = Command::new("powercfg.exe")
        .args(["/change", "standby-timeout-ac", &min_str])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .context("No se pudo ejecutar powercfg")?;
    if !status.success() {
        bail!("No se pudo cambiar el tiempo de suspensión.");
    }
    Ok(if minutes == 0 {
        "Suspensión automática (CA) desactivada.".to_string()
    } else {
        format!("Suspensión automática (CA) ajustada a {minutes} min.")
    })
}

pub fn set_monitor_timeout_ac(minutes: u32) -> Result<String> {
    let min_str = minutes.to_string();
    let status = Command::new("powercfg.exe")
        .args(["/change", "monitor-timeout-ac", &min_str])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .context("No se pudo ejecutar powercfg")?;
    if !status.success() {
        bail!("No se pudo cambiar el tiempo de apagado de pantalla.");
    }
    Ok(if minutes == 0 {
        "Apagado automático de pantalla (CA) desactivado.".to_string()
    } else {
        format!("Apagado de pantalla (CA) ajustado a {minutes} min.")
    })
}

pub fn set_mouse_acceleration(disable: bool) -> Result<String> {
    let key = CURRENT_USER
        .create(r"Control Panel\Mouse")
        .context("No se pudo abrir HKCU\\Control Panel\\Mouse")?;
    let (speed, t1, t2, mut params): (&str, &str, &str, [i32; 3]) = if disable {
        ("0", "0", "0", [0, 0, 0])
    } else {
        ("1", "6", "10", [6, 10, 1])
    };
    key.set_string("MouseSpeed", speed)?;
    key.set_string("MouseThreshold1", t1)?;
    key.set_string("MouseThreshold2", t2)?;

    let ok = unsafe {
        SystemParametersInfoW(
            SPI_SETMOUSE,
            0,
            Some(params.as_mut_ptr().cast()),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    };
    if let Err(e) = ok {
        log::warn!("SystemParametersInfoW(SPI_SETMOUSE) falló: {e}");
    }

    Ok(if disable {
        "Aceleración del ratón desactivada inmediatamente.".to_string()
    } else {
        "Aceleración del ratón restaurada a valores predeterminados.".to_string()
    })
}

pub fn set_basic_telemetry(disable: bool) -> Result<String> {
    let script = if disable {
        concat!(
            "New-Item -Path 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\DataCollection' -Force | Out-Null; ",
            "Set-ItemProperty -Path 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\DataCollection' -Name 'AllowTelemetry' -Type DWord -Value 0; ",
            "New-Item -Path 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\AdvertisingInfo' -Force | Out-Null; ",
            "Set-ItemProperty -Path 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\AdvertisingInfo' -Name 'DisabledByGroupPolicy' -Type DWord -Value 1; ",
            "New-Item -Path 'HKCU:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Privacy' -Force | Out-Null; ",
            "Set-ItemProperty -Path 'HKCU:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Privacy' -Name 'TailoredExperiencesWithDiagnosticDataEnabled' -Type DWord -Value 0; ",
            "foreach ($s in 'DiagTrack','dmwappushservice') { ",
            "  if (Get-Service -Name $s -ErrorAction SilentlyContinue) { ",
            "    Stop-Service -Name $s -Force -ErrorAction SilentlyContinue; ",
            "    Set-Service -Name $s -StartupType Disabled -ErrorAction SilentlyContinue ",
            "  } ",
            "}"
        )
    } else {
        concat!(
            "New-Item -Path 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\DataCollection' -Force | Out-Null; ",
            "Set-ItemProperty -Path 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\DataCollection' -Name 'AllowTelemetry' -Type DWord -Value 3; ",
            "Remove-ItemProperty -Path 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\AdvertisingInfo' -Name 'DisabledByGroupPolicy' -ErrorAction SilentlyContinue; ",
            "Set-ItemProperty -Path 'HKCU:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Privacy' -Name 'TailoredExperiencesWithDiagnosticDataEnabled' -Type DWord -Value 1; ",
            "foreach ($s in 'DiagTrack','dmwappushservice') { ",
            "  if (Get-Service -Name $s -ErrorAction SilentlyContinue) { ",
            "    Set-Service -Name $s -StartupType Automatic -ErrorAction SilentlyContinue ",
            "  } ",
            "}"
        )
    };

    let args = format!("-NoProfile -NonInteractive -ExecutionPolicy Bypass -Command \"{script}\"");
    let code = winshell::run_elevated_hidden_and_wait("powershell.exe", &args)?;
    if code != 0 {
        bail!("PowerShell devolvió código {code} al configurar la telemetría.");
    }
    Ok(if disable {
        "Telemetría básica y servicios DiagTrack desactivados.".to_string()
    } else {
        "Telemetría básica restaurada a valores predeterminados.".to_string()
    })
}

/// Desactiva (o reactiva) la protección en tiempo real de Windows Defender.
/// Aplica la directiva DisableRealtimeMonitoring y, si el equipo lo permite,
/// Set-MpPreference. Requiere UAC: se ejecuta elevado y con ventana oculta.
/// Esto deja el camino libre para ejecutar DefenderRemover sin interferencias.
pub fn set_defender_realtime(disable: bool) -> Result<String> {
    let script = defender_realtime_script(disable);
    let args = format!("-NoProfile -NonInteractive -ExecutionPolicy Bypass -Command \"{script}\"");
    let code = winshell::run_elevated_hidden_and_wait("powershell.exe", &args)?;
    if code != 0 {
        bail!("PowerShell devolvió código {code} al configurar Windows Defender.");
    }
    Ok(if disable {
        "Windows Defender desactivado (protección en tiempo real fuera).".to_string()
    } else {
        "Windows Defender reactivado (protección en tiempo real).".to_string()
    })

}

pub fn remove_bloatware_packages(packages: &[String]) -> Result<String> {
    let valid: Vec<&str> = packages
        .iter()
        .map(String::as_str)
        .filter(|p| is_allowed_bloatware_package(p))
        .collect();
    if valid.is_empty() {
        bail!("No se seleccionó ningún paquete válido.");
    }

    let commands: Vec<String> = valid
        .iter()
        .map(|pkg| format!("Get-AppxPackage -Name '{pkg}' | Remove-AppxPackage -ErrorAction SilentlyContinue"))
        .collect();
    let script = commands.join("; ");

    let status = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &script,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .context("No se pudo ejecutar PowerShell para desinstalar apps")?;

    if !status.success() {
        bail!("No se pudieron desinstalar algunas aplicaciones seleccionadas.");
    }

    Ok(format!(
        "Se procesó la desinstalación de {} app(s) bloatware.",
        valid.len()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_power_scheme_names_and_guids() {
        assert_eq!(
            parse_active_power_scheme(
                "GUID de esquema de energía: 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c  (Alto rendimiento)"
            ),
            PowerPlanKind::HighPerformance
        );
        assert_eq!(
            parse_active_power_scheme(
                "Power Scheme GUID: 381b4222-f694-41f0-9685-ff5bb260df2e  (Balanced)"
            ),
            PowerPlanKind::Balanced
        );
        assert_eq!(
            parse_active_power_scheme(
                "GUID de esquema de energía: 11111111-2222-3333-4444-555555555555  (Mi Plan Custom)"
            ),
            PowerPlanKind::Other("Mi Plan Custom".to_string())
        );
    }

    #[test]
    fn parses_powercfg_query_ac_minutes_english_and_spanish() {
        let en = r#"
    Power Setting GUID: 29f6c1db-86da-48c5-9fdb-f2b67b1f44da  (Sleep after)
      Current AC Power Setting Index: 0x00000708
      Current DC Power Setting Index: 0x00000384
"#;
        assert_eq!(parse_powercfg_ac_minutes(en), Some(30));

        let es = r#"
    GUID de configuración de energía: 3c0bc021-c8a8-4e07-a973-6b14cbcb2b7e  (Apagar la pantalla tras)
      Índice de configuración de energía de CA actual: 0x00000384
      Índice de configuración de energía de CC actual: 0x0000012c
"#;
        assert_eq!(parse_powercfg_ac_minutes(es), Some(15));

        let never = r#"
      Índice de configuración de energía de CA actual: 0x00000000
      Índice de configuración de energía de CC actual: 0x00000258
"#;
        assert_eq!(parse_powercfg_ac_minutes(never), Some(0));
    }

    #[test]
    fn validates_allowed_bloatware_packages_only() {
        assert!(is_allowed_bloatware_package("Microsoft.BingNews"));
        assert!(is_allowed_bloatware_package("Clipchamp.Clipchamp"));
        assert!(!is_allowed_bloatware_package("Microsoft.WindowsStore"));
        assert!(!is_allowed_bloatware_package("foo'; Remove-Item C:\\"));
    }

    #[test]
    fn builds_correct_defender_scripts() {
        let disable = defender_realtime_script(true);
        assert!(disable.contains("DisableRealtimeMonitoring"));
        assert!(disable.contains("-Value 1"));
        assert!(disable.contains("Set-MpPreference -DisableRealtimeMonitoring $true"));
        let enable = defender_realtime_script(false);
        assert!(enable.contains("DisableRealtimeMonitoring"));
        assert!(enable.contains("Remove-ItemProperty"));
        assert!(enable.contains("Set-MpPreference -DisableRealtimeMonitoring $false"));
    }
}
