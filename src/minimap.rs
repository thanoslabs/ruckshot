use bevy::prelude::*;

use crate::{
    GameState,
    controls::Player,
    world::{SIDE, Tile},
    world_view::{ActiveRegion, grid_position},
};

const BLOCK: usize = 4;
const WIDTH: usize = SIDE / BLOCK;
const PIXEL: f32 = 4.0;

#[derive(Resource, Default)]
struct Discovery {
    seed: Option<u64>,
    seen: Vec<bool>,
    history: std::collections::HashMap<u64, Vec<bool>>,
    origin: Option<(usize, usize)>,
    open: bool,
}

#[derive(Component)]
struct MapPixel {
    offset: Vec2,
}

pub struct MinimapPlugin;

impl Plugin for MinimapPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Discovery>().add_systems(
            PostUpdate,
            (discover, redraw, anchor)
                .chain()
                .before(bevy::transform::TransformSystem::TransformPropagate),
        );
    }
}

fn discover(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameState>>,
    region: Res<ActiveRegion>,
    player: Query<&Transform, With<Player>>,
    mut map: ResMut<Discovery>,
) {
    if map.seed != Some(region.seed()) {
        if let Some(seed) = map.seed {
            let seen = std::mem::take(&mut map.seen);
            map.history.insert(seed, seen);
        }
        map.seed = Some(region.seed());
        map.seen = map
            .history
            .remove(&region.seed())
            .unwrap_or_else(|| vec![false; WIDTH * WIDTH]);
        map.origin = None;
    }
    if *state.get() != GameState::Playing {
        if map.open {
            map.open = false;
        }
        return;
    }
    if keys.just_pressed(KeyCode::KeyM) {
        map.open = !map.open;
    }
    let Some((x, y)) = player
        .iter()
        .next()
        .and_then(|pose| grid_position(pose.translation.truncate()))
    else {
        return;
    };
    let origin = (x / BLOCK, y / BLOCK);
    if map.origin == Some(origin) {
        return;
    }
    map.origin = Some(origin);
    for y in origin.1.saturating_sub(2)..=(origin.1 + 2).min(WIDTH - 1) {
        for x in origin.0.saturating_sub(2)..=(origin.0 + 2).min(WIDTH - 1) {
            map.seen[y * WIDTH + x] = true;
        }
    }
}

fn redraw(
    mut commands: Commands,
    map: Res<Discovery>,
    region: Res<ActiveRegion>,
    old: Query<Entity, With<MapPixel>>,
) {
    if !map.is_changed() {
        return;
    }
    for entity in &old {
        commands.entity(entity).despawn();
    }
    if !map.open {
        return;
    }
    for y in 0..WIDTH {
        for x in 0..WIDTH {
            let color = if map.origin == Some((x, y)) {
                Color::srgb(0.4, 1.0, 0.5)
            } else if !map.seen[y * WIDTH + x] {
                Color::srgb(0.04, 0.05, 0.06)
            } else if (x, y) == (region.0.exit.0 / BLOCK, region.0.exit.1 / BLOCK) {
                Color::srgb(1.0, 0.75, 0.25)
            } else {
                match region.0.tile(x * BLOCK + 2, y * BLOCK + 2) {
                    Some(Tile::Wall | Tile::Floor) => Color::srgb(0.5, 0.55, 0.6),
                    Some(Tile::Road) => Color::srgb(0.35, 0.36, 0.3),
                    _ => Color::srgb(0.15, 0.24, 0.19),
                }
            };
            commands.spawn((
                MapPixel {
                    offset: Vec2::new(x as f32 * PIXEL - 64.0, y as f32 * PIXEL - 64.0),
                },
                Sprite::from_color(color, Vec2::splat(PIXEL)),
                Transform::default(),
            ));
        }
    }
}

type MapCamera<'w, 's> = Query<'w, 's, &'static Transform, (With<Camera2d>, Without<MapPixel>)>;

fn anchor(camera: MapCamera, mut pixels: Query<(&MapPixel, &mut Transform)>) {
    let Some(camera) = camera.iter().next() else {
        return;
    };
    for (pixel, mut pose) in &mut pixels {
        pose.translation = (camera.translation.truncate() + pixel.offset).extend(45.0);
    }
}
