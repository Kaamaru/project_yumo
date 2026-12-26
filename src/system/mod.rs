use bevy::prelude::*;

pub mod camera;
pub mod ui;

use ui::test;

use crate::system::camera::CameraPlugin;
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
        .add_plugins(CameraPlugin)
        .add_plugins(ui::UiPlugin)
            // .add_systems(Startup, test::add_test_ui)
            ;
    }
}

// UiPlugin
