use bevy::prelude::*;

use crate::{
    controls::{CombatFeedback, Player},
    world::{Region, SIDE, TILE_SIZE, Tile, neighbors},
};

#[derive(Resource)]
pub struct ActiveRegion(pub(crate) Region);

impl Default for ActiveRegion {
    fn default() -> Self {
        Self(Region::generate(42))
    }
}

impl ActiveRegion {
    pub fn exit_position(&self) -> Vec2 {
        let (x, y) = self.0.exit;
        (Vec2::new(x as f32, y as f32) - Vec2::splat(63.5)) * TILE_SIZE
    }

    pub fn encounters(&self) -> Vec<Vec2> {
        self.0
            .encounters()
            .into_iter()
            .map(|(x, y)| (Vec2::new(x as f32, y as f32) - Vec2::splat(63.5)) * TILE_SIZE)
            .collect()
    }

    pub fn loot_sites(&self) -> Vec<Vec2> {
        self.0
            .loot_sites()
            .into_iter()
            .map(|(x, y)| (Vec2::new(x as f32, y as f32) - Vec2::splat(63.5)) * TILE_SIZE)
            .collect()
    }

    pub fn advance(&mut self, seed: u64) {
        self.0 = Region::generate(seed);
    }

    pub fn seed(&self) -> u64 {
        self.0.seed
    }

    fn tile_at(&self, point: Vec2) -> bool {
        let tile = (point / TILE_SIZE).floor() + Vec2::splat(64.0);
        tile.x >= 0.0 && tile.y >= 0.0 && self.0.walkable(tile.x as usize, tile.y as usize)
    }

    fn clear(&self, point: Vec2, radius: f32) -> bool {
        [-radius, radius].into_iter().all(|x| {
            [-radius, radius]
                .into_iter()
                .all(|y| self.tile_at(point + Vec2::new(x, y)))
        })
    }

    pub fn slide(&self, start: Vec2, delta: Vec2, radius: f32) -> Vec2 {
        let mut result = start;
        let x = result + Vec2::new(delta.x, 0.0);
        if self.clear(x, radius) {
            result = x;
        }
        let y = result + Vec2::new(0.0, delta.y);
        if self.clear(y, radius) {
            result = y;
        }
        result
    }

    pub fn wall_hit(&self, start: Vec2, end: Vec2) -> Option<f32> {
        let steps = (start.distance(end) / 2.0).ceil().max(1.0) as u32;
        (0..=steps).find_map(|i| {
            let t = i as f32 / steps as f32;
            (!self.tile_at(start.lerp(end, t))).then_some(t)
        })
    }
}

#[derive(Resource, Default)]
pub struct Navigation {
    origin: Option<(usize, usize)>,
    distances: Vec<u16>,
}

pub(crate) fn grid_position(point: Vec2) -> Option<(usize, usize)> {
    let tile = (point / TILE_SIZE).floor() + Vec2::splat(64.0);
    (tile.x >= 0.0 && tile.y >= 0.0 && tile.x < SIDE as f32 && tile.y < SIDE as f32)
        .then_some((tile.x as usize, tile.y as usize))
}

impl Navigation {
    pub fn direction(&self, start: Vec2, target: Vec2) -> Vec2 {
        let Some((x, y)) = grid_position(start) else {
            return Vec2::ZERO;
        };
        if self.origin == Some((x, y)) || self.distances.is_empty() {
            return (target - start).normalize_or_zero();
        }
        let current = self.distances[y * SIDE + x];
        let next = neighbors(x, y)
            .into_iter()
            .filter(|&(nx, ny)| nx < SIDE && ny < SIDE)
            .min_by_key(|&(nx, ny)| self.distances[ny * SIDE + nx]);
        if let Some((nx, ny)) = next
            && self.distances[ny * SIDE + nx] < current
        {
            let center = (Vec2::new(nx as f32, ny as f32) - Vec2::splat(63.5)) * TILE_SIZE;
            return (center - start).normalize_or_zero();
        }
        Vec2::ZERO
    }
}

fn update_navigation(
    region: Res<ActiveRegion>,
    player: Query<&Transform, With<Player>>,
    mut navigation: ResMut<Navigation>,
) {
    let Some(origin) = player
        .iter()
        .next()
        .and_then(|pose| grid_position(pose.translation.truncate()))
    else {
        return;
    };
    if navigation.origin != Some(origin) || region.is_changed() {
        navigation.origin = Some(origin);
        navigation.distances = region.0.distances(origin);
    }
}

#[derive(Component)]
struct RegionVisual;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ActiveRegion>()
            .init_resource::<Navigation>()
            .add_systems(PostUpdate, render.run_if(resource_changed::<ActiveRegion>))
            .add_systems(PreUpdate, update_navigation)
            .add_systems(Update, follow);
    }
}

fn render(
    mut commands: Commands,
    region: Res<ActiveRegion>,
    old: Query<Entity, With<RegionVisual>>,
    art: Option<Res<crate::art::PixelArt>>,
) {
    for entity in &old {
        commands.entity(entity).despawn();
    }
    for position in [Vec2::splat(16.0), region.exit_position()] {
        commands.spawn((
            RegionVisual,
            if let Some(art) = &art {
                Sprite {
                    image: art.pad.clone(),
                    custom_size: Some(Vec2::splat(48.0)),
                    ..default()
                }
            } else {
                Sprite::from_color(Color::srgb(0.85, 0.7, 0.25), Vec2::splat(48.0))
            },
            Transform::from_translation(position.extend(-3.0)),
        ));
    }
    for (position, color) in crate::extraction::zones() {
        commands.spawn((
            RegionVisual,
            Sprite {
                image: art.as_ref().map(|a| a.zone.clone()).unwrap_or_default(),
                ..Sprite::from_color(color, Vec2::splat(96.0))
            },
            Transform::from_translation(position.extend(-3.0)),
        ));
    }
    // Wall faces occupy the southern half of exposed wall cells.
    // Keep the visual footprint inside the existing collision grid.
    if let Some(art) = &art {
        for y in 1..SIDE {
            for x in 0..SIDE {
                if region.0.tiles[y * SIDE + x] != Tile::Wall
                    || region.0.tiles[(y - 1) * SIDE + x] == Tile::Wall
                {
                    continue;
                }
                let center = (Vec2::new(x as f32, y as f32) - Vec2::splat(63.5)) * TILE_SIZE;
                commands.spawn((
                    RegionVisual,
                    art.wall_face(Vec2::new(TILE_SIZE, TILE_SIZE * 0.5)),
                    Transform::from_translation(
                        (center - Vec2::Y * TILE_SIZE * 0.25)
                            .extend(crate::art::depth(center.y - TILE_SIZE * 0.5) + 0.01),
                    ),
                ));
                commands.spawn((
                    RegionVisual,
                    Sprite::from_color(
                        Color::srgba(0.025, 0.01, 0.08, 0.42),
                        Vec2::new(TILE_SIZE, 6.0),
                    ),
                    Transform::from_translation(
                        (center - Vec2::Y * (TILE_SIZE * 0.5 + 3.0)).extend(-4.0),
                    ),
                ));
            }
        }
    }
    // Edge highlights join adjacent caps without changing collision.
    if art.is_some() {
        for y in 0..SIDE {
            for x in 0..SIDE {
                if region.0.tiles[y * SIDE + x] != Tile::Wall {
                    continue;
                }
                let center = (Vec2::new(x as f32, y as f32) - Vec2::splat(63.5)) * TILE_SIZE;
                let z = crate::art::depth(center.y - TILE_SIZE * 0.5) + 0.02;
                for (exposed, offset, size) in [
                    (
                        x == 0 || region.0.tiles[y * SIDE + x - 1] != Tile::Wall,
                        Vec2::new(-15.0, 8.0),
                        Vec2::new(2.0, 16.0),
                    ),
                    (
                        x + 1 == SIDE || region.0.tiles[y * SIDE + x + 1] != Tile::Wall,
                        Vec2::new(15.0, 8.0),
                        Vec2::new(2.0, 16.0),
                    ),
                ] {
                    if exposed {
                        commands.spawn((
                            RegionVisual,
                            Sprite::from_color(Color::srgb(0.17, 0.16, 0.23), size),
                            Transform::from_translation((center + offset).extend(z)),
                        ));
                    }
                }
            }
        }
    }
    // Merge horizontal runs to avoid one sprite per tile.
    for y in 0..SIDE {
        let mut x = 0;
        while x < SIDE {
            let tile = region.0.tiles[y * SIDE + x];
            let start = x;
            x += 1;
            while x < SIDE && region.0.tiles[y * SIDE + x] == tile {
                x += 1;
            }
            let color = match tile {
                Tile::Ground => Color::srgb(0.15, 0.20, 0.18),
                Tile::Road => Color::srgb(0.30, 0.31, 0.28),
                Tile::Floor => Color::srgb(0.24, 0.29, 0.32),
                Tile::Wall => Color::srgb(0.49, 0.55, 0.58),
                Tile::Door => Color::srgb(0.38, 0.34, 0.25),
            };
            let size = Vec2::new((x - start) as f32 * TILE_SIZE, TILE_SIZE);
            let mut sprite = if let Some(art) = &art {
                art.terrain_sprite(tile, size, y)
            } else {
                Sprite::from_color(color, size)
            };
            if matches!(tile, Tile::Ground | Tile::Road | Tile::Floor) {
                let variation = ((region.seed() ^ (y as u64 * 73 + start as u64 * 31)) % 7) as f32;
                let shade = 0.94 + variation * 0.01;
                sprite.color = Color::srgb(shade, shade, shade);
            }
            commands.spawn((
                RegionVisual,
                sprite,
                Transform::from_xyz(
                    ((start + x) as f32 / 2.0 - 64.0) * TILE_SIZE,
                    (y as f32 + 0.5 - 64.0) * TILE_SIZE,
                    if tile == Tile::Wall {
                        crate::art::depth((y as f32 - 64.0) * TILE_SIZE)
                    } else {
                        -5.0
                    },
                ),
            ));
        }
    }
}

fn follow(
    players: Query<&Transform, (With<Player>, Without<Camera2d>)>,
    mut cameras: Query<&mut Transform, (With<Camera2d>, Without<Player>)>,
    feedback: Res<CombatFeedback>,
) {
    let Some(player) = players.iter().next() else {
        return;
    };
    for mut camera in &mut cameras {
        let target = player.translation.truncate() + feedback.camera_offset();
        camera.translation.x = target.x;
        camera.translation.y = target.y;
    }
}
