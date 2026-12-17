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
const LEFT: f32 = 16.0;
const TOP: f32 = -110.0;

fn interact(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    windows: Query<&Window>,
    mut view: ResMut<InventoryView>,
    mut loadout: ResMut<Loadout>,
    mut stash: ResMut<crate::stash::Stash>,
) {
    if keys.just_pressed(KeyCode::Tab) {
        view.open = !view.open;
        view.selected = None;
        view.dragging = false;
    }
    if !view.open {
        return;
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
    let point = cursor - Vec2::new(window.width(), window.height()) / 2.0;
    view.cursor = Some(point);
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
        view.hover = None;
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
            view.selected = Some(index);
            view.dragging = true;
            view.rotated = p.rotated;
            break;
        }
    }
}

fn cell_node(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(x),
        top: Val::Px(y),
        width: Val::Px(w),
        height: Val::Px(h),
        ..default()
    }
}

fn draw(
    mut commands: Commands,
    view: Res<InventoryView>,
    loadout: Res<Loadout>,
    old: Query<Entity, With<InventoryVisual>>,
    state: Res<State<GameState>>,
    icons: Option<Res<crate::hud::Icons>>,
    art: Option<Res<crate::art::PixelArt>>,
) {
    if !view.is_changed() && !loadout.is_changed() && !state.is_changed() {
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
    commands
        .spawn((
            InventoryVisual,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Percent(50.0),
                ..default()
            },
            GlobalZIndex(20),
            bevy::ui::FocusPolicy::Pass,
        ))
        .with_children(|root| {
            root.spawn((
                cell_node(
                    -200.0,
                    TOP - 44.0,
                    228.0 + f32::from(w) * CELL,
                    f32::from(h) * CELL + 90.0,
                ),
                BackgroundColor(Color::srgb(0.08, 0.11, 0.15)),
            ));
            root.spawn((
                cell_node(LEFT, TOP - 32.0, 300.0, 28.0),
                Text::new(format!(
                    "{} | R rotate / Shift-click pack",
                    loadout.pack.definition().name
                )),
                TextFont::from_font_size(16.0),
            ));
            if let Some(art) = &art {
                root.spawn((
                    cell_node(-144.0, TOP - 8.0, 96.0, 96.0),
                    ImageNode::new(art.player[0].clone()),
                ));
            }
            for (i, item) in [loadout.pack, loadout.armor, loadout.shield]
                .into_iter()
                .chain(loadout.weapons)
                .enumerate()
            {
                let x = -184.0 + (i % 3) as f32 * 56.0;
                let y = TOP + 100.0 + (i / 3) as f32 * 56.0;
                root.spawn((
                    cell_node(x, y, 50.0, 50.0),
                    BackgroundColor(Color::srgb(0.20, 0.27, 0.29)),
                    ImageNode::new(icons.item(item)),
                ));
            }
            for y in 0..h {
                for x in 0..w {
                    root.spawn((
                        cell_node(
                            LEFT + f32::from(x) * CELL,
                            TOP + f32::from(y) * CELL,
                            CELL - 2.0,
                            CELL - 2.0,
                        ),
                        BackgroundColor(Color::srgb(0.15, 0.19, 0.24)),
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
                let color = if view.selected == Some(index) {
                    Color::srgb(0.8, 0.65, 0.25)
                } else {
                    Color::srgb(0.28, 0.5, 0.4)
                };
                root.spawn((
                    cell_node(
                        x,
                        y,
                        f32::from(width) * CELL - 3.0,
                        f32::from(height) * CELL - 3.0,
                    ),
                    BackgroundColor(color),
                ));
                if view.selected != Some(index) || !view.dragging {
                    root.spawn((
                        cell_node(
                            x + (f32::from(width) - 1.0) * CELL / 2.0,
                            y + (f32::from(height) - 1.0) * CELL / 2.0,
                            CELL,
                            CELL,
                        ),
                        ImageNode::new(icons.item(p.stack.item)),
                    ));
                }
                root.spawn((
                    cell_node(x + 3.0, y + 2.0, 40.0, 20.0),
                    Text::new(p.stack.count.to_string()),
                    TextFont::from_font_size(12.0),
                ));
                if let Some((hx, hy)) = view.hover
                    && p.stack
                        .item
                        .cells(p.rotated)
                        .iter()
                        .any(|(dx, dy)| p.x + dx == hx && p.y + dy == hy)
                {
                    root.spawn((
                        cell_node(LEFT, TOP + f32::from(h) * CELL + 5.0, 300.0, 40.0),
                        Text::new(format!(
                            "{}  •  {} g  •  {} × {}  •  stack {}/{}",
                            d.name, d.grams, d.width, d.height, p.stack.count, d.stack
                        )),
                        TextFont::from_font_size(14.0),
                    ));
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
                    Color::srgba(0.95, 0.25, 0.25, 0.6)
                };
                for (dx, dy) in candidate.stack.item.cells(candidate.rotated) {
                    root.spawn((
                        cell_node(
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
                    cell_node(cursor.x - CELL / 2.0, cursor.y - CELL / 2.0, CELL, CELL),
                    ImageNode::new(icons.item(entry.stack.item)),
                ));
            }
        });
}

fn equipment_slot_at(point: Vec2) -> Option<EquipmentSlot> {
    let positions = [
        (EquipmentSlot::Pack, Vec2::new(-184.0, TOP + 100.0)),
        (EquipmentSlot::Armor, Vec2::new(-128.0, TOP + 100.0)),
        (EquipmentSlot::Shield, Vec2::new(-72.0, TOP + 100.0)),
        (EquipmentSlot::Weapon(0), Vec2::new(-184.0, TOP + 156.0)),
        (EquipmentSlot::Weapon(1), Vec2::new(-128.0, TOP + 156.0)),
        (EquipmentSlot::Weapon(2), Vec2::new(-72.0, TOP + 156.0)),
    ];
    positions.into_iter().find_map(|(slot, center)| {
        (point.x >= center.x
            && point.x < center.x + 50.0
            && point.y >= center.y
            && point.y < center.y + 50.0)
            .then_some(slot)
    })
}
