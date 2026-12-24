use bevy::{
    camera::{Viewport, visibility::RenderLayers},
    color::palettes::css::WHITE,
    prelude::*,
};

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(MainCursorWorldPosition::default())
            .insert_resource(MainCursorScreenPosition::default())
            .insert_resource(ClearColor(Color::srgba(0.1, 0.1, 0.1, 1.0)))
            .add_systems(Startup, setup_camera)
            .add_systems(Update, (get_mouse_position, draw_grid));
    }
}

#[derive(Component)]
struct WorldCamera;

#[derive(Component)]
struct WindowCamera;

// World
#[derive(Resource, Default)]
pub struct MainCursorWorldPosition(pub Vec2);

// TOP LEFT ORIGIN
#[derive(Resource, Default)]
pub struct MainCursorScreenPosition(Vec2);

fn setup_camera(mut commands: Commands, window: Single<&Window>) {
    let window_size = window.resolution.physical_size().as_vec2();
    println!("{:?}", window_size);
    let world_viewport_size = Vec2::new(window_size.x * 0.5, window_size.y).as_uvec2();
    let world_viewport = Some(Viewport {
        physical_position: UVec2::ZERO,
        physical_size: world_viewport_size,
        ..default()
    });

    // game world cam
    commands.spawn((
        WorldCamera,
        Camera2d,
        Camera {
            order: 1,
            viewport: world_viewport,
            clear_color: ClearColorConfig::Custom(Color::srgba(0.0, 0.2, 0.5, 1.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    commands.spawn((
        WindowCamera,
        Camera2d,
        RenderLayers::layer(10),
        Camera {
            order: 0,
            // viewport: world_viewport,
            // clear_color: ClearColorConfig::Custom(Color::srgba(0.0, 0.2, 0.5, 1.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    // window camera
}

fn draw_grid(mut gizmos: Gizmos) {
    gizmos.grid_2d(
        Isometry2d::IDENTITY,
        UVec2::new(10, 10),
        Vec2::splat(100.0),
        Color::BLACK,
    );
}

fn update_world_viewport(
    world_camera_query: Single<&mut Camera, With<WorldCamera>>,
    window: Single<&Window>,
) {
    let mut world_camera = world_camera_query;
    let window_size = window.resolution.physical_size().as_vec2();

    if let Some(viewport) = &mut world_camera.viewport {};
}

fn get_mouse_position(
    mut world_position_resource: ResMut<MainCursorWorldPosition>,
    mut screen_position_resource: ResMut<MainCursorScreenPosition>,
    camera_query: Single<(&Camera, &GlobalTransform), With<WorldCamera>>,
    window_query: Single<&Window>,
    mut gizmos: Gizmos,
) {
    let (camera, camera_transform) = camera_query.into_inner();
    if let Some(cursor_position) = window_query.cursor_position()
        && let Ok(world_position) = camera.viewport_to_world_2d(camera_transform, cursor_position)
    {
        gizmos.circle_2d(world_position, 10.0, WHITE);
        world_position_resource.0 = world_position;
        screen_position_resource.0 = cursor_position;
    }

    // println!("W= {:?}", world_position_resource.0);
    // println!("S= {:?}", screen_position_resource.0);
}
