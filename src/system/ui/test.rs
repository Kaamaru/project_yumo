use bevy::{
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_widgets::{Activate, Button, observe},
};

use crate::system::camera::WindowCamera;

pub fn add_test_ui(
    mut commands: Commands,
    assets: Res<AssetServer>,
    window_camera_q: Query<Entity, With<WindowCamera>>,
) {
    let Ok(window_camera_entity) = window_camera_q.single() else {
        return;
    };

    commands.spawn((
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            my_button_bundle(&assets),
            observe(|_activate: On<Activate>| {
                println!("I have been clicked!!");
            })
        )],
        UiTargetCamera(window_camera_entity),
    ));
}

fn my_button_bundle(asset_server: &AssetServer) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        Node {
            width: px(100),
            height: px(50),
            border: UiRect::all(px(5)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(Color::BLACK),
        BorderColor::all(Color::BLACK),
        children![(Text::new("Yo?"))],
    )
}

const NORMAL_BUTTON: Color = Color::srgb(0.15, 0.15, 0.15);
const HOVERED_BUTTON: Color = Color::srgb(0.25, 0.25, 0.25);
const PRESSED_BUTTON: Color = Color::srgb(0.35, 0.75, 0.35);

// const NORMAL_BUTTON: Color = Color::WHITE;
// const HOVERED_BUTTON: Color = Color::WHITE;
// const PRESSED_BUTTON: Color = Color::WHITE;
pub fn upate_button_state(
    mut buttons_query: Query<
        (
            &Hovered,
            Has<Pressed>,
            &mut BackgroundColor,
            &mut BorderColor,
            &Children,
        ),
        With<Button>,
    >,
) {
    for (hovered, pressed, mut background_color, mut border_color, children) in buttons_query {
        match (hovered.get(), pressed) {
            (_, true) => {
                *background_color = PRESSED_BUTTON.into();
                // println!("I have been...");
            }
            (true, false) => {
                *background_color = HOVERED_BUTTON.into();
            }
            (false, false) => {
                *background_color = NORMAL_BUTTON.into();
            }
        }
    }
}
