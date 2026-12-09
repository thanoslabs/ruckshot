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
        true
    }
}

pub struct AugmentPlugin;

impl Plugin for AugmentPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, award.run_if(in_state(GameState::Playing)));
    }
}

fn award(stats: Res<Expedition>, mut build: ResMut<RunBuild>) {
    let kills = stats.kills.saturating_sub(build.observed_kills);
    build.observed_kills = stats.kills;
    build.grant(kills.saturating_mul(XP_PER_KILL));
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
