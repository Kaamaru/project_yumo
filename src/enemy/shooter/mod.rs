use std::f32::consts::{FRAC_PI_2, PI};

use bevy::{
    color::palettes::tailwind::CYAN_600, ecs::relationship::RelationshipSourceCollection,
    prelude::*,
};

use crate::{
    enemy::bullet::{
        AttackSkillList, AttackSkillType, BasicBulletAttribute,
        ringattack::make_basic_circle,
        sweepattack::{BasicSweepAttackAttribute, SweepAttackEntity},
    },
    system::RenderingSequence,
};

mod dude1;

pub struct ShooterEnemyPlugin;

impl Plugin for ShooterEnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, dude1::spawn_dude1)
            .add_systems(Update, tick_shooting_cooldown);
    }
}

pub trait ShooterEnemyTrait {
    fn next_attack(&self);
}

#[derive(Component)]
pub struct SkillShootingTimer(Timer);

#[derive(Component)]
pub struct EnemyShootingTimer(Timer);

pub fn tick_shooting_cooldown(
    time: Res<Time>,
    mut shooter_query: Query<
        (
            &Transform,
            &mut SkillShootingTimer,
            &AttackSkillList,
            Entity,
        ),
        With<SkillShootingTimer>,
    >,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    for (shooter_transform, mut skill_timer, attack_skill_list, shooter_entity) in
        shooter_query.iter_mut()
    {
        if skill_timer.0.tick(time.delta()).just_finished() {
            // spawn
            println!("I shoot..");
            println!("{:?}", attack_skill_list);

            for attack_type in attack_skill_list.0.iter() {
                match attack_type {
                    AttackSkillType::BasicCircle1 => {
                        make_basic_circle(
                            100.0,
                            100,
                            shooter_transform.translation.xy(),
                            &mut commands,
                            &mut meshes,
                            &mut materials,
                        );
                    }
                    AttackSkillType::BasicSweep1 => {
                        let x = shooter_transform;

                        let rendering_sequence = RenderingSequence::SpecialBullet;
                        let spawn_position = Vec3::new(
                            0.0,
                            0.0,
                            rendering_sequence.as_z_from_parent(RenderingSequence::EnemyHitBox),
                        );
                        let mut attribute = BasicBulletAttribute::BASIC_CIRCLE;
                        let bullet_size = attribute.size;
                        let mut new_sweep_entity: Entity = commands
                            .spawn((
                                rendering_sequence,
                                Transform::from_translation(spawn_position)
                                    .with_rotation(Quat::from_rotation_z(3.0 / 2.0 * FRAC_PI_2)),
                                attribute,
                                Mesh2d(meshes.add(Rectangle::new(50.0, 10.0))),
                                MeshMaterial2d(materials.add(Color::Srgba(CYAN_600))),
                                SweepAttackEntity(shooter_entity),
                                BasicSweepAttackAttribute::new(FRAC_PI_2, 1.0, 10),
                            ))
                            .id();
                        commands.entity(shooter_entity).add_child(new_sweep_entity);

                        // observer should handle the rest idk..

                    }
                    _ => (),
                }
            }
        }
    }
}
