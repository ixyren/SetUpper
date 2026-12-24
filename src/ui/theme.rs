use gpui_kit::{Hsla, assets::IconName, hsla, rgb};

/// Paleta sobria y cuadriculada en tonos grafito/acero para SetUpper.
pub struct Palette;

impl Palette {
    pub fn bg() -> Hsla {
        rgb(0x0b0c0e).into()
    }
    pub fn header() -> Hsla {
        rgb(0x101114).into()
    }
    pub fn surface() -> Hsla {
        rgb(0x141619).into()
    }
    pub fn surface_current() -> Hsla {
        rgb(0x181a1e).into()
    }
    pub fn surface_hover() -> Hsla {
        rgb(0x1d2025).into()
    }
    pub fn row_bg() -> Hsla {
        rgb(0x101215).into()
    }
    pub fn row_hover() -> Hsla {
        rgb(0x181b20).into()
    }
    pub fn border() -> Hsla {
        rgb(0x282b30).into()
    }
    pub fn border_strong() -> Hsla {
        rgb(0x3e434c).into()
    }
    pub fn border_hover() -> Hsla {
        rgb(0x4c525d).into()
    }
    pub fn border_success() -> Hsla {
        hsla(0.39, 0.55, 0.42, 0.55)
    }
    pub fn rail_line() -> Hsla {
        rgb(0x2c3037).into()
    }
    pub fn dot_pending() -> Hsla {
        rgb(0x4b5058).into()
    }
    pub fn dot_pending_border() -> Hsla {
        rgb(0x6e747f).into()
    }
    pub fn text() -> Hsla {
        rgb(0xe8eaed).into()
    }
    pub fn text_muted() -> Hsla {
        rgb(0x9aa0a8).into()
    }
    pub fn text_subtle() -> Hsla {
        rgb(0x6a707a).into()
    }
    pub fn accent() -> Hsla {
        rgb(0x608fd4).into()
    }
    pub fn accent_soft() -> Hsla {
        hsla(0.59, 0.58, 0.60, 0.14)
    }
    pub fn success() -> Hsla {
        rgb(0x34b86a).into()
    }
    pub fn success_soft() -> Hsla {
        hsla(0.40, 0.56, 0.46, 0.14)
    }
    pub fn warning() -> Hsla {
        rgb(0xd99b26).into()
    }
    pub fn warning_soft() -> Hsla {
        hsla(0.11, 0.72, 0.50, 0.14)
    }
    pub fn danger() -> Hsla {
        rgb(0xd9534f).into()
    }
    pub fn danger_soft() -> Hsla {
        hsla(0.0, 0.66, 0.58, 0.14)
    }
    pub fn danger_pastel() -> Hsla {
        rgb(0xfca5a5).into()
    }
    pub fn danger_pastel_bg() -> Hsla {
        hsla(0.0, 0.68, 0.58, 0.16)
    }
    pub fn danger_pastel_hover() -> Hsla {
        hsla(0.0, 0.68, 0.58, 0.25)
    }
    pub fn danger_pastel_border() -> Hsla {
        hsla(0.0, 0.68, 0.65, 0.42)
    }
    pub fn chip_bg() -> Hsla {
        rgb(0x1b1e23).into()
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
