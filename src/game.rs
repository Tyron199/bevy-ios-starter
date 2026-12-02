//! Placeholder game: a dot follows your finger (or mouse) and every tap bumps a
//! counter and plays a haptic. Replace this file with your game.

use bevy::prelude::*;

use crate::native::{self, Haptic};

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb(0.06, 0.07, 0.12)))
            .init_resource::<Taps>()
            .add_systems(Startup, setup)
            .add_systems(Update, (pointer_input, follow_pointer, pulse, update_label).chain());
    }
}

#[derive(Resource, Default)]
struct Taps {
    count: u32,
    target: Option<Vec2>,
}

#[derive(Component)]
struct Dot {
    pulse: f32,
}

#[derive(Component)]
struct Label;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    native::keep_screen_awake(true);

    commands.spawn(Camera2d);
    commands.spawn((
        Dot { pulse: 0.0 },
        Mesh2d(meshes.add(Circle::new(36.0))),
        MeshMaterial2d(materials.add(Color::srgb(0.4, 0.75, 1.0))),
        Transform::default(),
    ));

    // UI is laid out with flexbox, in logical pixels, so it scales across devices.
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            top: Val::Percent(18.0),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_child((
            Label,
            Text::new(""),
            TextFont::from_font_size(24.0),
            TextColor(Color::WHITE),
            TextLayout::justify(Justify::Center),
        ));
}

/// Converts window coordinates (origin top-left, y down) to 2D world coordinates.
fn to_world(pos: Vec2, window: &Window) -> Vec2 {
    Vec2::new(pos.x - window.width() / 2.0, window.height() / 2.0 - pos.y)
}

fn pointer_input(
    mut taps: ResMut<Taps>,
    window: Single<&Window>,
    touches: Res<Touches>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut dot: Single<&mut Dot>,
) {
    let (pos, tapped) = if let Some(pos) = touches.first_pressed_position() {
        (Some(pos), touches.any_just_pressed())
    } else {
        (window.cursor_position(), mouse.just_pressed(MouseButton::Left))
    };

    if let Some(pos) = pos {
        taps.target = Some(to_world(pos, &window));
    }
    if tapped {
        taps.count += 1;
        dot.pulse = 1.0;
        native::haptic(Haptic::Light);
    }
}

fn follow_pointer(taps: Res<Taps>, time: Res<Time>, mut dot: Single<&mut Transform, With<Dot>>) {
    let Some(target) = taps.target else { return };
    // Frame-rate independent smoothing.
    let k = 1.0 - (-12.0 * time.delta_secs()).exp();
    let next = dot.translation.truncate().lerp(target, k);
    dot.translation = next.extend(0.0);
}

fn pulse(time: Res<Time>, dot: Single<(&mut Dot, &mut Transform)>) {
    let (mut dot, mut transform) = dot.into_inner();
    dot.pulse = (dot.pulse - time.delta_secs() * 4.0).max(0.0);
    transform.scale = Vec3::splat(1.0 + 0.5 * dot.pulse);
}

fn update_label(taps: Res<Taps>, mut label: Single<&mut Text, With<Label>>) {
    if !taps.is_changed() {
        return;
    }
    let text = if taps.count == 0 {
        "Tap anywhere".to_string()
    } else {
        format!("Taps: {}", taps.count)
    };
    if label.0 != text {
        label.0 = text;
    }
}
