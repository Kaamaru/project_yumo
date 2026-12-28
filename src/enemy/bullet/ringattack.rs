use std::f32::consts::{FRAC_PI_2, PI};

use bevy::{
    color::palettes::css::{GREEN, WHITE},
    prelude::*,
};

use crate::{
    enemy::bullet::{BasicBullet, BasicBulletAttribute, BulletEntity, EnemyBulletEntity},
    system::RenderingSequence,
};

pub fn pattern_basic_circle(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
}

pub fn press_to_basic_circle(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
) {
    if keyboard_input.just_pressed(KeyCode::KeyP) {
        make_basic_circle(
            100.0,
            100,
            Vec2::new(0.0, 300.0),
            &mut commands,
            &mut meshes,
            &mut materials,
        );
    }
}
pub fn make_basic_circle(
    radius: f32,
    bullet_amount: u32,
    origin: Vec2,
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
) {
    let circumfrence = 2.0 * PI * radius;
    let bullet_gap_angle = (2.0 * PI) / bullet_amount as f32;
    for n in 0..bullet_amount {
        let normalized_direction = Vec2::new(
            (n as f32 * bullet_gap_angle).cos(),
            (n as f32 * bullet_gap_angle).sin(),
        )
        .normalize_or_zero();
        let bullet_spawn_ring_position = origin + (normalized_direction * radius);
        let rendering_sequence = RenderingSequence::Bullet;
        let spawn_position = Vec3::new(
            bullet_spawn_ring_position.x,
            bullet_spawn_ring_position.y,
            rendering_sequence.as_z(),
        );
        let mut attribute = BasicBulletAttribute::BASIC_CIRCLE;
        attribute.direction = normalized_direction;
        let bullet_size = attribute.size;
        let new_bullet_entity = commands
            .spawn((
                rendering_sequence,
                Transform::from_translation(spawn_position),
                attribute,
                Mesh2d(meshes.add(Circle::new(bullet_size))),
                MeshMaterial2d(materials.add(Color::Srgba(GREEN))),
                BasicBullet,
                BulletEntity,
                EnemyBulletEntity,
            ))
            .id();
    }
}
