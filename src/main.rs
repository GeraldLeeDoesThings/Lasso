#![warn(clippy::all, clippy::nursery)]
#![feature(negative_impls)]

mod app;
mod config;
mod dialog;
mod embedding;
mod event_stream;
mod openai;
mod toolbox;
mod tools;

use ratatui::{init, restore};

use crate::{
    app::LassoApp, config::Config, openai::OpenAIClient, toolbox::Toolbox,
    tools::function_tool::PingTool,
};

#[tokio::main]
async fn main() {
    let config: Config = Config::default();
    let mut toolbox: Toolbox = Toolbox::new();
    toolbox.add_function_tool(PingTool::new());
    let mut app = LassoApp::new(
        toolbox,
        &config,
        OpenAIClient::from_config(Config::default()),
    );
    let mut terminal = init();
    let _ = app.run(&mut terminal).await;
    restore();
}
