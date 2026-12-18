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
    // the person's own records made before joining (`me….`) become theirs first (`crate::act::me`)
    if client.person_id().is_some() {
        crate::act::me(k, phone, client.person_id());
    }
    // before the first push what's there comes down first and the records made before joining take this phone's
    // ids (Plenty Core's `Engine::ready_to_push`); then your own things come back after a reinstall or on a new phone
    // (`Engine::sync_restoring`), and what's waiting is sent and what's new fetched
    let prefix = client.prefix().unwrap_or_default();
    let result = {
        let source = Source::new(k);
        let engine = Engine::new(client, &source);
        let restore = plenty_store::StoreRestore::new(&k.store, &prefix, &[bookmarks::COLLECTION]);
        engine
            .ready_to_push(
                plenty_store::rekey::due(&k.store, bookmarks::COLLECTION, &prefix),
                || own_ids(k, &prefix).map(|_| ()),
            )
            .and_then(|()| engine.sync_restoring(&restore))
            .map(|(r, _)| r)
    };
    let report = match result {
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

/// A record's id once the phone has joined, for one made before (`plenty_store::rekey`): a link, folder, rule or smart folder
/// (`bm_…`, `crate::act::next_id` with no prefix) takes the phone's prefix; a person's own record about one
/// (`<person>.<link id>`) follows its link. Anything else keeps its id (the `unsorted` folder, `<person>.lock`).
pub fn joined_id(id: &str, moved: &plenty_store::rekey::Moves, prefix: &str) -> Option<String> {
    if id.starts_with("bm_") && !id.contains('.') {
        return Some(format!("{prefix}{id}"));
    }
    let (who, rest) = id.split_once('.')?;
    moved.get(rest).map(|to| format!("{who}.{to}"))
}

/// Records made before joining take this phone's ids (`plenty_store::rekey`).
pub fn own_ids(k: &Kept, prefix: &str) -> Result<plenty_store::rekey::Moves, String> {
    plenty_store::rekey::on_join(&k.store, bookmarks::COLLECTION, prefix, |id, moved| {
        joined_id(id, moved, prefix)
    })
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

#[cfg(test)]
mod tests {
    use super::*;
    use bookmarks::model::{Folder, Link, Mine, Record};

    #[test]
    fn records_made_before_joining_sync_under_the_phones_prefix() {
        let dir = tempfile::tempdir().unwrap();
        let k = Kept::open(dir.path()).unwrap();
        let me = "per_aaaaaaaa";
        let folder = Folder {
            id: "bm_folder2345678".into(),
            name: "Recipes".into(),
            ..Folder::default()
        };
        k.put(&Record::Folder(folder), 1).unwrap();
        let link = Link {
            id: "bm_link23456789".into(),
            url: "https://example.org/".into(),
            folder: "bm_folder2345678".into(),
            ..Link::default()
        };
        k.put(&Record::Link(link), 1).unwrap();
        let mine = Mine {
            id: Mine::id_for(me, "bm_link23456789"),
            favourite: true,
            ..Mine::default()
        };
        k.put(&Record::Mine(mine), 1).unwrap();
        let p = "dev_abcdefgh.";
        own_ids(&k, p).unwrap();
        let mut sent: Vec<String> = k
            .store
            .pending(bookmarks::COLLECTION)
            .unwrap()
            .into_iter()
            .map(|x| x.change.id)
            .collect();
        sent.sort();
        assert_eq!(
            sent,
            vec![
                format!("{p}bm_folder2345678"),
                format!("{p}bm_link23456789"),
                format!("{me}.{p}bm_link23456789"),
            ]
        );
        // the link is still in its folder, still a favourite
        let all = bookmarks::model::All::from_records(k.records(), me);
        let recipes = all.folders.iter().find(|f| f.name == "Recipes").unwrap();
        assert_eq!(all.links[0].folder, recipes.id);
        assert_eq!(all.mine[0].id, Mine::id_for(me, &all.links[0].id));
        assert!(all.mine[0].favourite);
        assert_eq!(
            joined_id("unsorted", &plenty_store::rekey::Moves::new(), p),
            None
        );
    }
}
