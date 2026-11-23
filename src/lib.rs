//! Tide of Eras — an original 16-bit-style time-travel JRPG.
//!
//! Layout:
//! - `engine`   rendering helpers, font, synth, input (keyboard + touch), UI, effects
//! - `art`      procedural pixel art and the texture cache
//! - `content`  story, maps, world data, stats, music
//! - `game`     field / battle / menus / party state
//! - `platform` per-OS differences (save location, touch-first, quitting)
//! - `i18n`     translations (English text is the key; lang/*.txt)
//! - `store`    the paid unlock for Chapters 2-4 (Google Play Billing on Android)
//! - `store`    the paid unlock for Chapters 2-4 (Google Play Billing on Android)
//! - `app`      window config, frame rendering and the main loop
//! - `devtools` desktop-only tools (screenshots, autoplay bot, WAV/icon/sprite export)
pub mod app;
pub mod art;
pub mod content;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub mod devtools;
pub mod engine;
pub mod game;
pub mod i18n;
pub mod platform;
pub mod store;

/// Entry point shared by every platform.
pub async fn run() {
    let args: Vec<String> = std::env::args().collect();
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if devtools::dispatch(&args).await {
        return;
    }
    app::run(&args).await;
}
