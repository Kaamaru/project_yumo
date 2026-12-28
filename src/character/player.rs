use bevy::{curve::JumpAt::Start, prelude::*};

use crate::{
    camera::MainCursorWorldPosition, character::{
        movement::{PlayerAttribute, PlayerPostition, PlayerVelocity},
        player,
    }, enemy::bullet::{BulletEntity, EnemyBulletEntity}, system::{RenderingSequence, spatialgrid::*},
};

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_player)
            .add_systems(Update, (report_bullet, report_nearby_bullet).chain());
    }
}

#[derive(Component)]
pub struct PlayerEntity;

#[derive(Component)]
pub struct PlayerHitboxEntity;

fn setup_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    info!("Yo");
    let rendering_sequence_hitbox = RenderingSequence::PlayerHitBox;
    let spawn_position_hitbox = Vec3::new(0.0, 0.0, rendering_sequence_hitbox.as_z());
    let rendering_sequence_sprite = RenderingSequence::PlayerSprite;
    let spawn_position_sprite = Vec3::new(
        0.0,
        0.0,
        rendering_sequence_sprite.as_z_from_parent(rendering_sequence_hitbox),
    );

    let player_size = 25.0;
    let pivot = Vec2::new(0.0, player_size * -0.5) * 0.0;
    let triangle = Triangle2d::new(
        Vec2::new(0.0, player_size) - pivot,
        Vec2::new(-player_size, -player_size) - pivot,
        Vec2::new(player_size, -player_size) - pivot,
    );
    println!("{:?}", triangle);
    let player_sprite_entity = commands
        .spawn((
            PlayerEntity,
            RenderingSequence::PlayerSprite,
            Transform::from_translation(spawn_position_sprite),
            Mesh2d(meshes.add(triangle)),
            MeshMaterial2d(materials.add(Color::Srgba(Srgba::rgba_u8(255, 0, 0, 255)))),
        ))
        .id();
    let player_hitbox_entity = commands
        .spawn((
            PlayerHitboxEntity,
            RenderingSequence::PlayerHitBox,
            Transform::from_translation(spawn_position_hitbox),
            Mesh2d(meshes.add(Circle::new(player_size / 5.0))),
            MeshMaterial2d(materials.add(Color::Srgba(Srgba::WHITE))),
            PlayerVelocity(Vec2::ZERO),
            PlayerAttribute::TEST1,
        ))
        .id();

    commands
        .entity(player_hitbox_entity)
        .add_child(player_sprite_entity);
}

fn report_nearby_bullet(
    spatialgridmap_resource: Res<SpatialGridMap>,
    player_position_resource: Res<PlayerPostition>,
    bullet_query: Query<&Transform, With<EnemyBulletEntity>>,
    mut commands: Commands,
) {
    let grid_size = spatialgridmap_resource.grid_size;

    let grid_origin = spatialgridmap_resource.grid_origin;
    let grid_dimension = spatialgridmap_resource.grid_dimension;
    let vecvec = &spatialgridmap_resource.collider_map;
    // let player_neighbor_cells =  ;
    let player_neighbor_cells = spatial_grid_get_neighbor_indices_from_coordinate(
        spatial_grid_world_position_bucket(grid_size, player_position_resource.0, grid_dimension),
        grid_dimension,
    );

    for i in 0..player_neighbor_cells.1 {
        let bucket_index = player_neighbor_cells.0[i as usize];
        let bucket = &vecvec[bucket_index as usize];
        if !bucket.is_empty() {
            // println!("{:?}", bucket);
            bucket.iter().for_each(|&entity| {
                if let Ok(bullet_transform) = bullet_query.get(entity) {
                    let distance =
                        (player_position_resource.0 - bullet_transform.translation.xy()).length();
                    // println!("{}", distance);
                    if distance < 10.0 {
                        println!("Skill Issue!!!");
                        commands.entity(entity).despawn();
                    }
                }
            });
        }
    }
}

fn report_bullet(spatialgridmap_resource: Res<SpatialGridMap>) {
    let vecvec = &spatialgridmap_resource.collider_map;
    let mut bullets_seen: Vec<Entity> = Vec::new();

    // for bucket_i in 0..vecvec.iter().count() {
    //     if !vecvec[bucket_i].is_empty() {
    //         println! {"{} = {:?}",bucket_i,vecvec[bucket_i]}
    //     }
    //     // bullets_seen.extend_from_slice(bucket);
    // }
    // if !bullets_seen.is_empty() {
    //     println!("{:?}", bullets_seen);
    // }

    // for bucket in vecvec {
    //     if !bucket.is_empty() {
    //         println! {"{:?}",bucket}
    //     }
    //     bullets_seen.extend_from_slice(bucket);
    // }
    // if !bullets_seen.is_empty() {
    //     println!("{:?}", bullets_seen);
    // }
}
