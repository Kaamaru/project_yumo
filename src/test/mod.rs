use bevy::prelude::*;

use crate::enemy::bullet::basic::spawn_basic_onkeypress;

pub struct TestingPlugin;

impl Plugin for TestingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, once_run_some_debug)
            .add_systems(Update, spawn_basic_onkeypress);
        //     .add_systems(Update, prank_player);
    }
}



fn once_run_some_debug() {
    for i in -1..=1{
         for j in -1..=1{
        print!("{},{} ",j,i);
    }
        print!("\n");
    }
}
