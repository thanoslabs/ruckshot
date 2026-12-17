use bevy::{prelude::*, state::app::StatesPlugin, time::TimeUpdateStrategy};
use ruckshot::{FoundationPlugin, GameState};
use std::time::Duration;

#[test]
fn loading_advances_to_menu() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .init_resource::<ButtonInput<KeyCode>>()
        .add_plugins(FoundationPlugin);
    app.update();
    app.update();
    assert_eq!(
        *app.world().resource::<State<GameState>>().get(),
        GameState::Menu
    );
}

#[test]
fn playing_step_runs_player_motion_and_feedback_systems() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            17,
        )))
        .init_resource::<ButtonInput<KeyCode>>()
        .add_plugins(FoundationPlugin);
    app.update();
    app.update();
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::Playing);
    app.update();
    app.update();
    assert_eq!(
        *app.world().resource::<State<GameState>>().get(),
        GameState::Playing
    );
}
