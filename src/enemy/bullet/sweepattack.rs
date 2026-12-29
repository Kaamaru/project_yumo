use std::{f32::consts::PI, time::Duration};

use bevy::{
    color::palettes::css::{PURPLE, WHITE},
    prelude::*,
};

use crate::{
    enemy::bullet::{BasicBullet, BasicBulletAttribute, BulletEntity, EnemyBulletEntity},
    system::RenderingSequence,
};

#[derive(Component, Debug)]
pub struct BasicSweepAttackAttribute {
    pub sweep_angle: f32,
    pub sweep_angle_step: f32,
    // in seconds
    pub shoot_timer: Timer,
    pub bullets_remaining: u32,
}

#[derive(Debug)]
pub struct BasicSweepAttackConfig {
    pub angle_size: f32,
    pub shoot_duration: Duration,
    pub count: u32,
}
//  s = vt

impl BasicSweepAttackAttribute {
    pub fn new(angle_size: f32, shoot_duration: Duration, count: u32) -> Self {
        let sweep_angle = angle_size;
        let sweep_angle_step = if count > 1 {
            angle_size / (count - 1) as f32
        } else {
            0.0
        };
        let interval = shoot_duration.as_secs_f32() / count as f32;
        let shoot_timer = Timer::from_seconds(interval, TimerMode::Repeating);
        let bullets_remaining = count;
        Self {
            sweep_angle,
            sweep_angle_step,
            shoot_timer,
            bullets_remaining,
        }
    }

    pub fn from_shoot_speed(angle_size: f32, shoot_speed: f32, count: u32) -> Self {
        let shoot_duration = count as f32 / shoot_speed;
        BasicSweepAttackAttribute::new(angle_size, Duration::from_secs_f32(shoot_duration), count)
    }
}

#[derive(Component)]
pub struct SweepAttackEntity(pub Entity);
// pub struct BasicSweepAttackAttribute {
//     pub sweep_angle: f32,
//     pub sweep_angle_step: f32,
//     pub shoot_timer: Timer,
//     pub bullets_remaining: u32,
// }
pub fn on_sweepattack_spawn(
    add_observer: On<Add<SweepAttackEntity>>,
    mut newadd_query: Query<
        (
            &mut Transform,
            &mut BasicSweepAttackAttribute,
            &SweepAttackEntity,
            Entity,
        ),
        With<SweepAttackEntity>,
    >,
) {
    if let Ok((mut transform, mut sweepattack_attr, sweepattack_tag, entity)) =
        newadd_query.get_mut(add_observer.entity)
    {
        // do setup shit here
        transform.rotation = Quat::from_rotation_z(1.5 * PI);
        let half_angle = sweepattack_attr.sweep_angle * 0.5;
        transform.rotate_z(-1.0 * half_angle);
        // println!("{:?}",sweepattack_attr);
    };
}

pub fn press_to_basic_sweep(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
) {
    if keyboard_input.just_pressed(KeyCode::KeyO) {
        // make_basic_sweep(100.0, 100, &mut commands, &mut meshes, &mut materials);
    }
}

pub fn tick_basic_sweepattack(
    transform_query: Query<&Transform, Without<SweepAttackEntity>>,
    mut sweepattack_query: Query<
        (
            &mut Transform,
            &mut BasicSweepAttackAttribute,
            &SweepAttackEntity,
            Entity,
        ),
        With<SweepAttackEntity>,
    >,
    time: Res<Time>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    //  meshes: &mut ResMut<Assets<Mesh>>,
    // materials: &mut ResMut<Assets<ColorMaterial>>,
) {
    for (mut transform, mut sweepattack_attr, sweepattack_tag, sweepattack_entity) in
        sweepattack_query.iter_mut()
    {
        let delta_time = time.delta_secs();
        sweepattack_attr.shoot_timer.tick(time.delta());
        let ticks_due = sweepattack_attr.shoot_timer.times_finished_this_tick();
        let Ok(parent_transform) = transform_query.get(sweepattack_tag.0) else {
            commands.entity(sweepattack_entity).despawn();
            continue;
        };
        // n ticks here!
        for i in 0..ticks_due {
            if sweepattack_attr.bullets_remaining == 0 {
                break;
            }
            // println!("times_finished_this_tick");

            //shoot
            // * TODO - do your shit

            let origin = parent_transform.translation;
            let rendering_sequence = RenderingSequence::Bullet;
            let spawn_position = Vec3::new(origin.x, origin.y, rendering_sequence.as_z());
            let mut attribute = BasicBulletAttribute::TEST1;
            attribute.direction = transform.right().truncate().normalize_or_zero();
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

            // *
            sweepattack_attr.bullets_remaining -= 1;
            // turn
            transform.rotate_z(sweepattack_attr.sweep_angle_step);
        }
        // cehck and despawn
        if sweepattack_attr.bullets_remaining == 0 {
            commands.entity(sweepattack_entity).despawn();
        }
    }
}

pub fn make_basic_sweep(
    angle: f32,
    bullet_amount: u32,
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
) {
    // let circumfrence = 2.0 * PI * radius;
    // let bullet_gap_angle = (2.0 * PI) / bullet_amount as f32;
    // for n in 0..bullet_amount {
    //     let normalized_direction = Vec2::new(
    //         (n as f32 * bullet_gap_angle).cos(),
    //         (n as f32 * bullet_gap_angle).sin(),
    //     )
    //     .normalize_or_zero();
    //     let bullet_spawn_ring_position = Vec2::new(0.0, 300.0) + (normalized_direction * radius);
    //     let rendering_sequence = RenderingSequence::Bullet;
    //     let spawn_position = Vec3::new(
    //         bullet_spawn_ring_position.x,
    //         bullet_spawn_ring_position.y,
    //         rendering_sequence.as_z(),
    //     );
    //     let mut attribute = BasicBulletAttribute::BASIC_CIRCLE;
    //     attribute.direction = normalized_direction;
    //     let bullet_size = attribute.size;
    //     let new_bullet_entity = commands
    //         .spawn((
    //             rendering_sequence,
    //             Transform::from_translation(spawn_position),
    //             attribute,
    //             Mesh2d(meshes.add(Circle::new(bullet_size))),
    //             MeshMaterial2d(materials.add(Color::Srgba(PURPLE))),
    //             BasicBullet,
    //             BulletEntity,
    //             EnemyBulletEntity,
    //         ))
    //         .id();
    // }
}
