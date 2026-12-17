use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::{
    GameState,
    controls::{CombatFeedback, Dodge, Player, PlayerCommand},
    world::Tile,
};

#[derive(Component)]
pub struct PlayerBody;

#[derive(Component)]
pub struct PlayerShadow;

#[derive(Component)]
pub struct PlayerPack;

#[derive(Component)]
pub struct PlayerWeapon;

#[derive(Component)]
pub struct PlayerArmor;

#[derive(Resource)]
pub struct PixelArt {
    pub player: [Handle<Image>; 5],
    terrain: [Handle<Image>; 5],
    wall_face: Handle<Image>,
}

pub(crate) fn image(data: Vec<u8>, repeat: bool) -> Image {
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
        let frames: [&[u8]; 5] = [
            include_bytes!("../assets/player/civvie.png"),
            include_bytes!("../assets/player/walk1.png"),
            include_bytes!("../assets/player/walk2.png"),
            include_bytes!("../assets/player/side.png"),
            include_bytes!("../assets/player/rear.png"),
        ];
        let player = frames.map(|bytes| {
            images.add(
                Image::from_buffer(
                    bytes,
                    bevy::image::ImageType::Extension("png"),
                    bevy::image::CompressedImageFormats::NONE,
                    true,
                    ImageSampler::Descriptor(ImageSamplerDescriptor::nearest()),
                    RenderAssetUsages::default(),
                )
                .expect("embedded Civvie PNG must decode"),
            )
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

type BodyPlayer<'w, 's> =
    Query<'w, 's, (&'static Transform, &'static Dodge), (With<Player>, Without<PlayerBody>)>;
type PackPlayer<'w, 's> =
    Query<'w, 's, &'static Transform, (With<Player>, Without<PlayerPack>, Without<PlayerShadow>)>;
type PackSprites<'w, 's> = Query<
    'w,
    's,
    (&'static mut Transform, &'static mut Sprite),
    (With<PlayerPack>, Without<PlayerShadow>, Without<Player>),
>;
type ShadowSprites<'w, 's> = Query<
    'w,
    's,
    &'static mut Transform,
    (With<PlayerShadow>, Without<PlayerPack>, Without<Player>),
>;
type ArmorPlayer<'w, 's> = Query<
    'w,
    's,
    (&'static Transform, &'static crate::combat::Defense),
    (With<Player>, Without<PlayerArmor>),
>;

pub fn animate_player(
    art: Option<Res<PixelArt>>,
    time: Res<Time>,
    state: Res<State<GameState>>,
    input: Res<PlayerCommand>,
    feedback: Res<CombatFeedback>,
    player: BodyPlayer,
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
        let bob = if moving && frame == 1 { 1.0 } else { 0.0 };
        body.translation = pose.rotation.inverse() * Vec3::new(0.0, 5.0 + bob, 0.1);
        let aim = (pose.rotation * Vec3::X).truncate();
        let facing = if moving { input.movement } else { aim };
        let index = if facing.y > facing.x.abs() {
            4
        } else if facing.x.abs() > facing.y.abs() {
            3
        } else {
            frame
        };
        sprite.image = art.player[index].clone();
        sprite.flip_x = facing.x < 0.0;
        sprite.color = if feedback.hit_flash_active() {
            Color::srgb(2.5, 0.45, 0.45)
        } else if dodge.is_invulnerable() {
            if ((time.elapsed_secs() * 30.0) as u32).is_multiple_of(2) {
                Color::srgb(2.5, 2.5, 2.5)
            } else {
                Color::WHITE
            }
        } else {
            Color::WHITE
        };
    }
}

pub fn equipment_visuals(
    loadout: Res<crate::equipment::Loadout>,
    player: PackPlayer,
    mut packs: PackSprites,
    mut shadows: ShadowSprites,
) {
    let Some(pose) = player.iter().next() else {
        return;
    };
    let inverse = pose.rotation.inverse();
    for (mut transform, mut sprite) in &mut packs {
        let size = match loadout.pack {
            crate::items::ItemId::Hauler => 20.0,
            crate::items::ItemId::Field => 16.0,
            _ => 12.0,
        };
        sprite.custom_size = Some(Vec2::new(size, 12.0));
        transform.rotation = inverse;
        transform.translation = inverse * Vec3::new(-6.0, 0.0, 0.05);
    }
    for mut transform in &mut shadows {
        transform.rotation = inverse;
        transform.translation = inverse * Vec3::new(0.0, -10.0, -0.1);
    }
}

pub fn depth(y: f32) -> f32 {
    -y * 0.001
}

pub fn sort_player(mut player: Query<&mut Transform, With<Player>>) {
    for mut pose in &mut player {
        pose.translation.z = depth(pose.translation.y);
    }
}

pub fn weapon_visuals(
    arsenal: Res<crate::weapons::Arsenal>,
    icons: Option<Res<crate::hud::Icons>>,
    player: Query<&Transform, (With<Player>, Without<PlayerWeapon>)>,
    mut weapons: Query<(&mut Sprite, &mut Transform), With<PlayerWeapon>>,
) {
    let Some(icons) = icons else { return };
    let Some(player) = player.iter().next() else {
        return;
    };
    let length = match arsenal.selected {
        1 => 28.0,
        2 => 34.0,
        _ => 20.0,
    };
    for (mut sprite, mut pose) in &mut weapons {
        sprite.image = icons.item(
            [
                crate::items::ItemId::Pistol,
                crate::items::ItemId::Smg,
                crate::items::ItemId::Shotgun,
            ][arsenal.selected],
        );
        sprite.custom_size = Some(Vec2::new(length, length));
        sprite.color = Color::WHITE;
        sprite.flip_y = (player.rotation * Vec3::X).x < 0.0;
        pose.translation.x = 9.0 + length * 0.5;
    }
}

pub fn armor_visuals(
    player: ArmorPlayer,
    mut armor: Query<(&mut Transform, &mut Sprite), With<PlayerArmor>>,
) {
    let Some((pose, defense)) = player.iter().next() else {
        return;
    };
    for (mut transform, mut sprite) in &mut armor {
        transform.rotation = pose.rotation.inverse();
        transform.translation = pose.rotation.inverse() * Vec3::new(0.0, -2.0, 0.2);
        sprite.color = if defense.integrity > 0.0 {
            Color::srgba(0.26, 0.32, 0.24, 0.85)
        } else {
            Color::NONE
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn southern_objects_draw_in_front() {
        assert!(depth(-32.0) > depth(32.0));
    }
}
