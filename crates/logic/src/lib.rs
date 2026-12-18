//! Plenty Bookmarks' app logic, with no screens: what the Slint app (`crates/app`) and the shell's hooks (the share
//! sheet, the tile, widgets, background jobs) use.
//!
//! - [`phone`]: everything the logic asks of the phone and the network (the shell on Android, fakes in tests).
//! - [`keep`]: what's kept, in Plenty Core's store (one collection, `bookmarks`), with the settings and state.
//! - [`act`]: the changes people make, with Undo and the bin.
//! - [`net`]: details, page copies and link checks, every hop checked.
//! - [`jobs`]: the background work: details, downloads, link checks, reminders.
//! - [`lock`]: locked folders, sealed end to end.
//! - [`sync`]: Plenty Connect's round and public folder links.
//! - [`devices`]: Sync with another device.
//! - [`data`]: Your data, Backups and every import and export.
//! - [`pages`]: Bookmarks' own Settings pages.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod act;
pub mod data;
pub mod devices;
#[cfg(test)]
pub mod fake;
pub mod jobs;
pub mod keep;
pub mod lock;
pub mod net;
pub mod notes;
pub mod pages;
pub mod phone;
pub mod sync;

/// The app colour (handover §3): teal.
pub const BAR: u32 = 0x0F766E;
/// The accent: yellow.
pub const ACCENT: u32 = 0xF7C948;
/// The app's key (Plenty Connect, backups, the Keystore key).
pub const APP: &str = bookmarks::APP_KEY;
/// The app's ID.
pub const APP_ID: &str = bookmarks::APP_ID;
/// The version.
pub const VERSION: &str = "0.22.0";

/// Plenty Core's backups, for Transfer between devices' Send to a device nearby (`lan`).
pub use plenty_backup;

/// A word: Bookmarks' own, else Plenty Core's.
pub fn w(key: &str) -> String {
    if bookmarks::words::has(key) {
        bookmarks::words::w(key)
    } else {
        plenty_ui::words::word(key).to_string()
    }
}

/// A word with its blanks filled (`%1$s`…).
pub fn fill(key: &str, args: &[&str]) -> String {
    let mut s = w(key);
    for (i, a) in args.iter().enumerate() {
        s = s.replace(&format!("%{}$s", i + 1), a);
    }
    s
}
