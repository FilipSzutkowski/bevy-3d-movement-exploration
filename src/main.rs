use std::{f32::consts::PI, time::Duration};

use bevy::{
    dev_tools::infinite_grid::{InfiniteGrid, InfiniteGridPlugin},
    prelude::*,
    world_serialization::WorldInstanceReady,
};
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};

const MANNEQUIN_PATH: &str = "characters/mannequin.glb";

#[derive(Debug, Component)]
struct PendingModel(Handle<Gltf>);

#[derive(Debug, Component, Reflect)]
struct CharacterRig {
    graph_handle: Handle<AnimationGraph>,
    animator: CharacterAnimator,
}

#[derive(Debug, Component, Clone, Copy, Reflect)]
struct CharacterAnimator {
    character: Entity,
    idle: AnimationNodeIndex,
    jog: AnimationNodeIndex,
}

#[derive(Debug, Component, Reflect)]
struct MovementConfig {
    run_speed: f32,
}

#[derive(Component, Default, PartialEq, Reflect)]
struct Velocity(Vec3);

#[derive(Component)]
struct Player;

fn main() {
    App::new()
        .insert_resource(GlobalAmbientLight {
            color: Color::WHITE,
            brightness: 2000.,
            ..default()
        })
        .add_plugins((DefaultPlugins, InfiniteGridPlugin))
        .add_plugins((EguiPlugin::default(), WorldInspectorPlugin::new()))
        .add_systems(Startup, setup)
        .add_systems(Update, load_character_models)
        .add_systems(
            Update,
            (read_keyboard_input, move_characters, update_animations).chain(),
        )
        .run();
}

fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    commands.spawn(InfiniteGrid);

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

    // Camera
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(Vec3::new(0.0, 4.0, 6.0)).looking_at(Vec3::Y, Vec3::Y),
    ));
}

fn load_character_models(
    mut commands: Commands,
    assets: Res<AssetServer>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    pending: Query<(Entity, &PendingModel)>,
) {
    for (character, model) in &pending {
        info!("got pending model: {:?}", &model.0);

        if !assets.is_loaded_with_dependencies(&model.0) {
            info!("not loaded, skipping");
            continue;
        }

        let Some(gltf) = gltfs.get(&model.0) else {
            info!("couldn't get gltf, skipping");
            continue;
        };

        info!(
            "Available animations: {:?}",
            gltf.named_animations.keys().collect::<Vec<_>>()
        );

        let clip = |name: &str| {
            gltf.named_animations
                .get(name)
                .expect("Missing animation: {name}")
                .clone()
        };

        let (graph, node_indices) =
            AnimationGraph::from_clips([clip("Idle_Loop"), clip("Jog_Fwd_Loop")]);

        let rig = CharacterRig {
            graph_handle: graphs.add(graph),
            animator: {
                CharacterAnimator {
                    character,
                    idle: node_indices[0],
                    jog: node_indices[1],
                }
            },
        };

        info!("Spawning CharacterRig: {:?}", &rig);

        commands
            .spawn((
                ChildOf(character),
                WorldAssetRoot(gltf.scenes[0].clone()),
                Transform::from_rotation(Quat::from_rotation_y(PI)),
                rig,
            ))
            .observe(bind_character_animation_players);

        info!("Removing PendingModel from entity");
        commands.entity(character).remove::<PendingModel>();
    }
}

fn bind_character_animation_players(
    scene_ready: On<WorldInstanceReady>,
    mut commands: Commands,
    rigs: Query<&CharacterRig>,
    children: Query<&Children>,
    players: Query<(), With<AnimationPlayer>>,
) {
    let Ok(rig) = rigs.get(scene_ready.entity) else {
        return;
    };

    for entity in children.iter_descendants(scene_ready.entity) {
        if players.contains(entity) {
            commands.entity(entity).insert((
                AnimationGraphHandle(rig.graph_handle.clone()),
                AnimationTransitions::new(),
                rig.animator,
            ));
        }
    }
}

fn update_animations(
    characters: Query<&Velocity>,
    mut animators: Query<(
        &CharacterAnimator,
        &mut AnimationPlayer,
        &mut AnimationTransitions,
    )>,
) {
    for (animator, mut player, mut transitions) in &mut animators {
        let Ok(velocity) = characters.get(animator.character) else {
            warn!("could not find velocity");
            continue;
        };

        let speed = velocity.0.length();

        let desired_animation = if speed > 0.1 {
            animator.jog
        } else {
            animator.idle
        };

        if transitions.get_main_animation() != Some(desired_animation) {
            transitions
                .play(&mut player, desired_animation, Duration::from_millis(150))
                .repeat();
        }
    }
}

fn read_keyboard_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut players: Query<&mut Velocity, With<Player>>,
) {
    let pressed = |key| {
        if keyboard.pressed(key) { 1.0 } else { 0.0 }
    };

    let direction = Vec3::new(
        pressed(KeyCode::KeyD) - pressed(KeyCode::KeyA),
        0.0,
        pressed(KeyCode::KeyS) - pressed(KeyCode::KeyW),
    );

    let new_velocity = direction.normalize_or_zero();

    for mut velocity in &mut players {
        if velocity.set_if_neq(Velocity(new_velocity)) {
            info!("Velocity {:?}", velocity.0)
        }
    }
}

fn move_characters(
    time: Res<Time>,
    mut characters: Query<(&mut Velocity, &MovementConfig, &mut Transform)>,
) {
    let dt = time.delta_secs();

    for (mut velocity, movement_config, mut transform) in &mut characters {
        velocity.0 *= movement_config.run_speed;

        transform.translation += velocity.0 * dt;

        if velocity.0.length_squared() > 0.001 {
            transform.look_to(velocity.0, Vec3::Y);
        }
    }
}
