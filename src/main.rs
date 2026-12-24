#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod catalog;
mod downloader;
mod gpu;
mod icons;
mod installed;
mod installer;
mod sound;
mod tweaks;
mod ui;
mod updater;
mod watcher;
mod winshell;

use gpui_kit::{
    AppContext, Bounds, Size, TaskExt, WindowBounds, WindowOptions,
    component::{
        TitleBar,
        theme::{Theme, ThemeMode},
    },
    px, size,
};
use std::borrow::Cow;

const GOOGLE_SANS_TTF: &[u8] = include_bytes!("../assets/fonts/GoogleSans.ttf");

fn main() {
    // Velopack debe ejecutarse primero: gestiona instalación/actualización y puede reiniciar.
    velopack::VelopackApp::build().run();

    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    log::info!("Iniciando SetUpper v{}", env!("CARGO_PKG_VERSION"));

    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
            gpui_kit::init(cx);

            if let Err(e) = cx
                .text_system()
                .add_fonts(vec![Cow::Borrowed(GOOGLE_SANS_TTF)])
            {
                log::warn!("No se pudo registrar la fuente Google Sans: {e}");
            }

            Theme::change(ThemeMode::Dark, None, cx);
            Theme::global_mut(cx).font_family = "Google Sans".into();

            let bounds = Bounds::centered(None, size(px(1140.0), px(840.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(Size {
                    width: px(540.0),
                    height: px(580.0),
                }),
                ..TitleBar::window_options()
            };

            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| ui::SetUpperApp::new(window, cx))
            })
            .detach_and_log_err(cx);
        });
}
