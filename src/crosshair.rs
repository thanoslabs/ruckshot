use bevy::{prelude::*, window::PrimaryWindow};

use crate::{GameState, inventory_ui::InventoryView};

pub struct CrosshairPlugin;

#[derive(Component)]
struct Crosshair;

impl Plugin for CrosshairPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(Update, follow_cursor);
    }
}

fn setup(mut commands: Commands, images: Option<ResMut<Assets<Image>>>) {
    let Some(mut images) = images else {
        return;
    };
    let mut data = vec![0; 16 * 16 * 4];
    for y in 0..16 {
        for x in 0..16 {
            let dx = (x as i32 * 2 - 15).abs();
            let dy = (y as i32 * 2 - 15).abs();
            let arm = (dx <= 3 && (5..=13).contains(&dy)) || (dy <= 3 && (5..=13).contains(&dx));
            let outline =
                (dx <= 5 && (3..=15).contains(&dy)) || (dy <= 5 && (3..=15).contains(&dx));
            let color = if arm {
                [235, 238, 218, 255]
            } else if outline {
                [20, 25, 24, 255]
            } else {
                [0, 0, 0, 0]
            };
            let offset = (y * 16 + x) * 4;
            data[offset..offset + 4].copy_from_slice(&color);
        }
    }
    let image = images.add(crate::art::image(data, false));
    commands.spawn((
        Crosshair,
        ImageNode::new(image),
        Node {
            position_type: PositionType::Absolute,
            width: Val::Px(24.0),
            height: Val::Px(24.0),
            ..default()
        },
        GlobalZIndex(100),
        bevy::ui::FocusPolicy::Pass,
        Visibility::Hidden,
    ));
}

fn follow_cursor(
    state: Res<State<GameState>>,
    inventory: Res<InventoryView>,
    scale: Res<bevy::ui::UiScale>,
    build: Res<crate::augments::RunBuild>,
    extraction: Res<crate::extraction::Extraction>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut crosshairs: Query<(&mut Node, &mut Visibility), With<Crosshair>>,
) {
    let Some(mut window) = windows.iter_mut().next() else {
        return;
    };
    let cursor = window.cursor_position();
    let active = *state.get() == GameState::Playing
        && !inventory.open
        && (build.choices.is_empty() || extraction.active.is_some())
        && window.focused
        && cursor.is_some()
        && !crosshairs.is_empty();
    window.cursor_options.visible = !active;
    for (mut node, mut visibility) in &mut crosshairs {
        *visibility = if active {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if let Some(position) = cursor {
            node.left = Val::Px(position.x / scale.0 - 12.0);
            node.top = Val::Px(position.y / scale.0 - 12.0);
        }
    }
}
