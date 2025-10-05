use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct Performance {
    pub accuracy: Accuracy,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Accuracy {
    #[serde(rename = "95")]
    pub _95: f64,
    #[serde(rename = "96")]
    pub _96: f64,
    #[serde(rename = "97")]
    pub _97: f64,
    #[serde(rename = "98")]
    pub _98: f64,
    #[serde(rename = "99")]
    pub _99: f64,
    #[serde(rename = "100")]
    pub _100: f64,
}
