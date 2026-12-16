//! Plenty Bookmarks' engine: everything the app knows and works out, without screens or a phone, so it's all tested
//! on a computer. Times are ms since 1970 (UTC); dates in words use the phone's time zone, handed in. No AI anywhere:
//! tags come from people and from Rules (design handover §1).
//!
//! - [`model`]: the records in the `bookmarks` collection (handover §9.2), unknown fields and kinds kept.
//! - [`settings`]: every setting's key, starting value, and what stays on this phone (§7).
//! - [`save`]: saving a link: cleaning, duplicates, where it goes, Rules, page copies (§5.8, §5.9, §8.1, §8.2).
//! - [`rules`]: Rules, in order, adding up (§7.3, §8.7).
//! - [`tags`]: counting, renaming, deleting and suggesting tags.
//! - [`search`]: search and its words (§8.6), smart folders.
//! - [`folders`]: folders in folders, moving without loops, arranging, the bin, Open all.
//! - [`lists`]: what each tab shows (§5.2–§5.5).
//! - [`reading`]: the reading list: progress, read at the end, reminders, the "still want these?" card (§8.8).
//! - [`checks`]: link checks (§8.5).
//! - [`cleanup`]: Clean up (§5.12).
//! - [`imports`] and [`exports`]: every format in §9.4; [`bookfile`]: the Plenty Bookmarks file.
//! - [`time`] and [`words`]: dates and every word a person sees.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod bookfile;
pub mod checks;
pub mod cleanup;
pub mod exports;
pub mod folders;
pub mod imports;
pub mod lists;
pub mod model;
pub mod reading;
pub mod rules;
pub mod save;
pub mod search;
pub mod settings;
pub mod tags;
pub mod time;
pub mod words;

/// The collection every Plenty Bookmarks record lives in.
pub const COLLECTION: &str = "bookmarks";
/// The app key Plenty Connect sees.
pub const APP_KEY: &str = "bookmarks";
/// The app ID on Android.
pub const APP_ID: &str = "org.plentysoftware.bookmarks";
/// The longest note kept (handover §8.11).
pub const NOTE_MAX: usize = 20_000;
