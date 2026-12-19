use bevy::prelude::*;

use crate::{equipment::Loadout, items::Stack};

#[derive(Resource, serde::Serialize, serde::Deserialize)]
pub struct Stash {
    #[serde(default)]
    pub items: Vec<Stack>,
    #[serde(default = "default_hotbar")]
    pub hotbar: [Option<crate::items::ItemId>; 4],
}

fn default_hotbar() -> [Option<crate::items::ItemId>; 4] {
    [Some(crate::items::ItemId::Medkit), None, None, None]
}

impl Default for Stash {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            hotbar: default_hotbar(),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn read() -> Option<String> {
    std::fs::read_to_string("ruckshot-stash.json").ok()
}

#[cfg(target_arch = "wasm32")]
fn read() -> Option<String> {
    web_sys::window()?
        .local_storage()
        .ok()??
        .get_item("ruckshot-stash-v1")
        .ok()?
}

#[cfg(not(target_arch = "wasm32"))]
fn write(value: &str) {
    if std::fs::write("ruckshot-stash.tmp", value).is_ok() {
        let _ = std::fs::rename("ruckshot-stash.tmp", "ruckshot-stash.json");
    }
}

#[cfg(target_arch = "wasm32")]
fn write(value: &str) {
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item("ruckshot-stash-v1", value);
    }
}

fn save(stash: &Stash) {
    if let Ok(value) = serde_json::to_string(stash) {
        write(&value);
    }
}

pub fn restore(mut stash: ResMut<Stash>) {
    if let Some(value) = read()
        && let Ok(saved) = serde_json::from_str(&value)
    {
        *stash = saved;
    }
}

pub fn bank(
    mut stash: ResMut<Stash>,
    mut loadout: ResMut<Loadout>,
    mut stats: ResMut<crate::expedition::Expedition>,
) {
    stats.recovered_items = loadout.storage.entries().iter().map(|p| p.stack).collect();
    stats.recovered = loadout
        .storage
        .entries()
        .iter()
        .map(|p| p.stack.count)
        .sum();
    stash
        .items
        .extend(loadout.storage.entries().iter().map(|p| p.stack));
    *loadout = Loadout::default();
    save(&stash);
}

pub fn prepare(
    keys: Res<ButtonInput<KeyCode>>,
    mut stash: ResMut<Stash>,
    mut loadout: ResMut<Loadout>,
) {
    if keys.just_pressed(KeyCode::KeyL)
        && let Some(stack) = stash.items.last().copied()
        && loadout.storage.insert(stack)
    {
        stash.items.pop();
        save(&stash);
    }
    if keys.just_pressed(KeyCode::KeyK)
        && let Some(stack) = loadout.storage.remove(0)
    {
        stash.items.push(stack);
        save(&stash);
    }
}

pub(crate) fn deposit(stash: &mut Stash, loadout: &mut Loadout) {
    if let Some(stack) = loadout.storage.remove(0) {
        stash.items.push(stack);
        save(stash);
    }
}

pub(crate) fn withdraw(stash: &mut Stash, loadout: &mut Loadout) {
    if let Some(stack) = stash.items.last().copied()
        && loadout.storage.insert(stack)
    {
        stash.items.pop();
        save(stash);
    }
}

pub(crate) fn withdraw_at(stash: &mut Stash, loadout: &mut Loadout, index: usize) -> bool {
    if !withdraw_stack(stash, loadout, index) {
        return false;
    }
    save(stash);
    true
}

fn withdraw_stack(stash: &mut Stash, loadout: &mut Loadout, index: usize) -> bool {
    let Some(stack) = stash.items.get(index).copied() else {
        return false;
    };
    if !loadout.storage.insert(stack) {
        return false;
    }
    stash.items.remove(index);
    true
}

pub(crate) fn deposit_at(stash: &mut Stash, loadout: &mut Loadout, index: usize) -> bool {
    if !deposit_stack(stash, loadout, index) {
        return false;
    }
    save(stash);
    true
}

fn deposit_stack(stash: &mut Stash, loadout: &mut Loadout, index: usize) -> bool {
    let Some(stack) = loadout.storage.remove(index) else {
        return false;
    };
    stash.items.push(stack);
    true
}

pub(crate) fn assign_hotbar(stash: &mut Stash, slot: usize, item: Option<crate::items::ItemId>) {
    if slot < stash.hotbar.len() {
        stash.hotbar[slot] = item.filter(|id| *id == crate::items::ItemId::Medkit);
        save(stash);
    }
}

pub fn lose(mut loadout: ResMut<Loadout>, mut stats: ResMut<crate::expedition::Expedition>) {
    stats.lost_items = loadout.storage.entries().iter().map(|p| p.stack).collect();
    *loadout = Loadout::default();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stash_items_and_hotbar_round_trip_through_persistence_format() {
        let stash = Stash {
            items: vec![Stack {
                item: crate::items::ItemId::Ammo,
                count: 42,
            }],
            hotbar: [
                Some(crate::items::ItemId::Medkit),
                None,
                None,
                Some(crate::items::ItemId::Medkit),
            ],
        };
        let encoded = serde_json::to_string(&stash).unwrap();
        let restored: Stash = serde_json::from_str(&encoded).unwrap();
        assert_eq!(restored.items, stash.items);
        assert_eq!(restored.hotbar, stash.hotbar);
    }

    #[test]
    fn older_stash_data_uses_default_hotbar_assignment() {
        let restored: Stash = serde_json::from_str(r#"{"items":[]}"#).unwrap();
        assert_eq!(restored.hotbar[0], Some(crate::items::ItemId::Medkit));
    }

    #[test]
    fn stash_transfers_preserve_item_counts() {
        let mut stash = Stash::default();
        stash.items.push(Stack {
            item: crate::items::ItemId::Ammo,
            count: 24,
        });
        let mut loadout = Loadout::default();
        let before = stash.items.iter().map(|stack| stack.count).sum::<u32>()
            + loadout.storage.count(crate::items::ItemId::Ammo);
        assert!(withdraw_stack(&mut stash, &mut loadout, 0));
        assert_eq!(
            stash.items.iter().map(|stack| stack.count).sum::<u32>()
                + loadout.storage.count(crate::items::ItemId::Ammo),
            before,
        );
        let index = loadout
            .storage
            .entries()
            .iter()
            .position(|entry| entry.stack.item == crate::items::ItemId::Ammo)
            .unwrap();
        assert!(deposit_stack(&mut stash, &mut loadout, index));
        assert_eq!(
            stash.items.iter().map(|stack| stack.count).sum::<u32>()
                + loadout.storage.count(crate::items::ItemId::Ammo),
            before,
        );
    }
}
