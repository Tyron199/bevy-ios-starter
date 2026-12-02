//! App entry point and window setup. Gameplay lives in `game.rs`, and calls into
//! iOS go through `native.rs`.

mod game;
pub mod native;
#[cfg(not(target_os = "ios"))]
mod dev;

use bevy::prelude::*;

/// Called from `ios/main.swift`. winit then takes over the main thread (it calls
/// `UIApplicationMain`), so this never returns.
#[cfg(target_os = "ios")]
#[unsafe(no_mangle)]
pub extern "C" fn game_main() {
    run();
}

pub fn run() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(window()),
        ..default()
    }))
    .add_plugins(game::GamePlugin);

    #[cfg(not(target_os = "ios"))]
    app.add_plugins(dev::DevPlugin);

    app.run();
}

#[cfg(target_os = "ios")]
fn window() -> Window {
    use bevy::window::WindowMode;
    Window {
        resizable: false,
        mode: WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
        prefers_home_indicator_hidden: true,
        prefers_status_bar_hidden: true,
        ..default()
    }
}

#[cfg(not(target_os = "ios"))]
fn window() -> Window {
    // Phone-shaped window (iPhone logical size, portrait) for desktop testing.
    // Override with GAME_WINDOW=WIDTHxHEIGHT, e.g. GAME_WINDOW=844x390 for landscape.
    let (w, h) = std::env::var("GAME_WINDOW")
        .ok()
        .and_then(|s| {
            let (w, h) = s.split_once('x')?;
            Some((w.parse().ok()?, h.parse().ok()?))
        })
        .unwrap_or((390u32, 844u32));
    Window {
        title: "Game (desktop)".into(),
        resolution: (w, h).into(),
        ..default()
    }
}
