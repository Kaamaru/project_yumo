use bevy::prelude::*;

pub mod camera;
pub mod spatialgrid;
pub mod ui;

use ui::test;

use crate::system::{camera::CameraPlugin, spatialgrid::SpatialGridPlugin};
// pub use camera::*;

pub const PLAYFIELD_AREA: Vec2 = Vec2::new(600.0, 700.0);

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum CameraSystemSet {
    Spawn,
    Ui,
}

pub struct SystemPlugin;

impl Plugin for SystemPlugin {
    fn build(&self, app: &mut App) {
        app
        .add_plugins(spatialgrid::SpatialGridPlugin)
        .add_plugins(camera::CameraPlugin)
        .add_plugins(ui::UiPlugin)
            // .add_systems(Startup, test::add_test_ui)
            ;
    }
}

#[derive(Component, Debug, Copy, Clone)]
#[repr(i8)]
pub enum RenderingSequence {
    PlayerSprite,
    EnemySprite,
    Bullet,
    SpecialBullet,
    EnemyHitBox,
    PlayerHitBox,
    
}
impl RenderingSequence {
    pub const LAYER_STEP: f32 = 10.0;
    pub fn as_z(&self) -> f32 {
        return (*self as i8) as f32 * Self::LAYER_STEP;
    }

    // pray that parent's Z never changes
    pub fn as_z_from_parent(&self, parent_rs: Self) -> f32 {
        return self.as_z() - parent_rs.as_z();
    }
}
