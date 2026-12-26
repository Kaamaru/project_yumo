use bevy::prelude::*;
pub mod basic;
use basic::update_basic;

pub struct EnemyBulletPlugin;

impl Plugin for EnemyBulletPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (update_basic).chain());
        //     .add_systems(Update, prank_player);
    }
}
#[derive(Component)]

pub struct BasicBullet;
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

    // pub const RANDOMTEST1: Self = Self{
    //     speed:100.0,
    //     direction: {
    //         let new = random
    //         Vec2::NEG_Y
    //     }
    // };
}
