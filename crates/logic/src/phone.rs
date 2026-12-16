//! What Plenty Bookmarks' logic asks of the phone and the network. On Android the app answers through Plenty Core's
//! shell; in tests a fake answers. Everything has a harmless default.

use std::net::IpAddr;
use std::path::PathBuf;

/// A notification (Plenty Core's `notify::Notice` on the phone).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Notice {
    /// The app's own number for it: showing the same number again replaces it.
    pub id: i32,
    /// Its channel.
    pub channel: String,
    /// Its title.
    pub title: String,
    /// Its words.
    pub text: String,
    /// The place a tap opens.
    pub open: String,
}

/// The phone, as the logic sees it.
pub trait Phone {
    /// Now, in ms since 1970.
    fn now(&self) -> i64;
    /// The phone's time zone (an IANA name).
    fn zone(&self) -> String;
    /// A random number for new ids.
    fn seed(&self) -> u64;
    /// Where the app keeps its store and settings.
    fn data_dir(&self) -> Option<PathBuf>;
    /// Shows a notification.
    fn show(&self, _notice: &Notice) {}
    /// Takes a notification away.
    fn hide(&self, _id: i32) {}
    /// Runs a background job soon (`sync` a few seconds after a change).
    fn run_job(&self, _job: &str, _network: bool) {}
    /// Runs a background job every `minutes` (0 stops it).
    fn every(&self, _job: &str, _minutes: i64) {}
    /// Rings a reminder at a time (0 takes it away).
    fn remind_at(&self, _id: i32, _at: i64, _title: &str, _text: &str) {}
    /// Draws the widgets again.
    fn widgets_changed(&self) {}
    /// Seals bytes with the phone's Keystore (a locked folder's key).
    fn seal(&self, _plain: &[u8]) -> Option<Vec<u8>> {
        None
    }
    /// Opens bytes the Keystore sealed.
    fn open_sealed(&self, _sealed: &[u8]) -> Option<Vec<u8>> {
        None
    }
    /// A line in the phone's log: ids and counts only.
    fn log(&self, _line: &str) {}
}

/// The phone's time zone, as jiff knows it (UTC when the name isn't known).
pub fn tz(phone: &dyn Phone) -> jiff::tz::TimeZone {
    jiff::tz::TimeZone::get(&phone.zone()).unwrap_or(jiff::tz::TimeZone::UTC)
}

/// The background jobs.
pub mod jobs {
    /// Plenty Connect's sync.
    pub const SYNC: &str = "sync";
    /// Link checks.
    pub const CHECKS: &str = "checks";
    /// Reading-list downloads (page copies).
    pub const DOWNLOADS: &str = "downloads";
    /// A backup a day.
    pub const BACKUP: &str = "backup";
}

/// One answer on the way of a fetch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hop {
    /// Sent somewhere else (`Location`, as given) with its status.
    Redirect(u16, String),
    /// The answer: its body (as much as was asked for) and its content type.
    Page(Vec<u8>, String),
    /// An answer with a problem status.
    Status(u16),
    /// No answer (timed out, refused, cut off).
    NoAnswer,
}

/// The network (Plenty Core's `fetch_hop` and the system's look-up on the phone; a fake in tests).
pub trait Net: Send + Sync {
    /// Fetches one address, never following a redirect. `plain_host`: the one host plain http may reach.
    fn hop(
        &self,
        url: &str,
        max_bytes: u64,
        plain_host: Option<&str>,
        headers: &[(&str, &str)],
    ) -> Hop;
    /// Looks a host up (None: the name doesn't exist).
    fn resolve(&self, host: &str) -> Option<Vec<IpAddr>>;
}
