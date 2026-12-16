use bevy::prelude::*;

use crate::{GameState, equipment::Loadout, hud::Icons, items::Stack, stash::Stash};

#[derive(Component)]
struct StashUi;

#[derive(Component, Clone, Copy)]
enum StashAction {
    Deposit(usize),
    Withdraw(usize),
}

pub struct StashUiPlugin;

impl Plugin for StashUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (interact, draw, responsive).chain());
    }
}

fn responsive(
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut panels: Query<&mut Node, With<StashUi>>,
) {
    let narrow = windows
        .iter()
        .next()
        .is_some_and(|window| window.width() < 700.0);
    for mut panel in &mut panels {
        panel.left = Val::Percent(if narrow { 4.0 } else { 51.0 });
        panel.right = Val::Px(if narrow { 16.0 } else { 16.0 });
        panel.top = Val::Percent(if narrow { 48.0 } else { 12.0 });
        panel.bottom = Val::Percent(if narrow { 18.0 } else { 18.0 });
    }
}

fn interact(
    state: Res<State<GameState>>,
    buttons: Query<(&Interaction, &StashAction), Changed<Interaction>>,
    mut stash: ResMut<Stash>,
    mut loadout: ResMut<Loadout>,
) {
    if *state.get() != GameState::Menu {
        return;
    }
    for (interaction, action) in &buttons {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match action {
            StashAction::Deposit(index) => {
                crate::stash::deposit_at(&mut stash, &mut loadout, *index)
            }
            StashAction::Withdraw(index) => {
                crate::stash::withdraw_at(&mut stash, &mut loadout, *index)
            }
        };
    }
}

fn draw(
    mut commands: Commands,
    state: Res<State<GameState>>,
    stash: Res<Stash>,
    loadout: Res<Loadout>,
    icons: Option<Res<Icons>>,
    old: Query<Entity, With<StashUi>>,
) {
    if !state.is_changed() && !stash.is_changed() && !loadout.is_changed() {
        return;
    }
    for entity in &old {
        commands.entity(entity).despawn();
    }
    if *state.get() != GameState::Menu {
        return;
    }
    let Some(icons) = icons else { return };
    commands
        .spawn((
            StashUi,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(51.0),
                right: Val::Px(16.0),
                top: Val::Percent(12.0),
                bottom: Val::Percent(18.0),
                padding: UiRect::all(Val::Px(14.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                ..default()
            },
            GlobalZIndex(11),
            BackgroundColor(Color::srgba(0.07, 0.10, 0.11, 0.94)),
        ))
        .with_children(|root| {
            root.spawn((Text::new("FIELD STASH  ·  click to transfer"), TextFont::from_font_size(18.0)));
            root.spawn((Text::new("Banked"), TextFont::from_font_size(14.0)));
            root.spawn(Node { flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap, column_gap: Val::Px(5.0), row_gap: Val::Px(5.0), ..default() })
                .with_children(|rows| {
                    for (index, stack) in stash.items.iter().copied().enumerate() {
                        stash_row(rows, &icons, stack, StashAction::Withdraw(index));
                    }
                    if stash.items.is_empty() {
                        rows.spawn((Text::new("No banked items yet"), TextFont::from_font_size(12.0)));
                    }
                });
            root.spawn((Text::new("Carried"), TextFont::from_font_size(14.0)));
            root.spawn(Node { flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap, column_gap: Val::Px(5.0), row_gap: Val::Px(5.0), ..default() })
                .with_children(|rows| {
                    for (index, placement) in loadout.storage.entries().iter().enumerate() {
                        stash_row(rows, &icons, placement.stack, StashAction::Deposit(index));
                    }
                    if loadout.storage.entries().is_empty() {
                        rows.spawn((Text::new("Pack is empty"), TextFont::from_font_size(12.0)));
                    }
                });
            root.spawn((Text::new("Hotbar assignment: open inventory, hover an item, then Ctrl + 1–4. Use slots with 4–7."), TextFont::from_font_size(11.0)));
        });
}

fn stash_row(parent: &mut ChildSpawnerCommands, icons: &Icons, stack: Stack, action: StashAction) {
    parent
        .spawn((
            action,
            Button,
            Node {
                width: Val::Px(94.0),
                min_height: Val::Px(44.0),
                padding: UiRect::all(Val::Px(4.0)),
                align_items: AlignItems::Center,
                column_gap: Val::Px(5.0),
                ..default()
            },
            BackgroundColor(Color::srgb(0.20, 0.27, 0.29)),
        ))
        .with_children(|row| {
            row.spawn((
                ImageNode::new(icons.item(stack.item)),
                Node {
                    width: Val::Px(24.0),
                    height: Val::Px(24.0),
                    ..default()
                },
            ));
            row.spawn((
                Text::new(format!("{} ×{}", stack.item.definition().name, stack.count)),
                TextFont::from_font_size(11.0),
            ));
        });
}
