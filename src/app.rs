
use std::sync::mpsc::Receiver;

use gpui::{
    div, prelude::*, px, rgb, Context, Div, Window
};
use struct_iterable::Iterable;
use crate::types::{data::Data, gameplay::Mods};

use crate::config::Config;

pub struct App {
    pub data: Option<Data>,
    pub data_receiver: Receiver<Data>,
    pub config: Config
}

impl App {
    pub fn update_data(&mut self, data: Data) {
        self.data = Some(data);
    }
}
 
impl Render for App {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        window.request_animation_frame();

        if let Ok(data) = self.data_receiver.try_recv() {
            self.update_data(data);
        };

        let config = &self.config;

        if let Some(data) = &self.data {
            div()
                .size_full()
                .flex()
                .flex_col()
                .p(px(2.0))
                .bg(rgb(0x000000))
                .font_family(config.font_family.to_owned())
                .text_color(rgb(0xffffff))
                .gap_1()
                .children([
                    progress_bar(config, data),
                    beatmap_info(config, data),
                    play_info(config, data),
                    hits(config, data)
                ])
        } else { no_data() }
    }
}

fn format_mods_gameplay(mods: &Mods) -> String {
    match mods.name.len() {
        0 => "".into(),
        _ => format!("+{}", mods.name)
    }
}

fn round_to_decimal(n: f64, d: f64) -> f64 {
    let decimal = 10_f64.powf(d);
    (n * decimal).round() / decimal
}

fn no_data() -> Div {
    div()
        .bg(rgb(0x000000))
        .text_2xl()
        .text_color(rgb(0xffffff))
        .child("No data")
}

fn beatmap_info(config: &Config, data: &Data) -> Div {
    div()
        .flex()
        .flex_col()
        .children([
            format!("{} - {}",
                data.beatmap.artist,
                data.beatmap.title,
            ),
            format!("⚝{} AR{} BPM{} OD{}",
                data.beatmap.stats.stars.total,
                data.beatmap.stats.ar.converted,
                data.beatmap.stats.bpm.common,
                data.beatmap.stats.od.converted,
            )
        ])
}

fn play_info(config: &Config, data: &Data) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_0()
        .children([
            format!("{}/{}pp UR{} | {} {}% {}",
                round_to_decimal(data.play.pp.current, 0.),
                round_to_decimal(data.performance.accuracy._100, 0.),
                round_to_decimal(data.play.unstable_rate, 0.),
                data.play.rank.current,
                round_to_decimal(data.play.accuracy, 2.),
                format_mods_gameplay(&data.play.mods)
            ),
        ])
}

fn progress_bar(config: &Config, data: &Data) -> Div {
    let duration = data.beatmap.time.last_object - data.beatmap.time.first_object;
    let progress = data.beatmap.time.live / duration;
    match config.enable_progress_bar {
        true => {
            div()
                .w(px(config.window_w / 2.))
                .flex()
                .flex_row()
                .items_center()
                .gap_0()
                .child(
                    div()
                        .h(px(5.0))
                        .w(px(config.window_w / 2. * progress as f32))
                        .bg(rgb(0xffffff)),
                )
        },
        false => { div() }
    }
}

fn hits(config: &Config, data: &Data) -> Div {
    match config.enable_hit_count {
        true => {
            let mut hits: Vec<Div> = vec![];
            for (name, value) in data.play.hits.iter().rev() {
                if let Some(v) = value.downcast_ref::<u64>() {
                    hits.push(
                        div()
                            .flex()
                            .flex_row()
                            .px_2()
                            .border_l_2()
                            .w_4()
                            .border_color(rgb(match name {
                                "_0" => 0xff0000,
                                "_50" => 0xff00ff,
                                "_100" => 0x0000ff,
                                "_300" => 0x00ff00,
                                _ => 0xffffff
                            }))
                            .child(format!("{:?}", v))
                    );
                }
            };
            div()
                .flex()
                .flex_col()
                .children(hits)
        },
        false => { div() }
    }
}
