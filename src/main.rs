use bevy::prelude::*;

const MANNEQUIN_PATH: &str = "characters/mannequin.glb";

#[derive(Debug, Component)]
struct PendingModel(Handle<Gltf>);

#[derive(Component)]
struct CharacterRig;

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
        .run();
}

fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    info!("mannequin model at: {}", MANNEQUIN_PATH);
    commands.spawn((Player, PendingModel(assets.load(MANNEQUIN_PATH))));

    // Camera
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(100.0, 100.0, 150.0).looking_at(Vec3::new(0.0, 20.0, 0.0), Vec3::Y),
    ));

    // Plane
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(500000.0, 500000.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.3, 0.5, 0.3))),
    ));
}

fn load_character_models(
    mut commands: Commands,
    assets: Res<AssetServer>,
    gltfs: Res<Assets<Gltf>>,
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

        info!("Removing PendingModel from entity");
        commands.entity(character).remove::<PendingModel>();
    }
}
