use bevy::prelude::*;

use crate::character::{MovementConfig, PendingModel, Velocity};

const MANNEQUIN_PATH: &str = "characters/mannequin.glb";

#[derive(Component)]
pub struct Player;

pub fn spawn_player(mut commands: Commands, assets: Res<AssetServer>) {
    info!("mannequin model at: {}", MANNEQUIN_PATH);
    commands.spawn((
        Name::new("Mannequin"),
        Player,
        Transform::default(),
        Visibility::default(),
        Velocity::default(),
        MovementConfig { run_speed: 5.36 },
        PendingModel(assets.load(MANNEQUIN_PATH)),
    ));
}

pub fn read_keyboard_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut players: Query<(&mut Velocity, &MovementConfig), With<Player>>,
) {
    let pressed = |key| {
        if keyboard.pressed(key) { 1.0 } else { 0.0 }
    };

    let direction = Vec3::new(
        pressed(KeyCode::KeyD) - pressed(KeyCode::KeyA),
        0.0,
        pressed(KeyCode::KeyS) - pressed(KeyCode::KeyW),
    );

    let direction = direction.normalize_or_zero();

    for (mut velocity, movement_config) in &mut players {
        let new_velocity = direction * movement_config.run_speed;

        if velocity.set_if_neq(Velocity(new_velocity)) {
            info!("Velocity {:?}", velocity.0)
        }
    }
}
