use bevy::prelude::*;

mod arena;
pub mod combat;
mod controls;
pub mod equipment;
pub mod inventory;
mod inventory_ui;
pub mod items;
pub mod patterns;
mod weapons;
use controls::{ControlsPlugin, Dodge, Player};

#[derive(States, Default, Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum GameState {
    #[default]
    Loading,
    Menu,
    Playing,
    Paused,
}

pub struct FoundationPlugin;

impl Plugin for FoundationPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>()
            .init_resource::<equipment::Loadout>()
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            .insert_resource(ClearColor(Color::srgb(0.08, 0.10, 0.13)))
            .add_plugins((
                ControlsPlugin,
                weapons::WeaponsPlugin,
                combat::CombatPlugin,
                arena::ArenaPlugin,
                inventory_ui::InventoryPlugin,
            ))
            .add_systems(Startup, setup)
            .add_systems(OnEnter(GameState::Loading), finish_loading)
            .add_systems(Update, state_controls);
    }
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn((
        Player,
        Dodge::default(),
        combat::Health(100.0),
        combat::Defense::starter(),
        Sprite::from_color(Color::srgb(0.6, 0.8, 0.6), Vec2::splat(24.0)),
    ));
}

fn finish_loading(mut next: ResMut<NextState<GameState>>) {
    next.set(GameState::Menu);
}

fn state_controls(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameState>>,
    mut next: ResMut<NextState<GameState>>,
) {
    match state.get() {
        GameState::Menu if keys.just_pressed(KeyCode::Enter) => next.set(GameState::Playing),
        GameState::Playing if keys.just_pressed(KeyCode::Escape) => next.set(GameState::Paused),
        GameState::Paused if keys.just_pressed(KeyCode::Escape) => next.set(GameState::Playing),
        _ => {}
    }
}
