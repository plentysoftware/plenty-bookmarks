//! Plenty Bookmarks' own settings (design handover §7): every key, its starting value, its choices, and which stay on
//! this phone (never synced, never in the settings copy). Kept as JSON values so a newer phone's keys survive.

use serde_json::{Map, Value};

/// A setting: its key, its starting value, and whether it stays on this phone.
pub struct Key {
    /// The key (`save.target`).
    pub key: &'static str,
    /// The starting value.
    pub default: fn() -> Value,
    /// Never synced or copied to other phones.
    pub phone_only: bool,
}

macro_rules! keys {
    ($( $k:expr => $d:expr, $p:expr; )*) => {
        /// Every setting, in the order the pages show them.
        pub const KEYS: &[Key] = &[ $( Key { key: $k, default: || serde_json::json!($d), phone_only: $p } ),* ];
    };
}

keys! {
    "save.target" => "last", false;
    "save.targetFolder" => "", false;
    "save.ask" => false, false;
    "save.cleanTracking" => true, false;
    "save.fetchDetails" => true, false;
    "save.toReadingList" => false, false;
    "save.duplicates" => "tell", false;
    "save.lastFolder" => "unsorted", true;
    "open.with" => "browser", true;
    "checks.every" => "week", false;
    "checks.wifiOnly" => true, true;
    "checks.charging" => false, true;
    "checks.moved" => "ask", false;
    "checks.wayback" => false, false;
    "checks.last" => 0, true;
    "lock.after" => 60, true;
    "lock.hideFromSearch" => true, false;
    "lock.hideFolders" => false, false;
    "reading.download" => "wifi", true;
    "reading.keep" => "untilRead", false;
    "reading.markAtEnd" => true, false;
    "reading.afterRead" => "keep", false;
    "reader.size" => 2, false;
    "reader.spacing" => 2, false;
    "reader.theme" => "app", false;
    "reader.font" => "sans", false;
    "reading.reminders" => "off", false;
    "reading.reminderAt" => "6 08:00", false;
    "reading.nudgeAfter" => 0, false;
    "reading.nudgeKept" => 0, true;
    "copies.keep" => "reading", false;
    "copies.pdfs" => true, false;
    "copies.wayback" => false, false;
    "online.websites" => true, false;
    "online.archive" => false, false;
    "notify.reminders" => true, false;
    "notify.broken" => true, false;
    "links.sort" => "newest", false;
    "links.show" => "list", false;
    "folders.sort" => "manual", false;
    "reading.sort" => "newest", false;
    "tags.sort" => "name", false;
    "import.keepKey" => false, true;
}

/// The settings, as kept.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Settings {
    /// Every value set (unknown keys kept).
    pub values: Map<String, Value>,
}

/// Whether a key stays on this phone.
pub fn phone_only(key: &str) -> bool {
    KEYS.iter().any(|k| k.key == key && k.phone_only)
}

fn default_of(key: &str) -> Value {
    KEYS.iter()
        .find(|k| k.key == key)
        .map(|k| (k.default)())
        .unwrap_or(Value::Null)
}

impl Settings {
    /// From kept values.
    pub fn from_map(values: Map<String, Value>) -> Settings {
        Settings { values }
    }

    /// A value (its starting value when not set).
    pub fn get(&self, key: &str) -> Value {
        self.values
            .get(key)
            .cloned()
            .unwrap_or_else(|| default_of(key))
    }

    /// A word value.
    pub fn text(&self, key: &str) -> String {
        match self.get(key) {
            Value::String(s) => s,
            v => v.to_string(),
        }
    }

    /// A switch.
    pub fn on(&self, key: &str) -> bool {
        self.get(key).as_bool().unwrap_or(false)
    }

    /// A number.
    pub fn num(&self, key: &str) -> i64 {
        let v = self.get(key);
        v.as_i64()
            .or_else(|| v.as_f64().map(|f| f as i64))
            .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
            .unwrap_or(0)
    }

    /// Sets a value.
    pub fn set(&mut self, key: &str, v: Value) {
        self.values.insert(key.to_string(), v);
    }

    /// What goes to other phones: everything but the phone-only keys.
    pub fn to_sync(&self) -> Map<String, Value> {
        self.values
            .iter()
            .filter(|(k, _)| !phone_only(k))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }

    /// Takes settings from another phone, leaving this phone's own keys alone.
    pub fn take_synced(&mut self, from: &Map<String, Value>) {
        for (k, v) in from {
            if !phone_only(k) {
                self.values.insert(k.clone(), v.clone());
            }
        }
    }

    /// Every setting back to its starting value (Reset all settings), except where quick saves go.
    pub fn reset(&mut self) {
        let last = self.values.get("save.lastFolder").cloned();
        self.values.clear();
        if let Some(l) = last {
            self.values.insert("save.lastFolder".into(), l);
        }
    }

    /// How often link checks run, in days (0: off).
    pub fn check_days(&self) -> i64 {
        match self.text("checks.every").as_str() {
            "off" => 0,
            "month" => 30,
            _ => 7,
        }
    }

    /// Days unread before the "still want these?" card (0: off).
    pub fn nudge_days(&self) -> i64 {
        self.num("reading.nudgeAfter").clamp(0, 365)
    }

    /// Seconds a locked folder stays open.
    pub fn lock_after_secs(&self) -> i64 {
        self.num("lock.after").clamp(0, 3600)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn starting_values() {
        let s = Settings::default();
        assert_eq!(s.text("save.target"), "last");
        assert!(!s.on("save.ask"));
        assert!(s.on("save.cleanTracking"));
        assert!(s.on("save.fetchDetails"));
        assert!(!s.on("save.toReadingList"));
        assert_eq!(s.text("save.duplicates"), "tell");
        assert_eq!(s.text("open.with"), "browser");
        assert_eq!(s.check_days(), 7);
        assert!(s.on("checks.wifiOnly"));
        assert!(!s.on("checks.charging"));
        assert_eq!(s.text("checks.moved"), "ask");
        assert!(!s.on("checks.wayback"));
        assert_eq!(s.lock_after_secs(), 60);
        assert!(s.on("lock.hideFromSearch"));
        assert!(!s.on("lock.hideFolders"));
        assert_eq!(s.text("reading.download"), "wifi");
        assert_eq!(s.text("reading.keep"), "untilRead");
        assert!(s.on("reading.markAtEnd"));
        assert_eq!(s.text("reading.afterRead"), "keep");
        assert_eq!(s.text("reader.theme"), "app");
        assert_eq!(s.text("reader.font"), "sans");
        assert_eq!(s.text("reading.reminders"), "off");
        assert_eq!(s.nudge_days(), 0);
        assert_eq!(s.text("copies.keep"), "reading");
        assert!(s.on("copies.pdfs"));
        assert!(!s.on("copies.wayback"));
    }

    #[test]
    fn phone_only_keys_stay() {
        let mut s = Settings::default();
        s.set("open.with", json!("ask"));
        s.set("save.ask", json!(true));
        s.set("future.key", json!(3));
        let sent = s.to_sync();
        assert!(!sent.contains_key("open.with"));
        assert!(sent.contains_key("save.ask"));
        assert!(sent.contains_key("future.key"));
        let mut other = Settings::default();
        other.set("open.with", json!("copy"));
        let mut incoming = Map::new();
        incoming.insert("open.with".into(), json!("browser"));
        incoming.insert("checks.every".into(), json!("month"));
        other.take_synced(&incoming);
        assert_eq!(other.text("open.with"), "copy");
        assert_eq!(other.check_days(), 30);
        for k in [
            "open.with",
            "checks.wifiOnly",
            "checks.charging",
            "lock.after",
            "reading.download",
            "import.keepKey",
        ] {
            assert!(phone_only(k), "{k}");
        }
    }

    #[test]
    fn reset_keeps_where_saves_go() {
        let mut s = Settings::default();
        s.set("save.lastFolder", json!("f1"));
        s.set("save.ask", json!(true));
        s.reset();
        assert!(!s.on("save.ask"));
        assert_eq!(s.text("save.lastFolder"), "f1");
    }
}
