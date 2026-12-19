use crate::ui::*;
use bevy::prelude::*;

use crate::{
    GameState,
    combat::{Defense, Health},
    controls::Player,
    equipment::Loadout,
    items::ItemId,
    weapons::Arsenal,
};

pub struct HudPlugin;

type HotbarImages<'w, 's> = Query<
    'w,
    's,
    (&'static HotbarIcon, &'static mut ImageNode),
    (With<HotbarIcon>, Without<WeaponIcon>),
>;

#[derive(Component)]
struct HudRoot;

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
    Reserve,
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
    let colors: [[u8; 3]; 14] = [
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
    // Use broad edge shadows so the icons remain legible at 1x.
    for y in 1..15 {
        for x in 0..16 {
            let offset = (y * 16 + x) * 4;
            if data[offset + 3] == 0 {
                continue;
            }
            let top = data[offset + 3 - 64] == 0;
            let bottom = data[offset + 3 + 64] == 0;
            let color = if matches!(index, 8 | 9) && y >= 10 {
                [255, 202, 72]
            } else if matches!(index, 7 | 12 | 13) && y == 9 {
                [74, 54, 53]
            } else if matches!(index, 7 | 12 | 13) && (7..9).contains(&x) && (8..11).contains(&y) {
                [255, 218, 115]
            } else if top {
                colors[index].map(|v| v.saturating_add(44))
            } else if bottom {
                colors[index].map(|v| v.saturating_sub(54))
            } else {
                continue;
            };
            data[offset..offset + 3].copy_from_slice(&color);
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
        app.add_systems(Startup, setup.after(crate::setup))
            .add_systems(Update, update);
    }
}

fn bar(p: &mut ChildSpawnerCommands, meter: Meter, node: Node, color: Color) {
    p.spawn((node, BackgroundColor(INK)))
        .with_children(|track| {
            track.spawn((
                meter,
                Node {
                    height: Val::Percent(100.),
                    ..default()
                },
                BackgroundColor(color),
            ));
        });
}
fn setup(
    mut commands: Commands,
    images: Option<ResMut<Assets<Image>>>,
    art: Option<Res<crate::art::PixelArt>>,
) {
    let (Some(mut images), Some(art)) = (images, art) else {
        return;
    };
    let icons = Icons(std::array::from_fn(|i| match i {
        3..=5 => art.guns[i - 3].clone(),
        _ => images.add(crate::art::image(icon_data(i), false)),
    }));
    commands
        .spawn((
            HudRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                ..default()
            },
            Visibility::Hidden,
        ))
        .with_children(|root| {
            root.spawn((rect(16., 14., 116., 152.), BackgroundColor(PANEL)))
                .with_children(|p| {
                    p.spawn((
                        Counter::Region,
                        rect(12., 5., 100., 20.),
                        label("REGION 01", 16., CREAM),
                    ));
                    write(p, 12., 128., "[M] Map", 15., MUTED);
                });
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(18.),
                right: Val::Px(18.),
                bottom: Val::Px(18.),
                align_items: AlignItems::End,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            })
            .with_children(|row| {
                row.spawn(panel(226., 120.)).with_children(|p| {
                    p.spawn((
                        Counter::Stamina,
                        rect(10., 5., 200., 20.),
                        label("", 16., MINT),
                    ));
                    for (i, (counter, meter, c)) in [
                        (Counter::Health, Meter::Health, RED),
                        (
                            Counter::Shield,
                            Meter::Shield,
                            Color::srgb_u8(113, 196, 248),
                        ),
                        (Counter::Armor, Meter::Armor, GOLD),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let y = 26. + i as f32 * 27.;
                        p.spawn((rect(8., y, 26., 26.), ImageNode::new(icons.0[i].clone())));
                        p.spawn((counter, rect(40., y + 3., 38., 20.), label("", 17., CREAM)));
                        bar(p, meter, rect(80., y + 8., 126., 10.), c);
                    }
                });
                row.spawn(panel(280., 104.)).with_children(|p| {
                    p.spawn((
                        Counter::Level,
                        rect(8., 4., 70., 20.),
                        label("", 15., CREAM),
                    ));
                    bar(p, Meter::Experience, rect(78., 10., 184., 6.), MINT);
                    for i in 0..4 {
                        p.spawn((
                            rect(8. + i as f32 * 65., 30., 60., 60.),
                            BackgroundColor(SLOT),
                        ))
                        .with_children(|slot| {
                            slot.spawn((
                                HotbarIcon(i),
                                rect(13., 12., 34., 34.),
                                ImageNode::new(icons.0[6].clone()),
                            ));
                            write(slot, 4., 2., (i + 4).to_string(), 15., MUTED);
                            slot.spawn((
                                Counter::Hotbar(i),
                                rect(34., 40., 26., 19.),
                                label("", 16., CREAM),
                            ));
                        });
                    }
                });
                row.spawn(panel(226., 102.)).with_children(|p| {
                    p.spawn((
                        WeaponIcon,
                        rect(10., 0., 52., 52.),
                        ImageNode::new(icons.0[3].clone()),
                    ));
                    p.spawn((
                        Counter::Ammo,
                        rect(73., 6., 135., 36.),
                        label("", 30., CREAM),
                    ));
                    p.spawn((
                        Counter::Reserve,
                        rect(130., 15., 86., 25.),
                        label("", 18., MUTED),
                    ));
                    bar(p, Meter::Reload, rect(10., 48., 196., 4.), GOLD);
                    p.spawn((
                        Counter::Weight,
                        rect(10., 58., 204., 24.),
                        label("", 16., CREAM),
                    ));
                    bar(p, Meter::Weight, rect(10., 82., 196., 5.), GOLD);
                });
            });
        });
    commands.insert_resource(icons);
}
type HudResources<'w> = (
    Res<'w, State<GameState>>,
    Res<'w, Arsenal>,
    Res<'w, Loadout>,
    Res<'w, crate::minimap::Discovery>,
    Res<'w, crate::arena::Round>,
    Option<Res<'w, Icons>>,
    Res<'w, crate::stash::Stash>,
);

fn update(
    (state, arsenal, loadout, map, round, icons, stash): HudResources,
    player: Query<(&Health, &Defense, &crate::controls::Dodge), With<Player>>,
    (mut roots, overlays): (Query<&mut Visibility, With<HudRoot>>, OverlayState),
    mut meters: Query<(&Meter, &mut Node, &mut BackgroundColor)>,
    mut counters: Query<(&Counter, &mut Text)>,
    mut weapons: Query<&mut ImageNode, (With<WeaponIcon>, Without<HotbarIcon>)>,
    mut hotbar_icons: HotbarImages,
) {
    let build = &overlays.build;
    for mut visibility in &mut roots {
        *visibility = if *state.get() == GameState::Playing
            && !overlays.inventory.open
            && !overlays.picking()
            && !map.expanded
        {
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
            Counter::Ammo => arsenal.magazines[arsenal.selected].to_string(),
            Counter::Reserve if arsenal.reload > 0. => String::new(),
            Counter::Reserve => format!(
                "/ {}",
                loadout.storage.count(
                    crate::weapons::item_index(loadout.weapons[arsenal.selected])
                        .map(crate::weapons::ammo_type)
                        .unwrap_or(crate::items::ItemId::Ammo),
                )
            ),
            Counter::Weight => {
                format!("[Tab] {kg:.1}kg {used}/{}", usize::from(w) * usize::from(h))
            }
            Counter::Hotbar(slot) => stash.hotbar[*slot]
                .map_or_else(String::new, |item| loadout.storage.count(item).to_string()),
            Counter::Level => format!(" LV {} ", build.level + 1),
            Counter::Stamina => format!(
                "DODGE {}{}",
                "◆".repeat(usize::from(dodge.charges)),
                "◇".repeat(usize::from(dodge.capacity.saturating_sub(dodge.charges)))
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
            if let Some(item) = stash.hotbar[slot.0] {
                image.image = icons.item(item);
                image.color = Color::WHITE;
            } else {
                image.color = Color::NONE;
            }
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
