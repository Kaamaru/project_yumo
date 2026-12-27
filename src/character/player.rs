use bevy::{curve::JumpAt::Start, prelude::*};

use crate::{
    camera::MainCursorWorldPosition,
    character::{
        movement::{PlayerAttribute, PlayerVelocity},
        player,
    },
    system::RenderingSequence,
};

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_player)
            .add_systems(Update, prank_player);
    }
}

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct PlayerHitbox;

fn setup_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    info!("Yo");
    let rendering_sequence_hitbox = RenderingSequence::PlayerHitBox;
    let spawn_position_hitbox = Vec3::new(0.0, 0.0, rendering_sequence_hitbox.as_z());
    let rendering_sequence_sprite = RenderingSequence::PlayerSprite;
    let spawn_position_sprite = Vec3::new(
        0.0,
        0.0,
        rendering_sequence_sprite.as_z_from_parent(rendering_sequence_hitbox),
    );

    let player_size = 25.0;
    let pivot = Vec2::new(0.0, player_size * -0.5) * 0.0;
    let triangle = Triangle2d::new(
        Vec2::new(0.0, player_size) - pivot,
        Vec2::new(-player_size, -player_size) - pivot,
        Vec2::new(player_size, -player_size) - pivot,
    );
    println!("{:?}", triangle);
    let player_sprite_entity = commands
        .spawn((
            Player,
            RenderingSequence::PlayerSprite,
            Transform::from_translation(spawn_position_sprite),
            Mesh2d(meshes.add(triangle)),
            MeshMaterial2d(materials.add(Color::Srgba(Srgba::rgba_u8(255, 0, 0, 255)))),
        ))
        .id();
    let player_hitbox_entity = commands
        .spawn((
            PlayerHitbox,
            RenderingSequence::PlayerHitBox,
            Transform::from_translation(spawn_position_hitbox),
            Mesh2d(meshes.add(Circle::new(player_size / 5.0))),
            MeshMaterial2d(materials.add(Color::Srgba(Srgba::WHITE))),
            PlayerVelocity(Vec2::ZERO),
            PlayerAttribute::TEST1,
        ))
        .id();

    commands
        .entity(player_hitbox_entity)
        .add_child(player_sprite_entity);
}

fn prank_player(
    mut meshes: ResMut<Assets<Mesh>>,
    world_cursor_pos: Res<MainCursorWorldPosition>,
    mut player_query: Query<(&mut Mesh2d, &mut Transform), With<Player>>,
) {
    for (mut triangle_mesh, mut player_transform) in player_query {
        // //Chnage vertices
        // let player_size = 100.0;
        // let triangle = Triangle2d::new(
        //     Vec2::new(world_cursor_pos.0.x, world_cursor_pos.0.y),
        //     Vec2::new(-player_size, -player_size),
        //     Vec2::new(player_size, -player_size),
        // );
        // triangle_mesh.0 = meshes.add(triangle);

        // //rotate
        // let to_player = (world_cursor_pos.0 - player_transform.translation.xy()).normalize();

        // let rotate_to_player = Quat::from_rotation_arc(Vec3::Y, to_player.extend(0.0));
        // player_transform.rotation = rotate_to_player;
    }
}
