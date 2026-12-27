use bevy::prelude::*;

/// Configures a camera to follow an entity at a fixed offset.
#[derive(Debug, Component, Reflect)]
pub struct FollowCamera {
    /// The entity whose position the camera tracks.
    pub target: Entity,
    /// The displacement from the target, independent of its rotation.
    pub offset: Vec3,
}

/// Moves each [`FollowCamera`] to its target's position plus a fixed offset.
///
/// Only translation is updated, allowing the camera to follow its target
/// without inheriting its rotation or scale.
///
/// Should run after target movement to avoid a one-frame delay.
pub fn follow_targets(
    targets: Query<&Transform, Without<FollowCamera>>,
    mut cameras: Query<(&FollowCamera, &mut Transform)>,
) {
    for (follow_camera, transform) in &mut cameras {
        let Ok(target) = targets.get(follow_camera.target) else {
            warn!("could not find FollowCamera target: {:?}", follow_camera);
            continue;
        };

        let position = target.translation + follow_camera.offset;

        transform
            .map_unchanged(|t| &mut t.translation)
            .set_if_neq(position);
    }
}
