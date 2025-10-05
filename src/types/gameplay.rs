use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct Play {
    pub accuracy: f64,
    pub combo: Combo,
    pub hits: Hits,
    pub mods: Mods,
    pub rank: Rank,
    pub pp: Pp,
    #[serde(rename = "unstableRate")]
    pub unstable_rate: f64,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Combo {
    pub current: u64,
    pub max: u64,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Hits {
    #[serde(rename = "0")]
    pub _0: u64,
    #[serde(rename = "50")]
    pub _50: u64,
    #[serde(rename = "100")]
    pub _100: u64,
    #[serde(rename = "300")]
    pub _300: u64,
    #[serde(rename = "sliderBreaks")]
    pub sliderbreaks: u64,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Mods {
    pub number: f64,
    pub name: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Rank {
    pub current: String,
    #[serde(rename = "maxThisPlay")]
    pub max_this_play: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Pp {
    pub current: f64,
    pub fc: f64,
}
