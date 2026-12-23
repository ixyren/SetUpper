use gpui_kit::{Hsla, assets::IconName, hsla, rgb};

/// Paleta sobria y moderna en modo oscuro para SetUpper.
pub struct Palette;

impl Palette {
    pub fn bg() -> Hsla {
        rgb(0x0c0f14).into()
    }
    pub fn sidebar() -> Hsla {
        rgb(0x10141b).into()
    }
    pub fn surface() -> Hsla {
        rgb(0x151a23).into()
    }
    pub fn surface_hover() -> Hsla {
        rgb(0x1b222d).into()
    }
    pub fn surface_elevated() -> Hsla {
        rgb(0x181e28).into()
    }
    pub fn border() -> Hsla {
        rgb(0x252d3a).into()
    }
    pub fn border_hover() -> Hsla {
        rgb(0x3a4860).into()
    }
    pub fn border_accent() -> Hsla {
        rgb(0x3b82f6).into()
    }
    pub fn text() -> Hsla {
        rgb(0xe8edf5).into()
    }
    pub fn text_muted() -> Hsla {
        rgb(0x8c98ab).into()
    }
    pub fn text_subtle() -> Hsla {
        rgb(0x637083).into()
    }
    pub fn accent() -> Hsla {
        rgb(0x3b82f6).into()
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
        rgb(0x1e2531).into()
    }
}

/// Asigna un icono Lucide a cada categoría conocida.
pub fn category_icon(category: &str) -> IconName {
    match category.trim().to_lowercase().as_str() {
        "desarrollo" | "dev" | "programación" => IconName::Code,
        "utilidades" | "herramientas" => IconName::Wrench,
        "archivos" | "ficheros" => IconName::Folder,
        "multimedia" | "audio" | "video" | "vídeo" => IconName::Play,
        "internet" | "web" | "navegadores" => IconName::Globe,
        "sistema" | "terminal" => IconName::Cpu,
        "configuración" | "ajustes" => IconName::Settings,
        _ => IconName::Package,
    }
}

/// Color de acento sutil para el icono de cada categoría.
pub fn category_tint(category: &str) -> Hsla {
    match category.trim().to_lowercase().as_str() {
        "desarrollo" | "dev" | "programación" => rgb(0x60a5fa).into(),
        "utilidades" | "herramientas" => rgb(0xfbbf24).into(),
        "archivos" | "ficheros" => rgb(0x34d399).into(),
        "multimedia" | "audio" | "video" | "vídeo" => rgb(0xf472b6).into(),
        "internet" | "web" | "navegadores" => rgb(0x38bdf8).into(),
        "sistema" | "terminal" => rgb(0xa78bfa).into(),
        _ => rgb(0x94a3b8).into(),
    }
}

pub fn category_tint_soft(category: &str) -> Hsla {
    let mut c = category_tint(category);
    c.a = 0.14;
    c
}
