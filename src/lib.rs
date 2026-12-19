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
mod settings;
mod stash;
mod stash_ui;
mod ui;
mod weapons;
pub mod world;
mod world_view;
use controls::{ControlsPlugin, Dodge, Knockback, Player};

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
            .configure_sets(
                FixedUpdate,
                controls::GameplaySimulation.run_if(ui::not_picking),
            )
            .init_resource::<equipment::Loadout>()
            .init_resource::<augments::RunBuild>()
            .init_resource::<extraction::Extraction>()
            .init_resource::<expedition::Expedition>()
            .init_resource::<seed::SeedSelection>()
            .init_resource::<stash::Stash>()
            .init_resource::<settings::GameSettings>()
            .init_resource::<bevy::ui::UiScale>()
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
            .add_systems(
                Startup,
                (ui::install, setup, stash::restore, settings::restore).chain(),
            )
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
            .add_systems(PreUpdate, ui::fit)
            .add_systems(OnEnter(GameState::Menu), reset_overlays)
            .add_systems(OnEnter(GameState::Victory), stash::bank)
            .add_systems(OnEnter(GameState::Defeat), stash::lose)
            .add_systems(Update, stash::prepare.run_if(in_state(GameState::Menu)))
            .add_systems(OnEnter(GameState::Loading), finish_loading)
            .add_systems(Update, (state_controls, settings::input, ui::highlight))
            .add_systems(
                Update,
                expedition::elapsed
                    .run_if(in_state(GameState::Playing))
                    .run_if(controls::simulation_active)
                    .run_if(ui::not_picking),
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
            Knockback::default(),
            combat::Health(100.0),
            combat::Defense::starter(),
            Sprite::from_color(Color::NONE, Vec2::splat(24.0)),
        ))
        .with_children(|parent| {
            if let Some(art) = &art {
                parent.spawn((
                    art::PlayerShadow,
                    Sprite {
                        image: art.shadow.clone(),
                        ..Sprite::from_color(Color::srgba(1., 1., 1., 0.5), Vec2::new(24., 7.5))
                    },
                    Transform::from_xyz(0.0, -10.0, -0.1),
                ));
                parent.spawn((
                    art::PlayerPack,
                    Sprite::from_image(art.pack.clone()),
                    Transform::from_xyz(-6.0, 0.0, 0.05),
                ));
                parent.spawn((
                    art::PlayerArmor,
                    Sprite {
                        image: art.vest.clone(),
                        ..Sprite::from_color(Color::NONE, Vec2::new(12.0, 7.0))
                    },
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

fn reset_overlays(
    mut build: ResMut<augments::RunBuild>,
    mut view: ResMut<inventory_ui::InventoryView>,
) {
    *build = default();
    *view = default();
}

#[cfg(test)]
mod ui_tests {
    use super::*;
    use bevy::state::app::StatesPlugin;

    fn playing() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<ButtonInput<KeyCode>>()
            .add_plugins(FoundationPlugin);
        app.update();
        app.update();
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        app.update();
        app.update();
        let world = app.world_mut();
        world
            .query_filtered::<&mut combat::Health, With<Player>>()
            .single_mut(world)
            .unwrap()
            .0 = 50.;
        let mut build = world.resource_mut::<augments::RunBuild>();
        build.pending = 1;
        build.choices = vec![0, 1, 2];
        app
    }

    #[test]
    fn upgrade_key_does_not_also_consume_the_medkit() {
        let mut app = playing();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Digit4);
        app.update();
        let world = app.world();
        assert_eq!(world.resource::<augments::RunBuild>().ranks[0], 1);
        assert_eq!(
            world
                .resource::<equipment::Loadout>()
                .storage
                .count(items::ItemId::Medkit),
            2
        );
    }

    #[test]
    fn deferred_upgrade_leaves_healing_available_during_extraction() {
        let mut app = playing();
        let world = app.world_mut();
        world.resource_mut::<extraction::Extraction>().active = Some(1);
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Digit4);
        world.run_schedule(Update);
        assert_eq!(world.resource::<augments::RunBuild>().ranks[0], 0);
        assert_eq!(
            world
                .resource::<equipment::Loadout>()
                .storage
                .count(items::ItemId::Medkit),
            1
        );
    }
}
