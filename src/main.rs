use bevy::{
    color::palettes::css::ORANGE,
    prelude::*,
    sprite_render::{Wireframe2dConfig, Wireframe2dPlugin},
};

mod character;
use character::player;

mod system;
use system::*;

fn main() {
    App::new()
        // .add_plugins(DefaultPlugins)
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    present_mode: bevy::window::PresentMode::AutoNoVsync,
                    ..default()
                }),
                ..default()
            }),
            Wireframe2dPlugin::default(),
        ))
        .insert_resource(Wireframe2dConfig {
            global: true,
            default_color: Color::Srgba(ORANGE),
        })
        .add_plugins(player::PlayerPlugin)
        .add_plugins(camera::CameraPlugin)
        .add_systems(Startup, my_setup)
        .run();
}

fn my_setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {

    // commands.spawn((
    //     Mesh2d(meshes.add(Circle::new(10.0))),
    //     MeshMaterial2d(materials.add(Color::Srgba(Srgba::rgba_u8(255, 50, 50, 200)))),
    //     Transform::from_xyz(0.0, 0.0, 0.0),
    // ));
}
