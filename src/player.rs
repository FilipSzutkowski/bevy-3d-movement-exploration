use bevy::prelude::*;

use crate::{
    camera::{FollowCamera, follow_targets},
    character::{CharacterSet, MovementConfig, PendingModel, Velocity},
};

const MANNEQUIN_PATH: &str = "characters/mannequin.glb";
const CAMERA_OFFSET: Vec3 = Vec3::new(0.0, 3.5, 6.0);

#[derive(Component)]
struct Player;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player).add_systems(
            Update,
            (
                read_keyboard_input.in_set(CharacterSet::Input),
                follow_targets.after(CharacterSet::Movement),
            ),
        );
    }
}

fn spawn_player(mut commands: Commands, assets: Res<AssetServer>) {
    info!("mannequin model at: {}", MANNEQUIN_PATH);
    let player = commands
        .spawn((
            Name::new("Mannequin"),
            Player,
            Transform::default(),
            Visibility::default(),
            Velocity::default(),
            MovementConfig { run_speed: 5.36 },
            PendingModel(assets.load(MANNEQUIN_PATH)),
        ))
        .id();

    commands.spawn((
        Name::new("PlayerCamera"),
        Camera3d::default(),
        Transform::from_translation(CAMERA_OFFSET).looking_at(Vec3::new(0., 1.5, 0.), Vec3::Y),
        FollowCamera {
            target: player,
            offset: CAMERA_OFFSET,
        },
    ));
}

fn read_keyboard_input(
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
