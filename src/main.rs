#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod catalog;
mod downloader;
mod gpu;
mod installed;
mod installer;
mod ui;
mod updater;
mod watcher;
mod winshell;

use gpui_kit::{
    AppContext, Bounds, Size, TaskExt, WindowBounds, WindowOptions,
    component::theme::{Theme, ThemeMode},
    px, size,
};

fn main() {
    // Velopack debe ejecutarse primero: gestiona instalación/actualización y puede reiniciar.
    velopack::VelopackApp::build().run();

    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    log::info!("Iniciando SetUpper v{}", env!("CARGO_PKG_VERSION"));

    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
            gpui_kit::init(cx);
            Theme::change(ThemeMode::Dark, None, cx);

            let bounds = Bounds::centered(None, size(px(1100.0), px(820.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(Size {
                    width: px(520.0),
                    height: px(560.0),
                }),
                titlebar: Some(gpui_kit::TitlebarOptions {
                    title: Some("SetUpper".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };

            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| ui::SetUpperApp::new(window, cx))
            })
            .detach_and_log_err(cx);
        });
}
