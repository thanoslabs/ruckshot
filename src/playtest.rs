use bevy::prelude::*;

use crate::{
    GameState,
    combat::{Defense, Enemy, Health, HitResolved},
    controls::Player,
    equipment::Loadout,
    weapons::Arsenal,
};

pub struct PlaytestPlugin;

#[derive(Component)]
struct Hud;

#[derive(Component)]
struct Message;

#[derive(Component)]
struct DamageNumber(f32);

impl Plugin for PlaytestPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(Update, (hud, feedback, animate_numbers))
            .add_systems(
                PostUpdate,
                anchor_text.before(bevy::transform::TransformSystem::TransformPropagate),
            );
    }
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Hud,
        Text2d::new(""),
        TextFont::from_font_size(16.0),
        Transform::from_xyz(0.0, 248.0, 30.0),
    ));
    commands.spawn((
        Message,
        Text2d::new(""),
        TextFont::from_font_size(24.0),
        Transform::from_xyz(0.0, 0.0, 40.0),
    ));
}

type HudText<'w, 's> = Query<'w, 's, &'static mut Text2d, (With<Hud>, Without<Message>)>;
type MessageText<'w, 's> = Query<'w, 's, &'static mut Text2d, (With<Message>, Without<Hud>)>;

type HudState<'w> = (
    Res<'w, State<GameState>>,
    Res<'w, crate::seed::SeedSelection>,
    Res<'w, crate::expedition::Expedition>,
    Res<'w, crate::extraction::Extraction>,
    Res<'w, crate::stash::Stash>,
    Res<'w, crate::augments::RunBuild>,
);

fn hud(
    (state, seed, expedition, extraction, stash, build): HudState,
    arsenal: Res<Arsenal>,
    loadout: Res<Loadout>,
    players: Query<(&Health, &Defense), With<Player>>,
    enemies: Query<&Health, With<Enemy>>,
    mut stats: HudText,
    mut message: MessageText,
) {
    if let Some((hp, defense)) = players.iter().next() {
        let i = arsenal.selected;
        let alive = enemies.iter().filter(|hp| hp.0 > 0.0).count();
        let value = format!(
            "HP {:.0}   SHIELD {:.0}   ARMOR {:.0}   |   {} {} / {} {}   |   {:.1} kg   |   {} foes\nLV {}  XP {}/{}",
            hp.0,
            defense.shield,
            defense.integrity,
            ["PISTOL", "SMG", "SHOTGUN"][i],
            arsenal.magazines[i],
            loadout.storage.count(crate::weapons::ammo_type(i)),
            if arsenal.reload > 0.0 { "RELOAD" } else { "" },
            loadout.grams() as f32 / 1000.0,
            alive,
            build.level + 1,
            build.xp,
            build.threshold()
        );
        for mut text in &mut stats {
            if text.0 != value {
                text.0.clone_from(&value);
            }
        }
    }
    let menu = format!(
        "RUCKSHOT\nSeed: {} | Stash: {} stacks\nK deposit / L withdraw | ENTER deploy\nE loot / H heal / M map / F gate",
        if seed.digits.is_empty() {
            "random"
        } else {
            &seed.digits
        },
        stash.items.len()
    );
    let result = format!(
        "{}\nTime {:.0}s | {} kills | {} bosses | {} regions\n{} units banked\nENTER to return to stash",
        if *state.get() == GameState::Victory {
            "EXTRACTED"
        } else {
            "EXPEDITION LOST"
        },
        expedition.seconds,
        expedition.kills,
        expedition.bosses,
        expedition.regions,
        expedition.recovered
    );
    let countdown = extraction.active.map_or_else(String::new, |index| {
        format!(
            "{} extraction: {:.1}s",
            ["Standard", "Contested", "Conditional"][index],
            extraction.remaining
        )
    });
    let offers = build
        .choices
        .iter()
        .enumerate()
        .map(|(slot, &index)| format!("{}: {}", slot + 4, crate::augments::NAMES[index]))
        .collect::<Vec<_>>()
        .join("\n");
    let value = match state.get() {
        GameState::Loading => "Loading",
        GameState::Menu => menu.as_str(),
        GameState::Playing if extraction.active.is_none() => offers.as_str(),
        GameState::Playing => countdown.as_str(),
        GameState::Paused => "PAUSED\nESC to resume",
        GameState::Victory | GameState::Defeat => result.as_str(),
    };
    for mut text in &mut message {
        if text.0 != value {
            text.0 = value.to_owned();
        }
    }
}

fn feedback(
    mut commands: Commands,
    mut hits: EventReader<HitResolved>,
    targets: Query<&Transform>,
) {
    for hit in hits.read() {
        let Ok(pose) = targets.get(hit.target) else {
            continue;
        };
        commands.spawn((
            DamageNumber(0.65),
            Text2d::new(format!("{:.0}", hit.damage.amount)),
            TextFont::from_font_size(15.0),
            TextColor(Color::srgb(1.0, 0.78, 0.35)),
            Transform::from_xyz(pose.translation.x, pose.translation.y + 20.0, 10.0),
        ));
    }
}

fn animate_numbers(
    mut commands: Commands,
    time: Res<Time>,
    mut numbers: Query<(Entity, &mut DamageNumber, &mut Transform)>,
) {
    for (entity, mut number, mut pose) in &mut numbers {
        number.0 -= time.delta_secs();
        pose.translation.y += time.delta_secs() * 35.0;
        if number.0 <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

type AnchorCamera<'w, 's> =
    Query<'w, 's, &'static Transform, (With<Camera2d>, Without<Hud>, Without<Message>)>;
type AnchoredText<'w, 's> =
    Query<'w, 's, (&'static mut Transform, Option<&'static Hud>), Or<(With<Hud>, With<Message>)>>;

fn anchor_text(camera: AnchorCamera, mut text: AnchoredText) {
    let Some(camera) = camera.iter().next() else {
        return;
    };
    for (mut pose, hud) in &mut text {
        pose.translation.x = camera.translation.x;
        pose.translation.y = camera.translation.y + if hud.is_some() { 248.0 } else { 0.0 };
    }
}
