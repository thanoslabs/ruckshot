use bevy::prelude::*;

mod arena;
mod art;
mod augments;
pub mod combat;
mod controls;
mod crosshair;
pub mod equipment;
mod expedition;
mod extraction;
mod hud;
pub mod inventory;
mod inventory_ui;
pub mod items;
mod minimap;
pub mod patterns;
mod playtest;
mod seed;
mod stash;
mod stash_ui;
mod weapons;
pub mod world;
mod world_view;
use controls::{ControlsPlugin, Dodge, Player};

#[derive(States, Default, Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum GameState {
    #[default]
    Loading,
    Menu,
    Playing,
    Paused,
    Victory,
    Defeat,
}

pub struct FoundationPlugin;

impl Plugin for FoundationPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>()
            .init_resource::<equipment::Loadout>()
            .init_resource::<augments::RunBuild>()
            .init_resource::<extraction::Extraction>()
            .init_resource::<expedition::Expedition>()
            .init_resource::<seed::SeedSelection>()
            .init_resource::<stash::Stash>()
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            .insert_resource(ClearColor(Color::srgb(0.08, 0.10, 0.13)))
            .add_plugins((
                ControlsPlugin,
                augments::AugmentPlugin,
                weapons::WeaponsPlugin,
                combat::CombatPlugin,
                arena::ArenaPlugin,
                inventory_ui::InventoryPlugin,
                playtest::PlaytestPlugin,
                world_view::WorldPlugin,
                minimap::MinimapPlugin,
                hud::HudPlugin,
                crosshair::CrosshairPlugin,
                stash_ui::StashUiPlugin,
            ))
            .add_systems(Startup, (setup, stash::restore))
            .add_systems(
                Update,
                (
                    art::animate_player,
                    art::equipment_visuals,
                    art::weapon_visuals,
                    art::armor_visuals,
                    art::sort_player,
                ),
            )
            .add_systems(OnEnter(GameState::Victory), stash::bank)
            .add_systems(OnEnter(GameState::Defeat), stash::lose)
            .add_systems(Update, stash::prepare.run_if(in_state(GameState::Menu)))
            .add_systems(OnEnter(GameState::Loading), finish_loading)
            .add_systems(Update, (state_controls, camera_zoom))
            .add_systems(
                Update,
                expedition::elapsed.run_if(in_state(GameState::Playing)),
            )
            .add_systems(Update, seed::edit_seed.run_if(in_state(GameState::Menu)));
    }
}

fn setup(mut commands: Commands, images: Option<ResMut<Assets<Image>>>) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scale: 0.4,
            ..OrthographicProjection::default_2d()
        }),
    ));
    let art = images.map(|mut images| art::PixelArt::new(&mut images));
    commands
        .spawn((
            Player,
            Dodge::default(),
            combat::Health(100.0),
            combat::Defense::starter(),
            Sprite::from_color(Color::NONE, Vec2::splat(24.0)),
        ))
        .with_children(|parent| {
            if let Some(art) = &art {
                parent.spawn((
                    art::PlayerShadow,
                    Sprite::from_color(Color::srgba(0.0, 0.0, 0.0, 0.22), Vec2::new(22.0, 7.0)),
                    Transform::from_xyz(0.0, -10.0, -0.1),
                ));
                parent.spawn((
                    art::PlayerPack,
                    Sprite::from_color(Color::srgb(0.34, 0.29, 0.20), Vec2::new(12.0, 12.0)),
                    Transform::from_xyz(-6.0, 0.0, 0.05),
                ));
                parent.spawn((
                    art::PlayerArmor,
                    Sprite::from_color(Color::NONE, Vec2::new(13.0, 7.0)),
                    Transform::from_xyz(0.0, -2.0, 0.2),
                ));
                parent.spawn((
                    art::PlayerBody,
                    Sprite {
                        image: art.player[0].clone(),
                        custom_size: Some(Vec2::splat(36.0)),
                        ..default()
                    },
                    Transform::from_xyz(0.0, 5.0, 0.1),
                ));
            }
            parent.spawn((
                art::PlayerWeapon,
                Sprite::from_color(Color::srgb(0.85, 0.9, 0.92), Vec2::new(18.0, 6.0)),
                Transform::from_xyz(14.0, 0.0, 0.5),
            ));
        });
    if let Some(art) = art {
        commands.insert_resource(art);
    }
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
        GameState::Playing if keys.just_pressed(KeyCode::KeyT) => next.set(GameState::Defeat),
        GameState::Playing if keys.just_pressed(KeyCode::Escape) => next.set(GameState::Paused),
        GameState::Victory | GameState::Defeat if keys.just_pressed(KeyCode::Enter) => {
            next.set(GameState::Menu);
        }
        GameState::Paused if keys.just_pressed(KeyCode::Escape) => next.set(GameState::Playing),
        _ => {}
    }
}

fn camera_zoom(
    keys: Res<ButtonInput<KeyCode>>,
    mut cameras: Query<&mut Projection, With<Camera2d>>,
) {
    for mut projection in &mut cameras {
        if let Projection::Orthographic(ortho) = &mut *projection {
            if keys.just_pressed(KeyCode::Equal) {
                ortho.scale = (ortho.scale - 0.05).max(0.25);
            }
            if keys.just_pressed(KeyCode::Minus) {
                ortho.scale = (ortho.scale + 0.05).min(1.5);
            }
            if keys.just_pressed(KeyCode::Digit0) {
                ortho.scale = 0.4;
            }
        }
    }
}
