//! What Plenty Bookmarks keeps on the phone: its records in Plenty Core's store (one collection, `bookmarks`), the
//! settings file (`bookmarks-settings.json`) and the app's own state (`bookmarks-app.json`: first open done, this
//! phone's own person id when it isn't joined, the Keystore-sealed key of locked folders, the shared look settings).
//! Every read is fresh from the store, so a sync or another thread's change is always seen.
//!
//! Locked folders' links arrive from other phones sealed (`plenty_crypto::container`); they're opened here, in
//! memory, when this phone has the key. Without the key they show nowhere.

use std::path::{Path, PathBuf};

use bookmarks::model::{All, Record};
use bookmarks::settings::Settings;
use bookmarks::COLLECTION;
use plenty_crypto::keys::Key;
use plenty_store::Store;
use serde_json::{json, Map, Value};

/// The app's own state, beside the store.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct State {
    /// First open is done.
    pub welcomed: bool,
    /// This phone's own person id while it isn't joined.
    pub me: String,
    /// A count for new ids.
    pub n: u64,
    /// The person's shared Plenty Core settings (look, accessibility, region, App lock), as Plenty Core keeps them.
    pub shared: Map<String, Value>,
    /// The person Plenty Connect knows on this phone, once joined ("" before).
    pub person: String,
    /// The locked folders' key, sealed by the Keystore (base64), or "".
    pub lock_key: String,
    /// The backup folder the person picked (Android's address for it), or "".
    pub backup_tree: String,
    /// The Karakeep or Linkwarden access key, Keystore-sealed, when "Keep the key for next time" was ticked.
    pub import_key: String,
}

impl State {
    fn read(v: &Value) -> State {
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        State {
            welcomed: v.get("welcomed").and_then(Value::as_bool).unwrap_or(false),
            me: s("me"),
            n: v.get("n").and_then(Value::as_u64).unwrap_or(0),
            shared: v
                .get("shared")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default(),
            person: s("person"),
            lock_key: s("lockKey"),
            backup_tree: s("backupTree"),
            import_key: s("importKey"),
        }
    }

    fn to_value(&self) -> Value {
        json!({
            "welcomed": self.welcomed,
            "me": self.me,
            "n": self.n,
            "shared": self.shared,
            "person": self.person,
            "lockKey": self.lock_key,
            "backupTree": self.backup_tree,
            "importKey": self.import_key,
        })
    }
}

/// Plenty Connect's own small file (`bookmarks-sync.json`): when the last sync worked and the last problem.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SyncInfo {
    /// When the last sync worked (ms since 1970), 0 for never.
    pub last: i64,
    /// What went wrong the last time, or "".
    pub problem: String,
    /// Minutes between syncs (0: the usual 15).
    pub minutes: i64,
}

impl SyncInfo {
    /// Reads the file in `dir`.
    pub fn read(dir: &Path) -> SyncInfo {
        let v: Value = std::fs::read_to_string(dir.join("bookmarks-sync.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or(Value::Null);
        SyncInfo {
            last: v.get("last").and_then(Value::as_i64).unwrap_or(0),
            problem: v
                .get("problem")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            minutes: v.get("minutes").and_then(Value::as_i64).unwrap_or(0),
        }
    }

    /// Changes the file in `dir`.
    pub fn change(dir: &Path, f: impl FnOnce(&mut SyncInfo)) {
        let mut i = SyncInfo::read(dir);
        f(&mut i);
        let v = json!({"last": i.last, "problem": i.problem, "minutes": i.minutes});
        let _ = std::fs::write(dir.join("bookmarks-sync.json"), v.to_string());
    }
}

/// Why something couldn't be kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem(pub String);

/// Everything kept, open.
pub struct Kept {
    /// The store.
    pub store: Store,
    /// The settings.
    pub settings: Settings,
    /// The app's own state.
    pub state: State,
    /// The locked folders' key, while this phone has it open (never written down unsealed).
    pub key: Option<Key>,
    dir: PathBuf,
}

impl Kept {
    /// The folder everything is kept in.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Opens (or makes) what's kept in `dir`.
    pub fn open(dir: &Path) -> Result<Kept, Problem> {
        std::fs::create_dir_all(dir).map_err(|e| Problem(e.to_string()))?;
        let store = Store::open(&dir.join("store")).map_err(|e| Problem(e.to_string()))?;
        let settings = std::fs::read_to_string(dir.join("bookmarks-settings.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .and_then(|v| v.as_object().cloned())
            .map(Settings::from_map)
            .unwrap_or_default();
        let state = std::fs::read_to_string(dir.join("bookmarks-app.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .map(|v| State::read(&v))
            .unwrap_or_default();
        Ok(Kept {
            store,
            settings,
            state,
            key: None,
            dir: dir.to_path_buf(),
        })
    }

    /// Writes the settings file and the state (each whole, through a temporary file).
    pub fn save(&self) -> Result<(), Problem> {
        write_whole(
            &self.dir.join("bookmarks-settings.json"),
            &Value::Object(self.settings.values.clone()).to_string(),
        )?;
        write_whole(
            &self.dir.join("bookmarks-app.json"),
            &self.state.to_value().to_string(),
        )
    }

    /// The person on this phone: Plenty Connect's id once joined, else this phone's own.
    pub fn me(&self) -> String {
        if self.state.person.is_empty() {
            self.state.me.clone()
        } else {
            self.state.person.clone()
        }
    }

    /// A record's data as this phone can read it: a sealed one opened when the key is here.
    fn readable(&self, id: &str, data: Value) -> Option<Value> {
        if plenty_crypto::container::is_sealed_record(&data) {
            let key = self.key.as_ref()?;
            return plenty_crypto::container::open_record(key, id, &data).ok();
        }
        Some(data)
    }

    /// Every record in the collection that this phone can read (sealed ones it can't open are left out).
    pub fn records(&self) -> Vec<Record> {
        self.store
            .list(COLLECTION)
            .unwrap_or_default()
            .into_iter()
            .filter(|s| !s.deleted)
            .filter_map(|s| {
                let data = self.readable(&s.id, s.data)?;
                Some(Record::read_or_keep(&s.id, data))
            })
            .collect()
    }

    /// Everything, sorted into kinds, for the person on this phone.
    pub fn all(&self) -> All {
        All::from_records(self.records(), &self.me())
    }

    /// One record.
    pub fn record(&self, id: &str) -> Option<Record> {
        let s = self
            .store
            .get(COLLECTION, id)
            .ok()
            .flatten()
            .filter(|s| !s.deleted)?;
        let data = self.readable(id, s.data)?;
        Some(Record::read_or_keep(id, data))
    }

    /// Who a record belongs to and who it's shared with: (owner, share).
    pub fn share_of(&self, id: &str) -> (String, String) {
        self.store
            .get(COLLECTION, id)
            .ok()
            .flatten()
            .map(|s| (s.owner, s.share))
            .unwrap_or_default()
    }

    /// Keeps a record (it's marked to be sent).
    pub fn put(&self, r: &Record, now: i64) -> Result<(), Problem> {
        self.store
            .put(COLLECTION, r.id(), r.to_value(), now)
            .map_err(|e| Problem(e.to_string()))
    }

    /// What's in the bin from Bookmarks: (id, record, when it went).
    pub fn bin(&self) -> Vec<(String, Record, i64)> {
        self.store
            .bin(COLLECTION)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|s| {
                let data = self.readable(&s.id, s.data)?;
                let r = Record::read_or_keep(&s.id, data);
                matches!(
                    r,
                    Record::Link(_) | Record::Folder(_) | Record::Smart(_) | Record::Rule(_)
                )
                .then_some((s.id, r, s.deleted_at.unwrap_or(0)))
            })
            .collect()
    }

    /// A page copy's readable text (Markdown is made from it later), if kept on this phone.
    pub fn copy_html(&self, hash: &str) -> Option<String> {
        let h = plenty_model::source::FileHash::parse(hash)?;
        let mut f = self.store.open_kept(&h).ok()?;
        let mut s = String::new();
        std::io::Read::read_to_string(&mut f, &mut s).ok()?;
        Some(s)
    }

    /// Whether a kept file is on this phone.
    pub fn has_file(&self, hash: &str) -> bool {
        plenty_model::source::FileHash::parse(hash).is_some_and(|h| self.store.has_file(&h))
    }

    /// Keeps bytes as a file by their hash: the hash.
    pub fn keep_bytes(&self, bytes: &[u8]) -> Option<String> {
        let mut r = std::io::Cursor::new(bytes);
        self.store
            .keep_file(&mut r, 64 * 1024 * 1024)
            .ok()
            .map(|(h, _)| h.as_str().to_string())
    }

    /// A kept file's bytes.
    pub fn file_bytes(&self, hash: &str) -> Option<Vec<u8>> {
        let h = plenty_model::source::FileHash::parse(hash)?;
        let mut f = self.store.open_kept(&h).ok()?;
        let mut v = Vec::new();
        std::io::Read::read_to_end(&mut f, &mut v).ok()?;
        Some(v)
    }
}

fn write_whole(path: &Path, text: &str) -> Result<(), Problem> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, text).map_err(|e| Problem(e.to_string()))?;
    std::fs::rename(&tmp, path).map_err(|e| Problem(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bookmarks::model::Link;

    #[test]
    fn records_and_state_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        k.put(
            &Record::Link(Link {
                id: "l1".into(),
                url: "https://e.com/".into(),
                ..Default::default()
            }),
            1,
        )
        .unwrap();
        assert_eq!(k.all().links.len(), 1);
        assert!(k.all().folder("unsorted").is_some());
        k.state.welcomed = true;
        k.settings.set("save.ask", json!(true));
        k.save().unwrap();
        drop(k);
        let back = Kept::open(dir.path()).unwrap();
        assert!(back.state.welcomed);
        assert!(back.settings.on("save.ask"));
    }

    #[test]
    fn sealed_records_show_only_with_the_key() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        let (_, key) = plenty_crypto::container::Lock::new("p", 10_000).unwrap();
        let data = Record::Link(Link {
            id: "s".into(),
            url: "https://bank.example/".into(),
            folder: "f".into(),
            ..Default::default()
        })
        .to_value();
        let sealed =
            plenty_crypto::container::seal_record(&key, "s", &data, &["kind", "folder"]).unwrap();
        k.store.put(COLLECTION, "s", sealed, 1).unwrap();
        assert!(k.all().links.is_empty());
        k.key = Some(key);
        assert_eq!(k.all().links[0].url, "https://bank.example/");
    }
}
