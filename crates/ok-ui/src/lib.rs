// Copied from octane-twitch crates/ot-ui/src/lib.rs @e7d80d9
//! Shared UI library for Octane for Kick (`ok-ui`): screens, GLES2 renderer, text layout over
//! `Glyphs`, async image/emote loader, chat, catalog worker, playback state machine, and `Shell`.
//! Platform crates (`ok-webos`, `ok-android`) provide `Platform`, `Glyphs`, and the GLES2 context.

pub mod app;
pub mod catalog;
pub mod chat;
pub mod chatset;
pub mod platform;
pub mod player;
pub mod shell;
pub mod signin;
pub mod ui;

pub use ok_core::{chatlayout, prefs};

use std::sync::{Arc, OnceLock};

pub type Log = Arc<dyn Fn(&str) + Send + Sync>;

static LOG_FN: OnceLock<Log> = OnceLock::new();

pub fn init_log(logger: Log) {
    let _ = LOG_FN.set(logger);
}

pub fn log(msg: &str) {
    if let Some(f) = LOG_FN.get() {
        f(msg);
    } else {
        eprintln!("{msg}");
    }
}
