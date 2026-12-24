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

/// Parsea un color hexadecimal `#RRGGBB` en `Hsla`.
pub fn parse_hex_color(hex: &str) -> Option<Hsla> {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() != 6 {
        return None;
    }
    let val = u32::from_str_radix(clean, 16).ok()?;
    Some(rgb(val).into())
}

/// Icono Lucide asociado a cada paso del asistente.
pub fn step_icon(step_id: &str) -> IconName {
    match step_id.trim().to_ascii_lowercase().as_str() {
        "runtimes" => IconName::Blocks,
        "drivers" => IconName::Cpu,
        "desarrollo" => IconName::Code,
        "sistema" => IconName::Wrench,
        "mis-apps" => IconName::Sparkles,
        "internet" => IconName::Globe,
        "gaming" => IconName::Gamepad2,
        "multimedia" => IconName::Play,
        "artcraft" => IconName::Palette,
        _ => IconName::Package,
    }
}

/// Acento cromático sutil para cada paso.
pub fn step_tint(step_id: &str) -> Hsla {
    match step_id.trim().to_ascii_lowercase().as_str() {
        "runtimes" => rgb(0x60a5fa).into(),
        "drivers" => rgb(0x34d399).into(),
        "desarrollo" => rgb(0xa78bfa).into(),
        "sistema" => rgb(0xfbbf24).into(),
        "mis-apps" => rgb(0xc084fc).into(),
        "internet" => rgb(0x38bdf8).into(),
        "gaming" => rgb(0xf43f5e).into(),
        "multimedia" => rgb(0xfb923c).into(),
        "artcraft" => rgb(0xf472b6).into(),
        _ => rgb(0x94a3b8).into(),
    }
}

pub fn step_tint_soft(step_id: &str) -> Hsla {
    let mut c = step_tint(step_id);
    c.a = 0.14;
    c
}

/// Icono Lucide personalizado por aplicación, con fallback al icono de su paso.
pub fn item_icon(icon_key: Option<&str>, step_id: &str) -> IconName {
    let Some(key) = icon_key else {
        return step_icon(step_id);
    };
    match key.trim().to_ascii_lowercase().as_str() {
        "activity" => IconName::Activity,
        "cpu" => IconName::Cpu,
        "gamepad-2" => IconName::Gamepad2,
        "mouse" => IconName::Mouse,
        "headphones" => IconName::Headphones,
        "shield" => IconName::Shield,
        "lock" => IconName::Lock,
        "lock-open" => IconName::LockOpen,
        "send" => IconName::Send,
        "message-circle" => IconName::MessageCircle,
        "music" => IconName::Music,
        "video" => IconName::Video,
        "scissors" => IconName::Scissors,
        "mic" => IconName::Mic,
        "pin" => IconName::Pin,
        "magnet" => IconName::Magnet,
        "share-2" => IconName::Share2,
        "hard-drive" => IconName::HardDrive,
        "zap" => IconName::Zap,
        "flame" => IconName::Flame,
        "globe" => IconName::Globe,
        "code" => IconName::Code,
        "folder" => IconName::Folder,
        "palette" => IconName::Palette,
        "wrench" => IconName::Wrench,
        "package" => IconName::Package,
        "sparkles" => IconName::Sparkles,
        "camera" => IconName::Camera,
        "film" => IconName::Film,
        "clapperboard" => IconName::Clapperboard,
        "file-text" => IconName::FileText,
        "play" => IconName::Play,
        "tv" => IconName::Tv,
        "layers" => IconName::Layers,
        "terminal" => IconName::Terminal,
        "blocks" => IconName::Blocks,
        "download" => IconName::Download,
        "radio" => IconName::Radio,
        "compass" => IconName::Compass,
        "box" => IconName::Box,
        "rocket" => IconName::Rocket,
        "skull" => IconName::Skull,
        "crosshair" => IconName::Crosshair,
        "git-branch" => IconName::GitBranch,
        "monitor" => IconName::Monitor,
        _ => step_icon(step_id),
    }
}
