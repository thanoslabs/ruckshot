use bevy::prelude::*;

use crate::{
    GameState,
    combat::{Enemy, Health},
    controls::Player,
};

const STANDARD: f32 = 5.0;
const CONTESTED: f32 = 15.0;
const RADIUS: f32 = 48.0;

pub fn zones() -> [(Vec2, Color); 3] {
    [
        (Vec2::new(-1536.0, 16.0), Color::srgb(0.2, 0.65, 0.4)),
        (Vec2::new(1536.0, 16.0), Color::srgb(0.8, 0.45, 0.2)),
        (Vec2::new(16.0, -1536.0), Color::srgb(0.55, 0.4, 0.8)),
    ]
}

#[derive(Resource, Default)]
pub struct Extraction {
    pub remaining: f32,
    pub active: Option<usize>,
    pub contested: bool,
    pub locked: bool,
}

pub fn tick(
    time: Res<Time<Fixed>>,
    mut extraction: ResMut<Extraction>,
    player: Query<(&Transform, &Health), With<Player>>,
    enemies: Query<(&Transform, &Health), With<Enemy>>,
    mut next: ResMut<NextState<GameState>>,
) {
    let Some((pose, health)) = player.iter().next() else {
        return;
    };
    if health.0 <= 0.0 {
        return;
    }
    let position = pose.translation.truncate();
    extraction.locked = false;
    let zone = zones()
        .iter()
        .position(|(center, _)| position.distance(*center) <= RADIUS);
    let Some(index) = zone else {
        *extraction = Extraction::default();
        return;
    };
    if index == 2 && enemies.iter().any(|(_, hp)| hp.0 > 0.0) {
        *extraction = Extraction::default();
        extraction.locked = true;
        return;
    }
    if extraction.active != Some(index) {
        extraction.active = Some(index);
        extraction.remaining = if index == 1 { CONTESTED } else { STANDARD };
    }
    extraction.contested = index == 1
        && extraction_is_contested(
            position,
            enemies
                .iter()
                .map(|(pose, hp)| (pose.translation.truncate(), hp.0 > 0.0)),
        );
    if extraction.contested {
        return;
    }
    extraction.remaining = (extraction.remaining - time.delta_secs()).max(0.0);
    if extraction.remaining == 0.0 {
        next.set(GameState::Victory);
    }
}

fn extraction_is_contested(player: Vec2, mut enemies: impl Iterator<Item = (Vec2, bool)>) -> bool {
    enemies.any(|(position, alive)| alive && position.distance(player) < 192.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_live_nearby_enemies_contest_extraction() {
        assert!(extraction_is_contested(
            Vec2::ZERO,
            [(Vec2::new(100.0, 0.0), true)].into_iter(),
        ));
        assert!(!extraction_is_contested(
            Vec2::ZERO,
            [
                (Vec2::new(100.0, 0.0), false),
                (Vec2::new(250.0, 0.0), true)
            ]
            .into_iter(),
        ));
    }
}
