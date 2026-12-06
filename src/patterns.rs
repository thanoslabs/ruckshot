use bevy::prelude::*;

pub fn fan(direction: Vec2, count: u32, spread: f32) -> impl Iterator<Item = Vec2> {
    (0..count).map(move |index| {
        let angle = if count <= 1 {
            0.0
        } else {
            spread * (2.0 * index as f32 / (count - 1) as f32 - 1.0)
        };
        Vec2::from_angle(direction.to_angle() + angle)
    })
}

pub fn radial(count: u32, phase: f32) -> impl Iterator<Item = Vec2> {
    (0..count).map(move |index| {
        Vec2::from_angle(phase + index as f32 * std::f32::consts::TAU / count as f32)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patterns_have_expected_counts() {
        assert_eq!(fan(Vec2::X, 7, 0.32).count(), 7);
        assert_eq!(radial(12, 0.0).count(), 12);
        assert_eq!(radial(0, 0.0).count(), 0);
    }
}
