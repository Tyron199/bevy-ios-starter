//! Desktop-only developer helpers.
//!
//! `GAME_SCREENSHOT=shot.png cargo run --release` saves a screenshot after
//! `GAME_SCREENSHOT_AFTER` seconds (default 2) and quits. Handy for checking
//! visuals from scripts, CI, or a coding agent without a screen.

use std::path::PathBuf;

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};

pub struct DevPlugin;

impl Plugin for DevPlugin {
    fn build(&self, app: &mut App) {
        if let Some(path) = std::env::var_os("GAME_SCREENSHOT") {
            let after = std::env::var("GAME_SCREENSHOT_AFTER")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(2.0);
            app.insert_resource(ScreenshotPlan {
                path: path.into(),
                after,
            })
            .add_systems(Update, screenshot_and_quit);
        }
    }
}

#[derive(Resource)]
struct ScreenshotPlan {
    path: PathBuf,
    after: f32,
}

fn screenshot_and_quit(
    mut commands: Commands,
    time: Res<Time>,
    plan: Res<ScreenshotPlan>,
    mut taken: Local<bool>,
    mut exit: MessageWriter<AppExit>,
) {
    let t = time.elapsed_secs();
    if t > plan.after && !*taken {
        *taken = true;
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(plan.path.clone()));
    }
    if t > plan.after + 1.5 {
        exit.write(AppExit::Success);
    }
}
