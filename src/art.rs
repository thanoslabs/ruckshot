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
    wall_face: Handle<Image>,
}

const BODY: [&str; 16] = [
    "................",
    "....ooooooo.....",
    "...ohhhhhhhho...",
    "..ohHHhhhhhho...",
    "..ohhhhhhhhho...",
    "..ohsssssssho...",
    "..osesssseso....",
    "..osssssssso....",
    "...osSSSSso.....",
    "...oowwwwoo.....",
    "..oswwwwwwwso...",
    "..oowwwwwwoo....",
    "...obbbbbbo.....",
    "...obbobbo......",
    "...ooo.ooo......",
    "................",
];

fn pixel(c: u8) -> [u8; 4] {
    match c {
        b'o' => [25, 30, 32, 255],
        b'h' => [83, 54, 40, 255],
        b'H' => [125, 83, 54, 255],
        b's' => [228, 164, 110, 255],
        b'S' => [187, 119, 78, 255],
        b'e' => [35, 29, 28, 255],
        b'w' => [218, 211, 190, 255],
        b'b' => [65, 82, 101, 255],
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
                        let left = (3..6).contains(&x);
                        let right = (7..10).contains(&x);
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
                        3 if y == 0 || x == 0 => [91, 97, 91],
                        3 if y == 1 => [168, 173, 158],
                        3 => [130, 138, 126],
                        4 if x % 4 == 0 => [65, 56, 39],
                        _ => [128, 105, 63],
                    };
                    data.extend(base.map(|v| (v + noise).clamp(0, 255) as u8));
                    data.push(255);
                }
            }
            images.add(image(data, true))
        });
        let mut face = Vec::new();
        for y in 0..16 {
            for x in 0..16 {
                let color = if y == 0 {
                    [164, 169, 154, 255]
                } else if y == 15 || y % 5 == 0 || (x + (y / 5) * 4) % 8 == 0 {
                    [53, 61, 60, 255]
                } else {
                    [91, 102, 99, 255]
                };
                face.extend(color);
            }
        }
        let wall_face = images.add(image(face, true));
        Self {
            player,
            terrain,
            wall_face,
        }
    }

    pub fn wall_face(&self, size: Vec2) -> Sprite {
        Sprite {
            image: self.wall_face.clone(),
            custom_size: Some(size),
            image_mode: SpriteImageMode::Tiled {
                tile_x: true,
                tile_y: false,
                stretch_value: 2.0,
            },
            ..default()
        }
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
