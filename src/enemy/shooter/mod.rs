use std::f32::consts::{FRAC_PI_2, PI};

use bevy::{
    color::palettes::tailwind::CYAN_600, ecs::relationship::RelationshipSourceCollection,
    prelude::*,
};

use crate::{
    enemy::{
        EnemyAttribute,
        bullet::{
            AttackSkillSequence, AttackSkillType, BasicBulletAttribute,
            ringattack::make_basic_circle,
            sweepattack::{BasicSweepAttackAttribute, SweepAttackEntity},
        },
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
pub enum SkillShootingState {
    Active,
    OnCooldown(Timer),
    Inactive,
}
#[derive(Component)]
pub struct EnemyShootingTimer(Timer);

pub fn tick_shooting_cooldown(
    time: Res<Time>,
    mut shooter_query: Query<
        (
            &Transform,
            &mut SkillShootingState,
            &mut AttackSkillSequence,
            &EnemyAttribute,
            Entity,
        ),
        With<SkillShootingState>,
    >,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    for (
        shooter_transform,
        mut skill_shooting_state,
        mut attack_skill_sequence,
        enemy_attribute,
        shooter_entity,
    ) in shooter_query.iter_mut()
    {
        match &mut *skill_shooting_state {
            SkillShootingState::Inactive => {
                // println!("I retire..");
                continue;
            }
            SkillShootingState::OnCooldown(cooldown_timer) => {
                if cooldown_timer.tick(time.delta()).just_finished() {
                    *skill_shooting_state = SkillShootingState::Active;
                }
                // println!("I cooldown..");
            }
            SkillShootingState::Active => {
                // if skill_timer.tick(time.delta()).just_finished() {
                    // spawn
                    println!("I shoot..");

                    let steps_len = attack_skill_sequence.steps.len();
                    if steps_len == 0 {
                        continue;
                    }
                    let current_index = attack_skill_sequence.index;

                    let attack_type = &attack_skill_sequence.steps[current_index];

                    match attack_type {
                        AttackSkillType::Cooldown { cooldown_duration } => {
                            *skill_shooting_state = SkillShootingState::OnCooldown(Timer::new(
                                *cooldown_duration,
                                TimerMode::Once,
                            ));
                        }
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

                        // BasicSweepAttackAttribute::new(FRAC_PI_2, 1.0, 10),
                        AttackSkillType::BasicSweep1 {
                            angle_size,
                            shoot_duration,
                            count,
                        } => {
                            let x: &Transform = shooter_transform;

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
                                    Transform::from_translation(spawn_position).with_rotation(
                                        Quat::from_rotation_z(3.0 / 2.0 * FRAC_PI_2),
                                    ),
                                    attribute,
                                    Mesh2d(meshes.add(Rectangle::new(50.0, 10.0))),
                                    MeshMaterial2d(materials.add(Color::Srgba(CYAN_600))),
                                    SweepAttackEntity(shooter_entity),
                                    BasicSweepAttackAttribute::new(
                                        *angle_size,
                                        *shoot_duration,
                                        *count,
                                    ),
                                ))
                                .id();
                            commands.entity(shooter_entity).add_child(new_sweep_entity);

                            // observer should handle the rest idk..
                        }
                        _ => {warn!("Nah WTF?? (match attack_type)")},
                    }
                    attack_skill_sequence.index = if current_index + 1 >= steps_len {
                        info!("ranout of moves bro");
                        *skill_shooting_state = SkillShootingState::Inactive;
                        break;
                    } else {
                        current_index + 1
                    };
                // }
            }

            _ => (),
        }
    }
}
