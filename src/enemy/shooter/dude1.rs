use std::{f32::consts::FRAC_PI_2, time::Duration};

use bevy::prelude::*;

use crate::{
    enemy::{
        EnemyAttribute, EnemyEntity, EnemyHitBoxEntity,
        bullet::{AttackSkillSequence, AttackSkillType, sweepattack::BasicSweepAttackAttribute},
        shooter::{SkillShootingState, SkillShootingTimer},
    },
    system::RenderingSequence,
};

pub fn spawn_dude1(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let enemy_size = 50.0;
    let rendering_sequence_hitbox = RenderingSequence::EnemyHitBox;
    let spawn_position_hitbox = Vec3::new(0.0, 250.0, rendering_sequence_hitbox.as_z());
    let rendering_sequence_sprite = RenderingSequence::EnemySprite;
    let spawn_position_sprite = Vec3::new(
        0.0,
        0.0,
        rendering_sequence_sprite.as_z_from_parent(rendering_sequence_hitbox),
    );
    let enemy_sprite_entity = commands
        .spawn((
            EnemyEntity,
            RenderingSequence::EnemySprite,
            Transform::from_translation(spawn_position_sprite),
            Mesh2d(meshes.add(Capsule2d::new(enemy_size * 0.4, enemy_size * 0.4))),
            MeshMaterial2d(materials.add(Color::Srgba(Srgba::rgba_u8(255, 0, 0, 255)))),
        ))
        .id();

    let skillattack_sequence = vec![
        AttackSkillType::new_basicsweep1(90.0_f32.to_radians(), Duration::from_secs_f32(1.0), 20),
        AttackSkillType::new_cooldown_secs(0.25),
        AttackSkillType::new_basicsweep1(120.0_f32.to_radians(), Duration::from_secs_f32(1.0), 20),
        AttackSkillType::new_cooldown_secs(0.25),
        AttackSkillType::new_basicsweep1(150.0_f32.to_radians(), Duration::from_secs_f32(1.0), 20),
    ];

    let enemy_hitbox_entity = commands
        .spawn((
            EnemyHitBoxEntity,
            RenderingSequence::EnemyHitBox,
            Transform::from_translation(spawn_position_hitbox),
            Mesh2d(meshes.add(Circle::new(enemy_size * 0.5))),
            // MeshMaterial2d(materials.add(Color::Srgba(Srgba::WHITE))),
            MeshMaterial2d(materials.add(Color::srgba(0.0, 0.0, 0.0, 0.0))),
            EnemyAttribute::DUDE1,
            SkillShootingState::Active,
            AttackSkillSequence::new(skillattack_sequence),
        ))
        .id();

    commands
        .entity(enemy_hitbox_entity)
        .add_child(enemy_sprite_entity);

    // println!("== {:?}",enemy_sprite_entity)
}
