use bevy::{ecs::component, prelude::*};
use std::time::Duration;

use crate::enemy::bullet::BasicBulletAttribute;

pub mod bullet;
pub mod shooter;

pub struct EnemyPlugin;
#[derive(Component)]
pub struct EnemyEntity;
#[derive(Component)]
pub struct EnemyHitBoxEntity;

#[derive(Component)]
pub struct EnemyAttribute {
    pub health_point: f32,
    pub bullet_damage_mult: f32,
    pub attack_loop_interval: Duration,
}

impl EnemyAttribute {
    pub const DUDE1: Self = Self {
        health_point: 100.0,
        bullet_damage_mult: 1.0,
        // use millis cuz we can only allow integer contructor on const
        attack_loop_interval: Duration::from_millis(3000),
    };
}

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(bullet::EnemyBulletPlugin)
            .add_plugins(shooter::ShooterEnemyPlugin);
        //     .add_systems(Update, prank_player);
    }
}

pub enum EnemyType {
    Basic(BasicBulletAttribute),
}
