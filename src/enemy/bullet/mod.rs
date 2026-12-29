use std::time::Duration;

use bevy::prelude::*;
pub mod basic;
pub mod ringattack;
pub mod sweepattack;
use basic::update_basic;

use crate::{
    enemy::bullet::{
        ringattack::press_to_basic_circle,
        sweepattack::{BasicSweepAttackAttribute, on_sweepattack_spawn, tick_basic_sweepattack},
    },
    system::spatialgrid::*,
};

pub struct EnemyBulletPlugin;

impl Plugin for EnemyBulletPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (update_bullet_spatialgridmap, update_basic).chain())
            .add_systems(Update, press_to_basic_circle)
            .add_systems(Update, tick_basic_sweepattack)
            .add_observer(on_sweepattack_spawn);
    }
}

#[derive(Debug)]

pub enum AttackSkillType {
    Cooldown {
        cooldown_duration: Duration,
    },
    BasicCircle1,
    BasicSweep1 {
        angle_size: f32,
        shoot_duration: Duration,
        count: u32,
    },
}

impl AttackSkillType {
    pub fn new_basicsweep1(angle_size: f32, shoot_duration: Duration, count: u32) -> Self {
        Self::BasicSweep1 {
            angle_size,
            shoot_duration,
            count,
        }
    }

    pub fn new_cooldown_secs(cooldown_duration_secs: f32) -> Self {
        Self::Cooldown {
            cooldown_duration: Duration::from_secs_f32(cooldown_duration_secs),
        }
    }
}

#[derive(Component, Debug)]
pub struct AttackSkillSequence {
    pub steps: Vec<AttackSkillType>,
    pub index: usize,
}

impl AttackSkillSequence {
    pub fn new(steps: Vec<AttackSkillType>) -> Self {
        Self { steps, index: 0 }
    }
}

#[derive(Component)]
pub struct BasicBullet;
#[derive(Component)]
pub struct BulletEntity;
#[derive(Component)]
pub struct EnemyBulletEntity;
#[derive(Component)]
pub struct BasicBulletAttribute {
    pub speed: f32,
    pub base_speed: f32,
    pub direction: Vec2,
    pub size: f32,
    pub acceleration: f32,
    growth: f32,
}
impl BasicBulletAttribute {
    pub const TEST1: Self = Self {
        speed: 500.0,
        base_speed: 500.0,
        direction: Vec2::NEG_Y,
        size: 5.0,
        acceleration: -100.0,
        growth: 0.9,
    };

    pub const BASIC_CIRCLE: Self = Self {
        speed: 300.0,
        base_speed: 500.0,
        direction: Vec2::NEG_Y,
        size: 5.0,
        acceleration: -40.0,
        growth: 0.9,
    };

    pub const BASIC_SWEEP: Self = Self {
        speed: 300.0,
        base_speed: 500.0,
        direction: Vec2::NEG_Y,
        size: 5.0,
        acceleration: -40.0,
        growth: 0.9,
    };

    // pub const RANDOMTEST1: Self = Self{
    //     speed:100.0,
    //     direction: {
    //         let new = random
    //         Vec2::NEG_Y
    //     }
    // };
}

// re-assign each bullets to spatgridmap
fn update_bullet_spatialgridmap(
    mut spatialgridmap_resource: ResMut<SpatialGridMap>,
    bullet_query: Query<(&Transform, Entity), With<BulletEntity>>,
) {
    let grid_size = spatialgridmap_resource.grid_size;
    let grid_dimension = spatialgridmap_resource.grid_dimension;
    spatialgridmap_resource
        .collider_map
        .iter_mut()
        .for_each(|bucket| {
            bucket.clear();
        });
    for (transform, bullet_entity) in bullet_query.iter() {
        let bucket_coords = spatial_grid_world_position_bucket(
            grid_size,
            transform.translation.xy(),
            grid_dimension,
        );
        let bucket_vecvec_index = spatial_grid_uvec2_to_vecvec(bucket_coords, grid_dimension);

        spatialgridmap_resource.collider_map[bucket_vecvec_index as usize].push(bullet_entity);
    }
}
