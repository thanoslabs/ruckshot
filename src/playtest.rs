use crate::{hud::Icons, items::ItemId, ui::*};
use bevy::prelude::*;

use crate::{GameState, combat::HitResolved};

pub struct PlaytestPlugin;

#[derive(Component)]
struct Message;

#[derive(Component)]
pub(crate) struct MenuAction(pub KeyCode);

#[derive(Component)]
struct AugmentCard(usize);

#[derive(Component)]
struct ExtractionMeter;

#[derive(Component)]
struct ExtractionFill;

#[derive(Component)]
struct ExtractionLabel;

#[derive(Component)]
struct Picker(Vec<(usize, u8)>);

#[derive(Component)]
struct DamageNumber(f32);

impl Plugin for PlaytestPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                dialogs,
                feedback,
                animate_numbers,
                menu_click,
                augment_cards,
                augment_click,
                extraction_meter,
            ),
        );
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
    bars: Query<Entity, With<ExtractionMeter>>,
    mut fills: Query<(&mut Node, &mut BackgroundColor), With<ExtractionFill>>,
    mut labels: Query<&mut Text, With<ExtractionLabel>>,
) {
    let active = extraction
        .active
        .or(extraction.locked.then_some(2))
        .filter(|_| *state.get() == GameState::Playing);
    let Some(index) = active else {
        for entity in &bars {
            commands.entity(entity).despawn();
        }
        return;
    };
    let duration = if index == 1 { 15.0 } else { 5.0 };
    let width = if extraction.locked {
        0.
    } else {
        (1. - extraction.remaining / duration).clamp(0., 1.) * 100.
    };
    if bars.is_empty() {
        commands
            .spawn((
                ExtractionMeter,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(30.0),
                    top: Val::Px(22.),
                    width: Val::Percent(40.0),
                    padding: UiRect::all(Val::Px(8.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(4.0),
                    ..default()
                },
                GlobalZIndex(6),
                BackgroundColor(PANEL),
            ))
            .with_children(|root| {
                root.spawn((
                    ExtractionLabel,
                    Text::new(""),
                    TextFont::from_font_size(16.0),
                    TextColor(CREAM),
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
    for mut text in &mut labels {
        text.0 = if extraction.locked {
            "LOCKED / Eliminate all enemies".to_owned()
        } else if extraction.contested {
            format!(
                "EXTRACTION PAUSED   {:.1}s\nClear nearby enemies to resume",
                extraction.remaining
            )
        } else {
            format!(
                "{} EXTRACTION   {:.1}s",
                ["STANDARD", "CONTESTED", "CONDITIONAL"][index],
                extraction.remaining
            )
        };
    }
    for (mut node, mut color) in &mut fills {
        node.width = Val::Percent(width);
        color.0 = if extraction.contested {
            Color::srgb(0.85, 0.28, 0.23)
        } else {
            Color::srgb(0.35, 0.75, 0.49)
        };
    }
}

fn dialogs(
    mut commands: Commands,
    state: Res<State<GameState>>,
    stats: Res<crate::expedition::Expedition>,
    old: Query<Entity, With<Message>>,
    icons: Option<Res<Icons>>,
) {
    if !state.is_changed() {
        return;
    }
    for e in &old {
        commands.entity(e).despawn();
    }
    let Some(icons) = icons else { return };
    let paused = *state.get() == GameState::Paused;
    let won = *state.get() == GameState::Victory;
    if !paused && !won && *state.get() != GameState::Defeat {
        return;
    }
    commands.spawn((Message, modal(40))).with_children(|root| {
        if paused {
            root.spawn(panel(506., 370.)).with_children(|p| {
                write(p, 28., 20., "Paused", 32., CREAM);
                write(p, 28., 78., "FIELD CONTROLS", 16., GOLD);
                write(p, 28., 108., "[E] Loot    [H] Heal    [F] Gate", 19., CREAM);
                write(p, 28., 142., "[M] Map    [Tab] Inventory", 19., CREAM);
                write(p, 28., 196., "DISPLAY", 16., GOLD);
                write(p, 28., 226., "[-] [=] Zoom     [0] Reset zoom", 18., CREAM);
                write(p, 28., 258., "[ ]  UI scale", 18., CREAM);
                p.spawn(button(
                    MenuAction(KeyCode::Escape),
                    rect(274., 298., 198., 44.),
                    true,
                ))
                .with_child(label("[ESC] Resume", 20., INK));
            });
            return;
        }
        root.spawn(panel(752., 446.)).with_children(|p| {
            write(p, 26., 20., "RUN REPORT", 16., MUTED);
            write(
                p,
                26.,
                48.,
                if won { "Extracted" } else { "Expedition lost" },
                32.,
                if won { MINT } else { RED },
            );
            let time = stats.seconds as u32;
            write(
                p,
                26.,
                96.,
                format!(
                    "{:02}m {:02}s    Kills {}    Bosses {}    Regions {}",
                    time / 60,
                    time % 60,
                    stats.kills,
                    stats.bosses,
                    stats.regions
                ),
                18.,
                CREAM,
            );
            let items = if won {
                &stats.recovered_items
            } else {
                &stats.lost_items
            };
            let total: u32 = items.iter().map(|s| s.count).sum();
            write(
                p,
                26.,
                136.,
                format!("{}   {total} units", if won { "BANKED" } else { "LOST" }),
                17.,
                GOLD,
            );
            for (i, stack) in items.iter().enumerate() {
                let x = 26. + (i % 6) as f32 * 116.;
                let y = 166. + (i / 6) as f32 * 34.;
                p.spawn((rect(x, y, 110., 31.), BackgroundColor(SLOT)));
                p.spawn((
                    rect(x + 4., y, 31., 31.),
                    ImageNode::new(icons.item(stack.item)),
                ));
                write(p, x + 36., y + 6., format!("x{}", stack.count), 17., CREAM);
            }
            p.spawn(button(
                MenuAction(KeyCode::Enter),
                rect(420., 380., 292., 42.),
                true,
            ))
            .with_child(label("[ENTER] Return to stash", 18., INK));
        });
    });
}

fn augment_cards(
    mut commands: Commands,
    state: Res<State<GameState>>,
    overlays: OverlayState,
    icons: Option<Res<Icons>>,
    old: Query<(Entity, &Picker)>,
) {
    let Some(icons) = icons else { return };
    let build = &overlays.build;
    let visible = *state.get() == GameState::Playing && overlays.picking();
    for (e, previous) in &old {
        if visible
            && previous
                .0
                .iter()
                .copied()
                .eq(build.choices.iter().map(|&i| (i, build.ranks[i])))
        {
            return;
        }
        commands.entity(e).despawn();
    }
    if !visible {
        return;
    }
    let picker = Picker(build.choices.iter().map(|&i| (i, build.ranks[i])).collect());
    commands.spawn((picker, modal(26))).with_children(|root| {
        root.spawn(panel(832., 304.)).with_children(|p| {
            write(p, 24., 20., "LEVEL UP", 16., GOLD);
            write(p, 24., 44., "Choose an upgrade", 28., CREAM);
            for (slot, &index) in build.choices.iter().enumerate() {
                let item = [
                    ItemId::Ammo,
                    ItemId::Smg,
                    ItemId::Shells,
                    ItemId::Scout,
                    ItemId::Shield,
                    ItemId::Medkit,
                ][index];
                let (name, effect) = crate::augments::DESCRIPTIONS[index];
                p.spawn(button(
                    AugmentCard(index),
                    rect(22. + slot as f32 * 262., 92., 254., 146.),
                    false,
                ))
                .with_children(|c| {
                    c.spawn((rect(10., 6., 40., 40.), ImageNode::new(icons.item(item))));
                    write(c, 56., 16., format!("[{}] {name}", slot + 4), 18., CREAM);
                    write(
                        c,
                        14.,
                        56.,
                        format!("+{}", effect.replace(", ", ",\n")),
                        17.,
                        MINT,
                    );
                    write(
                        c,
                        14.,
                        110.,
                        format!("Rank {} → {}", build.ranks[index], build.ranks[index] + 1),
                        16.,
                        MUTED,
                    );
                });
            }
            write(p, 24., 256., "Click a card or press its number", 16., CREAM);
        });
    });
}
