use bevy::{
    dev_tools::infinite_grid::{InfiniteGrid, InfiniteGridPlugin},
    prelude::*,
};
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};

use crate::{
    character::{load_character_models, move_characters, update_animations},
    player::{read_keyboard_input, spawn_player},
};

mod character;
mod player;

fn main() {
    App::new()
        .insert_resource(GlobalAmbientLight {
            color: Color::WHITE,
            brightness: 2000.,
            ..default()
        })
        .add_plugins((DefaultPlugins, InfiniteGridPlugin))
        .add_plugins((EguiPlugin::default(), WorldInspectorPlugin::new()))
        .add_systems(Startup, (setup, spawn_player))
        .add_systems(Update, load_character_models)
        .add_systems(
            Update,
            (read_keyboard_input, move_characters, update_animations).chain(),
        )
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(InfiniteGrid);

    // Camera
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(Vec3::new(0.0, 4.0, 6.0)).looking_at(Vec3::Y, Vec3::Y),
    ));
}
