#![warn(clippy::all, clippy::nursery)]

mod app;
use crate::app::LassoApp;

fn main() {
    let mut app = LassoApp::new();
    let _ = ratatui::run(|terminal| app.run(terminal));
}
