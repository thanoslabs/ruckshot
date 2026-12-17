use bevy::prelude::*;

use crate::GameState;

const WALK_SPEED: f32 = 180.0;
const DODGE_SPEED: f32 = 420.0;
const DODGE_DURATION: f32 = 0.18;
const DODGE_RECHARGE: f32 = 0.65;
const KNOCKBACK_DECAY: f32 = 8.0;
const MAX_KNOCKBACK_SPEED: f32 = 520.0;
const HITSTOP_DURATION: f32 = 0.045;
const HIT_FLASH_DURATION: f32 = 0.14;
const CAMERA_SHAKE_DURATION: f32 = 0.16;
const CAMERA_SHAKE_STRENGTH: f32 = 3.0;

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

impl Dodge {
    pub fn is_invulnerable(&self) -> bool {
        self.remaining > 0.0
    }

    fn update_capacity(&mut self, capacity: u8) {
        if capacity > self.capacity {
            self.charges = self.charges.saturating_add(capacity - self.capacity);
        }
        self.capacity = capacity.max(1);
        self.charges = self.charges.min(self.capacity);
    }

    fn recharge(&mut self, dt: f32, recharge_factor: f32) {
        if self.charges >= self.capacity {
            return;
        }
        self.cooldown = (self.cooldown - dt).max(0.0);
        if self.cooldown == 0.0 {
            self.charges += 1;
            self.cooldown = DODGE_RECHARGE / recharge_factor.max(0.01);
        }
    }

    fn start(&mut self, direction: Vec2, recharge_factor: f32) -> bool {
        if self.charges == 0 || self.is_invulnerable() {
            return false;
        }
        if self.charges == self.capacity {
            self.cooldown = DODGE_RECHARGE / recharge_factor.max(0.01);
        }
        self.charges -= 1;
        self.direction = direction.normalize_or_zero();
        self.remaining = DODGE_DURATION;
        true
    }

    fn advance(&mut self, dt: f32) {
        self.remaining = (self.remaining - dt).max(0.0);
    }

    fn direction(&self) -> Vec2 {
        self.direction
    }
}

#[derive(Component, Default)]
pub struct Knockback {
    velocity: Vec2,
}

impl Knockback {
    pub fn apply(&mut self, direction: Vec2, strength: f32) {
        self.velocity = (self.velocity + direction.normalize_or_zero() * strength.max(0.0))
            .clamp_length_max(MAX_KNOCKBACK_SPEED);
    }

    fn step(&mut self, dt: f32) -> Vec2 {
        let displacement = self.velocity * dt;
        self.velocity *= (-KNOCKBACK_DECAY * dt).exp();
        if self.velocity.length_squared() < 1.0 {
            self.velocity = Vec2::ZERO;
        }
        displacement
    }
}

#[derive(Resource, Default)]
pub struct CombatFeedback {
    hitstop_remaining: f32,
    hit_flash_remaining: f32,
    shake_remaining: f32,
    shake_elapsed: f32,
}

impl CombatFeedback {
    pub fn player_hit(&mut self) {
        self.hitstop_remaining = self.hitstop_remaining.max(HITSTOP_DURATION);
        self.hit_flash_remaining = self.hit_flash_remaining.max(HIT_FLASH_DURATION);
        self.shake_remaining = self.shake_remaining.max(CAMERA_SHAKE_DURATION);
        self.shake_elapsed = 0.0;
    }

    pub fn hit_flash_active(&self) -> bool {
        self.hit_flash_remaining > 0.0
    }

    pub fn simulation_is_running(&self) -> bool {
        self.hitstop_remaining <= 0.0
    }

    pub fn camera_offset(&self) -> Vec2 {
        if self.shake_remaining <= 0.0 {
            return Vec2::ZERO;
        }
        let fade = (self.shake_remaining / CAMERA_SHAKE_DURATION).clamp(0.0, 1.0);
        Vec2::new(
            (self.shake_elapsed * 91.0).sin(),
            (self.shake_elapsed * 67.0).cos(),
        ) * CAMERA_SHAKE_STRENGTH
            * fade
    }

    fn tick(&mut self, dt: f32) {
        self.hitstop_remaining = (self.hitstop_remaining - dt).max(0.0);
        self.hit_flash_remaining = (self.hit_flash_remaining - dt).max(0.0);
        self.shake_remaining = (self.shake_remaining - dt).max(0.0);
        self.shake_elapsed += dt;
    }
}

#[derive(Resource, Default)]
pub struct PlayerCommand {
    pub movement: Vec2,
    pub aim: Option<Vec2>,
    pub dodge: bool,
}

impl PlayerCommand {
    /// Set movement from any input adapter and cap it to unit length.
    pub fn set_movement(&mut self, movement: Vec2) {
        self.movement = movement.clamp_length_max(1.0);
    }

    /// Set the world-space point the player should face.
    pub fn set_aim(&mut self, aim: Option<Vec2>) {
        self.aim = aim;
    }

    /// Queue one dodge press until the next fixed simulation step.
    pub fn request_dodge(&mut self) {
        self.dodge = true;
    }
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GameplaySimulation;

pub fn simulation_active(feedback: Res<CombatFeedback>) -> bool {
    feedback.simulation_is_running()
}

pub struct ControlsPlugin;

impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerCommand>()
            .init_resource::<CombatFeedback>()
            .configure_sets(FixedUpdate, GameplaySimulation.run_if(simulation_active))
            .add_systems(PreUpdate, sample_input.run_if(in_state(GameState::Playing)))
            .add_systems(PreUpdate, tick_feedback)
            .add_systems(
                FixedUpdate,
                move_player
                    .in_set(GameplaySimulation)
                    .run_if(in_state(GameState::Playing)),
            );
    }
}

fn tick_feedback(time: Res<Time<Real>>, mut feedback: ResMut<CombatFeedback>) {
    feedback.tick(time.delta_secs());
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
    command.set_movement(Vec2::new(
        axis(KeyCode::KeyD, KeyCode::KeyA),
        axis(KeyCode::KeyW, KeyCode::KeyS),
    ));
    if keys.just_pressed(KeyCode::Space) {
        command.request_dodge();
    }
    command.set_aim(
        windows
            .iter()
            .next()
            .and_then(Window::cursor_position)
            .and_then(|cursor| {
                let (camera, transform) = cameras.iter().next()?;
                camera.viewport_to_world_2d(transform, cursor).ok()
            }),
    );
}

fn move_player(
    time: Res<Time<Fixed>>,
    mut command: ResMut<PlayerCommand>,
    loadout: Res<crate::equipment::Loadout>,
    build: Res<crate::augments::RunBuild>,
    world: Res<crate::world_view::ActiveRegion>,
    mut players: Query<(&mut Transform, &mut Dodge, &mut Knockback), With<Player>>,
) {
    let dt = time.delta_secs();
    for (mut transform, mut dodge, mut knockback) in &mut players {
        let capacity = 1_u8.saturating_add(build.ranks[4]);
        dodge.update_capacity(capacity);
        dodge.recharge(dt, build.dodge_factor());
        if command.dodge {
            let direction = if command.movement != Vec2::ZERO {
                command.movement
            } else {
                (transform.rotation * Vec3::X).truncate()
            };
            dodge.start(direction, build.dodge_factor());
        }
        let voluntary_velocity = if dodge.is_invulnerable() {
            dodge.direction() * DODGE_SPEED * loadout.dodge_factor()
        } else {
            command.movement * WALK_SPEED * loadout.movement_factor() * build.speed_factor()
        };
        let displacement = voluntary_velocity * dt + knockback.step(dt);
        transform.translation = world
            .slide(transform.translation.truncate(), displacement, 12.0)
            .extend(transform.translation.z);
        dodge.advance(dt);
        if let Some(aim) = command.aim {
            let direction = aim - transform.translation.truncate();
            if direction.length_squared() > 0.0 {
                transform.rotation = Quat::from_rotation_z(direction.y.atan2(direction.x));
            }
        }
    }
    command.dodge = false;
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;

    #[derive(Resource, Default)]
    struct FixedTicks(u32);

    fn count_fixed_tick(mut ticks: ResMut<FixedTicks>) {
        ticks.0 += 1;
    }

    #[test]
    fn movement_commands_are_capped_for_controller_neutral_diagonals() {
        let mut command = PlayerCommand::default();
        command.set_movement(Vec2::new(1.0, 1.0));
        assert!((command.movement.length() - 1.0).abs() < 0.0001);
        command.set_movement(Vec2::ZERO);
        assert_eq!(command.movement, Vec2::ZERO);
    }

    #[test]
    fn dodge_consumes_one_charge_and_has_a_fixed_invulnerability_window() {
        let mut dodge = Dodge::default();
        assert!(dodge.start(Vec2::Y, 1.0));
        assert_eq!(dodge.charges, 0);
        assert!(dodge.is_invulnerable());
        assert!(!dodge.start(Vec2::X, 1.0));
        dodge.advance(DODGE_DURATION);
        assert!(!dodge.is_invulnerable());
        assert_eq!(dodge.charges, 0);
    }

    #[test]
    fn knockback_is_applied_and_decays_without_affecting_input_commands() {
        let mut knockback = Knockback::default();
        knockback.apply(Vec2::X, 100.0);
        knockback.apply(Vec2::X, MAX_KNOCKBACK_SPEED);
        assert!(knockback.velocity.length() <= MAX_KNOCKBACK_SPEED);
        let initial_speed = knockback.velocity.length();
        assert!(knockback.step(0.1).x > 0.0);
        assert!(knockback.velocity.length() < initial_speed);
        let mut command = PlayerCommand::default();
        command.set_movement(Vec2::Y);
        assert_eq!(command.movement, Vec2::Y);
    }

    #[test]
    fn player_hit_requests_brief_hitstop_flash_and_camera_shake() {
        let mut feedback = CombatFeedback::default();
        assert!(feedback.simulation_is_running());
        feedback.player_hit();
        assert!(!feedback.simulation_is_running());
        assert!(feedback.hitstop_remaining > 0.0);
        assert!(feedback.hit_flash_active());
        assert_ne!(feedback.camera_offset(), Vec2::ZERO);
        feedback.tick(HITSTOP_DURATION);
        assert!(feedback.simulation_is_running());
        assert!(feedback.hitstop_remaining <= 0.0);
    }

    #[test]
    fn hitstop_pauses_the_gameplay_fixed_update_set() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .add_plugins(ControlsPlugin)
            .init_resource::<FixedTicks>()
            .add_systems(FixedUpdate, count_fixed_tick.in_set(GameplaySimulation));
        app.world_mut().run_schedule(FixedUpdate);
        let before_hit = app.world().resource::<FixedTicks>().0;
        assert!(before_hit > 0);

        app.world_mut()
            .resource_mut::<CombatFeedback>()
            .player_hit();
        app.world_mut().run_schedule(FixedUpdate);
        app.world_mut().run_schedule(FixedUpdate);
        assert_eq!(app.world().resource::<FixedTicks>().0, before_hit);

        app.world_mut()
            .resource_mut::<CombatFeedback>()
            .tick(HITSTOP_DURATION);
        app.world_mut().run_schedule(FixedUpdate);
        assert!(app.world().resource::<FixedTicks>().0 > before_hit);
    }
}
