use std::{f32::consts::PI, time::Duration};

use bevy::{prelude::*, world_serialization::WorldInstanceReady};

const MANNEQUIN_PATH: &str = "characters/mannequin.glb";

#[derive(Debug, Component)]
struct PendingModel(Handle<Gltf>);

#[derive(Debug, Component)]
struct CharacterRig {
    graph_handle: Handle<AnimationGraph>,
    animator: CharacterAnimator,
}

#[derive(Debug, Component, Clone, Copy)]
struct CharacterAnimator {
    character: Entity,
    idle: AnimationNodeIndex,
    jog: AnimationNodeIndex,
}

#[derive(Component, Default)]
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
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, load_character_models)
        .add_systems(
            Update,
            (read_keyboard_input, move_characters, update_animations).chain(),
        )
        .run();
}

fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    info!("mannequin model at: {}", MANNEQUIN_PATH);
    commands.spawn((
        Player,
        Transform::default(),
        Visibility::default(),
        Velocity::default(),
        PendingModel(assets.load(MANNEQUIN_PATH)),
    ));

    // Camera
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(Vec3::new(0.0, 4.0, 6.0)).looking_at(Vec3::Y, Vec3::Y),
    ));

    // Plane
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(500000.0, 500000.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.43, 0.18, 0.2))),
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

        // Idle_Loop
        // Jog_Fwd_Loop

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

    for mut velocity in &mut players {
        velocity.0 = direction.normalize_or_zero();
    }
}

fn move_characters(mut characters: Query<(&Velocity, &mut Transform)>) {
    for (velocity, mut transform) in &mut characters {
        if velocity.0.length_squared() > 0.001 {
            transform.look_to(velocity.0, Vec3::Y);
        }
    }
}
