use crate::{
    character::player::{PlayerEntity, PlayerHitboxEntity},
    system::PLAYFIELD_AREA,
};
use bevy::prelude::*;

pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(PlayerPostition::default())
            .add_systems(Update, (move_basic, move_basic_apply).chain());
        //     .add_systems(Update, prank_player);
    }
}

#[derive(Resource, Default, Copy, Clone)]
pub struct PlayerPostition(pub Vec2);

#[derive(Component)]
pub struct PlayerVelocity(pub Vec2);
#[derive(Component)]
pub struct PlayerAttribute {
    pub normal: f32,
    pub focus: f32,
}

impl PlayerAttribute {
    // mf is lazy
    pub const TEST1: Self = Self {
        normal: 300.0,
        focus: 150.0,
    };

    pub fn new(normal: f32, focus: f32) -> Self {
        Self { normal, focus }
    }
}

// for new attributes that I will be lazy to assign manually.
impl Default for PlayerAttribute {
    fn default() -> Self {
        Self {
            normal: 100.0,
            focus: 50.0,
        }
    }
}

fn move_basic(
    mut player_query: Query<(&PlayerAttribute, &mut PlayerVelocity), With<PlayerHitboxEntity>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
) {
    // info!("{}", &player_query.iter().count());
    for (attributes, mut velocity) in player_query.iter_mut() {
        let mut player_speed = attributes.normal;
        if keyboard_input.pressed(KeyCode::ShiftLeft) {
            player_speed = attributes.focus;
        }

        let mut direction = Vec2::ZERO;
        if keyboard_input.pressed(KeyCode::ArrowUp) {
            direction.y += 1.0;
        }
        if keyboard_input.pressed(KeyCode::ArrowDown) {
            direction.y += -1.0;
        }
        if keyboard_input.pressed(KeyCode::ArrowRight) {
            direction.x += 1.0;
        }
        if keyboard_input.pressed(KeyCode::ArrowLeft) {
            direction.x += -1.0;
        }
        direction = direction.normalize_or_zero();

        velocity.0 = direction * player_speed;
    }
}

fn move_basic_apply(
    mut player_query: Query<(&mut Transform, &mut PlayerVelocity), With<PlayerHitboxEntity>>,
    time: Res<Time>,
    mut player_position_resouce : ResMut<PlayerPostition>
) {
    for (mut transform, mut velocity) in player_query.iter_mut() {
        let delta_time = time.delta_secs();
        let mut new_position = transform.translation + (velocity.0 * delta_time).extend(0.0);

        // restrict and apply
        new_position.x = new_position
            .x
            .clamp(PLAYFIELD_AREA.x * -0.5, PLAYFIELD_AREA.x * 0.5);
        new_position.y = new_position
            .y
            .clamp(PLAYFIELD_AREA.y * -0.5, PLAYFIELD_AREA.y * 0.5);

        transform.translation = new_position;
        player_position_resouce.0 = transform.translation.xy();
        
    }
}
