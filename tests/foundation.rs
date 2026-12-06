use bevy::{prelude::*, state::app::StatesPlugin};
use ruckshot::{FoundationPlugin, GameState};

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
