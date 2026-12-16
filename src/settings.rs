use bevy::{prelude::*, ui::UiScale};

const DEFAULT_ZOOM: f32 = 0.4;
const MIN_ZOOM: f32 = 0.2;
const MAX_ZOOM: f32 = 1.5;
const MIN_UI_SCALE: f32 = 0.75;
const MAX_UI_SCALE: f32 = 1.5;

#[derive(Resource, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct GameSettings {
    pub zoom: f32,
    pub ui_scale: f32,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            zoom: DEFAULT_ZOOM,
            ui_scale: 1.0,
        }
    }
}

impl GameSettings {
    fn clamp(&mut self) {
        self.zoom = self.zoom.clamp(MIN_ZOOM, MAX_ZOOM);
        self.ui_scale = self.ui_scale.clamp(MIN_UI_SCALE, MAX_UI_SCALE);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn read() -> Option<String> {
    std::fs::read_to_string("ruckshot-settings.json").ok()
}

#[cfg(target_arch = "wasm32")]
fn read() -> Option<String> {
    web_sys::window()?
        .local_storage()
        .ok()??
        .get_item("ruckshot-settings-v1")
        .ok()?
}

#[cfg(not(target_arch = "wasm32"))]
fn write(value: &str) {
    if std::fs::write("ruckshot-settings.tmp", value).is_ok() {
        let _ = std::fs::rename("ruckshot-settings.tmp", "ruckshot-settings.json");
    }
}

#[cfg(target_arch = "wasm32")]
fn write(value: &str) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item("ruckshot-settings-v1", value);
    }
}

fn save(settings: &GameSettings) {
    if let Ok(value) = serde_json::to_string(settings) {
        write(&value);
    }
}

pub fn restore(
    mut settings: ResMut<GameSettings>,
    mut ui_scale: ResMut<UiScale>,
    mut cameras: Query<&mut Projection, With<Camera2d>>,
) {
    if let Some(value) = read()
        && let Ok(saved) = serde_json::from_str::<GameSettings>(&value)
    {
        *settings = saved;
    }
    settings.clamp();
    ui_scale.0 = settings.ui_scale;
    for mut projection in &mut cameras {
        if let Projection::Orthographic(orthographic) = &mut *projection {
            orthographic.scale = settings.zoom;
        }
    }
    save(&settings);
}

pub fn input(
    keys: Res<ButtonInput<KeyCode>>,
    mut settings: ResMut<GameSettings>,
    mut ui_scale: ResMut<UiScale>,
    mut cameras: Query<&mut Projection, With<Camera2d>>,
) {
    let mut changed = false;
    if keys.just_pressed(KeyCode::Equal) {
        settings.zoom = (settings.zoom - 0.05).max(MIN_ZOOM);
        changed = true;
    }
    if keys.just_pressed(KeyCode::Minus) {
        settings.zoom = (settings.zoom + 0.05).min(MAX_ZOOM);
        changed = true;
    }
    if keys.just_pressed(KeyCode::Digit0) {
        settings.zoom = DEFAULT_ZOOM;
        changed = true;
    }
    if keys.just_pressed(KeyCode::BracketRight) {
        settings.ui_scale = (settings.ui_scale + 0.1).min(MAX_UI_SCALE);
        changed = true;
    }
    if keys.just_pressed(KeyCode::BracketLeft) {
        settings.ui_scale = (settings.ui_scale - 0.1).max(MIN_UI_SCALE);
        changed = true;
    }
    if changed {
        ui_scale.0 = settings.ui_scale;
        for mut projection in &mut cameras {
            if let Projection::Orthographic(orthographic) = &mut *projection {
                orthographic.scale = settings.zoom;
            }
        }
        save(&settings);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restored_settings_are_clamped_to_supported_ranges() {
        let mut settings = GameSettings {
            zoom: -2.0,
            ui_scale: 20.0,
        };
        settings.clamp();
        assert_eq!(settings.zoom, MIN_ZOOM);
        assert_eq!(settings.ui_scale, MAX_UI_SCALE);
    }

    #[test]
    fn zoom_and_ui_scale_survive_persistence_round_trip() {
        let settings = GameSettings {
            zoom: 0.65,
            ui_scale: 1.2,
        };
        let encoded = serde_json::to_string(&settings).unwrap();
        let restored: GameSettings = serde_json::from_str(&encoded).unwrap();
        assert_eq!(restored.zoom, settings.zoom);
        assert_eq!(restored.ui_scale, settings.ui_scale);
    }
}
