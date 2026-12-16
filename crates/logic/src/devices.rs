//! Sync with another device (Settings › Other ways to sync; Step 2's "Sync with another device"): Plenty Bookmarks's
//! records go between paired phones on the same Wi-Fi through Plenty Core's runner (`plenty_sync::phone::runner`),
//! each under the same id on every phone, photos as files by their SHA-256. A phone joined to Plenty Connect leaves
//! this to Plenty Connect, so nothing goes twice.

use std::io::Read;

use plenty_store::Store;
use plenty_sync::phone::core::{FileRef, Records, Store as SyncStore};
use serde_json::{Map, Value};

/// The app's key for pairing.
pub const APP: &str = bookmarks::APP_KEY;
/// The background job.
pub const JOB: &str = "other_sync";

/// Plenty Bookmarks's records as the runner sees them.
pub struct Phones<'a> {
    /// The store.
    pub store: &'a Store,
    /// This phone is joined to Plenty Connect (which keeps the records in step instead).
    pub joined: bool,
}

impl SyncStore for Phones<'_> {
    fn records(&self, collection: &str) -> Result<Records, String> {
        Ok(self
            .store
            .list(collection)
            .map_err(|e| e.to_string())?
            .into_iter()
            .filter(|s| !s.deleted)
            .filter_map(|s| s.data.as_object().cloned().map(|m| (s.id, m)))
            .collect())
    }
    fn include(&self, _collection: &str, _local: &str, _data: &Map<String, Value>) -> bool {
        !self.joined
    }
    fn changed_of(&self, _collection: &str, data: &Map<String, Value>) -> Option<i64> {
        // a timer knows when it last changed; anything else falls back to the family's fields
        data.get("changedAt")
            .and_then(Value::as_i64)
            .filter(|t| *t > 0)
            .or_else(|| plenty_sync::phone::core::changed_field(data))
    }
    fn shared_id_of(
        &self,
        _collection: &str,
        local: &str,
        _data: &Map<String, Value>,
    ) -> Option<String> {
        Some(local.to_string())
    }
    fn write(
        &self,
        collection: &str,
        local: Option<&str>,
        data: &Map<String, Value>,
    ) -> Result<Option<String>, String> {
        let Some(id) = local
            .map(str::to_string)
            .or_else(|| data.get("id").and_then(Value::as_str).map(str::to_string))
        else {
            return Ok(None);
        };
        if data.get("kind").and_then(Value::as_str).is_none() {
            return Ok(None);
        }
        self.store
            .put(collection, &id, Value::Object(data.clone()), 0)
            .map_err(|e| e.to_string())?;
        Ok(Some(id))
    }
    fn delete(&self, collection: &str, local: &str) -> Result<(), String> {
        self.store
            .delete(collection, local, 0)
            .map_err(|e| e.to_string())
    }
    fn files(&self, _collection: &str, data: &Map<String, Value>) -> Vec<FileRef> {
        // a link's icon, preview picture and page copy go with it, by their SHA-256
        let mut hashes: Vec<&str> = Vec::new();
        for k in ["icon", "image"] {
            if let Some(h) = data.get(k).and_then(Value::as_str) {
                hashes.push(h);
            }
        }
        if let Some(h) = data
            .get("copy")
            .and_then(|c| c.get("hash"))
            .and_then(Value::as_str)
        {
            hashes.push(h);
        }
        hashes
            .into_iter()
            .filter(|h| plenty_model::source::FileHash::parse(h).is_some())
            .map(|h| FileRef {
                hash: h.to_string(),
                size: -1,
                name: h.to_string(),
            })
            .collect()
    }
    fn open_file(&self, _collection: &str, file: &FileRef) -> Option<Box<dyn Read>> {
        let h = plenty_model::source::FileHash::parse(&file.hash)?;
        let f = self.store.open_kept(&h).ok()?;
        Some(Box::new(f))
    }
    fn save_file(&self, _collection: &str, file: &FileRef, path: &std::path::Path) -> bool {
        let Ok(mut f) = std::fs::File::open(path) else {
            return false;
        };
        matches!(self.store.keep_file(&mut f, 64 * 1024 * 1024), Ok((h, _)) if h.as_str() == file.hash)
    }
}

/// When the next background sync with the other device runs (in seconds), from how often it's set to run.
pub fn next_in(now: i64, minutes: i64) -> i64 {
    plenty_sync::phone::runner::delay_to_slot(now, minutes.max(15)) / 1000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_go_out_and_come_in_under_the_same_id() {
        let d = tempfile::tempdir().unwrap();
        let store = Store::open(d.path()).unwrap();
        let p = Phones {
            store: &store,
            joined: false,
        };
        let mut link = Map::new();
        link.insert("kind".into(), Value::String("link".into()));
        link.insert("url".into(), Value::String("https://e.com/".into()));
        assert_eq!(
            p.write(bookmarks::COLLECTION, Some("dev.l1"), &link)
                .unwrap()
                .as_deref(),
            Some("dev.l1")
        );
        let rubbish = Map::new();
        assert_eq!(
            p.write(bookmarks::COLLECTION, Some("x"), &rubbish).unwrap(),
            None,
            "rubbish isn't kept"
        );
        let all = p.records(bookmarks::COLLECTION).unwrap();
        assert_eq!(all.len(), 1);
        assert!(p.include(bookmarks::COLLECTION, "dev.l1", &all[0].1));
        let joined = Phones {
            store: &store,
            joined: true,
        };
        assert!(!joined.include(bookmarks::COLLECTION, "dev.l1", &all[0].1));
        let mut e = Map::new();
        e.insert("icon".into(), Value::String("a".repeat(43)));
        e.insert("copy".into(), serde_json::json!({"hash": "b".repeat(43)}));
        e.insert("image".into(), Value::String("not a hash".into()));
        assert_eq!(p.files(bookmarks::COLLECTION, &e).len(), 2);
        p.delete(bookmarks::COLLECTION, "dev.l1").unwrap();
        assert!(p.records(bookmarks::COLLECTION).unwrap().is_empty());
        assert!(next_in(0, 15) >= 0);
    }
}
