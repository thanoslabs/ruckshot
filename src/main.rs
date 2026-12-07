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
                        #[cfg(target_arch = "wasm32")]
                        canvas: Some("#ruckshot".into()),
                        #[cfg(target_arch = "wasm32")]
                        fit_canvas_to_parent: true,
                        #[cfg(target_arch = "wasm32")]
                        prevent_default_event_handling: true,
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
