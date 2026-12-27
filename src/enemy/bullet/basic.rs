use bevy::{
    color::palettes::css::{BLUE, WHITE},
    prelude::*,
};

use crate::{
    character::movement::PlayerPostition, enemy::bullet::{BasicBullet, BasicBulletAttribute, BulletEntity, EnemyBulletEntity}, system::{PLAYFIELD_AREA, RenderingSequence},
};

pub fn spawn_basic_onkeypress(
    mut commands: Commands,
    player_position_resource: Res<PlayerPostition>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    if keyboard_input.just_pressed(KeyCode::KeyK) {
        let player_positon = player_position_resource.0;
        spawn_basic(&mut commands, player_positon, &mut meshes, &mut materials)
    }
}

pub fn spawn_basic(
    commands: &mut Commands,
    player_positon: Vec2,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
) {
    let rendering_sequence = RenderingSequence::Bullet;
    let spawn_position = Vec3::new(player_positon.x, 300.0, rendering_sequence.as_z());
    let attribute = BasicBulletAttribute::TEST1;
    let bullet_size = attribute.size;
    let new_bullet_entity = commands
        .spawn((
            rendering_sequence,
            Transform::from_translation(spawn_position),
            attribute,
            Mesh2d(meshes.add(Circle::new(bullet_size))),
            MeshMaterial2d(materials.add(Color::Srgba(WHITE))),
            BasicBullet,
            BulletEntity,
            EnemyBulletEntity,
        ))
        .id();
}

pub fn update_basic(
    mut commands: Commands,
    mut bullet_query: Query<(&mut Transform, &mut BasicBulletAttribute, Entity), With<BasicBullet>>,
    time: Res<Time>,
) {
    for (mut transform, mut attribute, bullet_entity) in bullet_query.iter_mut() {
        // clear up if exceed border
        let playfield_area_rect =
            Rect::from_center_size(Vec2::ZERO, PLAYFIELD_AREA + Vec2::new(50.0, 50.0));
        if !playfield_area_rect.contains(transform.translation.xy()) {
            commands.entity(bullet_entity).despawn();
            // info!("Commited Suicide!");
        }

        //  move at constant speed
        let time_delta = time.delta_secs();
        attribute.speed += attribute.acceleration * 3.0 * time_delta;
        attribute.speed = attribute.speed.max(attribute.base_speed * 0.1);
        let move_delta = attribute.direction * attribute.speed * time_delta;
        transform.translation += move_delta.extend(0.0);
    }
}
