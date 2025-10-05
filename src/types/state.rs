use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct State {
    pub number: u32,
    pub name: String
}
