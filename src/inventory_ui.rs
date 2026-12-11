use bevy::prelude::*;

use crate::{GameState, equipment::Loadout};

#[derive(Resource, Default)]
pub struct InventoryView {
    pub open: bool,
    selected: Option<usize>,
    rotated: bool,
    dragging: bool,
    hover: Option<(u8, u8)>,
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
const LEFT: f32 = -144.0;
const TOP: f32 = 144.0;

fn interact(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    mut view: ResMut<InventoryView>,
    mut loadout: ResMut<Loadout>,
) {
    if keys.just_pressed(KeyCode::Tab) {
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
    let Some((camera, transform)) = cameras.iter().next() else {
        return;
    };
    let Ok(world) = camera.viewport_to_world_2d(transform, cursor) else {
        return;
    };
    let center = transform.translation().truncate();
    let world = world - center;
    let x = ((world.x - LEFT) / CELL).floor();
    let y = ((TOP - world.y) / CELL).floor();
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
            view.selected = Some(index);
            view.dragging = true;
            view.rotated = p.rotated;
            break;
        }
    }
}

fn draw(
    mut commands: Commands,
    view: Res<InventoryView>,
    loadout: Res<Loadout>,
    old: Query<Entity, With<InventoryVisual>>,
    state: Res<State<GameState>>,
    camera: Query<Ref<Transform>, With<Camera2d>>,
    icons: Option<Res<crate::hud::Icons>>,
) {
    let Some(camera) = camera.iter().next() else {
        return;
    };
    if !view.is_changed() && !loadout.is_changed() && !state.is_changed() && !camera.is_changed() {
        return;
    }
    for entity in &old {
        commands.entity(entity).despawn();
    }
    if !view.open || *state.get() != GameState::Playing {
        return;
    }
    let (w, h) = loadout.storage.dimensions();
    commands.spawn((
        InventoryVisual,
        Sprite::from_color(
            Color::srgb(0.08, 0.11, 0.15),
            Vec2::new(f32::from(w) * CELL + 24.0, f32::from(h) * CELL + 64.0),
        ),
        Transform::from_xyz(
            camera.translation.x + LEFT + f32::from(w) * CELL / 2.0,
            camera.translation.y + TOP - f32::from(h) * CELL / 2.0 + 8.0,
            19.0,
        ),
    ));
    commands.spawn((
        InventoryVisual,
        Text2d::new(format!(
            "{} | Drag items / R rotate",
            loadout.pack.definition().name
        )),
        TextFont::from_font_size(13.0),
        Transform::from_xyz(
            camera.translation.x + LEFT + f32::from(w) * CELL / 2.0,
            camera.translation.y + TOP + 22.0,
            22.0,
        ),
    ));
    for y in 0..h {
        for x in 0..w {
            commands.spawn((
                InventoryVisual,
                Sprite::from_color(Color::srgb(0.15, 0.19, 0.24), Vec2::splat(CELL - 2.0)),
                Transform::from_xyz(
                    camera.translation.x + LEFT + (f32::from(x) + 0.5) * CELL,
                    camera.translation.y + TOP - (f32::from(y) + 0.5) * CELL,
                    20.0,
                ),
            ));
        }
    }
    for (index, p) in loadout.storage.entries().iter().enumerate() {
        let color = if view.selected == Some(index) {
            Color::srgb(0.8, 0.65, 0.25)
        } else {
            Color::srgb(0.28, 0.5, 0.4)
        };
        for (dx, dy) in p.stack.item.cells(p.rotated) {
            commands.spawn((
                InventoryVisual,
                Sprite::from_color(color, Vec2::splat(CELL - 5.0)),
                Transform::from_xyz(
                    camera.translation.x + LEFT + (f32::from(p.x + dx) + 0.5) * CELL,
                    camera.translation.y + TOP - (f32::from(p.y + dy) + 0.5) * CELL,
                    21.0,
                ),
            ));
        }
        let d = p.stack.item.definition();
        let (width, height) = if p.rotated {
            (d.height, d.width)
        } else {
            (d.width, d.height)
        };
        let center = Vec2::new(
            camera.translation.x + LEFT + (f32::from(p.x) + f32::from(width) / 2.0) * CELL,
            camera.translation.y + TOP - (f32::from(p.y) + f32::from(height) / 2.0) * CELL,
        );
        if let Some(icons) = &icons {
            commands.spawn((
                InventoryVisual,
                Sprite {
                    image: icons.item(p.stack.item),
                    custom_size: Some(Vec2::splat(CELL - 8.0)),
                    ..default()
                },
                Transform::from_translation(center.extend(22.0)),
            ));
        }
        commands.spawn((
            InventoryVisual,
            Text2d::new(p.stack.count.to_string()),
            TextFont::from_font_size(12.0),
            Transform::from_xyz(
                center.x + f32::from(width) * CELL / 2.0 - 10.0,
                center.y - f32::from(height) * CELL / 2.0 + 9.0,
                22.5,
            ),
        ));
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
            commands.spawn((
                InventoryVisual,
                Sprite::from_color(color, Vec2::splat(CELL - 6.0)),
                Transform::from_xyz(
                    camera.translation.x + LEFT + (f32::from(x) + f32::from(dx) + 0.5) * CELL,
                    camera.translation.y + TOP - (f32::from(y) + f32::from(dy) + 0.5) * CELL,
                    23.0,
                ),
            ));
        }
    }
}
