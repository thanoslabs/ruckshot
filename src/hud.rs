use bevy::prelude::*;

use crate::{
    GameState,
    augments::RunBuild,
    combat::{Defense, Health},
    controls::Player,
    equipment::Loadout,
    items::ItemId,
    weapons::Arsenal,
};

pub struct HudPlugin;

type ResponsivePanels<'w, 's> =
    Query<'w, 's, &'static mut Node, (With<HudPanel>, Without<HudBottomRow>, Without<HudHotbar>)>;
type ResponsiveHotbars<'w, 's> =
    Query<'w, 's, &'static mut Node, (With<HudHotbar>, Without<HudBottomRow>, Without<HudPanel>)>;
type HotbarImages<'w, 's> = Query<
    'w,
    's,
    (&'static HotbarIcon, &'static mut ImageNode),
    (With<HotbarIcon>, Without<WeaponIcon>),
>;

#[derive(Component)]
struct HudRoot;

#[derive(Component)]
struct HudBottomRow;

#[derive(Component)]
struct HudPanel;

#[derive(Component)]
struct HudHotbar;

#[derive(Component, Clone, Copy)]
enum Meter {
    Health,
    Shield,
    Armor,
    Weight,
    Experience,
    Reload,
}

#[derive(Component, Clone, Copy)]
enum Counter {
    Ammo,
    Weight,
    Level,
    Region,
    Stamina,
    Health,
    Shield,
    Armor,
    Hotbar(usize),
}

#[derive(Component)]
struct WeaponIcon;

#[derive(Component)]
struct HotbarIcon(usize);

#[derive(Resource)]
pub(crate) struct Icons([Handle<Image>; 14]);

impl Icons {
    pub(crate) fn item(&self, item: ItemId) -> Handle<Image> {
        let index = match item {
            ItemId::Pistol => 3,
            ItemId::Smg => 4,
            ItemId::Shotgun => 5,
            ItemId::Medkit => 6,
            ItemId::Armor => 2,
            ItemId::Shield => 1,
            ItemId::Scout => 7,
            ItemId::Ammo => 8,
            ItemId::Shells => 9,
            ItemId::Scrap => 10,
            ItemId::Relic => 11,
            ItemId::Field => 12,
            ItemId::Hauler => 13,
        };
        self.0[index].clone()
    }
}

const MASKS: [[&str; 10]; 14] = [
    [
        "................",
        "................",
        "..###....###....",
        ".#####..#####...",
        ".############...",
        "..##########....",
        "...########.....",
        "....######......",
        ".....####.......",
        "......##........",
    ],
    [
        "................",
        "..############..",
        "..############..",
        "..############..",
        "..############..",
        "...##########...",
        "....########....",
        ".....######.....",
        "......####......",
        ".......##.......",
    ],
    [
        "................",
        "...###....###...",
        "..####....####..",
        ".##############.",
        "..############..",
        "...##########...",
        "...##########...",
        "...##########...",
        "...##########...",
        "................",
    ],
    [
        "................",
        "................",
        "..############..",
        "..############..",
        "..########......",
        ".....####.......",
        ".....####.......",
        ".....####.......",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        ".##############.",
        "..############..",
        "....########....",
        "....###..###....",
        "....###..###....",
        ".........###....",
        "................",
        "................",
    ],
    [
        "................",
        "................",
        ".##############.",
        ".##############.",
        "..#######.......",
        "..####..........",
        "..###...........",
        "................",
        "................",
        "................",
    ],
    [
        "................",
        ".....######.....",
        ".....#....#.....",
        "..############..",
        "..############..",
        "..############..",
        "..############..",
        "..############..",
        "..############..",
        "................",
    ],
    [
        "................",
        ".....######.....",
        ".....#....#.....",
        "...##########...",
        "..############..",
        "..############..",
        "..############..",
        "..############..",
        "...##########...",
        "................",
    ],
    [
        "................",
        "...##..##..##...",
        "..####.##.####..",
        "..####.##.####..",
        "..####.##.####..",
        "..####.##.####..",
        "..####.##.####..",
        "..####.##.####..",
        "..####.##.####..",
        "................",
    ],
    [
        "................",
        "..####..####....",
        "..####..####....",
        "..####..####....",
        "..####..####....",
        "..####..####....",
        "..####..####....",
        "..####..####....",
        "..####..####....",
        "................",
    ],
    [
        "................",
        "..#####.........",
        "..##.##..#####..",
        "..#####..##.##..",
        ".....##..#####..",
        "...########.....",
        "...##...##......",
        "...#######......",
        "................",
        "................",
    ],
    [
        "................",
        ".......##.......",
        ".....######.....",
        "....########....",
        "...##########...",
        "...##########...",
        "....########....",
        ".....######.....",
        ".......##.......",
        "................",
    ],
    [
        ".....######.....",
        ".....#....#.....",
        "..############..",
        ".##############.",
        ".##############.",
        ".##############.",
        ".##############.",
        ".##############.",
        "..############..",
        "................",
    ],
    [
        "....########....",
        "....#......#....",
        ".##############.",
        "################",
        "################",
        "################",
        "################",
        "################",
        ".##############.",
        "................",
    ],
];

fn icon_data(index: usize) -> Vec<u8> {
    let colors = [
        [211, 99, 91],
        [111, 180, 211],
        [185, 169, 124],
        [173, 187, 188],
        [173, 187, 188],
        [173, 187, 188],
        [218, 216, 192],
        [179, 153, 105],
        [214, 180, 100],
        [192, 78, 60],
        [145, 155, 159],
        [95, 205, 192],
        [116, 143, 104],
        [139, 120, 95],
    ];
    let mut data = vec![0; 16 * 16 * 4];
    for (y, row) in MASKS[index].iter().enumerate() {
        for (x, pixel) in row.bytes().enumerate() {
            if pixel == b'#' {
                let offset = ((y + 3) * 16 + x) * 4;
                data[offset..offset + 3].copy_from_slice(&colors[index]);
                data[offset + 3] = 255;
            }
        }
    }
    if index == 6 {
        for y in 8..12 {
            for x in 5..11 {
                if (7..9).contains(&x) || (9..11).contains(&y) {
                    let offset = (y * 16 + x) * 4;
                    data[offset..offset + 4].copy_from_slice(&[191, 72, 66, 255]);
                }
            }
        }
    }
    data
}

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(Update, (update, responsive_layout));
    }
}

fn responsive_layout(
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut rows: Query<&mut Node, With<HudBottomRow>>,
    mut panels: ResponsivePanels,
    mut hotbars: ResponsiveHotbars,
) {
    let narrow = windows
        .iter()
        .next()
        .is_some_and(|window| window.width() < 700.0);
    for mut row in &mut rows {
        row.flex_direction = if narrow {
            FlexDirection::Column
        } else {
            FlexDirection::Row
        };
        row.align_items = if narrow {
            AlignItems::Stretch
        } else {
            AlignItems::End
        };
        row.justify_content = if narrow {
            JustifyContent::End
        } else {
            JustifyContent::SpaceBetween
        };
    }
    for mut panel in &mut panels {
        panel.width = Val::Percent(if narrow { 100.0 } else { 25.0 });
        panel.max_width = Val::Px(if narrow { 420.0 } else { 260.0 });
    }
    for mut hotbar in &mut hotbars {
        hotbar.width = Val::Percent(if narrow { 100.0 } else { 42.0 });
    }
}

fn panel() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        padding: UiRect::all(Val::Px(8.0)),
        row_gap: Val::Px(5.0),
        ..default()
    }
}

fn label(text: &str, size: f32) -> (Text, TextFont, TextColor) {
    (
        Text::new(text),
        TextFont::from_font_size(size),
        TextColor(Color::srgb(0.88, 0.90, 0.84)),
    )
}

fn icon(handle: Handle<Image>, size: f32) -> (ImageNode, Node) {
    (
        ImageNode::new(handle),
        Node {
            width: Val::Px(size),
            height: Val::Px(size),
            ..default()
        },
    )
}

fn bar(parent: &mut ChildSpawnerCommands, meter: Meter, color: Color, height: f32) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(height),
                ..default()
            },
            BackgroundColor(Color::srgb(0.20, 0.23, 0.23)),
        ))
        .with_children(|parent| {
            parent.spawn((
                meter,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(color),
            ));
        });
}

fn setup(mut commands: Commands, images: Option<ResMut<Assets<Image>>>) {
    let Some(mut images) = images else {
        return;
    };
    let icons = Icons(std::array::from_fn(|i| {
        images.add(crate::art::image(icon_data(i), false))
    }));
    let bg = BackgroundColor(Color::srgba(0.07, 0.10, 0.11, 0.88));
    commands
        .spawn((
            HudRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            Visibility::Hidden,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(12.0),
                    top: Val::Px(8.0),
                    width: Val::Px(128.0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Counter::Region,
                label("REGION 01", 13.0),
            ));
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(20.0),
                    left: Val::Px(12.0),
                    right: Val::Px(12.0),
                    column_gap: Val::Px(8.0),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::End,
                    ..default()
                },
                HudBottomRow,
            ))
            .with_children(|row| {
                row.spawn((
                    Node {
                        width: Val::Percent(25.0),
                        min_width: Val::Px(112.0),
                        ..panel()
                    },
                    HudPanel,
                    bg,
                ))
                .with_children(|p| {
                    p.spawn((Counter::Stamina, label("DODGE", 12.0)));
                    for (i, meter, color, height) in [
                        (0, Meter::Health, Color::srgb(0.81, 0.33, 0.30), 12.0),
                        (1, Meter::Shield, Color::srgb(0.39, 0.68, 0.85), 8.0),
                        (2, Meter::Armor, Color::srgb(0.72, 0.64, 0.44), 6.0),
                    ] {
                        p.spawn(Node {
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|line| {
                            line.spawn(icon(icons.0[i].clone(), 22.0));
                            line.spawn((
                                [Counter::Health, Counter::Shield, Counter::Armor][i],
                                label("", 12.0),
                            ));
                            line.spawn(Node {
                                flex_grow: 1.0,
                                ..default()
                            })
                            .with_children(|p| bar(p, meter, color, height));
                        });
                    }
                });
                row.spawn((
                    Node {
                        width: Val::Percent(42.0),
                        column_gap: Val::Px(4.0),
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    HudHotbar,
                ))
                .with_children(|p| {
                    for i in 0..4 {
                        p.spawn((
                            Node {
                                width: Val::Percent(24.0),
                                min_width: Val::Px(34.0),
                                height: Val::Px(48.0),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                flex_direction: FlexDirection::Column,
                                ..default()
                            },
                            bg,
                        ))
                        .with_children(|slot| {
                            slot.spawn(label(["4", "5", "6", "7"][i], 10.0));
                            slot.spawn((HotbarIcon(i), icon(icons.0[6].clone(), 24.0)));
                            slot.spawn((Counter::Hotbar(i), label("", 12.0)));
                        });
                    }
                });
                row.spawn((
                    Node {
                        width: Val::Percent(25.0),
                        min_width: Val::Px(112.0),
                        ..panel()
                    },
                    HudPanel,
                    bg,
                ))
                .with_children(|p| {
                    p.spawn(Node {
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|line| {
                        line.spawn((WeaponIcon, icon(icons.0[3].clone(), 40.0)));
                        line.spawn((Counter::Ammo, label("", 20.0)));
                    });
                    bar(p, Meter::Reload, Color::srgb(0.84, 0.69, 0.35), 4.0);
                    p.spawn(Node {
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|line| {
                        line.spawn(icon(icons.0[7].clone(), 22.0));
                        line.spawn((Counter::Weight, label("", 12.0)));
                    });
                    bar(p, Meter::Weight, Color::srgb(0.74, 0.64, 0.42), 5.0);
                });
            });
            root.spawn(Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(5.0),
                left: Val::Px(12.0),
                right: Val::Px(12.0),
                ..default()
            })
            .with_children(|p| {
                bar(p, Meter::Experience, Color::srgb(0.60, 0.72, 0.43), 6.0);
            });
            root.spawn(Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(2.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|p| {
                p.spawn((Counter::Level, label("", 12.0), bg));
            });
        });
    commands.insert_resource(icons);
}

type HudResources<'w> = (
    Res<'w, State<GameState>>,
    Res<'w, Arsenal>,
    Res<'w, Loadout>,
    Res<'w, RunBuild>,
    Res<'w, crate::arena::Round>,
    Option<Res<'w, Icons>>,
    Res<'w, crate::stash::Stash>,
);

fn update(
    (state, arsenal, loadout, build, round, icons, stash): HudResources,
    player: Query<(&Health, &Defense, &crate::controls::Dodge), With<Player>>,
    mut roots: Query<&mut Visibility, With<HudRoot>>,
    mut meters: Query<(&Meter, &mut Node, &mut BackgroundColor)>,
    mut counters: Query<(&Counter, &mut Text)>,
    mut weapons: Query<&mut ImageNode, (With<WeaponIcon>, Without<HotbarIcon>)>,
    mut hotbar_icons: HotbarImages,
) {
    for mut visibility in &mut roots {
        *visibility = if *state.get() == GameState::Playing {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    let Some((health, defense, dodge)) = player.iter().next() else {
        return;
    };
    let kg = loadout.grams() as f32 / 1000.0;
    let (w, h) = loadout.storage.dimensions();
    let used: usize = loadout
        .storage
        .entries()
        .iter()
        .map(|p| p.stack.item.cells(p.rotated).len())
        .sum();
    for (meter, mut node, mut color) in &mut meters {
        let fraction = match meter {
            Meter::Health => health.0 / 100.0,
            Meter::Shield => defense.shield / defense.shield_max.max(1.0),
            Meter::Armor => defense.integrity / 40.0,
            Meter::Weight => kg / 40.0,
            Meter::Experience => build.xp as f32 / build.threshold().max(1) as f32,
            Meter::Reload if arsenal.reload_total > 0.0 => {
                1.0 - arsenal.reload / arsenal.reload_total
            }
            Meter::Reload => 0.0,
        };
        let target = fraction.clamp(0.0, 1.0) * 100.0;
        node.width = Val::Percent(target);
        if matches!(meter, Meter::Weight) {
            color.0 = if kg <= 12.0 {
                Color::srgb(0.60, 0.72, 0.43)
            } else if loadout.movement_factor() < 0.75 {
                Color::srgb(0.81, 0.33, 0.30)
            } else {
                Color::srgb(0.74, 0.64, 0.42)
            };
        }
    }
    for (counter, mut text) in &mut counters {
        let value = match counter {
            Counter::Ammo if arsenal.reload > 0.0 => "RELOAD".to_owned(),
            Counter::Ammo => format!(
                "{} / {}",
                arsenal.magazines[arsenal.selected],
                loadout.storage.count(
                    crate::weapons::item_index(loadout.weapons[arsenal.selected])
                        .map(crate::weapons::ammo_type)
                        .unwrap_or(crate::items::ItemId::Ammo),
                )
            ),
            Counter::Weight => format!("{kg:.1} kg  {used}/{}", usize::from(w) * usize::from(h)),
            Counter::Hotbar(slot) => stash.hotbar[*slot].map_or_else(
                || "–".to_owned(),
                |item| loadout.storage.count(item).to_string(),
            ),
            Counter::Level => format!(" LV {} ", build.level + 1),
            Counter::Stamina => format!(
                "DODGE {}{}",
                "■".repeat(usize::from(dodge.charges)),
                "□".repeat(usize::from(dodge.capacity.saturating_sub(dodge.charges)))
            ),
            Counter::Health => format!("{:.0}", health.0),
            Counter::Shield => format!("{:.0}", defense.shield),
            Counter::Armor => format!("{:.0}", defense.integrity),
            Counter::Region => format!("REGION {:02}", round.depth + 1),
        };
        if text.0 != value {
            text.0 = value;
        }
    }
    if let Some(icons) = icons {
        for mut image in &mut weapons {
            image.image = icons.item(loadout.weapons[arsenal.selected]);
        }
        for (slot, mut image) in &mut hotbar_icons {
            image.image =
                stash.hotbar[slot.0].map_or_else(|| icons.0[6].clone(), |item| icons.item(item));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_have_valid_rgba_dimensions() {
        for i in 0..MASKS.len() {
            assert_eq!(icon_data(i).len(), 16 * 16 * 4);
        }
    }
}
