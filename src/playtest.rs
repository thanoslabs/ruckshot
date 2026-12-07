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
            .add_systems(Update, (hud, feedback, animate_numbers));
    }
}

fn setup(mut commands: Commands) {
    for x in -11..=11 {
        commands.spawn((
            Sprite::from_color(Color::srgb(0.13, 0.17, 0.20), Vec2::new(1.0, 460.0)),
            Transform::from_xyz(x as f32 * 40.0, 0.0, -5.0),
        ));
    }
    for y in -5..=5 {
        commands.spawn((
            Sprite::from_color(Color::srgb(0.13, 0.17, 0.20), Vec2::new(880.0, 1.0)),
            Transform::from_xyz(0.0, y as f32 * 40.0, -5.0),
        ));
    }
    for y in [-230.0, 230.0] {
        commands.spawn((
            Sprite::from_color(Color::srgb(0.36, 0.44, 0.49), Vec2::new(880.0, 2.0)),
            Transform::from_xyz(0.0, y, -4.0),
        ));
    }
    for x in [-440.0, 440.0] {
        commands.spawn((
            Sprite::from_color(Color::srgb(0.36, 0.44, 0.49), Vec2::new(2.0, 460.0)),
            Transform::from_xyz(x, 0.0, -4.0),
        ));
    }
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

fn hud(
    state: Res<State<GameState>>,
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
            "HP {:.0}   SHIELD {:.0}   ARMOR {:.0}   |   {} {} / {} {}   |   {:.1} kg   |   {} foes",
            hp.0,
            defense.shield,
            defense.integrity,
            ["PISTOL", "SMG", "SHOTGUN"][i],
            arsenal.magazines[i],
            arsenal.reserve[i],
            if arsenal.reload > 0.0 { "RELOAD" } else { "" },
            loadout.grams() as f32 / 1000.0,
            alive
        );
        for mut text in &mut stats {
            if text.0 != value {
                text.0.clone_from(&value);
            }
        }
    }
    let value = match state.get() {
        GameState::Loading => "Loading",
        GameState::Menu => "RUCKSHOT\nPress ENTER to play\nWASD / Mouse / Space / Tab",
        GameState::Playing => "",
        GameState::Paused => "PAUSED\nESC to resume",
        GameState::Victory => "ARENA CLEARED\nENTER to play again",
        GameState::Defeat => "EXPEDITION LOST\nENTER to retry",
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
