use bevy::prelude::*;

use crate::GameState;

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct Dodge {
    pub remaining: f32,
    cooldown: f32,
    pub charges: u8,
    pub capacity: u8,
    direction: Vec2,
}

impl Default for Dodge {
    fn default() -> Self {
        Self {
            remaining: 0.0,
            cooldown: 0.0,
            direction: Vec2::ZERO,
            charges: 1,
            capacity: 1,
        }
    }
}

#[derive(Resource, Default)]
pub struct PlayerCommand {
    pub movement: Vec2,
    pub aim: Option<Vec2>,
    pub dodge: bool,
}

pub struct ControlsPlugin;

impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerCommand>()
            .add_systems(PreUpdate, sample_input.run_if(in_state(GameState::Playing)))
            .add_systems(
                FixedUpdate,
                move_player.run_if(in_state(GameState::Playing)),
            );
    }
}

fn sample_input(
    keys: Res<ButtonInput<KeyCode>>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    mut command: ResMut<PlayerCommand>,
) {
    let axis = |positive, negative| {
        f32::from(u8::from(keys.pressed(positive))) - f32::from(u8::from(keys.pressed(negative)))
    };
    command.movement = Vec2::new(
        axis(KeyCode::KeyD, KeyCode::KeyA),
        axis(KeyCode::KeyW, KeyCode::KeyS),
    )
    .normalize_or_zero();
    command.dodge |= keys.just_pressed(KeyCode::Space);
    command.aim = windows
        .iter()
        .next()
        .and_then(Window::cursor_position)
        .and_then(|cursor| {
            let (camera, transform) = cameras.iter().next()?;
            camera.viewport_to_world_2d(transform, cursor).ok()
        });
}

fn move_player(
    time: Res<Time<Fixed>>,
    mut command: ResMut<PlayerCommand>,
    loadout: Res<crate::equipment::Loadout>,
    build: Res<crate::augments::RunBuild>,
    world: Res<crate::world_view::ActiveRegion>,
    mut players: Query<(&mut Transform, &mut Dodge), With<Player>>,
) {
    let dt = time.delta_secs();
    for (mut transform, mut dodge) in &mut players {
        let capacity = 1 + build.ranks[4];
        if capacity > dodge.capacity {
            dodge.charges += capacity - dodge.capacity;
        }
        dodge.capacity = capacity;
        dodge.charges = dodge.charges.min(capacity);
        if dodge.charges < capacity {
            dodge.cooldown = (dodge.cooldown - dt).max(0.0);
            if dodge.cooldown == 0.0 {
                dodge.charges += 1;
                dodge.cooldown = 0.65 / build.dodge_factor();
            }
        }
        if command.dodge && dodge.charges > 0 && dodge.remaining == 0.0 {
            if dodge.charges == capacity {
                dodge.cooldown = 0.65 / build.dodge_factor();
            }
            dodge.charges -= 1;
            dodge.direction = if command.movement != Vec2::ZERO {
                command.movement
            } else {
                (transform.rotation * Vec3::X).truncate()
            };
            dodge.remaining = 0.18;
        }
        let rolling = dodge.remaining > 0.0;
        let velocity = if rolling {
            dodge.direction * 420.0 * loadout.dodge_factor()
        } else {
            command.movement * 180.0 * loadout.movement_factor() * build.speed_factor()
        };
        transform.translation = world
            .slide(transform.translation.truncate(), velocity * dt, 12.0)
            .extend(transform.translation.z);
        dodge.remaining = (dodge.remaining - dt).max(0.0);
        if let Some(aim) = command.aim {
            let direction = aim - transform.translation.truncate();
            if direction.length_squared() > 0.0 {
                transform.rotation = Quat::from_rotation_z(direction.y.atan2(direction.x));
            }
        }
    }
    command.dodge = false;
}
