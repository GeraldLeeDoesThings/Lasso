#![warn(clippy::all, clippy::nursery)]
#![feature(negative_impls)]

mod app;
mod config;
mod embedding;
mod model;
mod openai;
mod tools;

use ratatui::{init, restore};

use crate::{app::LassoApp, config::Config, model::ModelService};

#[tokio::main]
async fn main() {
    let config: Config = Config::default();
    let model_service: ModelService = ModelService::new(&config);

    let mut app = LassoApp::new();
    let mut terminal = init();
    let _ = app.run(&mut terminal).await;
    restore();
}
