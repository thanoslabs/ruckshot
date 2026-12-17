use bevy::prelude::*;
use std::collections::HashMap;

use crate::{
    GameState,
    controls::{CombatFeedback, Dodge, GameplaySimulation, Knockback, Player},
    weapons::Projectile,
};

#[derive(Component, Clone)]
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

#[derive(Component, Default, Clone)]
pub struct Defense {
    pub shield: f32,
    pub shield_max: f32,
    pub integrity: f32,
    pub resistance: f32,
    recharge_delay: f32,
}

impl Defense {
    pub fn starter() -> Self {
        Self {
            shield: 25.0,
            shield_max: 25.0,
            integrity: 40.0,
            resistance: 0.3,
            recharge_delay: 0.0,
        }
    }
}

pub fn resolve_damage(health: &mut Health, defense: &mut Defense, damage: Damage) {
    let mut remaining = damage.amount.max(0.0);
    if remaining == 0.0 {
        return;
    }
    defense.recharge_delay = 3.0;
    let absorbed = remaining.min(defense.shield);
    defense.shield -= absorbed;
    remaining -= absorbed;
    let reduction =
        (defense.resistance * (1.0 - damage.penetration.clamp(0.0, 1.0))).clamp(0.0, 1.0);
    let blocked = (remaining * reduction).min(defense.integrity);
    defense.integrity -= blocked;
    health.0 = (health.0 - (remaining - blocked)).max(0.0);
}

fn recharge(time: Res<Time<Fixed>>, mut actors: Query<(&Health, &mut Defense)>) {
    for (health, mut defense) in &mut actors {
        if health.0 <= 0.0 {
            continue;
        }
        defense.recharge_delay = (defense.recharge_delay - time.delta_secs()).max(0.0);
        if defense.recharge_delay == 0.0 {
            defense.shield = (defense.shield + 10.0 * time.delta_secs()).min(defense.shield_max);
        }
    }
}

pub fn modified_value(base: f32, flat: f32, additive: f32, multiplier: f32) -> f32 {
    ((base + flat) * (1.0 + additive) * multiplier).max(0.0)
}

#[derive(Component)]
pub struct Enemy;

#[derive(Component)]
pub struct Destructible;

#[derive(Component, Default, Clone)]
pub struct StatusEffects {
    burn: f32,
    chill: f32,
    corrosion: f32,
}

impl StatusEffects {
    pub fn apply(&mut self, kind: DamageKind) {
        match kind {
            DamageKind::Thermal => self.burn = 3.0,
            DamageKind::Cryogenic => self.chill = 2.0,
            DamageKind::Corrosive => self.corrosion = 3.0,
            _ => {}
        }
    }

    pub fn speed_factor(&self) -> f32 {
        if self.chill > 0.0 { 0.6 } else { 1.0 }
    }
}

fn tick_status(
    time: Res<Time<Fixed>>,
    mut actors: Query<(&mut Health, &mut Defense, &mut StatusEffects)>,
) {
    let dt = time.delta_secs();
    for (mut health, mut defense, mut status) in &mut actors {
        if health.0 <= 0.0 {
            continue;
        }
        if status.burn > 0.0 {
            health.0 = (health.0 - 4.0 * dt.min(status.burn)).max(0.0);
        }
        if status.corrosion > 0.0 {
            defense.integrity = (defense.integrity - 5.0 * dt.min(status.corrosion)).max(0.0);
        }
        status.burn = (status.burn - dt).max(0.0);
        status.chill = (status.chill - dt).max(0.0);
        status.corrosion = (status.corrosion - dt).max(0.0);
    }
}

fn remove_destroyed(mut commands: Commands, objects: Query<(Entity, &Health), With<Destructible>>) {
    for (entity, health) in &objects {
        if health.0 <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

#[derive(Event, Clone, Copy, Debug)]
pub struct HitResolved {
    pub target: Entity,
    pub damage: Damage,
    pub killed: bool,
    pub shield_broken: bool,
}

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_event::<HitResolved>().add_systems(
            FixedUpdate,
            (projectiles, melee, tick_status, recharge, remove_destroyed)
                .chain()
                .in_set(GameplaySimulation)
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
        &'static mut Defense,
        Option<&'static Player>,
        Option<&'static Dodge>,
        Option<&'static mut StatusEffects>,
        Option<&'static mut Knockback>,
    ),
    Without<Projectile>,
>;

fn projectiles(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    mut bullets: Query<(Entity, &mut Transform, &mut Projectile)>,
    mut targets: Targets,
    mut hits: EventWriter<HitResolved>,
    world: Res<crate::world_view::ActiveRegion>,
    mut feedback: ResMut<CombatFeedback>,
) {
    let mut grid: HashMap<IVec2, Vec<Entity>> = HashMap::new();
    for (entity, transform, _, _, _, _, _, _) in &targets {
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
                        let Ok((_, pose, health, _, player, dodge, _, _)) = targets.get(target)
                        else {
                            continue;
                        };
                        if health.0 <= 0.0
                            || player.is_some() != bullet.hostile
                            || dodge.is_some_and(Dodge::is_invulnerable)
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
        if let Some(wall_t) = world.wall_hit(start, end)
            && nearest.is_none_or(|(_, t)| wall_t <= t)
        {
            commands.entity(entity).despawn();
            continue;
        }
        if let Some((target, _)) = nearest {
            if let Ok((_, _, mut health, mut defense, player, _, status, knockback)) =
                targets.get_mut(target)
            {
                let had_shield = defense.shield > 0.0;
                resolve_damage(&mut health, &mut defense, bullet.damage);
                if player.is_some() {
                    if let Some(mut knockback) = knockback {
                        knockback.apply(bullet.velocity, 420.0);
                    }
                    feedback.player_hit();
                }
                hits.write(HitResolved {
                    target,
                    damage: bullet.damage,
                    killed: health.0 <= 0.0,
                    shield_broken: had_shield && defense.shield == 0.0,
                });
                if let Some(mut status) = status {
                    status.apply(bullet.damage.kind);
                }
            }
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation = end.extend(transform.translation.z);
        bullet.lifetime -= dt;
        if bullet.lifetime <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn melee(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Fixed>>,
    mut cooldown: Local<f32>,
    players: Query<(Entity, &Transform), With<Player>>,
    mut enemies: Query<(&Transform, &mut Health, &mut Defense), With<Enemy>>,
) {
    *cooldown = (*cooldown - time.delta_secs()).max(0.0);
    if !keys.pressed(KeyCode::KeyQ) || *cooldown > 0.0 {
        return;
    }
    let Some((source, player)) = players.iter().next() else {
        return;
    };
    *cooldown = 0.5;
    for (pose, mut health, mut defense) in &mut enemies {
        if pose.translation.distance(player.translation) < 45.0 {
            resolve_damage(
                &mut health,
                &mut defense,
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
    fn shield_then_armor_then_health() {
        let mut health = Health(100.0);
        let mut defense = Defense::starter();
        resolve_damage(
            &mut health,
            &mut defense,
            Damage {
                source: Entity::PLACEHOLDER,
                amount: 45.0,
                kind: DamageKind::Kinetic,
                penetration: 0.0,
            },
        );
        assert_eq!(defense.shield, 0.0);
        assert_eq!(defense.integrity, 34.0);
        assert_eq!(health.0, 86.0);
    }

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
