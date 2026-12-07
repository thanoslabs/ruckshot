use bevy::prelude::*;

use crate::{GameState, equipment::Loadout};

#[derive(Resource, Default)]
pub struct InventoryView {
    pub open: bool,
    selected: Option<usize>,
    rotated: bool,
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
    }
    if !view.open {
        return;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        view.rotated = !view.rotated;
    }
    if !mouse.is_some_and(|m| m.just_pressed(MouseButton::Left)) {
        return;
    }
    let Some(cursor) = windows.iter().next().and_then(Window::cursor_position) else {
        return;
    };
    let Some((camera, transform)) = cameras.iter().next() else {
        return;
    };
    let Ok(world) = camera.viewport_to_world_2d(transform, cursor) else {
        return;
    };
    let x = ((world.x - LEFT) / CELL).floor();
    let y = ((TOP - world.y) / CELL).floor();
    let (w, h) = loadout.storage.dimensions();
    if x < 0.0 || y < 0.0 || x >= f32::from(w) || y >= f32::from(h) {
        view.selected = None;
        return;
    }
    let (x, y) = (x as u8, y as u8);
    if let Some(index) = view.selected {
        if loadout.storage.relocate(index, x, y, view.rotated) {
            view.selected = None;
        }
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
    let (w, h) = loadout.storage.dimensions();
    for y in 0..h {
        for x in 0..w {
            commands.spawn((
                InventoryVisual,
                Sprite::from_color(Color::srgb(0.15, 0.19, 0.24), Vec2::splat(CELL - 2.0)),
                Transform::from_xyz(
                    LEFT + (f32::from(x) + 0.5) * CELL,
                    TOP - (f32::from(y) + 0.5) * CELL,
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
                    LEFT + (f32::from(p.x + dx) + 0.5) * CELL,
                    TOP - (f32::from(p.y + dy) + 0.5) * CELL,
                    21.0,
                ),
            ));
        }
        commands.spawn((
            InventoryVisual,
            Text2d::new(format!(
                "{} x{}",
                p.stack.item.definition().name,
                p.stack.count
            )),
            TextFont::from_font_size(11.0),
            Transform::from_xyz(
                LEFT + (f32::from(p.x) + 0.5) * CELL,
                TOP - (f32::from(p.y) + 0.5) * CELL,
                22.0,
            ),
        ));
    }
}
