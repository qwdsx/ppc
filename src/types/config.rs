


pub struct Config {
    pub window_w: f32,
    pub window_h: f32,
    pub enable_progress_bar: bool,
    pub enable_hit_count: bool,
    pub sleep_ms: u64
}

impl Default for Config {
    fn default() -> Self {
        Self {
            window_h: 250.,
            window_w: 500.,
            enable_progress_bar: true,
            enable_hit_count: true,
            sleep_ms: 500
        }
    }
}
