use bevy::prelude::*;

use crate::{GameState, combat::HitResolved};

pub struct PlaytestPlugin;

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

fn setup(mut commands: Commands, images: Option<Res<Assets<Image>>>) {
    if images.is_none() {
        return;
    }
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            bevy::ui::FocusPolicy::Pass,
            GlobalZIndex(10),
        ))
        .with_children(|parent| {
            parent.spawn((
                Message,
                Text::new(""),
                TextFont::from_font_size(20.0),
                TextLayout::new_with_justify(JustifyText::Center),
                Node {
                    padding: UiRect::all(Val::Px(24.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.07, 0.10, 0.11, 0.94)),
                Visibility::Hidden,
            ));
        });
}

type MessageText<'w, 's> =
    Query<'w, 's, (&'static mut Text, &'static mut Visibility), With<Message>>;

type HudState<'w> = (
    Res<'w, State<GameState>>,
    Res<'w, crate::seed::SeedSelection>,
    Res<'w, crate::expedition::Expedition>,
    Res<'w, crate::extraction::Extraction>,
    Res<'w, crate::stash::Stash>,
    Res<'w, crate::augments::RunBuild>,
);

fn hud((state, seed, expedition, extraction, stash, build): HudState, mut message: MessageText) {
    let menu = format!(
        "RUCKSHOT\nLOADOUT PREPARATION\nSeed: {} | Stash: {} stacks\n\n[K] Deposit     [L] Withdraw\n\n[ENTER] Deploy\n\nE loot / H heal / M map / F gate",
        if seed.digits.is_empty() {
            "random"
        } else {
            &seed.digits
        },
        stash.items.len()
    );
    let recovered = expedition
        .recovered_items
        .iter()
        .map(|stack| format!("{} ×{}", stack.item.definition().name, stack.count))
        .collect::<Vec<_>>()
        .join("\n");
    let result = format!(
        "{}\nTime {:.0}s | {} kills | {} bosses | {} regions\n{} units banked\n{}\n\n[ENTER] Return to stash",
        if *state.get() == GameState::Victory {
            "EXTRACTED"
        } else {
            "EXPEDITION LOST"
        },
        expedition.seconds,
        expedition.kills,
        expedition.bosses,
        expedition.regions,
        expedition.recovered,
        recovered
    );
    let countdown = extraction.active.map_or_else(String::new, |index| {
        format!(
            "{} EXTRACTION\n{:.1}s remaining",
            ["Standard", "Contested", "Conditional"][index],
            extraction.remaining
        )
    });
    let offers = build
        .choices
        .iter()
        .enumerate()
        .map(|(slot, &index)| {
            format!(
                "[{}]  {}  ·  Rank {}/3",
                slot + 4,
                crate::augments::NAMES[index],
                build.ranks[index]
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let offers = if offers.is_empty() {
        offers
    } else {
        format!("CHOOSE AN AUGMENT\\n\\n{offers}")
    };
    let value = match state.get() {
        GameState::Loading => "Loading",
        GameState::Menu => menu.as_str(),
        GameState::Playing if extraction.active.is_none() => offers.as_str(),
        GameState::Playing => countdown.as_str(),
        GameState::Paused => "PAUSED\nESC to resume",
        GameState::Victory | GameState::Defeat => result.as_str(),
    };
    for (mut text, mut visibility) in &mut message {
        *visibility = if value.is_empty() {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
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
