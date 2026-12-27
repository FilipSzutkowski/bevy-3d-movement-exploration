use std::{f32::consts::PI, time::Duration};

use bevy::{prelude::*, world_serialization::WorldInstanceReady};

#[derive(Debug, Component)]
pub struct PendingModel(pub Handle<Gltf>);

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
pub struct MovementConfig {
    pub run_speed: f32,
}

#[derive(Component, Default, PartialEq, Reflect)]
pub struct Velocity(pub Vec3);

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum CharacterSet {
    Input,
    Movement,
    Animation,
}

pub struct CharacterPlugin;

impl Plugin for CharacterPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            Update,
            (
                CharacterSet::Input,
                CharacterSet::Movement,
                CharacterSet::Animation,
            )
                .chain(),
        )
        .add_systems(Update, load_character_models)
        .add_systems(Update, move_characters.in_set(CharacterSet::Movement))
        .add_systems(Update, update_animations.in_set(CharacterSet::Animation));
    }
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
                .unwrap_or_else(|| panic!("Missing animation: {name}"))
                .clone()
        };

        let (graph, node_indices) =
            AnimationGraph::from_clips([clip("Idle_Loop"), clip("Jog_Fwd_Loop")]);

        let rig = CharacterRig {
            graph_handle: graphs.add(graph),
            animator: CharacterAnimator {
                character,
                idle: node_indices[0],
                jog: node_indices[1],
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

fn move_characters(time: Res<Time>, mut characters: Query<(&Velocity, &mut Transform)>) {
    let dt = time.delta_secs();

    for (velocity, mut transform) in &mut characters {
        if velocity.0 == Vec3::ZERO {
            continue;
        }

        transform.translation += velocity.0 * dt;

        if velocity.0.length_squared() > 0.001 {
            transform.look_to(velocity.0, Vec3::Y);
        }
    }
}
