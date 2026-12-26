use bevy::prelude::*;

use crate::system::CameraSystemSet;

pub mod test;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(Startup, CameraSystemSet::Ui.after(CameraSystemSet::Spawn))
        .add_systems(Startup, test::add_test_ui.in_set(CameraSystemSet::Ui))
            .add_systems(Update, test::upate_button_state);
    }
}
