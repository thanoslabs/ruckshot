use bevy::prelude::*;

#[derive(Resource, Default)]
pub struct SeedSelection {
    pub digits: String,
}

impl SeedSelection {
    pub fn choose(&self) -> u64 {
        if let Ok(seed) = self.digits.parse() {
            return seed;
        }
        let mut bytes = [0; 8];
        if getrandom::fill(&mut bytes).is_ok() {
            u64::from_le_bytes(bytes)
        } else {
            42
        }
    }
}

pub fn edit_seed(keys: Res<ButtonInput<KeyCode>>, mut seed: ResMut<SeedSelection>) {
    for (key, digit) in [
        (KeyCode::Digit0, '0'),
        (KeyCode::Digit1, '1'),
        (KeyCode::Digit2, '2'),
        (KeyCode::Digit3, '3'),
        (KeyCode::Digit4, '4'),
        (KeyCode::Digit5, '5'),
        (KeyCode::Digit6, '6'),
        (KeyCode::Digit7, '7'),
        (KeyCode::Digit8, '8'),
        (KeyCode::Digit9, '9'),
    ] {
        if keys.just_pressed(key) && seed.digits.len() < 19 {
            seed.digits.push(digit);
        }
    }
    if keys.just_pressed(KeyCode::Backspace) {
        seed.digits.pop();
    }
    if keys.just_pressed(KeyCode::Delete) {
        seed.digits.clear();
    }
}
