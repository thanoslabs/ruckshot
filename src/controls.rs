use bevy::prelude::*;

use crate::GameState;

#[derive(Component)]
pub struct Player;

#[derive(Resource, Default)]
pub struct PlayerCommand {
    pub movement: Vec2,
    pub aim: Option<Vec2>,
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
    command: Res<PlayerCommand>,
    mut players: Query<&mut Transform, With<Player>>,
) {
    for mut transform in &mut players {
        transform.translation += (command.movement * 120.0 * time.delta_secs()).extend(0.0);
        if let Some(aim) = command.aim {
            let direction = aim - transform.translation.truncate();
            if direction.length_squared() > 0.0 {
                transform.rotation = Quat::from_rotation_z(direction.y.atan2(direction.x));
            }
        }
    }
}
