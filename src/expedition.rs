use bevy::prelude::*;

#[derive(Resource)]
pub struct Expedition {
    pub seconds: f32,
    pub kills: u32,
    pub bosses: u32,
    pub regions: u32,
    pub recovered: u32,
}

impl Default for Expedition {
    fn default() -> Self {
        Self {
            seconds: 0.0,
            kills: 0,
            bosses: 0,
            regions: 1,
            recovered: 0,
        }
    }
}

pub fn elapsed(time: Res<Time>, mut stats: ResMut<Expedition>) {
    stats.seconds += time.delta_secs();
}
