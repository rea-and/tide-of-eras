//! Tide of Eras — native entry point (macOS, Windows, Linux, Android).
use macroquad::prelude::*;

fn window_conf() -> Conf {
    tide_of_eras::app::window_conf()
}

#[macroquad::main(window_conf)]
async fn main() {
    tide_of_eras::run().await;
}
