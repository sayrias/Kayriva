#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod i18n;
mod icons;
mod state;
mod theme;
mod views;

use app::{default_window_size, KayrivaApp};

fn main() -> iced::Result {
    #[allow(unused_mut)]
    let mut win = iced::window::Settings {
        size: default_window_size(),
        decorations: false,
        icon: icons::app_window_icon(),
        ..iced::window::Settings::default()
    };
    #[cfg(target_os = "linux")]
    {
        win.platform_specific.application_id = "io.github.sayrias.Kayriva".to_string();
    }
    iced::application(KayrivaApp::new, KayrivaApp::update, KayrivaApp::view)
        .title("Kayriva")
        .window(win)
        .settings(iced::Settings {
            default_font: theme::FONT_UI,
            default_text_size: iced::Pixels(13.5),
            antialiasing: true,
            ..iced::Settings::default()
        })
        .font(theme::FONT_UI_REGULAR_BYTES)
        .font(theme::FONT_UI_MEDIUM_BYTES)
        .font(theme::FONT_UI_SEMIBOLD_BYTES)
        .font(theme::FONT_UI_BOLD_BYTES)
        .font(theme::FONT_MONO_BYTES)
        .theme(KayrivaApp::theme)
        .subscription(KayrivaApp::subscription)
        .run()
}
