use gpui_kit::{Hsla, assets::IconName, hsla, rgb};

/// Paleta sobria y moderna en modo oscuro para SetUpper.
pub struct Palette;

impl Palette {
    pub fn bg() -> Hsla {
        rgb(0x0b0e14).into()
    }
    pub fn header() -> Hsla {
        rgb(0x0e1219).into()
    }
    pub fn surface() -> Hsla {
        rgb(0x131822).into()
    }
    pub fn surface_current() -> Hsla {
        rgb(0x171e2b).into()
    }
    pub fn surface_hover() -> Hsla {
        rgb(0x1c2433).into()
    }
    pub fn row_bg() -> Hsla {
        rgb(0x0f141d).into()
    }
    pub fn row_hover() -> Hsla {
        rgb(0x171f2e).into()
    }
    pub fn border() -> Hsla {
        rgb(0x232b39).into()
    }
    pub fn border_hover() -> Hsla {
        rgb(0x36435a).into()
    }
    pub fn border_accent() -> Hsla {
        rgb(0x3b82f6).into()
    }
    pub fn border_success() -> Hsla {
        hsla(0.39, 0.71, 0.45, 0.45)
    }
    pub fn rail_line() -> Hsla {
        rgb(0x252e3e).into()
    }
    pub fn text() -> Hsla {
        rgb(0xeaf0f8).into()
    }
    pub fn text_muted() -> Hsla {
        rgb(0x94a0b3).into()
    }
    pub fn text_subtle() -> Hsla {
        rgb(0x647185).into()
    }
    pub fn accent() -> Hsla {
        rgb(0x3b82f6).into()
    }
    pub fn accent_purple() -> Hsla {
        rgb(0x7c3aed).into()
    }
    pub fn accent_soft() -> Hsla {
        hsla(0.60, 0.90, 0.60, 0.14)
    }
    pub fn success() -> Hsla {
        rgb(0x22c55e).into()
    }
    pub fn success_soft() -> Hsla {
        hsla(0.39, 0.71, 0.45, 0.14)
    }
    pub fn warning() -> Hsla {
        rgb(0xf59e0b).into()
    }
    pub fn warning_soft() -> Hsla {
        hsla(0.10, 0.92, 0.50, 0.14)
    }
    pub fn danger() -> Hsla {
        rgb(0xef4444).into()
    }
    pub fn danger_soft() -> Hsla {
        hsla(0.0, 0.84, 0.60, 0.14)
    }
    pub fn chip_bg() -> Hsla {
        rgb(0x1d2533).into()
    }
}

/// Icono Lucide asociado a cada paso del asistente.
pub fn step_icon(step_id: &str) -> IconName {
    match step_id.trim().to_ascii_lowercase().as_str() {
        "vcredist" => IconName::Package,
        "directx" => IconName::Gamepad2,
        "gpu" => IconName::Cpu,
        "antigravity" => IconName::Code,
        "rustyfiles" => IconName::Folder,
        "artcraft" => IconName::Palette,
        "navegador" => IconName::Globe,
        "mis-apps" => IconName::Sparkles,
        "utilidades" => IconName::Wrench,
        _ => IconName::Package,
    }
}

/// Acento cromático sutil para cada paso.
pub fn step_tint(step_id: &str) -> Hsla {
    match step_id.trim().to_ascii_lowercase().as_str() {
        "vcredist" => rgb(0x60a5fa).into(),
        "directx" => rgb(0x818cf8).into(),
        "gpu" => rgb(0x34d399).into(),
        "antigravity" => rgb(0xa78bfa).into(),
        "rustyfiles" => rgb(0xfbbf24).into(),
        "artcraft" => rgb(0xf472b6).into(),
        "navegador" => rgb(0x38bdf8).into(),
        "mis-apps" => rgb(0xc084fc).into(),
        "utilidades" => rgb(0xfb923c).into(),
        _ => rgb(0x94a3b8).into(),
    }
}

pub fn step_tint_soft(step_id: &str) -> Hsla {
    let mut c = step_tint(step_id);
    c.a = 0.14;
    c
}
