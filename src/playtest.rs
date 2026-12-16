use bevy::prelude::*;

use crate::{GameState, combat::HitResolved};

pub struct PlaytestPlugin;

#[derive(Component)]
struct Message;

#[derive(Component)]
struct MenuAction(KeyCode);

#[derive(Component)]
struct AugmentCard(usize);

#[derive(Component)]
struct ExtractionMeter;

#[derive(Component)]
struct ExtractionFill;

#[derive(Component)]
struct ExtractionLabel;

#[derive(Component)]
struct RecoveredLoot;

#[derive(Component)]
struct DamageNumber(f32);

impl Plugin for PlaytestPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup).add_systems(
            Update,
            (
                hud,
                feedback,
                animate_numbers,
                menu_buttons,
                menu_click,
                augment_cards,
                augment_click,
                extraction_meter,
                recovered_loot,
                responsive_message,
                responsive_extraction,
            ),
        );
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
                    position_type: PositionType::Absolute,
                    left: Val::Percent(4.0),
                    top: Val::Percent(25.0),
                    width: Val::Percent(42.0),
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
);

fn hud((state, seed, expedition, extraction, stash): HudState, mut message: MessageText) {
    let menu = format!(
        "RUCKSHOT\nLOADOUT PREPARATION\nSeed: {} | Stash: {} stacks\n\n[K] Deposit     [L] Withdraw\n\n[ENTER] Deploy\n\nE loot / H heal / M map / F gate\n= / - Zoom     [ / ] UI scale",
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
    let value = match state.get() {
        GameState::Loading => "Loading",
        GameState::Menu => menu.as_str(),
        GameState::Playing if extraction.active.is_none() => "",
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

fn menu_buttons(
    mut commands: Commands,
    state: Res<State<GameState>>,
    old: Query<Entity, With<MenuAction>>,
    icons: Option<Res<crate::hud::Icons>>,
) {
    if !state.is_changed() || icons.is_none() {
        return;
    }
    for entity in &old {
        commands.entity(entity).despawn();
    }
    let actions: &[(&str, KeyCode)] = match state.get() {
        GameState::Menu => &[
            ("Deposit", KeyCode::KeyK),
            ("Withdraw", KeyCode::KeyL),
            ("Deploy", KeyCode::Enter),
        ],
        GameState::Paused => &[("Resume", KeyCode::Escape)],
        GameState::Victory | GameState::Defeat => &[("Return", KeyCode::Enter)],
        _ => &[],
    };
    for (i, &(name, key)) in actions.iter().enumerate() {
        commands
            .spawn((
                MenuAction(key),
                Button,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(60.0),
                    left: Val::Px(20.0 + i as f32 * 124.0),
                    width: Val::Px(116.0),
                    height: Val::Px(42.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                GlobalZIndex(30),
                BackgroundColor(Color::srgb(0.22, 0.32, 0.29)),
            ))
            .with_children(|p| {
                p.spawn((Text::new(name), TextFont::from_font_size(16.0)));
            });
    }
}

fn menu_click(
    mut next: ResMut<NextState<GameState>>,
    state: Res<State<GameState>>,
    mut stash: ResMut<crate::stash::Stash>,
    mut loadout: ResMut<crate::equipment::Loadout>,
    buttons: Query<(&Interaction, &MenuAction), Changed<Interaction>>,
) {
    for (interaction, action) in &buttons {
        if *interaction == Interaction::Pressed {
            match (state.get(), action.0) {
                (GameState::Menu, KeyCode::Enter) | (GameState::Paused, KeyCode::Escape) => {
                    next.set(GameState::Playing);
                }
                (GameState::Victory | GameState::Defeat, KeyCode::Enter) => {
                    next.set(GameState::Menu);
                }
                (GameState::Menu, KeyCode::KeyK) => crate::stash::deposit(&mut stash, &mut loadout),
                (GameState::Menu, KeyCode::KeyL) => {
                    crate::stash::withdraw(&mut stash, &mut loadout)
                }
                _ => {}
            }
        }
    }
}

fn augment_cards(
    mut commands: Commands,
    state: Res<State<GameState>>,
    build: Res<crate::augments::RunBuild>,
    extraction: Res<crate::extraction::Extraction>,
    icons: Option<Res<crate::hud::Icons>>,
    old: Query<(Entity, &AugmentCard)>,
) {
    let Some(icons) = icons else { return };
    let visible = *state.get() == GameState::Playing && extraction.active.is_none();
    if !visible || build.choices.is_empty() {
        for (entity, _) in &old {
            commands.entity(entity).despawn();
        }
        return;
    }
    if old.iter().count() == build.choices.len()
        && old.iter().all(|(_, card)| build.choices.contains(&card.0))
        && !state.is_changed()
    {
        return;
    }
    for (entity, _) in &old {
        commands.entity(entity).despawn();
    }
    for (slot, &index) in build.choices.iter().enumerate() {
        let item = [
            crate::items::ItemId::Ammo,
            crate::items::ItemId::Smg,
            crate::items::ItemId::Shells,
            crate::items::ItemId::Scout,
            crate::items::ItemId::Shield,
            crate::items::ItemId::Medkit,
        ][index];
        commands
            .spawn((
                AugmentCard(index),
                Button,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(20.0 + slot as f32 * 20.0),
                    top: Val::Percent(25.0),
                    width: Val::Percent(19.0),
                    padding: UiRect::all(Val::Px(12.0)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(8.0),
                    ..default()
                },
                GlobalZIndex(25),
                BackgroundColor(Color::srgb(0.12, 0.19, 0.18)),
            ))
            .with_children(|p| {
                p.spawn((
                    ImageNode::new(icons.item(item)),
                    Node {
                        width: Val::Px(48.0),
                        height: Val::Px(48.0),
                        ..default()
                    },
                ));
                p.spawn((
                    Text::new(format!(
                        "[{}] {}\nRank {} → {}",
                        slot + 4,
                        crate::augments::NAMES[index],
                        build.ranks[index],
                        build.ranks[index] + 1
                    )),
                    TextFont::from_font_size(16.0),
                ));
            });
    }
}

fn augment_click(
    mut build: ResMut<crate::augments::RunBuild>,
    state: Res<State<GameState>>,
    buttons: Query<(&Interaction, &AugmentCard), Changed<Interaction>>,
) {
    if *state.get() != GameState::Playing {
        return;
    }
    for (interaction, card) in &buttons {
        if *interaction == Interaction::Pressed && build.choices.contains(&card.0) {
            build.choose(card.0);
            break;
        }
    }
}

fn extraction_meter(
    mut commands: Commands,
    state: Res<State<GameState>>,
    extraction: Res<crate::extraction::Extraction>,
    mut bars: Query<Entity, With<ExtractionMeter>>,
    mut fills: Query<(&mut Node, &mut BackgroundColor), With<ExtractionFill>>,
    mut labels: Query<&mut Text, With<ExtractionLabel>>,
) {
    let active = extraction
        .active
        .filter(|_| *state.get() == GameState::Playing);
    let Some(index) = active else {
        for entity in &bars {
            commands.entity(entity).despawn();
        }
        return;
    };
    let duration = if index == 1 { 15.0 } else { 5.0 };
    let width = (1.0 - extraction.remaining / duration).clamp(0.0, 1.0) * 40.0;
    if bars.is_empty() {
        commands
            .spawn((
                ExtractionMeter,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(30.0),
                    top: Val::Percent(58.0),
                    width: Val::Percent(40.0),
                    padding: UiRect::all(Val::Px(8.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(4.0),
                    ..default()
                },
                GlobalZIndex(15),
                BackgroundColor(Color::srgba(0.05, 0.08, 0.09, 0.88)),
            ))
            .with_children(|root| {
                root.spawn((
                    ExtractionLabel,
                    Text::new(""),
                    TextFont::from_font_size(14.0),
                ));
                root.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(8.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.20, 0.23, 0.23)),
                ))
                .with_children(|bar| {
                    bar.spawn((
                        ExtractionFill,
                        Node {
                            width: Val::Percent(0.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.35, 0.75, 0.49)),
                    ));
                });
            });
    }
    let title = if extraction.contested {
        "CONTESTED · CLEAR HOSTILES"
    } else {
        "HOLD EXTRACTION"
    };
    for mut text in &mut labels {
        text.0 = format!("{title}  ·  {:.1}s", extraction.remaining);
    }
    for (mut node, mut color) in &mut fills {
        node.width = Val::Percent(width / 40.0 * 100.0);
        color.0 = if extraction.contested {
            Color::srgb(0.85, 0.28, 0.23)
        } else {
            Color::srgb(0.35, 0.75, 0.49)
        };
    }
}

fn responsive_message(
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut messages: Query<&mut Node, With<Message>>,
) {
    let narrow = windows
        .iter()
        .next()
        .is_some_and(|window| window.width() < 700.0);
    for mut node in &mut messages {
        node.left = Val::Percent(4.0);
        node.top = Val::Percent(if narrow { 4.0 } else { 25.0 });
        node.width = Val::Percent(if narrow { 92.0 } else { 42.0 });
    }
}

fn responsive_extraction(
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut panels: Query<&mut Node, With<ExtractionMeter>>,
) {
    let narrow = windows
        .iter()
        .next()
        .is_some_and(|window| window.width() < 700.0);
    for mut panel in &mut panels {
        panel.left = Val::Percent(if narrow { 6.0 } else { 30.0 });
        panel.width = Val::Percent(if narrow { 88.0 } else { 40.0 });
    }
}

fn recovered_loot(
    mut commands: Commands,
    state: Res<State<GameState>>,
    stats: Res<crate::expedition::Expedition>,
    icons: Option<Res<crate::hud::Icons>>,
    old: Query<Entity, With<RecoveredLoot>>,
) {
    if !state.is_changed() {
        return;
    }
    for entity in &old {
        commands.entity(entity).despawn();
    }
    let Some(icons) = icons else { return };
    if *state.get() != GameState::Victory {
        return;
    }
    commands
        .spawn((
            RecoveredLoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(15.0),
                right: Val::Percent(15.0),
                top: Val::Percent(12.0),
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(4.0),
                row_gap: Val::Px(4.0),
                ..default()
            },
            GlobalZIndex(15),
        ))
        .with_children(|root| {
            for stack in &stats.recovered_items {
                root.spawn((
                    Node {
                        width: Val::Px(48.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.12, 0.19, 0.18)),
                ))
                .with_children(|slot| {
                    slot.spawn((
                        ImageNode::new(icons.item(stack.item)),
                        Node {
                            width: Val::Px(40.0),
                            height: Val::Px(40.0),
                            ..default()
                        },
                    ));
                    slot.spawn((
                        Text::new(stack.count.to_string()),
                        TextFont::from_font_size(12.0),
                    ));
                });
            }
        });
}
