use crate::items::{ItemId, Stack};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placement {
    pub stack: Stack,
    pub x: u8,
    pub y: u8,
    pub rotated: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    width: u8,
    height: u8,
    entries: Vec<Placement>,
}

impl Grid {
    pub fn new(width: u8, height: u8) -> Self {
        Self {
            width,
            height,
            entries: Vec::new(),
        }
    }

    pub fn entries(&self) -> &[Placement] {
        &self.entries
    }

    pub fn dimensions(&self) -> (u8, u8) {
        (self.width, self.height)
    }

    pub fn fits(&self, p: &Placement, ignore: Option<usize>) -> bool {
        p.stack.item.cells(p.rotated).into_iter().all(|(dx, dy)| {
            let x = u16::from(p.x) + u16::from(dx);
            let y = u16::from(p.y) + u16::from(dy);
            x < u16::from(self.width)
                && y < u16::from(self.height)
                && !self.entries.iter().enumerate().any(|(i, other)| {
                    Some(i) != ignore
                        && other
                            .stack
                            .item
                            .cells(other.rotated)
                            .into_iter()
                            .any(|(a, b)| {
                                x == u16::from(other.x) + u16::from(a)
                                    && y == u16::from(other.y) + u16::from(b)
                            })
                })
        })
    }

    pub fn relocate(&mut self, index: usize, x: u8, y: u8, rotated: bool) -> bool {
        let Some(mut p) = self.entries.get(index).cloned() else {
            return false;
        };
        if let Some(target) = self.entries.iter().enumerate().position(|(i, other)| {
            i != index && other.x == x && other.y == y && other.stack.item == p.stack.item
        }) {
            let room = p.stack.item.definition().stack - self.entries[target].stack.count;
            let moved = room.min(p.stack.count);
            if moved > 0 {
                self.entries[target].stack.count += moved;
                self.entries[index].stack.count -= moved;
                if self.entries[index].stack.count == 0 {
                    self.entries.remove(index);
                }
                return true;
            }
        }
        p.x = x;
        p.y = y;
        p.rotated = rotated;
        if !self.fits(&p, Some(index)) {
            return false;
        }
        self.entries[index] = p;
        true
    }

    pub fn remove(&mut self, index: usize) -> Option<Stack> {
        (index < self.entries.len()).then(|| self.entries.remove(index).stack)
    }

    pub fn insert(&mut self, stack: Stack) -> bool {
        if stack.count == 0 {
            return false;
        }
        let mut next = self.clone();
        let mut remaining = stack.count;
        let limit = stack.item.definition().stack;
        for p in &mut next.entries {
            if p.stack.item == stack.item {
                let added = remaining.min(limit - p.stack.count);
                p.stack.count += added;
                remaining -= added;
            }
        }
        while remaining > 0 {
            let count = remaining.min(limit);
            let mut found = None;
            'search: for y in 0..next.height {
                for x in 0..next.width {
                    for rotated in [false, true] {
                        let p = Placement {
                            stack: Stack {
                                item: stack.item,
                                count,
                            },
                            x,
                            y,
                            rotated,
                        };
                        if next.fits(&p, None) {
                            found = Some(p);
                            break 'search;
                        }
                    }
                }
            }
            let Some(p) = found else {
                return false;
            };
            next.entries.push(p);
            remaining -= count;
        }
        *self = next;
        true
    }

    pub fn resize(&mut self, width: u8, height: u8) -> bool {
        let mut next = Self::new(width, height);
        for p in &self.entries {
            if !next.insert(p.stack) {
                return false;
            }
        }
        *self = next;
        true
    }

    pub fn count(&self, item: ItemId) -> u32 {
        self.entries
            .iter()
            .filter(|p| p.stack.item == item)
            .map(|p| p.stack.count)
            .sum()
    }

    pub fn consume(&mut self, item: ItemId, amount: u32) -> u32 {
        let mut remaining = amount;
        for p in &mut self.entries {
            if p.stack.item == item {
                let taken = remaining.min(p.stack.count);
                p.stack.count -= taken;
                remaining -= taken;
            }
        }
        self.entries.retain(|p| p.stack.count > 0);
        amount - remaining
    }

    pub fn grams(&self) -> u64 {
        self.entries
            .iter()
            .map(|p| u64::from(p.stack.count) * u64::from(p.stack.item.definition().grams))
            .sum()
    }
}

pub fn backpack_grid(item: ItemId) -> Option<Grid> {
    let side = match item {
        ItemId::Scout => 4,
        ItemId::Field => 5,
        ItemId::Hauler => 6,
        _ => return None,
    };
    Some(Grid::new(side, side))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_insert_is_atomic() {
        let mut grid = Grid::new(1, 1);
        assert!(grid.insert(Stack {
            item: ItemId::Ammo,
            count: 50
        }));
        let before = grid.clone();
        assert!(!grid.insert(Stack {
            item: ItemId::Ammo,
            count: 20
        }));
        assert_eq!(grid, before);
    }

    #[test]
    fn consumption_spans_stacks() {
        let mut grid = Grid::new(2, 2);
        assert!(grid.insert(Stack {
            item: ItemId::Ammo,
            count: 80
        }));
        assert_eq!(grid.consume(ItemId::Ammo, 70), 70);
        assert_eq!(grid.count(ItemId::Ammo), 10);
        assert_eq!(grid.consume(ItemId::Ammo, 20), 10);
        assert!(grid.entries().is_empty());
    }

    #[test]
    fn rotates_to_fit() {
        let mut grid = Grid::new(1, 4);
        assert!(grid.insert(Stack {
            item: ItemId::Shotgun,
            count: 1
        }));
        assert!(grid.entries()[0].rotated);
        assert!(!grid.relocate(0, 0, 0, false));
    }
}
