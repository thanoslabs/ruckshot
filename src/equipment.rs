use bevy::prelude::*;

use crate::{
    inventory::{Grid, backpack_grid},
    items::{ItemId, Stack},
};

#[derive(Resource)]
pub struct Loadout {
    pub pack: ItemId,
    pub storage: Grid,
    pub weapons: [ItemId; 3],
    pub armor: ItemId,
    pub shield: ItemId,
}

impl Default for Loadout {
    fn default() -> Self {
        let mut storage = Grid::new(4, 4);
        storage.insert(Stack {
            item: ItemId::Medkit,
            count: 2,
        });
        storage.insert(Stack {
            item: ItemId::Ammo,
            count: 138,
        });
        storage.insert(Stack {
            item: ItemId::Shells,
            count: 18,
        });
        Self {
            pack: ItemId::Scout,
            storage,
            weapons: [ItemId::Pistol, ItemId::Smg, ItemId::Shotgun],
            armor: ItemId::Armor,
            shield: ItemId::Shield,
        }
    }
}

impl Loadout {
    /// Atomically equips a single item from storage and returns the displaced item
    /// to the same storage grid. No loadout changes are applied if it does not fit.
    pub fn equip_from_storage(&mut self, index: usize, slot: EquipmentSlot) -> bool {
        let Some(entry) = self.storage.entries().get(index) else {
            return false;
        };
        if entry.stack.count != 1 || !slot.accepts(entry.stack.item) {
            return false;
        }

        let mut storage = self.storage.clone();
        let Some(incoming) = storage.remove(index) else {
            return false;
        };
        let mut weapons = self.weapons;
        let mut armor = self.armor;
        let mut shield = self.shield;
        let pack = self.pack;
        let displaced = match slot {
            EquipmentSlot::Weapon(index) => {
                let Some(current) = weapons.get(index).copied() else {
                    return false;
                };
                weapons[index] = incoming.item;
                current
            }
            EquipmentSlot::Armor => std::mem::replace(&mut armor, incoming.item),
            EquipmentSlot::Shield => std::mem::replace(&mut shield, incoming.item),
            EquipmentSlot::Pack => {
                let Some((width, height)) =
                    backpack_grid(incoming.item).map(|grid| grid.dimensions())
                else {
                    return false;
                };
                if !storage.resize(width, height) {
                    return false;
                }
                let previous = pack;
                if !storage.insert(Stack {
                    item: previous,
                    count: 1,
                }) {
                    return false;
                }
                self.pack = incoming.item;
                self.storage = storage;
                return true;
            }
        };
        if !storage.insert(Stack {
            item: displaced,
            count: 1,
        }) {
            return false;
        }
        self.weapons = weapons;
        self.armor = armor;
        self.shield = shield;
        self.storage = storage;
        true
    }

    pub fn swap_pack(&mut self, index: usize) -> bool {
        let Some(entry) = self.storage.entries().get(index) else {
            return false;
        };
        let replacement = entry.stack.item;
        let Some(grid) = backpack_grid(replacement) else {
            return false;
        };
        let mut next = self.storage.clone();
        next.remove(index);
        let (w, h) = grid.dimensions();
        if !next.resize(w, h)
            || !next.insert(Stack {
                item: self.pack,
                count: 1,
            })
        {
            return false;
        }
        self.pack = replacement;
        self.storage = next;
        true
    }

    pub fn grams(&self) -> u64 {
        self.storage.grams()
            + self
                .weapons
                .iter()
                .copied()
                .chain([self.pack, self.armor, self.shield])
                .map(|item| u64::from(item.definition().grams))
                .sum::<u64>()
    }

    pub fn movement_factor(&self) -> f32 {
        let excess = (self.grams() as f32 / 1000.0 - 12.0).max(0.0);
        (1.0 - excess * 0.014).max(0.45)
    }

    pub fn dodge_factor(&self) -> f32 {
        let excess = (self.grams() as f32 / 1000.0 - 12.0).max(0.0);
        (1.0 - excess * 0.019).max(0.4)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EquipmentSlot {
    Weapon(usize),
    Armor,
    Shield,
    Pack,
}

impl EquipmentSlot {
    pub fn accepts(self, item: ItemId) -> bool {
        match self {
            Self::Weapon(_) => matches!(item, ItemId::Pistol | ItemId::Smg | ItemId::Shotgun),
            Self::Armor => item == ItemId::Armor,
            Self::Shield => item == ItemId::Shield,
            Self::Pack => backpack_grid(item).is_some(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heavy_loot_reduces_mobility() {
        let mut loadout = Loadout::default();
        let before = loadout.movement_factor();
        assert!(loadout.storage.insert(Stack {
            item: ItemId::Scrap,
            count: 20,
        }));
        assert!(loadout.movement_factor() < before);
    }

    #[test]
    fn equipment_swap_preserves_items_and_rejects_invalid_items() {
        let mut loadout = Loadout::default();
        assert!(loadout.storage.insert(Stack { item: ItemId::Smg, count: 1 }));
        let index = loadout.storage.entries().iter().position(|entry| entry.stack.item == ItemId::Smg).unwrap();
        let before_total = loadout.storage.grams() + loadout.weapons[0].definition().grams as u64;
        assert!(loadout.equip_from_storage(index, EquipmentSlot::Weapon(0)));
        assert_eq!(loadout.weapons[0], ItemId::Smg);
        assert_eq!(loadout.storage.count(ItemId::Pistol), 1);
        assert_eq!(loadout.storage.grams() + loadout.weapons[0].definition().grams as u64, before_total);
        let index = loadout.storage.entries().iter().position(|entry| entry.stack.item == ItemId::Medkit).unwrap();
        let before = loadout.storage.clone();
        assert!(!loadout.equip_from_storage(index, EquipmentSlot::Shield));
        assert_eq!(loadout.storage, before);
    }

    #[test]
    fn full_storage_rejects_equipment_swap_without_losing_item() {
<<<<<<< HEAD
        let mut loadout = Loadout {
            pack: ItemId::Scout,
            storage: Grid::new(2, 1),
            weapons: [ItemId::Smg, ItemId::Smg, ItemId::Shotgun],
            armor: ItemId::Armor,
            shield: ItemId::Shield,
        };
        assert!(loadout.storage.insert(Stack {
            item: ItemId::Pistol,
            count: 1
        }));
=======
        let mut loadout = Loadout { pack: ItemId::Scout, storage: Grid::new(2, 1), weapons: [ItemId::Smg, ItemId::Smg, ItemId::Shotgun], armor: ItemId::Armor, shield: ItemId::Shield };
        assert!(loadout.storage.insert(Stack { item: ItemId::Pistol, count: 1 }));
>>>>>>> 1b353cf (feat(ui): add responsive layouts and interaction regressions)
        let before = loadout.storage.clone();
        assert!(!loadout.equip_from_storage(0, EquipmentSlot::Weapon(0)));
        assert_eq!(loadout.weapons[0], ItemId::Smg);
        assert_eq!(loadout.storage, before);
    }
}
