use bevy::prelude::*;

use crate::{
    GameState,
    combat::{
        Damage, DamageKind, Defense, Destructible, Enemy, Health, StatusEffects, resolve_damage,
    },
    controls::{CombatFeedback, Dodge, GameplaySimulation, Knockback, Player},
    weapons::{Arsenal, Projectile},
};

#[derive(Component, Clone)]
struct Foe {
    kind: usize,
    timer: f32,
}

#[derive(Component, Clone)]
struct AmmoDrop(crate::items::Stack);

#[derive(Component, Clone)]
struct LootCrate(crate::items::Stack);

#[derive(Resource, Default)]
pub(crate) struct Round {
    started: bool,
    finished: bool,
    previous: Option<RegionSnapshot>,
    pub(crate) depth: u8,
}

pub struct ArenaPlugin;

type NewVisuals<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Sprite,
        Option<&'static Foe>,
        Has<Destructible>,
        Has<LootCrate>,
        Has<AmmoDrop>,
        Option<&'static Projectile>,
    ),
    Added<Sprite>,
>;

// Reuse the simulation's sprite dimensions, including after a region restore.
fn dress_actors(art: Option<Res<crate::art::PixelArt>>, mut actors: NewVisuals) {
    let Some(art) = art else { return };
    for (mut sprite, foe, cover, cache, drop, projectile) in &mut actors {
        let texture = if let Some(foe) = foe {
            &art.foes[foe.kind]
        } else if cover {
            &art.cover
        } else if cache {
            &art.cache
        } else if drop {
            &art.drop_icon
        } else if projectile.is_some_and(|p| p.hostile) {
            &art.shot
        } else {
            continue;
        };
        sprite.image = texture.clone();
        sprite.color = Color::WHITE;
    }
}

impl Plugin for ArenaPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Round>()
            .add_systems(
                PostUpdate,
                dress_actors.before(TransformSystem::TransformPropagate),
            )
            .add_systems(
                Update,
                (restart, transition, open_crate, use_medkit)
                    .chain()
                    .run_if(in_state(GameState::Playing))
                    .run_if(crate::controls::simulation_active)
                    .run_if(crate::ui::not_picking),
            )
            .add_systems(OnExit(GameState::Victory), finish_round)
            .add_systems(OnExit(GameState::Defeat), finish_round)
            .add_systems(
                FixedUpdate,
                (enemy_ai, cleanup, crate::extraction::tick)
                    .chain()
                    .in_set(GameplaySimulation)
                    .run_if(in_state(GameState::Playing)),
            );
    }
}

type RoundEntities<'w, 's> = Query<
    'w,
    's,
    Entity,
    Or<(
        With<Enemy>,
        With<Projectile>,
        With<AmmoDrop>,
        With<Destructible>,
        With<LootCrate>,
    )>,
>;

type ResetPlayer<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Transform,
        &'static mut Health,
        &'static mut Dodge,
        &'static mut Defense,
        &'static mut Knockback,
    ),
    With<Player>,
>;

fn restart(
    mut commands: Commands,
    (mut round, mut world, seed): (
        ResMut<Round>,
        ResMut<crate::world_view::ActiveRegion>,
        Res<crate::seed::SeedSelection>,
    ),
    mut arsenal: ResMut<Arsenal>,
    mut player: ResetPlayer,
    old: RoundEntities,
) {
    if round.started && !round.finished {
        return;
    }
    world.advance(seed.choose());
    commands.insert_resource(crate::extraction::Extraction::default());
    commands.insert_resource(crate::expedition::Expedition::default());
    commands.insert_resource(crate::augments::RunBuild::default());
    round.previous = None;
    round.depth = 0;
    for entity in &old {
        commands.entity(entity).despawn();
    }
    for (mut pose, mut health, mut dodge, mut defense, mut knockback) in &mut player {
        *pose = Transform::default();
        health.0 = 100.0;
        *defense = Defense::starter();
        *dodge = Dodge::default();
        *knockback = Knockback::default();
    }
    spawn_region(&mut commands, &world, false);
    *arsenal = Arsenal::default();

    round.started = true;
    round.finished = false;
}

fn spawn_region(commands: &mut Commands, world: &crate::world_view::ActiveRegion, deeper: bool) {
    let kind = if deeper { 4 } else { 3 };
    commands.spawn((
        Enemy,
        Health(if deeper { 480.0 } else { 300.0 }),
        Defense::default(),
        StatusEffects::default(),
        Foe { kind, timer: 2.0 },
        Sprite::from_color(
            if deeper {
                Color::srgb(0.45, 0.25, 0.85)
            } else {
                Color::srgb(0.85, 0.25, 0.15)
            },
            Vec2::splat(48.0),
        ),
        Transform::from_xyz(16.0, 1056.0, 0.0),
    ));
    for x in [-140.0, 140.0] {
        commands.spawn((
            Destructible,
            Health(30.0),
            Defense::default(),
            Sprite::from_color(Color::srgb(0.5, 0.35, 0.2), Vec2::splat(28.0)),
            Transform::from_xyz(x, 0.0, 0.0),
        ));
    }
    for (index, position) in world.loot_sites().into_iter().enumerate() {
        use crate::items::{ItemId, Stack};
        let stack = match index % 4 {
            0 => Stack {
                item: ItemId::Medkit,
                count: 1,
            },
            1 => Stack {
                item: ItemId::Scrap,
                count: 3,
            },
            2 => Stack {
                item: ItemId::Ammo,
                count: 20,
            },
            _ => Stack {
                item: ItemId::Shells,
                count: 8,
            },
        };
        commands.spawn((
            LootCrate(stack),
            Sprite::from_color(Color::srgb(0.75, 0.58, 0.24), Vec2::splat(20.0)),
            Transform::from_translation(position.extend(0.5)),
        ));
    }
    for (index, position) in world.encounters().into_iter().enumerate() {
        let kind = index % 3;
        let color = [
            Color::srgb(0.9, 0.3, 0.3),
            Color::srgb(0.9, 0.5, 0.2),
            Color::srgb(0.7, 0.3, 0.9),
        ][kind];
        commands.spawn((
            Enemy,
            Health(60.0),
            Defense::default(),
            StatusEffects::default(),
            Foe {
                kind,
                timer: 1.5 + index as f32 * 0.2,
            },
            Sprite::from_color(
                color,
                [
                    Vec2::splat(26.0),
                    Vec2::new(32.0, 18.0),
                    Vec2::new(18.0, 32.0),
                ][kind],
            ),
            Transform::from_translation(position.extend(0.0)),
        ));
    }
}

type PlayerTarget<'w, 's> = Query<
    'w,
    's,
    (
        &'static Transform,
        &'static mut Health,
        &'static Dodge,
        &'static mut Defense,
        &'static mut Knockback,
    ),
    (With<Player>, Without<Enemy>),
>;
type EnemyActors<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Transform,
        &'static mut Foe,
        &'static Health,
        &'static StatusEffects,
    ),
    (With<Enemy>, Without<Player>),
>;

type EnemyAiResources<'w> = (
    Res<'w, Time<Fixed>>,
    Res<'w, Round>,
    Res<'w, crate::world_view::ActiveRegion>,
    Res<'w, crate::world_view::Navigation>,
    ResMut<'w, CombatFeedback>,
);

fn enemy_ai(
    mut commands: Commands,
    (time, round, world, navigation, mut feedback): EnemyAiResources,
    mut player: PlayerTarget,
    mut enemies: EnemyActors,
) {
    if !round.started || round.finished {
        return;
    }
    let Some((player_pose, mut health, dodge, mut defense, mut knockback)) =
        player.iter_mut().next()
    else {
        return;
    };
    let dt = time.delta_secs();
    for (source, mut pose, mut foe, enemy_health, status) in &mut enemies {
        if enemy_health.0 <= 0.0 {
            continue;
        }
        let delta = (player_pose.translation - pose.translation).truncate();
        if delta.length_squared() > 640.0 * 640.0 {
            continue;
        }
        let direction = delta.normalize_or_zero();
        let blocked = world
            .wall_hit(
                pose.translation.truncate(),
                player_pose.translation.truncate(),
            )
            .is_some();
        if foe.kind == 0 || (foe.kind == 1 && (delta.length() > 180.0 || blocked)) {
            let movement = if blocked {
                navigation.direction(
                    pose.translation.truncate(),
                    player_pose.translation.truncate(),
                )
            } else {
                direction
            };
            pose.translation = world
                .slide(
                    pose.translation.truncate(),
                    movement * 75.0 * status.speed_factor() * dt,
                    14.0,
                )
                .extend(pose.translation.z);
        }
        foe.timer -= dt;
        if foe.timer > 0.0 {
            continue;
        }
        foe.timer = match foe.kind {
            0 => 0.7,
            3 | 4 if enemy_health.0 < 150.0 => 0.8,
            3 | 4 => 1.4,
            _ => 1.6,
        };
        if foe.kind == 0 {
            if !blocked && delta.length() < 30.0 && !dodge.is_invulnerable() {
                resolve_damage(
                    &mut health,
                    &mut defense,
                    Damage {
                        source,
                        amount: 10.0,
                        kind: DamageKind::Kinetic,
                        penetration: 0.0,
                    },
                );
                knockback.apply(direction, 340.0);
                feedback.player_hit();
            }
            continue;
        }
        if blocked || delta.length() > 480.0 {
            continue;
        }
        let headings: Vec<_> = match foe.kind {
            2 => crate::patterns::radial(12, 0.0).collect(),
            3 => crate::patterns::fan(direction, 7, 0.65).collect(),
            4 => crate::patterns::radial(20, enemy_health.0 * 0.03).collect(),
            _ => crate::patterns::fan(direction, 1, 0.0).collect(),
        };
        for heading in headings {
            commands.spawn((
                Projectile {
                    velocity: heading * 160.0,
                    damage: Damage {
                        source,
                        amount: 12.0,
                        kind: DamageKind::Kinetic,
                        penetration: 0.0,
                    },
                    lifetime: 4.0,
                    hostile: true,
                },
                Sprite::from_color(Color::srgb(1.0, 0.2, 0.45), Vec2::splat(9.0)),
                Transform::from_translation(pose.translation + (heading * 18.0).extend(1.0)),
            ));
        }
    }
}

fn open_crate(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    player: Query<&Transform, With<Player>>,
    crates: Query<(Entity, &Transform, &LootCrate)>,
    mut loadout: ResMut<crate::equipment::Loadout>,
    world: Res<crate::world_view::ActiveRegion>,
) {
    if !keys.just_pressed(KeyCode::KeyE) {
        return;
    }
    let Some(pose) = player.iter().next() else {
        return;
    };
    let start = pose.translation.truncate();
    let nearest = crates
        .iter()
        .filter(|(_, pose, _)| {
            let end = pose.translation.truncate();
            start.distance(end) <= 48.0 && world.wall_hit(start, end).is_none()
        })
        .min_by(|a, b| {
            start
                .distance_squared(a.1.translation.truncate())
                .total_cmp(&start.distance_squared(b.1.translation.truncate()))
        });
    if let Some((entity, _, loot)) = nearest
        && loadout.storage.insert(loot.0)
    {
        commands.entity(entity).despawn();
    }
}

pub(crate) fn use_medkit(
    keys: Res<ButtonInput<KeyCode>>,
    inventory: Res<crate::inventory_ui::InventoryView>,
    mut loadout: ResMut<crate::equipment::Loadout>,
    stash: Res<crate::stash::Stash>,
    mut player: Query<&mut Health, With<Player>>,
    build: Res<crate::augments::RunBuild>,
) {
    if consumable_input_blocked(inventory.open) || keys.just_pressed(KeyCode::Tab) {
        return;
    }
    let selected_slot = [
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
    ]
    .into_iter()
    .position(|key| keys.just_pressed(key));
    let is_legacy_heal = keys.just_pressed(KeyCode::KeyH);
    let Some(item) = selected_slot
        .and_then(|slot| stash.hotbar[slot])
        .or_else(|| is_legacy_heal.then_some(crate::items::ItemId::Medkit))
    else {
        return;
    };
    if let Some(mut hp) = player.iter_mut().next()
        && hp.0 > 0.0
        && hp.0 < 100.0
        && loadout.storage.consume(item, 1) == 1
    {
        let strength = if item == crate::items::ItemId::Medkit {
            35.0
        } else {
            0.0
        };
        hp.0 = (hp.0 + strength * build.heal_factor()).min(100.0);
    }
}

fn consumable_input_blocked(inventory_open: bool) -> bool {
    inventory_open
}

#[cfg(test)]
mod input_tests {
    use super::*;

    #[test]
    fn hotbar_use_is_blocked_while_inventory_is_open() {
        assert!(consumable_input_blocked(true));
        assert!(!consumable_input_blocked(false));
    }
}

type DeadActors<'w, 's> =
    Query<'w, 's, (Entity, &'static Transform, &'static Health, &'static Foe), With<Enemy>>;

fn cleanup(
    mut commands: Commands,
    (mut round, mut stats): (ResMut<Round>, ResMut<crate::expedition::Expedition>),
    mut next: ResMut<NextState<GameState>>,
    mut loadout: ResMut<crate::equipment::Loadout>,
    player: Query<(&Transform, &Health), With<Player>>,
    enemies: DeadActors,
    drops: Query<(Entity, &Transform, &AmmoDrop)>,
) {
    if !round.started || round.finished {
        return;
    }
    let Some((pose, health)) = player.iter().next() else {
        return;
    };
    for (entity, enemy_pose, hp, foe) in &enemies {
        if hp.0 > 0.0 {
            continue;
        }
        stats.kills += 1;
        if foe.kind >= 3 {
            stats.bosses += 1;
        }
        commands.entity(entity).despawn();
        commands.spawn((
            AmmoDrop(crate::items::Stack {
                item: if foe.kind >= 3 {
                    crate::items::ItemId::Relic
                } else {
                    crate::items::ItemId::Scrap
                },
                count: if foe.kind >= 3 { 1 } else { 2 },
            }),
            Sprite::from_color(Color::srgb(0.2, 0.8, 0.9), Vec2::splat(12.0)),
            *enemy_pose,
        ));
    }
    for (entity, drop_pose, drop) in &drops {
        if pose.translation.distance(drop_pose.translation) < 25.0 && loadout.storage.insert(drop.0)
        {
            commands.entity(entity).despawn();
        }
    }
    if health.0 <= 0.0 {
        round.finished = true;
        next.set(GameState::Defeat);
        bevy::log::info!("Round ended. Press T to restart.");
    }
}

#[derive(Default)]
struct RegionSnapshot {
    seed: u64,
    actors: Vec<SavedActor>,
}

struct SavedActor {
    pose: Transform,
    sprite: Sprite,
    foe: Option<Foe>,
    health: Option<Health>,
    defense: Option<Defense>,
    status: Option<StatusEffects>,
    drop: Option<AmmoDrop>,
    loot: Option<LootCrate>,
}

type SnapshotActors<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Transform,
        &'static Sprite,
        Option<&'static Foe>,
        Option<&'static Health>,
        Option<&'static Defense>,
        Option<&'static StatusEffects>,
        Option<&'static AmmoDrop>,
        Option<&'static LootCrate>,
    ),
    (
        Without<Player>,
        Without<Projectile>,
        Or<(
            With<Enemy>,
            With<Destructible>,
            With<AmmoDrop>,
            With<LootCrate>,
        )>,
    ),
>;

fn transition(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    (mut round, mut stats): (ResMut<Round>, ResMut<crate::expedition::Expedition>),
    mut world: ResMut<crate::world_view::ActiveRegion>,
    mut player: Query<&mut Transform, With<Player>>,
    actors: SnapshotActors,
    bullets: Query<Entity, With<Projectile>>,
) {
    if !keys.just_pressed(KeyCode::KeyF) || !round.started || round.finished {
        return;
    }
    let Some(mut pose) = player.iter_mut().next() else {
        return;
    };
    let gate = if round.depth == 0 {
        world.exit_position()
    } else {
        Vec2::splat(16.0)
    };
    if pose.translation.truncate().distance(gate) > 64.0 {
        return;
    }
    let mut saved = RegionSnapshot {
        seed: world.seed(),
        actors: Vec::new(),
    };
    for (entity, pose, sprite, foe, health, defense, status, drop, loot) in &actors {
        saved.actors.push(SavedActor {
            pose: *pose,
            sprite: sprite.clone(),
            foe: foe.cloned(),
            health: health.cloned(),
            defense: defense.cloned(),
            status: status.cloned(),
            drop: drop.cloned(),
            loot: loot.cloned(),
        });
        commands.entity(entity).despawn();
    }
    for entity in &bullets {
        commands.entity(entity).despawn();
    }
    if let Some(previous) = round.previous.take() {
        world.advance(previous.seed);
        for actor in previous.actors {
            let mut entity = commands.spawn((actor.pose, actor.sprite));
            if let Some(foe) = actor.foe {
                entity.insert((Enemy, foe));
            } else if actor.health.is_some() {
                entity.insert(Destructible);
            }
            if let Some(health) = actor.health {
                entity.insert(health);
            }
            if let Some(defense) = actor.defense {
                entity.insert(defense);
            }
            if let Some(status) = actor.status {
                entity.insert(status);
            }
            if let Some(drop) = actor.drop {
                entity.insert(drop);
            }
            if let Some(loot) = actor.loot {
                entity.insert(loot);
            }
        }
    } else {
        world.advance(saved.seed ^ 0x72c4_12b9_7d11_01af);
        spawn_region(&mut commands, &world, true);
    }
    round.previous = Some(saved);
    round.depth ^= 1;
    stats.regions = 2;
    let destination = if round.depth == 0 {
        world.exit_position()
    } else {
        Vec2::splat(16.0)
    };
    pose.translation = destination.extend(0.0);
}

fn finish_round(mut round: ResMut<Round>) {
    round.finished = true;
}
