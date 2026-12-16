//! Plenty Connect (design handover §9.3, §12.2): one round of push and pull for the `bookmarks` collection through
//! Plenty Core's engine, with locked folders' records sealed on the way out (`crate::lock`), and a folder's public
//! view-only link (feature `public-folders`): turned on or off, and a new link that stops the old one.

use std::io::Read;

use plenty_model::record::{Change, Record as SyncRecord};
use plenty_model::source::{FileHash, Pending, SourceError, SyncSource};
use plenty_sync::{Client, Engine};
use serde_json::{json, Value};

use crate::keep::Kept;
use crate::phone::Phone;

/// The store, as the engine sees it: Bookmarks' collection, locked folders' records sealed as they go.
pub struct Source<'a> {
    /// What's kept.
    pub k: &'a Kept,
    all: bookmarks::model::All,
}

impl<'a> Source<'a> {
    /// The source for a round.
    pub fn new(k: &'a Kept) -> Source<'a> {
        Source { all: k.all(), k }
    }
}

impl SyncSource for Source<'_> {
    fn collections(&self) -> Vec<String> {
        vec![bookmarks::COLLECTION.to_string()]
    }
    fn pending(&self, collection: &str) -> Result<Vec<Pending>, SourceError> {
        let list = self.k.store.pending(collection)?;
        Ok(list
            .into_iter()
            .filter_map(|mut p| {
                if let Some(data) = p.change.data.take() {
                    let out = crate::lock::outgoing(self.k, &self.all, &p.change.id, &data)?;
                    p.change.data = Some(out);
                }
                Some(p)
            })
            .collect())
    }
    fn sent(&self, collection: &str, id: &str, rev: i64, mark: u64) -> Result<(), SourceError> {
        self.k.store.sent(collection, id, rev, mark)
    }
    fn apply(&self, record: &SyncRecord) -> Result<(), SourceError> {
        self.k.store.apply(record)
    }
    fn open_file(&self, hash: &FileHash) -> Result<Box<dyn Read + Send>, SourceError> {
        self.k.store.open_file(hash)
    }
    fn save_file(&self, hash: &FileHash, data: &mut dyn Read) -> Result<(), SourceError> {
        self.k.store.save_file(hash, data)
    }
    fn stays_here(&self, change: &Change) -> bool {
        self.k.store.stays_here(change)
    }
}

/// One round with the server: what was sent and fetched, or the problem in plain words.
pub fn round(client: &Client, k: &mut Kept, phone: &dyn Phone) -> Result<(usize, usize), String> {
    let _ = client.hello();
    let dir = k.dir().to_path_buf();
    if let Some(id) = client.person_id() {
        if k.state.person != id {
            k.state.person = id;
            let _ = k.save();
        }
    }
    let report = match Engine::new(client, &Source::new(k)).sync() {
        Ok(r) => r,
        Err(e) => {
            crate::keep::SyncInfo::change(&dir, |i| i.problem = e.message.clone());
            return Err(e.message);
        }
    };
    let now = phone.now();
    crate::keep::SyncInfo::change(&dir, |i| {
        i.last = now;
        i.problem.clear();
    });
    phone.widgets_changed();
    phone.log(&format!(
        "sync: sent {} got {}",
        report.sent, report.received
    ));
    Ok((report.sent, report.received))
}

/// A folder's public link, as the server gives it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PublicLink {
    /// The view-only page's address.
    pub url: String,
    /// Its RSS feed.
    pub rss: String,
}

fn link_from(v: &Value) -> Option<PublicLink> {
    let l = v.get("link")?;
    Some(PublicLink {
        url: l.get("url")?.as_str()?.to_string(),
        rss: l
            .get("subscribe")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
    })
}

/// Turns a folder's public link on, read only (a new one if `fresh`: the old one stops working), or reads the one
/// there is (Plenty Connect's public links, `public-folders`).
pub fn public_link(client: &Client, folder: &str, fresh: bool) -> Result<PublicLink, String> {
    let body = json!({ "on": true, "mode": "read", "renew": fresh });
    let v = client
        .call(
            "PUT",
            &format!("/api/v1/public-links/bookmarks/{folder}"),
            Some(&body),
        )
        .map_err(|e| e.message)?;
    link_from(&v).ok_or_else(|| crate::w("bm_public_failed"))
}

/// Turns a folder's public link off.
pub fn public_off(client: &Client, folder: &str) -> Result<(), String> {
    client
        .call(
            "DELETE",
            &format!("/api/v1/public-links/bookmarks/{folder}"),
            None,
        )
        .map(|_| ())
        .map_err(|e| e.message)
}

/// Whether the server has public folder links (`public-folders`).
pub fn has_public(client: &Client) -> bool {
    client
        .hello()
        .ok()
        .and_then(|h| h.get("features").cloned())
        .and_then(|f| f.as_array().cloned())
        .is_some_and(|f| f.iter().any(|x| x.as_str() == Some("public-folders")))
}
