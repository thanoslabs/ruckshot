use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::{
    GameState,
    controls::{Dodge, Player, PlayerCommand},
    world::Tile,
};

#[derive(Component)]
pub struct PlayerBody;

#[derive(Resource)]
pub struct PixelArt {
    pub player: [Handle<Image>; 3],
    terrain: [Handle<Image>; 5],
}

const BODY: [&str; 16] = [
    "................",
    ".....oooooo.....",
    "....ohhhhho.....",
    "....ohHHHho.....",
    "...oohhhhhoo....",
    "...ovvvvvvvo....",
    "...ovVVVVvvo....",
    "....ossssso.....",
    "..ooaaaaaaaoo...",
    "..ogaaAaaaggo...",
    "..ogaaAaaaggo...",
    "...oabbbbaoo....",
    "....obbbbo......",
    "....oo..oo......",
    "....oo..oo......",
    "................",
];

fn pixel(c: u8) -> [u8; 4] {
    match c {
        b'o' => [25, 30, 32, 255],
        b'h' => [99, 113, 93, 255],
        b'H' => [151, 160, 119, 255],
        b'v' => [42, 55, 60, 255],
        b'V' => [118, 194, 190, 255],
        b's' => [174, 139, 102, 255],
        b'a' => [90, 101, 75, 255],
        b'A' => [151, 150, 105, 255],
        b'g' => [124, 94, 61, 255],
        b'b' => [57, 64, 62, 255],
        _ => [0, 0, 0, 0],
    }
}

fn image(data: Vec<u8>, repeat: bool) -> Image {
    let mut image = Image::new(
        Extent3d {
            width: 16,
            height: 16,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    let mut sampler = ImageSamplerDescriptor::nearest();
    if repeat {
        sampler.address_mode_u = ImageAddressMode::Repeat;
        sampler.address_mode_v = ImageAddressMode::Repeat;
    }
    image.sampler = ImageSampler::Descriptor(sampler);
    image
}

impl PixelArt {
    pub fn new(images: &mut Assets<Image>) -> Self {
        let player = std::array::from_fn(|frame| {
            let mut data = Vec::new();
            for (y, row) in BODY.iter().enumerate() {
                for (x, c) in row.bytes().enumerate() {
                    let c = if y >= 13 && frame != 0 {
                        let left = (4..6).contains(&x);
                        let right = (8..10).contains(&x);
                        if (left && frame == 1) || (right && frame == 2) {
                            if y == 13 { b'.' } else { b'o' }
                        } else if (left || right) && y == 15 {
                            b'o'
                        } else {
                            c
                        }
                    } else {
                        c
                    };
                    data.extend(pixel(c));
                }
            }
            images.add(image(data, false))
        });
        let terrain = std::array::from_fn(|kind| {
            let mut data = Vec::new();
            for y in 0..16 {
                for x in 0..16 {
                    let noise = ((x * 37 + y * 71 + x * y * 13) % 11) as i16 - 5;
                    let base: [i16; 3] = match kind {
                        0 => [51, 60, 48],
                        1 => [76, 78, 73],
                        2 if x == 0 || y == 0 => [48, 53, 57],
                        2 => [75, 83, 87],
                        3 if y < 3 => [137, 144, 139],
                        3 if y > 11 => [48, 54, 56],
                        3 if y == 7 || x == (if y < 7 { 8 } else { 4 }) => [64, 72, 74],
                        3 => [101, 111, 112],
                        4 if x % 4 == 0 => [65, 56, 39],
                        _ => [128, 105, 63],
                    };
                    data.extend(base.map(|v| (v + noise).clamp(0, 255) as u8));
                    data.push(255);
                }
            }
            images.add(image(data, true))
        });
        Self { player, terrain }
    }

    pub fn terrain_sprite(&self, tile: Tile, size: Vec2) -> Sprite {
        let index = match tile {
            Tile::Ground => 0,
            Tile::Road => 1,
            Tile::Floor => 2,
            Tile::Wall => 3,
            Tile::Door => 4,
        };
        Sprite {
            image: self.terrain[index].clone(),
            custom_size: Some(size),
            image_mode: SpriteImageMode::Tiled {
                tile_x: true,
                tile_y: true,
                stretch_value: 2.0,
            },
            ..default()
        }
    }
}

pub fn animate_player(
    art: Option<Res<PixelArt>>,
    time: Res<Time>,
    state: Res<State<GameState>>,
    input: Res<PlayerCommand>,
    player: Query<(&Transform, &Dodge), (With<Player>, Without<PlayerBody>)>,
    mut bodies: Query<(&mut Transform, &mut Sprite), With<PlayerBody>>,
) {
    let Some(art) = art else { return };
    let Some((pose, dodge)) = player.iter().next() else {
        return;
    };
    let moving = *state.get() == GameState::Playing && input.movement != Vec2::ZERO;
    let frame = if moving {
        1 + (time.elapsed_secs() * 8.0) as usize % 2
    } else {
        0
    };
    for (mut body, mut sprite) in &mut bodies {
        body.rotation = pose.rotation.inverse();
        body.translation = pose.rotation.inverse() * Vec3::new(0.0, 5.0, 0.1);
        sprite.image = art.player[frame].clone();
        sprite.flip_x = (pose.rotation * Vec3::X).x < 0.0;
        sprite.color = if dodge.remaining > 0.0 {
            Color::srgb(0.7, 0.9, 1.0)
        } else {
            Color::WHITE
        };
    }
}
