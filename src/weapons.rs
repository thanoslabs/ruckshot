use bevy::prelude::*;

use crate::{
    GameState,
    combat::{Damage, DamageKind, modified_value},
    controls::{GameplaySimulation, Player},
};

#[derive(Clone, Copy)]
struct Weapon {
    capacity: u32,
    interval: f32,
    reload: f32,
    pellets: u32,
    spread: f32,
    damage: f32,
}

const WEAPONS: [Weapon; 3] = [
    Weapon {
        capacity: 12,
        interval: 0.25,
        reload: 0.8,
        pellets: 1,
        spread: 0.0,
        damage: 20.0,
    },
    Weapon {
        capacity: 30,
        interval: 0.09,
        reload: 1.1,
        pellets: 1,
        spread: 0.0,
        damage: 9.0,
    },
    Weapon {
        capacity: 6,
        interval: 0.65,
        reload: 1.3,
        pellets: 7,
        spread: 0.32,
        damage: 8.0,
    },
];

#[derive(Resource)]
pub struct Arsenal {
    pub selected: usize,
    pub magazines: [u32; 3],
    cooldown: f32,
    pub(crate) reload: f32,
    pub(crate) reload_total: f32,
}

impl Default for Arsenal {
    fn default() -> Self {
        Self {
            selected: 0,
            magazines: [12, 30, 6],
            cooldown: 0.0,
            reload: 0.0,
            reload_total: 0.0,
        }
    }
}

#[derive(Component)]
pub struct Projectile {
    pub velocity: Vec2,
    pub damage: Damage,
    pub lifetime: f32,
    pub hostile: bool,
}

#[derive(Resource, Default)]
struct WeaponInput {
    fire: bool,
    reload: bool,
    select: Option<usize>,
}

pub struct WeaponsPlugin;

impl Plugin for WeaponsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Arsenal>()
            .init_resource::<WeaponInput>()
            .add_systems(PreUpdate, sample.run_if(in_state(GameState::Playing)))
            .add_systems(
                FixedUpdate,
                fire.in_set(GameplaySimulation)
                    .run_if(in_state(GameState::Playing)),
            );
    }
}

fn sample(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    mut input: ResMut<WeaponInput>,
    view: Res<crate::inventory_ui::InventoryView>,
    build: Res<crate::augments::RunBuild>,
    extraction: Res<crate::extraction::Extraction>,
) {
    if (!build.choices.is_empty() && extraction.active.is_none())
        || blocks_weapon_input(view.open, keys.just_pressed(KeyCode::Tab))
    {
        *input = WeaponInput::default();
        return;
    }
    input.fire = mouse.is_some_and(|mouse| mouse.pressed(MouseButton::Left));
    input.reload |= keys.just_pressed(KeyCode::KeyR);
    for (index, key) in [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3]
        .into_iter()
        .enumerate()
    {
        if keys.just_pressed(key) {
            input.select = Some(index);
        }
    }
}

fn blocks_weapon_input(inventory_open: bool, inventory_toggled: bool) -> bool {
    inventory_open || inventory_toggled
}

pub fn ammo_type(index: usize) -> crate::items::ItemId {
    if index == 2 {
        crate::items::ItemId::Shells
    } else {
        crate::items::ItemId::Ammo
    }
}

pub fn item_index(item: crate::items::ItemId) -> Option<usize> {
    match item {
        crate::items::ItemId::Pistol => Some(0),
        crate::items::ItemId::Smg => Some(1),
        crate::items::ItemId::Shotgun => Some(2),
        _ => None,
    }
}

fn fire(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    mut input: ResMut<WeaponInput>,
    mut arsenal: ResMut<Arsenal>,
    players: Query<(Entity, &Transform), With<Player>>,
    mut loadout: ResMut<crate::equipment::Loadout>,
    build: Res<crate::augments::RunBuild>,
) {
    let dt = time.delta_secs();
    arsenal.cooldown = (arsenal.cooldown - dt).max(0.0);
    if let Some(index) = input.select.take()
        && index != arsenal.selected
    {
        arsenal.selected = index;
        arsenal.reload = 0.0;
        arsenal.reload_total = 0.0;
    }
    let slot = arsenal.selected;
    let Some(i) = loadout.weapons.get(slot).copied().and_then(item_index) else {
        arsenal.reload = 0.0;
        input.reload = false;
        return;
    };
    let weapon = WEAPONS[i];
    arsenal.magazines[slot] = arsenal.magazines[slot].min(weapon.capacity);
    let ammo = ammo_type(i);
    if arsenal.reload > 0.0 {
        arsenal.reload = (arsenal.reload - dt).max(0.0);
        if arsenal.reload == 0.0 {
            let rounds = loadout
                .storage
                .consume(ammo, weapon.capacity - arsenal.magazines[slot]);
            arsenal.magazines[slot] += rounds;
            arsenal.reload_total = 0.0;
        }
        input.reload = false;
        return;
    }
    if (std::mem::take(&mut input.reload) || (input.fire && arsenal.magazines[slot] == 0))
        && arsenal.magazines[slot] < weapon.capacity
        && loadout.storage.count(ammo) > 0
    {
        arsenal.reload = weapon.reload / build.reload_factor();
        arsenal.reload_total = arsenal.reload;
        return;
    }
    if !input.fire || arsenal.cooldown > 0.0 || arsenal.magazines[slot] == 0 {
        return;
    }
    let Some((source, player)) = players.iter().next() else {
        return;
    };
    arsenal.magazines[slot] -= 1;
    arsenal.cooldown = weapon.interval / build.fire_factor();
    let heading = (player.rotation * Vec3::X).truncate();
    for direction in crate::patterns::fan(heading, weapon.pellets, weapon.spread) {
        commands.spawn((
            Projectile {
                velocity: direction * 650.0,
                damage: Damage {
                    source,
                    amount: modified_value(weapon.damage, 0.0, 0.0, build.damage_factor()),
                    kind: [
                        DamageKind::Kinetic,
                        DamageKind::Thermal,
                        DamageKind::Cryogenic,
                    ][i],
                    penetration: 0.0,
                },
                lifetime: 1.5,
                hostile: false,
            },
            Sprite::from_color(Color::srgb(1.0, 0.85, 0.3), Vec2::new(8.0, 4.0)),
            Transform::from_translation(player.translation + (direction * 18.0).extend(1.0)),
        ));
    }
}

#[cfg(test)]
mod input_tests {
    use super::*;

    #[test]
    fn inventory_and_toggle_frames_suppress_weapon_inputs() {
        assert!(blocks_weapon_input(true, false));
        assert!(blocks_weapon_input(false, true));
        assert!(!blocks_weapon_input(false, false));
    }
}
