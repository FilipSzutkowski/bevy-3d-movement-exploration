use bevy::{
    dev_tools::infinite_grid::{InfiniteGrid, InfiniteGridPlugin},
    prelude::*,
};
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};

use crate::{character::CharacterPlugin, player::PlayerPlugin};

mod camera;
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
        .add_plugins((CharacterPlugin, PlayerPlugin))
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(InfiniteGrid);
}
