use crate::ui::*;
use bevy::prelude::*;

use crate::{
    GameState,
    controls::Player,
    world::{SIDE, Tile},
    world_view::{ActiveRegion, grid_position},
};

// Player diamond, extraction cross and gate arch, shared with the legend.
const MARKS: [[u8; 5]; 3] = [[4, 14, 31, 14, 4], [4, 4, 31, 4, 4], [14, 17, 17, 17, 17]];
const BLOCK: usize = 4;
const WIDTH: usize = SIDE / BLOCK;

#[derive(Resource, Default)]
pub(crate) struct Discovery {
    seed: Option<u64>,
    seen: Vec<bool>,
    history: std::collections::HashMap<u64, Vec<bool>>,
    origin: Option<(usize, usize)>,
    pub(crate) expanded: bool,
}

#[derive(Component)]
struct MapImage(bool);

#[derive(Resource)]
struct MapTexture(Handle<Image>);

pub struct MinimapPlugin;

impl Plugin for MinimapPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Discovery>()
            .add_systems(Startup, setup)
            .add_systems(Update, (discover, redraw).chain());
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
        if map.expanded {
            map.expanded = false;
        }
        return;
    }
    if keys.just_pressed(KeyCode::KeyM) {
        map.expanded = !map.expanded;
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

fn setup(mut commands: Commands, images: Option<ResMut<Assets<Image>>>) {
    let Some(mut images) = images else {
        return;
    };
    let texture = images.add(crate::art::image(vec![0; 16 * 16 * 4], false));
    commands.spawn((
        MapImage(false),
        ImageNode::new(texture.clone()),
        rect(29., 42., 90., 90.),
        GlobalZIndex(2),
        Visibility::Hidden,
    ));
    commands
        .spawn((MapImage(true), modal(8), Visibility::Hidden))
        .with_children(|root| {
            root.spawn(panel(642., 414.)).with_children(|p| {
                p.spawn((rect(24., 24., 352., 352.), ImageNode::new(texture.clone())));
                write(p, 404., 34., "Field map", 28., CREAM);
                for (i, (name, color)) in [
                    ("You", GOLD),
                    ("Extraction", MINT),
                    ("Gate", Color::srgb_u8(255, 126, 71)),
                    ("Road", Color::srgb_u8(139, 132, 146)),
                    ("Building", Color::srgb_u8(175, 185, 194)),
                ]
                .into_iter()
                .enumerate()
                {
                    let y = 100. + i as f32 * 40.;
                    if let Some(mask) = MARKS.get(i) {
                        for (row, bits) in mask.iter().enumerate() {
                            for col in 0..5 {
                                if bits & (16 >> col) != 0 {
                                    p.spawn((
                                        rect(
                                            406. + col as f32 * 3.,
                                            y + 2. + row as f32 * 3.,
                                            3.,
                                            3.,
                                        ),
                                        BackgroundColor(color),
                                    ));
                                }
                            }
                        }
                    } else {
                        p.spawn((rect(406., y + 2., 16., 16.), BackgroundColor(color)));
                    }
                    write(p, 438., y, name, 18., CREAM);
                }
                write(p, 404., 350., "[M] Close map", 18., MUTED);
            });
        });
    commands.insert_resource(MapTexture(texture));
}

fn redraw(
    map: Res<Discovery>,
    region: Res<ActiveRegion>,
    state: Res<State<GameState>>,
    texture: Option<Res<MapTexture>>,
    images: Option<ResMut<Assets<Image>>>,
    overlays: OverlayState,
    mut nodes: Query<(&MapImage, &mut Visibility)>,
) {
    for (mode, mut visibility) in &mut nodes {
        *visibility = if *state.get() == GameState::Playing
            && !overlays.inventory.open
            && !overlays.picking()
            && mode.0 == map.expanded
        {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if !map.is_changed() || map.seen.len() != WIDTH * WIDTH {
        return;
    }
    let (Some(texture), Some(mut images)) = (texture, images) else {
        return;
    };
    let side = if map.expanded { WIDTH } else { 9 };
    let (cx, cy) = map.origin.unwrap_or_default();
    let start = |v: usize| v.saturating_sub(side / 2).min(WIDTH - side);
    let left = start(cx);
    let bottom = start(cy);
    let pixels = side * 5;
    let mut data = vec![0; pixels * pixels * 4];
    for y in bottom..bottom + side {
        for x in left..left + side {
            let seen = map.seen[y * WIDTH + x];
            let mark = if map.origin == Some((x, y)) {
                Some((0, GOLD))
            } else if !seen {
                None
            } else if [(4, 16), (28, 16), (16, 4)].contains(&(x, y)) {
                Some((1, MINT))
            } else if (x, y) == (region.0.exit.0 / BLOCK, region.0.exit.1 / BLOCK) {
                Some((2, Color::srgb_u8(255, 126, 71)))
            } else {
                None
            };
            let terrain = if !seen {
                INK
            } else {
                match region.0.tile(x * BLOCK + 2, y * BLOCK + 2) {
                    Some(Tile::Wall | Tile::Floor) => Color::srgb_u8(175, 185, 194),
                    Some(Tile::Road) => Color::srgb_u8(139, 132, 146),
                    _ => Color::srgb_u8(42, 62, 49),
                }
            };
            for dy in 0..5 {
                for dx in 0..5 {
                    let color = match mark {
                        Some((index, c)) if MARKS[index][dy] & (16 >> dx) != 0 => c,
                        Some(_) => INK,
                        None => terrain,
                    };
                    let offset =
                        (((bottom + side - 1 - y) * 5 + dy) * pixels + (x - left) * 5 + dx) * 4;
                    data[offset..offset + 4].copy_from_slice(&color.to_srgba().to_u8_array());
                }
            }
        }
    }
    if let Some(image) = images.get_mut(&texture.0) {
        *image = Image::new(
            bevy::render::render_resource::Extent3d {
                width: pixels as u32,
                height: pixels as u32,
                depth_or_array_layers: 1,
            },
            bevy::render::render_resource::TextureDimension::D2,
            data,
            bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
            bevy::asset::RenderAssetUsages::default(),
        );
        image.sampler = bevy::image::ImageSampler::nearest();
    }
}
