use bevy::prelude::*;
use std::collections::HashMap;

use crate::{
    GameState,
    controls::{Dodge, Player},
    weapons::Projectile,
};

#[derive(Component)]
pub struct Health(pub f32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamageKind {
    Kinetic,
    Thermal,
    Electrical,
    Cryogenic,
    Corrosive,
    Explosive,
    Anomalous,
}

#[derive(Clone, Copy, Debug)]
pub struct Damage {
    pub source: Entity,
    pub amount: f32,
    pub kind: DamageKind,
    pub penetration: f32,
}

pub fn resolve_damage(health: &mut Health, damage: Damage) {
    health.0 = (health.0 - damage.amount.max(0.0)).max(0.0);
}

pub fn modified_value(base: f32, flat: f32, additive: f32, multiplier: f32) -> f32 {
    ((base + flat) * (1.0 + additive) * multiplier).max(0.0)
}

#[derive(Component)]
pub struct Enemy;

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (projectiles, melee)
                .chain()
                .run_if(in_state(GameState::Playing)),
        );
    }
}

fn cell(p: Vec2) -> IVec2 {
    (p / 64.0).floor().as_ivec2()
}

fn segment_hit(start: Vec2, end: Vec2, center: Vec2, radius: f32) -> Option<f32> {
    let delta = end - start;
    let offset = start - center;
    let a = delta.length_squared();
    let c = offset.length_squared() - radius * radius;
    if c <= 0.0 {
        return Some(0.0);
    }
    if a <= f32::EPSILON {
        return None;
    }
    let b = offset.dot(delta);
    let discriminant = b * b - a * c;
    if discriminant < 0.0 {
        return None;
    }
    let t = (-b - discriminant.sqrt()) / a;
    (0.0..=1.0).contains(&t).then_some(t)
}

type Targets<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Transform,
        &'static mut Health,
        Option<&'static Player>,
        Option<&'static Dodge>,
    ),
    Without<Projectile>,
>;

fn projectiles(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    mut bullets: Query<(Entity, &mut Transform, &mut Projectile)>,
    mut targets: Targets,
) {
    let mut grid: HashMap<IVec2, Vec<Entity>> = HashMap::new();
    for (entity, transform, _, _, _) in &targets {
        grid.entry(cell(transform.translation.truncate()))
            .or_default()
            .push(entity);
    }
    let dt = time.delta_secs();
    for (entity, mut transform, mut bullet) in &mut bullets {
        let start = transform.translation.truncate();
        let end = start + bullet.velocity * dt;
        let min = cell(start.min(end) - Vec2::splat(16.0));
        let max = cell(start.max(end) + Vec2::splat(16.0));
        let mut nearest = None;
        for x in min.x..=max.x {
            for y in min.y..=max.y {
                if let Some(entities) = grid.get(&IVec2::new(x, y)) {
                    for &target in entities {
                        let Ok((_, pose, health, player, dodge)) = targets.get(target) else {
                            continue;
                        };
                        if health.0 <= 0.0
                            || player.is_some() != bullet.hostile
                            || dodge.is_some_and(|d| d.remaining > 0.0)
                        {
                            continue;
                        }
                        if let Some(t) = segment_hit(start, end, pose.translation.truncate(), 14.0)
                            && nearest.is_none_or(|(_, best)| t < best)
                        {
                            nearest = Some((target, t));
                        }
                    }
                }
            }
        }
        if let Some((target, _)) = nearest {
            if let Ok((_, _, mut health, _, _)) = targets.get_mut(target) {
                resolve_damage(&mut health, bullet.damage);
            }
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation = end.extend(transform.translation.z);
        bullet.lifetime -= dt;
        if bullet.lifetime <= 0.0 || end.x.abs() > 470.0 || end.y.abs() > 260.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn melee(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Fixed>>,
    mut cooldown: Local<f32>,
    players: Query<(Entity, &Transform), With<Player>>,
    mut enemies: Query<(&Transform, &mut Health), With<Enemy>>,
) {
    *cooldown = (*cooldown - time.delta_secs()).max(0.0);
    if !keys.pressed(KeyCode::KeyQ) || *cooldown > 0.0 {
        return;
    }
    let Some((source, player)) = players.iter().next() else {
        return;
    };
    *cooldown = 0.5;
    for (pose, mut health) in &mut enemies {
        if pose.translation.distance(player.translation) < 45.0 {
            resolve_damage(
                &mut health,
                Damage {
                    source,
                    amount: 25.0,
                    kind: DamageKind::Kinetic,
                    penetration: 0.0,
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn modifier_order() {
        assert_eq!(modified_value(10.0, 2.0, 0.5, 2.0), 36.0);
    }

    #[test]
    fn fast_projectile_hits_thin_target() {
        assert!(
            segment_hit(Vec2::ZERO, Vec2::new(100.0, 0.0), Vec2::new(50.0, 0.0), 2.0).is_some()
        );
        assert!(
            segment_hit(
                Vec2::ZERO,
                Vec2::new(100.0, 0.0),
                Vec2::new(50.0, 10.0),
                2.0
            )
            .is_none()
        );
    }
}
