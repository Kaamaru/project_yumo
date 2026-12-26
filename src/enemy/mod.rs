use bevy::{ecs::component, prelude::*};

use crate::enemy::bullet::BasicBulletAttribute;

pub mod bullet;

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(bullet::EnemyBulletPlugin);
        //     .add_systems(Update, prank_player);
    }
}

pub enum EnemyType {
    Basic(BasicBulletAttribute),
}

