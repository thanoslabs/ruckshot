use crate::ui::*;
use bevy::prelude::*;

use crate::{
    GameState,
    equipment::{EquipmentSlot, Loadout},
};

#[derive(Resource, Default)]
pub struct InventoryView {
    pub open: bool,
    selected: Option<usize>,
    rotated: bool,
    dragging: bool,
    hover: Option<(u8, u8)>,
    cursor: Option<Vec2>,
}

#[derive(Component)]
struct InventoryVisual;

pub struct InventoryPlugin;

impl Plugin for InventoryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InventoryView>().add_systems(
            Update,
            (interact.run_if(in_state(GameState::Playing)), draw).chain(),
        );
    }
}

const CELL: f32 = 48.0;
const LEFT: f32 = -172.;
const TOP: f32 = -146.;
const GEAR_X: f32 = -395.;

fn interact(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    windows: Query<&Window>,
    scale: Res<bevy::ui::UiScale>,
    mut view: ResMut<InventoryView>,
    mut loadout: ResMut<Loadout>,
    mut stash: ResMut<crate::stash::Stash>,
) {
    if keys.just_pressed(KeyCode::Tab) {
        view.hover = None;
        view.cursor = None;
        view.open = !view.open;
        view.selected = None;
        view.dragging = false;
    }
    if !view.open {
        return;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        view.rotated = !view.rotated;
    }
    let Some(mouse) = mouse else {
        return;
    };
    let Some(cursor) = windows.iter().next().and_then(Window::cursor_position) else {
        return;
    };
    let Some(window) = windows.iter().next() else {
        return;
    };
    let point = (cursor - Vec2::new(window.width(), window.height()) / 2.0) / scale.0;
    if view.dragging {
        view.cursor = Some(point);
    }
    if view.dragging
        && mouse.just_released(MouseButton::Left)
        && let (Some(index), Some(slot)) = (view.selected, equipment_slot_at(point))
        && loadout.equip_from_storage(index, slot)
    {
        view.selected = None;
        view.dragging = false;
        return;
    }
    let x = ((point.x - LEFT) / CELL).floor();
    let y = ((point.y - TOP) / CELL).floor();
    let (w, h) = loadout.storage.dimensions();
    if x < 0.0 || y < 0.0 || x >= f32::from(w) || y >= f32::from(h) {
        if view.hover.is_some() {
            view.hover = None;
        }
        if mouse.just_released(MouseButton::Left) {
            view.selected = None;
            view.dragging = false;
        }
        return;
    }
    let (x, y) = (x as u8, y as u8);
    if view.hover != Some((x, y)) {
        view.hover = Some((x, y));
    }
    if keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight) {
        let slot = [
            KeyCode::Digit1,
            KeyCode::Digit2,
            KeyCode::Digit3,
            KeyCode::Digit4,
        ]
        .into_iter()
        .position(|key| keys.just_pressed(key));
        if let Some(slot) = slot
            && let Some((x, y)) = view.hover
            && let Some(entry) = loadout.storage.entries().iter().find(|p| {
                p.stack
                    .item
                    .cells(p.rotated)
                    .iter()
                    .any(|(dx, dy)| p.x + dx == x && p.y + dy == y)
            })
        {
            crate::stash::assign_hotbar(&mut stash, slot, Some(entry.stack.item));
        }
    }
    if view.dragging {
        if mouse.just_released(MouseButton::Left) {
            if let Some(index) = view.selected {
                loadout.storage.relocate(index, x, y, view.rotated);
            }
            view.selected = None;
            view.dragging = false;
        }
        return;
    }
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    for (index, p) in loadout.storage.entries().iter().enumerate() {
        if p.stack
            .item
            .cells(p.rotated)
            .iter()
            .any(|(dx, dy)| p.x + dx == x && p.y + dy == y)
        {
            if keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight) {
                loadout.swap_pack(index);
                break;
            }
            view.cursor = Some(point);
            view.selected = Some(index);
            view.dragging = true;
            view.rotated = p.rotated;
            break;
        }
    }
}

fn draw(
    mut commands: Commands,
    (view, stash): (Res<InventoryView>, Res<crate::stash::Stash>),
    loadout: Res<Loadout>,
    old: Query<Entity, With<InventoryVisual>>,
    state: Res<State<GameState>>,
    icons: Option<Res<crate::hud::Icons>>,
    art: Option<Res<crate::art::PixelArt>>,
) {
    if !view.is_changed() && !stash.is_changed() && !loadout.is_changed() && !state.is_changed() {
        return;
    }
    for entity in &old {
        commands.entity(entity).despawn();
    }
    if !view.open || *state.get() != GameState::Playing {
        return;
    }
    let Some(icons) = icons else { return };
    let (w, h) = loadout.storage.dimensions();
    let focused = view.selected.or_else(|| {
        let (x, y) = view.hover?;
        loadout.storage.entries().iter().position(|p| {
            p.stack
                .item
                .cells(p.rotated)
                .iter()
                .any(|(dx, dy)| p.x + dx == x && p.y + dy == y)
        })
    });
    commands
        .spawn((InventoryVisual, modal(20)))
        .with_children(|layer| {
            layer.spawn(panel(850., 458.));
            layer
                .spawn(Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(50.),
                    top: Val::Percent(50.),
                    width: Val::Px(0.),
                    height: Val::Px(0.),
                    ..default()
                })
                .with_children(|root| {
                    write(
                        root,
                        GEAR_X,
                        -205.,
                        loadout.pack.definition().name,
                        30.,
                        CREAM,
                    );
                    let used: usize = loadout
                        .storage
                        .entries()
                        .iter()
                        .map(|p| p.stack.item.cells(p.rotated).len())
                        .sum();
                    write(
                        root,
                        150.,
                        -200.,
                        format!(
                            "{:.1} kg    {used}/{} cells",
                            loadout.grams() as f32 / 1000.,
                            w * h
                        ),
                        18.,
                        GOLD,
                    );
                    write(root, GEAR_X, -22., "EQUIPPED", 16., MUTED);
                    write(
                        root,
                        GEAR_X,
                        175.,
                        "[R] Rotate    Shift + click pack to swap   Ctrl + 1-4 Medkit",
                        16.,
                        CREAM,
                    );
                    write(root, 268., 175., "[Tab] Close", 17., GOLD);
                    write(root, 146., TOP, "ITEM DETAILS", 16., MUTED);
                    write(
                        root,
                        146.,
                        60.,
                        format!(
                            "{:.1}% slower movement",
                            (1. - loadout.movement_factor()) * 100.
                        ),
                        17.,
                        GOLD,
                    );
                    write(root, 146., 90., "Weight above 12 kg", 16., MUTED);
                    if focused.is_none() {
                        write(root, 146., TOP + 42., "Hover over an item", 17., CREAM);
                    }
                    if let Some(art) = &art {
                        root.spawn((
                            rect(GEAR_X, TOP, 96., 96.),
                            ImageNode::new(art.player[0].clone()),
                        ));
                        write(root, GEAR_X + 100., TOP + 36., "Civvie", 19., CREAM);
                    }
                    for (i, item) in [loadout.pack, loadout.armor, loadout.shield]
                        .into_iter()
                        .chain(loadout.weapons)
                        .enumerate()
                    {
                        let x = GEAR_X + (i % 3) as f32 * 56.0;
                        let y = TOP + 154.0 + (i / 3) as f32 * 56.0;
                        root.spawn((
                            rect(x, y, 50.0, 50.0),
                            BackgroundColor(SLOT),
                            ImageNode::new(icons.item(item)),
                        ));
                    }
                    for y in 0..h {
                        for x in 0..w {
                            root.spawn((
                                rect(
                                    LEFT + f32::from(x) * CELL,
                                    TOP + f32::from(y) * CELL,
                                    CELL - 2.0,
                                    CELL - 2.0,
                                ),
                                BackgroundColor(SLOT),
                            ));
                        }
                    }
                    for (index, p) in loadout.storage.entries().iter().enumerate() {
                        let d = p.stack.item.definition();
                        let (width, height) = if p.rotated {
                            (d.height, d.width)
                        } else {
                            (d.width, d.height)
                        };
                        let x = LEFT + f32::from(p.x) * CELL;
                        let y = TOP + f32::from(p.y) * CELL;
                        let color = if focused == Some(index) {
                            GOLD
                        } else {
                            Color::srgb_u8(84, 77, 99)
                        };
                        root.spawn((
                            rect(
                                x,
                                y,
                                f32::from(width) * CELL - 3.0,
                                f32::from(height) * CELL - 3.0,
                            ),
                            BackgroundColor(color),
                        ));
                        if view.selected != Some(index) || !view.dragging {
                            root.spawn((
                                rect(
                                    x + (f32::from(width) - 1.0) * CELL / 2.0 + 6.,
                                    y + (f32::from(height) - 1.0) * CELL / 2.0,
                                    32.,
                                    32.,
                                ),
                                ImageNode::new(icons.item(p.stack.item)),
                            ));
                        }
                        write(
                            root,
                            x + 4.,
                            y + 28.,
                            p.stack.count.to_string(),
                            14.,
                            if focused == Some(index) { INK } else { CREAM },
                        );
                        if focused == Some(index) {
                            write(root, 146., TOP + 34., d.name, 22., CREAM);
                            write(
                                root,
                                146.,
                                TOP + 73.,
                                format!("{} g each   {} x {}", d.grams, width, height),
                                16.,
                                CREAM,
                            );
                            write(
                                root,
                                146.,
                                TOP + 101.,
                                format!("Stack  {} / {}", p.stack.count, d.stack),
                                16.,
                                CREAM,
                            );
                            if p.stack.item == crate::items::ItemId::Medkit {
                                let keys = stash
                                    .hotbar
                                    .iter()
                                    .enumerate()
                                    .filter(|(_, id)| **id == Some(p.stack.item))
                                    .map(|(i, _)| (i + 4).to_string())
                                    .collect::<Vec<_>>();
                                let text = if keys.is_empty() {
                                    "Unassigned".to_owned()
                                } else {
                                    format!("Use [{}]", keys.join("] ["))
                                };
                                write(root, 146., TOP + 136., text, 16., MINT);
                            }
                        }
                    }
                    if let (Some(index), Some((x, y))) = (view.selected, view.hover)
                        && let Some(entry) = loadout.storage.entries().get(index)
                    {
                        let mut candidate = entry.clone();
                        candidate.x = x;
                        candidate.y = y;
                        candidate.rotated = view.rotated;
                        let color = if loadout.storage.fits(&candidate, Some(index)) {
                            Color::srgba(0.3, 0.9, 0.5, 0.6)
                        } else {
                            write(root, 146., 22., "X  Blocked", 17., RED);
                            Color::srgba(0.95, 0.25, 0.25, 0.6)
                        };
                        for (dx, dy) in candidate.stack.item.cells(candidate.rotated) {
                            if x + dx >= w || y + dy >= h {
                                continue;
                            }
                            root.spawn((
                                rect(
                                    LEFT + (f32::from(x) + f32::from(dx)) * CELL,
                                    TOP + (f32::from(y) + f32::from(dy)) * CELL,
                                    CELL - 3.0,
                                    CELL - 3.0,
                                ),
                                BackgroundColor(color),
                            ));
                        }
                    }
                    if view.dragging
                        && let (Some(index), Some(cursor)) = (view.selected, view.cursor)
                        && let Some(entry) = loadout.storage.entries().get(index)
                    {
                        root.spawn((
                            rect(cursor.x - CELL / 2.0, cursor.y - CELL / 2.0, CELL, CELL),
                            ImageNode::new(icons.item(entry.stack.item)),
                        ));
                    }
                });
        });
}

fn equipment_slot_at(point: Vec2) -> Option<EquipmentSlot> {
    [
        EquipmentSlot::Pack,
        EquipmentSlot::Armor,
        EquipmentSlot::Shield,
        EquipmentSlot::Weapon(0),
        EquipmentSlot::Weapon(1),
        EquipmentSlot::Weapon(2),
    ]
    .into_iter()
    .enumerate()
    .find_map(|(i, slot)| {
        let origin = Vec2::new(
            GEAR_X + (i % 3) as f32 * 56.,
            TOP + 154. + (i / 3) as f32 * 56.,
        );
        Rect::from_corners(origin, origin + Vec2::splat(50.))
            .contains(point)
            .then_some(slot)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn equipment_grid_has_six_targets_with_inactive_gutters() {
        for (i, slot) in [
            EquipmentSlot::Pack,
            EquipmentSlot::Armor,
            EquipmentSlot::Shield,
            EquipmentSlot::Weapon(0),
            EquipmentSlot::Weapon(1),
            EquipmentSlot::Weapon(2),
        ]
        .into_iter()
        .enumerate()
        {
            let center = Vec2::new(
                GEAR_X + 25. + (i % 3) as f32 * 56.,
                TOP + 179. + (i / 3) as f32 * 56.,
            );
            assert_eq!(equipment_slot_at(center), Some(slot));
            assert_eq!(equipment_slot_at(center + Vec2::X * 28.), None);
        }
    }
}
