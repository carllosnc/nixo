#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod assets;
mod flags;
mod home;
mod keybindings;
mod mini_player;
mod osd;
mod playback;
mod player;
mod playlist_drawer;
mod popovers;
mod responsive;
mod seekbar;
mod theme;
mod toast;
mod tooltip;

use std::path::PathBuf;

use gpui::{
    App, AppContext, Application, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size,
};
use tracing::error;
use tracing_subscriber::EnvFilter;

use crate::assets::NixoAssets;
use crate::player::NixoGpuiPlayer;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let initial_file = std::env::args().nth(1).map(PathBuf::from);

    Application::new()
        .with_assets(NixoAssets)
        .run(move |cx: &mut App| {
            assets::register_fonts(cx);
            keybindings::register_keybindings(cx);

            let bounds = Bounds::centered(None, size(px(1120.0), px(680.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Nixo Media Player".into()),
                    appears_transparent: false,
                    ..Default::default()
                }),
                ..Default::default()
            };

            let open_result = cx.open_window(options, move |window, cx| {
                cx.new(|cx| NixoGpuiPlayer::new(initial_file, window, cx))
            });

            if let Err(err) = open_result {
                error!("Falha ao abrir janela GPUI: {err}");
                cx.quit();
            }
        });
}
