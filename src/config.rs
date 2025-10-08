use directories::ProjectDirs;
use figment::{Figment, providers::{Format, Serialized, Toml}};
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize)]
pub struct Config {
    pub window_w: f32,
    pub window_h: f32,
    pub enable_progress_bar: bool,
    pub enable_hit_count: bool,
    pub sleep_ms: u64,
    pub font_family: String
}

impl Config {
    pub fn load() -> Result<Self, Box<figment::Error>> {
        let proj_dirs =
            ProjectDirs::from("", "", "ppc").expect("Unable find home directory");
        let config_file = proj_dirs.config_dir().join("config.toml");

        Figment::from(Serialized::defaults(Config::default()))
            .merge(Toml::file(config_file))
            .extract()
            .map_err(Box::new)
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            window_h: 250.,
            window_w: 500.,
            enable_progress_bar: false,
            enable_hit_count: false,
            sleep_ms: 500,
            font_family: "".into()
        }
    }
}
