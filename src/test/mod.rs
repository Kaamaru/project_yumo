use bevy::prelude::*;

use crate::enemy::bullet::basic::spawn_basic_onkeypress;

pub struct TestingPlugin;

impl Plugin for TestingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, spawn_basic_onkeypress);
        //     .add_systems(Update, prank_player);
    }
}
