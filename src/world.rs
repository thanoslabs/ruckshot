//! Deterministic orthogonal region layout, independent of rendering.
use std::collections::VecDeque;

pub const SIDE: usize = 128;
pub const TILE_SIZE: f32 = 32.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Ground,
    Road,
    Floor,
    Wall,
    Door,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Region {
    pub seed: u64,
    pub tiles: Vec<Tile>,
    pub insertion: (usize, usize),
    pub exit: (usize, usize),
}

struct Stream(u64);

impl Stream {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
}

impl Region {
    pub fn generate(seed: u64) -> Self {
        let mut rng = Stream(seed);
        let mut region = Self {
            seed,
            tiles: vec![Tile::Ground; SIDE * SIDE],
            insertion: (64, 64),
            exit: (64, 120),
        };
        for i in 0..SIDE {
            region.set(i, 0, Tile::Wall);
            region.set(i, SIDE - 1, Tile::Wall);
            region.set(0, i, Tile::Wall);
            region.set(SIDE - 1, i, Tile::Wall);
        }
        for i in 1..SIDE - 1 {
            for offset in 62..=66 {
                region.set(i, offset, Tile::Road);
                region.set(offset, i, Tile::Road);
            }
        }
        for by in [8, 36, 76, 104] {
            for bx in [8, 36, 76, 104] {
                let w = 10 + (rng.next() % 9) as usize;
                let h = 10 + (rng.next() % 9) as usize;
                for y in by..by + h {
                    for x in bx..bx + w {
                        let edge = x == bx || y == by || x == bx + w - 1 || y == by + h - 1;
                        region.set(x, y, if edge { Tile::Wall } else { Tile::Floor });
                    }
                }
                match rng.next() % 3 {
                    0 => {}
                    1 => {
                        let partition = by + h / 2;
                        for x in bx + 1..bx + w - 1 {
                            region.set(x, partition, Tile::Wall);
                        }
                        for x in bx + w / 2 - 1..=bx + w / 2 + 1 {
                            region.set(x, partition, Tile::Door);
                        }
                    }
                    _ => {
                        let partition = bx + w / 2;
                        for y in by + 1..by + h - 1 {
                            region.set(partition, y, Tile::Wall);
                        }
                        for y in by + h / 2 - 1..=by + h / 2 + 1 {
                            region.set(partition, y, Tile::Door);
                        }
                    }
                }
                for x in bx + w / 2 - 1..=bx + w / 2 + 1 {
                    region.set(x, by, Tile::Door);
                    region.set(x, by + h - 1, Tile::Door);
                }
            }
        }
        region
    }

    fn set(&mut self, x: usize, y: usize, tile: Tile) {
        self.tiles[y * SIDE + x] = tile;
    }

    pub fn tile(&self, x: usize, y: usize) -> Option<Tile> {
        if x >= SIDE || y >= SIDE {
            return None;
        }
        Some(self.tiles[y * SIDE + x])
    }

    pub fn walkable(&self, x: usize, y: usize) -> bool {
        self.tile(x, y).is_some_and(|tile| tile != Tile::Wall)
    }

    pub fn encounters(&self) -> Vec<(usize, usize)> {
        let mut rng = Stream(self.seed ^ 0xa34f_1259_91ce_44b7);
        let mut positions = Vec::new();
        for by in [8, 36, 76, 104] {
            for bx in [8, 36, 76, 104] {
                let candidates: Vec<_> = (by..by + 18)
                    .flat_map(|y| (bx..bx + 18).map(move |x| (x, y)))
                    .filter(|&(x, y)| self.tile(x, y) == Some(Tile::Floor))
                    .collect();
                if !candidates.is_empty() {
                    positions.push(candidates[(rng.next() % candidates.len() as u64) as usize]);
                }
            }
        }
        positions
    }

    pub fn loot_sites(&self) -> Vec<(usize, usize)> {
        let encounters = self.encounters();
        let mut rng = Stream(self.seed ^ 0xb41c_77a9_88e2_015d);
        let mut sites = Vec::new();
        for by in [8, 36, 76, 104] {
            for bx in [8, 36, 76, 104] {
                let candidates: Vec<_> = (by..by + 18)
                    .flat_map(|y| (bx..bx + 18).map(move |x| (x, y)))
                    .filter(|&(x, y)| {
                        self.tile(x, y) == Some(Tile::Floor) && !encounters.contains(&(x, y))
                    })
                    .collect();
                if !candidates.is_empty() {
                    sites.push(candidates[(rng.next() % candidates.len() as u64) as usize]);
                }
            }
        }
        sites
    }

    pub fn distances(&self, origin: (usize, usize)) -> Vec<u16> {
        let mut distances = vec![u16::MAX; SIDE * SIDE];
        if !self.walkable(origin.0, origin.1) {
            return distances;
        }
        let mut queue = VecDeque::from([origin]);
        distances[origin.1 * SIDE + origin.0] = 0;
        while let Some((x, y)) = queue.pop_front() {
            let distance = distances[y * SIDE + x] + 1;
            for (nx, ny) in neighbors(x, y) {
                if self.walkable(nx, ny) && distances[ny * SIDE + nx] == u16::MAX {
                    distances[ny * SIDE + nx] = distance;
                    queue.push_back((nx, ny));
                }
            }
        }
        distances
    }

    pub fn reachable(&self) -> Vec<bool> {
        let mut seen = vec![false; SIDE * SIDE];
        let mut queue = VecDeque::from([self.insertion]);
        seen[self.insertion.1 * SIDE + self.insertion.0] = true;
        while let Some((x, y)) = queue.pop_front() {
            for (nx, ny) in [
                (x.wrapping_sub(1), y),
                (x + 1, y),
                (x, y.wrapping_sub(1)),
                (x, y + 1),
            ] {
                if self.walkable(nx, ny) && !seen[ny * SIDE + nx] {
                    seen[ny * SIDE + nx] = true;
                    queue.push_back((nx, ny));
                }
            }
        }
        seen
    }
}

pub fn neighbors(x: usize, y: usize) -> [(usize, usize); 4] {
    [
        (x.wrapping_sub(1), y),
        (x + 1, y),
        (x, y.wrapping_sub(1)),
        (x, y + 1),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_and_varied() {
        assert_eq!(Region::generate(42), Region::generate(42));
        assert_ne!(Region::generate(42).tiles, Region::generate(43).tiles);
    }

    #[test]
    fn encounters_are_deterministic_and_on_floors() {
        let region = Region::generate(42);
        let encounters = region.encounters();
        assert_eq!(encounters.len(), 16);
        assert_eq!(encounters, Region::generate(42).encounters());
        for (x, y) in encounters {
            assert_eq!(region.tile(x, y), Some(Tile::Floor));
        }
    }

    #[test]
    fn loot_sites_do_not_overlap_encounters() {
        for seed in 0..64 {
            let region = Region::generate(seed);
            let encounters = region.encounters();
            let sites = region.loot_sites();
            assert_eq!(sites.len(), 16);
            for (x, y) in sites {
                assert_eq!(region.tile(x, y), Some(Tile::Floor));
                assert!(!encounters.contains(&(x, y)));
            }
        }
    }

    #[test]
    fn navigation_distances_respect_walls() {
        let region = Region::generate(42);
        let distances = region.distances(region.insertion);
        assert_eq!(distances[64 * SIDE + 64], 0);
        assert_eq!(distances[64 * SIDE + 65], 1);
        assert_eq!(distances[0], u16::MAX);
        assert_ne!(distances[120 * SIDE + 64], u16::MAX);
    }

    #[test]
    fn every_walkable_tile_is_connected() {
        for seed in 0..64 {
            let region = Region::generate(seed);
            let seen = region.reachable();
            assert!(seen[region.exit.1 * SIDE + region.exit.0]);
            for (index, tile) in region.tiles.iter().enumerate() {
                assert_eq!(seen[index], *tile != Tile::Wall);
            }
        }
    }
}
