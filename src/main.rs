use bevy::prelude::*;
use ruckshot::FoundationPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Ruckshot".into(),
                resolution: (960., 540.).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(FoundationPlugin)
        .run();
}
