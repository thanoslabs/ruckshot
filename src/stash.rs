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
    let Some(stack) = stash.items.get(index).copied() else {
        return false;
    };
    if !loadout.storage.insert(stack) {
        return false;
    }
    stash.items.remove(index);
    save(stash);
    true
}

pub(crate) fn deposit_at(stash: &mut Stash, loadout: &mut Loadout, index: usize) -> bool {
    let Some(stack) = loadout.storage.remove(index) else {
        return false;
    };
    stash.items.push(stack);
    save(stash);
    true
}

pub(crate) fn assign_hotbar(stash: &mut Stash, slot: usize, item: Option<crate::items::ItemId>) {
    if slot < stash.hotbar.len() {
        stash.hotbar[slot] = item.filter(|id| *id == crate::items::ItemId::Medkit);
        save(stash);
    }
}

pub fn lose(mut loadout: ResMut<Loadout>) {
    *loadout = Loadout::default();
}
