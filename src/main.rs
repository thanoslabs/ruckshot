use bevy::{
    diagnostic::{EntityCountDiagnosticsPlugin, FrameTimeDiagnosticsPlugin, LogDiagnosticsPlugin},
    prelude::*,
};
use ruckshot::FoundationPlugin;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Ruckshot".into(),
                        resolution: (960., 540.).into(),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins((
            FoundationPlugin,
            FrameTimeDiagnosticsPlugin::default(),
            EntityCountDiagnosticsPlugin,
            LogDiagnosticsPlugin::default(),
        ))
        .run();
}
