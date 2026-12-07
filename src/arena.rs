use bevy::prelude::*;

use crate::{
    GameState,
    combat::{
        Damage, DamageKind, Defense, Destructible, Enemy, Health, StatusEffects, resolve_damage,
    },
    controls::{Dodge, Player},
    weapons::{Arsenal, Projectile},
};

#[derive(Component)]
struct Foe {
    kind: usize,
    timer: f32,
}

#[derive(Component)]
struct AmmoDrop(crate::items::Stack);

#[derive(Component)]
struct LootCrate(crate::items::Stack);

#[derive(Resource, Default)]
struct Round {
    started: bool,
    finished: bool,
}

pub struct ArenaPlugin;

impl Plugin for ArenaPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Round>()
            .add_systems(
                Update,
                (restart, open_crate)
                    .chain()
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(
                FixedUpdate,
                (enemy_ai, cleanup)
                    .chain()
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
    ),
    With<Player>,
>;

fn restart(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    (mut round, mut world): (ResMut<Round>, ResMut<crate::world_view::ActiveRegion>),
    mut arsenal: ResMut<Arsenal>,
    mut loadout: ResMut<crate::equipment::Loadout>,
    mut player: ResetPlayer,
    old: RoundEntities,
) {
    if round.started && !round.finished && !keys.just_pressed(KeyCode::KeyT) {
        return;
    }
    if round.started {
        let seed = world.seed().wrapping_add(1);
        world.advance(seed);
    }
    for entity in &old {
        commands.entity(entity).despawn();
    }
    for (mut pose, mut health, mut dodge, mut defense) in &mut player {
        *pose = Transform::default();
        health.0 = 100.0;
        *defense = Defense::starter();
        *dodge = Dodge::default();
    }
    for x in [-140.0, 140.0] {
        commands.spawn((
            Destructible,
            Health(30.0),
            Defense::default(),
            Sprite::from_color(Color::srgb(0.5, 0.35, 0.2), Vec2::splat(28.0)),
            Transform::from_xyz(x, 0.0, 0.0),
        ));
    }
    *arsenal = Arsenal::default();
    *loadout = crate::equipment::Loadout::default();
    round.started = true;
    round.finished = false;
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

fn enemy_ai(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    round: Res<Round>,
    mut player: PlayerTarget,
    mut enemies: EnemyActors,
    world: Res<crate::world_view::ActiveRegion>,
    navigation: Res<crate::world_view::Navigation>,
) {
    if !round.started || round.finished {
        return;
    }
    let Some((player_pose, mut health, dodge, mut defense)) = player.iter_mut().next() else {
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
        foe.timer = if foe.kind == 0 { 0.7 } else { 1.6 };
        if foe.kind == 0 {
            if !blocked && delta.length() < 30.0 && dodge.remaining <= 0.0 {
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
            }
            continue;
        }
        if blocked || delta.length() > 480.0 {
            continue;
        }
        let headings: Vec<_> = if foe.kind == 2 {
            crate::patterns::radial(12, 0.0).collect()
        } else {
            crate::patterns::fan(direction, 1, 0.0).collect()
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
            start.distance_squared(a.1.translation.truncate())
                .total_cmp(&start.distance_squared(b.1.translation.truncate()))
        });
    if let Some((entity, _, loot)) = nearest
        && loadout.storage.insert(loot.0)
    {
        commands.entity(entity).despawn();
    }
}

fn cleanup(
    mut commands: Commands,
    mut round: ResMut<Round>,
    mut next: ResMut<NextState<GameState>>,
    mut loadout: ResMut<crate::equipment::Loadout>,
    player: Query<(&Transform, &Health), With<Player>>,
    enemies: Query<(Entity, &Transform, &Health), With<Enemy>>,
    drops: Query<(Entity, &Transform, &AmmoDrop)>,
) {
    if !round.started || round.finished {
        return;
    }
    let Some((pose, health)) = player.iter().next() else {
        return;
    };
    let mut alive = 0;
    for (entity, enemy_pose, hp) in &enemies {
        if hp.0 > 0.0 {
            alive += 1;
            continue;
        }
        commands.entity(entity).despawn();
        commands.spawn((
            AmmoDrop(crate::items::Stack {
                item: crate::items::ItemId::Scrap,
                count: 2,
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
    if health.0 <= 0.0 || alive == 0 {
        round.finished = true;
        next.set(if health.0 <= 0.0 {
            GameState::Defeat
        } else {
            GameState::Victory
        });
        bevy::log::info!("Round ended. Press T to restart.");
    }
}
