use bevy::prelude::*;

use crate::{
    GameState,
    controls::Player,
    world::{SIDE, Tile},
    world_view::{ActiveRegion, grid_position},
};

const BLOCK: usize = 4;
const WIDTH: usize = SIDE / BLOCK;

#[derive(Resource, Default)]
struct Discovery {
    seed: Option<u64>,
    seen: Vec<bool>,
    history: std::collections::HashMap<u64, Vec<bool>>,
    origin: Option<(usize, usize)>,
    expanded: bool,
}

#[derive(Component)]
struct MapImage;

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
        MapImage,
        ImageNode::new(texture.clone()),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(12.0),
            top: Val::Px(30.0),
            width: Val::Px(128.0),
            height: Val::Px(128.0),
            ..default()
        },
        Visibility::Hidden,
    ));
    commands.insert_resource(MapTexture(texture));
}

fn redraw(
    map: Res<Discovery>,
    region: Res<ActiveRegion>,
    state: Res<State<GameState>>,
    texture: Option<Res<MapTexture>>,
    images: Option<ResMut<Assets<Image>>>,
    mut nodes: Query<(&mut Node, &mut Visibility), With<MapImage>>,
) {
    for (mut node, mut visibility) in &mut nodes {
        *visibility = if *state.get() == GameState::Playing {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        let size = if map.expanded { 256.0 } else { 128.0 };
        node.width = Val::Px(size);
        node.height = Val::Px(size);
    }
    if !map.is_changed() || map.seen.len() != WIDTH * WIDTH {
        return;
    }
    let (Some(texture), Some(mut images)) = (texture, images) else {
        return;
    };
    let mut data = Vec::with_capacity(WIDTH * WIDTH * 4);
    for y in (0..WIDTH).rev() {
        for x in 0..WIDTH {
            let color = if map.origin == Some((x, y)) {
                [239, 215, 144, 255]
            } else if !map.seen[y * WIDTH + x] {
                [16, 21, 23, 255]
            } else if (x, y) == (region.0.exit.0 / BLOCK, region.0.exit.1 / BLOCK) {
                [228, 173, 91, 255]
            } else if [(4, 16), (28, 16), (16, 4)].contains(&(x, y)) {
                [118, 195, 145, 255]
            } else {
                match region.0.tile(x * BLOCK + 2, y * BLOCK + 2) {
                    Some(Tile::Wall | Tile::Floor) => [111, 126, 121, 255],
                    Some(Tile::Road) => [84, 94, 85, 255],
                    _ => [42, 62, 49, 255],
                }
            };
            data.extend(color);
        }
    }
    if let Some(image) = images.get_mut(&texture.0) {
        *image = Image::new(
            bevy::render::render_resource::Extent3d {
                width: WIDTH as u32,
                height: WIDTH as u32,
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
