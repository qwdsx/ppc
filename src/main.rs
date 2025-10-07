use std::sync::mpsc;
use futures_util::StreamExt;
use tokio_tungstenite::connect_async;

use gpui::{
    prelude::*, px, size, App, Application, Bounds, TitlebarOptions, WindowBounds, WindowOptions
};

mod types;
mod app;

mod config;
use config::Config;

use crate::types::data::Data;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let (tx, rx) = mpsc::channel::<Data>();

    let config = Config::load()?;

    tokio::spawn(async move {
        loop {
            if let Ok(data) = stream_data("ws://localhost:24050/websocket/v2").await {
                let _ = tx.send(data);
            }
            tokio::time::sleep(std::time::Duration::from_millis(config.sleep_ms)).await;
        }
    });

    Application::new().run(move |cx: &mut App| {
        let app = cx.new(|_| app::App {
            data: None,
            data_receiver: rx,
            config: config.to_owned()
        });

        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(
                    Bounds::centered(
                        None,
                        size(
                            px(config.window_w),
                            px(config.window_h)
                        ),
                        cx
                    )
                )),
                titlebar: Some(TitlebarOptions {
                    title: Some("ppc".into()),

                    ..Default::default()
                }),
                app_id: Some("ppc".into()),
                ..Default::default()
            },
            |_, _cx| app,
        )
        .unwrap();
    });

    Ok(())
}

pub async fn stream_data(ws_url: &str) -> Result<Data, Box<dyn std::error::Error>> {
    let (mut ws_stream, _) = connect_async(ws_url).await?;
    if let Some(msg) = ws_stream.next().await {
       let data: Data = serde_json::from_slice(&msg?.clone().into_data())?;
       Ok(data)
    } else {
        Err("Err".into())
    }
}
