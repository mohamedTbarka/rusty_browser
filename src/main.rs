mod app;
mod layout;
mod network;
mod parser;
mod render;
mod style;

use app::BrowserApp;
use iced::application;

fn main() -> iced::Result {
    application("My Browser", BrowserApp::update, BrowserApp::view)
        .subscription(BrowserApp::subscription)
        .run_with(BrowserApp::new)
}
