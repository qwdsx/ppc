use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct Beatmap {
    pub artist: String,
    pub title: String,
    pub stats: Stats,
    pub time: Time
}

#[derive(Deserialize, Debug, Clone)]
pub struct Time {
    pub live: f64,
    #[serde(rename = "firstObject")]
    pub first_object: f64,
    #[serde(rename = "lastObject")]
    pub last_object: f64
}

#[derive(Deserialize, Debug, Clone)]
pub struct Stats {
    pub ar: StatsDeep,
    pub cs: StatsDeep,
    pub od: StatsDeep,
    pub hp: StatsDeep,
    pub stars: Stars,
    pub bpm: Bpm,
    #[serde(rename = "maxCombo")]
    pub max_combo: f64,
}

#[derive(Deserialize, Debug, Clone)]
pub struct StatsDeep {
    pub original: f64,
    pub converted: f64,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Stars {
    pub live: f64,
    pub total: f64,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Bpm {
    pub common: f64,
    pub min: f64,
    pub max: f64,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Mods {
    pub str: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Pp {
    #[serde(rename = "95")]
    pub _95: f64,
    #[serde(rename = "100")]
    pub _100: f64,
}
