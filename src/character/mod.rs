use bevy::prelude::*;


pub mod movement;
pub mod player;
// pub use player::*;

pub struct CharacterPlugin;

impl Plugin for CharacterPlugin {
    fn build(&self, app: &mut App) {
        app
        .add_plugins(player::PlayerPlugin)
        .add_plugins(movement::MovementPlugin)
        ;
    }
}
