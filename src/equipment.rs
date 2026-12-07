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
}
