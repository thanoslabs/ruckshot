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
    pub player: [Handle<Image>; 9],
    pub guns: [Handle<Image>; 3],
    pub pack: Handle<Image>,
    pub vest: Handle<Image>,
    pub shadow: Handle<Image>,
    terrain: [Handle<Image>; 14],
    pub foes: [Handle<Image>; 5],
    pub cover: Handle<Image>,
    pub cache: Handle<Image>,
    pub drop_icon: Handle<Image>,
    pub pad: Handle<Image>,
    pub zone: Handle<Image>,
    pub shot: Handle<Image>,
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
        let frames: [&[u8]; 9] = [
            include_bytes!("../assets/player/civvie.png"),
            include_bytes!("../assets/player/walk1.png"),
            include_bytes!("../assets/player/walk2.png"),
            include_bytes!("../assets/player/side.png"),
            include_bytes!("../assets/player/side1.png"),
            include_bytes!("../assets/player/side2.png"),
            include_bytes!("../assets/player/rear.png"),
            include_bytes!("../assets/player/rear1.png"),
            include_bytes!("../assets/player/rear2.png"),
        ];
        let mut load = |bytes: &[u8]| {
            images.add(
                Image::from_buffer(
                    bytes,
                    bevy::image::ImageType::Extension("png"),
                    bevy::image::CompressedImageFormats::NONE,
                    true,
                    ImageSampler::Descriptor(ImageSamplerDescriptor::nearest()),
                    RenderAssetUsages::default(),
                )
                .expect("embedded sprite must decode"),
            )
        };
        let player = frames.map(&mut load);
        macro_rules! field {
            ($name:literal) => {
                load(include_bytes!(concat!("../assets/field/", $name, ".png")))
            };
        }
        Self {
            player,
            guns: [
                load(include_bytes!("../assets/player/pistol.png")),
                load(include_bytes!("../assets/player/smg.png")),
                load(include_bytes!("../assets/player/shotgun.png")),
            ],
            pack: load(include_bytes!("../assets/player/pack.png")),
            vest: load(include_bytes!("../assets/player/vest.png")),
            shadow: load(include_bytes!("../assets/player/shadow.png")),
            terrain: [
                field!("ground0"),
                field!("ground1"),
                field!("ground2"),
                field!("ground3"),
                field!("road0"),
                field!("road1"),
                field!("road2"),
                field!("road3"),
                field!("floor0"),
                field!("floor1"),
                field!("floor2"),
                field!("floor3"),
                field!("cap"),
                field!("door"),
            ],
            wall_face: field!("face"),
            foes: [
                field!("raider"),
                field!("crawler"),
                field!("spire"),
                field!("warden"),
                field!("oracle"),
            ],
            cover: field!("cover"),
            cache: field!("cache"),
            drop_icon: field!("drop"),
            pad: field!("pad"),
            zone: field!("zone"),
            shot: field!("shot"),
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

    pub fn terrain_sprite(&self, tile: Tile, size: Vec2, row: usize) -> Sprite {
        let index = match tile {
            Tile::Ground => row % 4,
            Tile::Road => 4 + row % 4,
            Tile::Floor => 8 + row % 4,
            Tile::Wall => 12,
            Tile::Door => 13,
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

#[derive(bevy::ecs::system::SystemParam)]
pub struct PlayerMotion<'w> {
    time: Res<'w, Time>,
    state: Res<'w, State<GameState>>,
    input: Res<'w, PlayerCommand>,
}
#[derive(Clone, Copy, PartialEq)]
enum View {
    Front,
    Side,
    Rear,
}
struct Pose {
    view: View,
    left: bool,
    step: usize,
    bob: f32,
}
impl PlayerMotion<'_> {
    fn pose(&self, transform: &Transform) -> Pose {
        let moving = *self.state.get() == GameState::Playing && self.input.movement != Vec2::ZERO;
        let facing = if moving {
            self.input.movement
        } else {
            (transform.rotation * Vec3::X).truncate()
        };
        let view = if facing.y > facing.x.abs() {
            View::Rear
        } else if facing.x.abs() > facing.y.abs() {
            View::Side
        } else {
            View::Front
        };
        let step = if moving {
            [1, 0, 2, 0][(self.time.elapsed_secs() * 14.) as usize % 4]
        } else {
            0
        };
        Pose {
            view,
            left: facing.x < 0.,
            step,
            bob: if moving && step == 0 { 1.5 } else { 0. },
        }
    }
}
pub fn animate_player(
    art: Option<Res<PixelArt>>,
    motion: PlayerMotion,
    feedback: Res<CombatFeedback>,
    player: BodyPlayer,
    mut bodies: Query<(&mut Transform, &mut Sprite), With<PlayerBody>>,
) {
    let Some(art) = art else { return };
    let Some((pose, dodge)) = player.iter().next() else {
        return;
    };
    let frame = motion.pose(pose);
    for (mut body, mut sprite) in &mut bodies {
        body.rotation = pose.rotation.inverse();
        body.translation = pose.rotation.inverse() * Vec3::new(0.0, 5.0 + frame.bob, 0.1);
        sprite.image = art.player[frame.view as usize * 3 + frame.step].clone();
        sprite.flip_x = frame.left;
        sprite.color = if feedback.hit_flash_active() {
            Color::srgb(2.5, 0.45, 0.45)
        } else if dodge.is_invulnerable() {
            if ((motion.time.elapsed_secs() * 30.0) as u32).is_multiple_of(2) {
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
    motion: PlayerMotion,
    loadout: Res<crate::equipment::Loadout>,
    player: PackPlayer,
    mut packs: PackSprites,
    mut shadows: ShadowSprites,
) {
    let Some(pose) = player.iter().next() else {
        return;
    };
    let frame = motion.pose(pose);
    let inverse = pose.rotation.inverse();
    for (mut transform, mut sprite) in &mut packs {
        let size = match loadout.pack {
            crate::items::ItemId::Hauler => 20.0,
            crate::items::ItemId::Field => 16.0,
            _ => 12.0,
        };
        sprite.custom_size = Some(Vec2::new(size, 12.0));
        transform.rotation = inverse;
        let (x, z) = match frame.view {
            View::Rear => (0., 0.25),
            View::Side => (if frame.left { 9. } else { -9. }, 0.05),
            View::Front => (0., 0.05),
        };
        transform.translation = inverse * Vec3::new(x, -4.0 + frame.bob, z);
    }
    for mut transform in &mut shadows {
        transform.rotation = inverse;
        transform.translation = inverse * Vec3::new(0.0, -12.0, -0.1);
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
    art: Option<Res<PixelArt>>,
    player: Query<&Transform, (With<Player>, Without<PlayerWeapon>)>,
    mut weapons: Query<(&mut Sprite, &mut Transform), With<PlayerWeapon>>,
) {
    let Some(art) = art else { return };
    let Some(player) = player.iter().next() else {
        return;
    };
    let length = match arsenal.selected {
        1 => 28.0,
        2 => 34.0,
        _ => 20.0,
    };
    for (mut sprite, mut pose) in &mut weapons {
        sprite.image = art.guns[arsenal.selected].clone();
        sprite.custom_size = Some(Vec2::new(length, length));
        sprite.color = Color::WHITE;
        sprite.flip_y = (player.rotation * Vec3::X).x < 0.0;
        pose.translation.x = 9.0 + length * 0.5;
    }
}

pub fn armor_visuals(
    motion: PlayerMotion,
    player: ArmorPlayer,
    mut armor: Query<(&mut Transform, &mut Sprite), With<PlayerArmor>>,
) {
    let Some((pose, defense)) = player.iter().next() else {
        return;
    };
    let frame = motion.pose(pose);
    for (mut transform, mut sprite) in &mut armor {
        transform.rotation = pose.rotation.inverse();
        transform.translation = pose.rotation.inverse() * Vec3::new(0.0, -5.5 + frame.bob, 0.2);
        sprite.color = if defense.integrity > 0.0 && frame.view == View::Front {
            Color::WHITE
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
