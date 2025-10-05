use serde::Deserialize;

use crate::types::{beatmap::Beatmap, gameplay::Play, performance::Performance, state::State};

#[derive(Deserialize, Debug, Clone)]
pub struct Data {
    pub state: State,
    pub play: Play,
    pub beatmap: Beatmap,
    pub performance: Performance,
}
