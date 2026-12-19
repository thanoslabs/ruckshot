use bevy::prelude::*;

use crate::{GameState, expedition::Expedition};

const XP_PER_KILL: u32 = 25;

#[derive(Resource, Default)]
pub struct RunBuild {
    pub xp: u32,
    pub level: u32,
    pub pending: u32,
    pub ranks: [u8; 6],
    observed_kills: u32,
    pub choices: Vec<usize>,
    observed_regions: u32,
    observed_bosses: u32,
}

impl RunBuild {
    fn factor(&self, index: usize, step: f32) -> f32 {
        1.0 + f32::from(self.ranks[index]) * step
    }

    pub fn damage_factor(&self) -> f32 {
        self.factor(0, 0.15)
    }

    pub fn fire_factor(&self) -> f32 {
        self.factor(1, 0.12)
    }

    pub fn reload_factor(&self) -> f32 {
        self.factor(2, 0.20)
    }

    pub fn speed_factor(&self) -> f32 {
        self.factor(3, 0.10)
    }

    pub fn dodge_factor(&self) -> f32 {
        self.factor(4, 0.15)
    }

    pub fn heal_factor(&self) -> f32 {
        self.factor(5, 0.20)
    }

    pub fn grant(&mut self, xp: u32) {
        self.xp = self.xp.saturating_add(xp);
        while self.xp >= self.threshold() && self.level < 18 {
            self.xp -= self.threshold();
            self.level += 1;
            self.pending += 1;
        }
    }

    pub fn threshold(&self) -> u32 {
        75 + self.level * 25
    }

    pub fn choose(&mut self, index: usize) -> bool {
        if self.pending == 0 || index >= self.ranks.len() || self.ranks[index] >= 3 {
            return false;
        }
        self.ranks[index] += 1;
        self.pending -= 1;
        self.choices.clear();
        true
    }
}

pub struct AugmentPlugin;

impl Plugin for AugmentPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (select.after(crate::arena::use_medkit), award, offer)
                .chain()
                .run_if(in_state(GameState::Playing)),
        );
    }
}

fn award(stats: Res<Expedition>, mut build: ResMut<RunBuild>) {
    let kills = stats.kills.saturating_sub(build.observed_kills);
    build.observed_kills = stats.kills;
    build.grant(kills.saturating_mul(XP_PER_KILL));
    if stats.regions > build.observed_regions.max(1) {
        build.grant(75);
    }
    build.observed_regions = stats.regions;
    let bosses = stats.bosses.saturating_sub(build.observed_bosses);
    build.observed_bosses = stats.bosses;
    build.grant(bosses.saturating_mul(125));
}

pub const DESCRIPTIONS: [(&str, &str); 6] = [
    ("Heavy rounds", "15% damage"),
    ("Rapid fire", "12% fire rate"),
    ("Quick hands", "20% reload rate"),
    ("Fleet foot", "10% speed"),
    ("Evasion", "1 charge, +15% recovery"),
    ("Medic", "20% healing"),
];

fn offer(mut build: ResMut<RunBuild>, region: Res<crate::world_view::ActiveRegion>) {
    if build.pending == 0 || !build.choices.is_empty() {
        return;
    }
    let start = (region.seed().wrapping_add(u64::from(build.level)) % 6) as usize;
    build.choices = (0..6)
        .map(|i| (i + start) % 6)
        .filter(|&i| build.ranks[i] < 3)
        .take(3)
        .collect();
}

fn select(
    keys: Res<ButtonInput<KeyCode>>,
    mut build: ResMut<RunBuild>,
    inventory: Res<crate::inventory_ui::InventoryView>,
    extraction: Res<crate::extraction::Extraction>,
) {
    if inventory.open || extraction.active.is_some() || keys.just_pressed(KeyCode::Tab) {
        return;
    }
    for (slot, key) in [KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6]
        .into_iter()
        .enumerate()
    {
        if keys.just_pressed(key)
            && let Some(&index) = build.choices.get(slot)
        {
            build.choose(index);
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_rewards_and_rank_caps() {
        let mut build = RunBuild::default();
        build.grant(450);
        assert_eq!(build.level, 4);
        for _ in 0..3 {
            assert!(build.choose(0));
        }
        assert!(!build.choose(0));
        assert_eq!(build.pending, 1);
        assert!((build.damage_factor() - 1.45).abs() < 0.001);
    }
}
