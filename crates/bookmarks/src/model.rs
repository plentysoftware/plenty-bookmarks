//! The records in the `bookmarks` collection (design handover §9.2): one collection, a `kind` in each record's data.
//! Every record keeps the fields it doesn't know (`extra`), and kinds it doesn't know are kept whole
//! ([`Record::Other`]), so a newer phone's records survive an older one. Times are ms since 1970.
//!
//! ```
//! use bookmarks::model::Record;
//! let r = Record::from_value("l1", serde_json::json!({"kind":"link","url":"https://e.com/","title":"E","folder":"unsorted","future":7})).unwrap();
//! assert!(r.to_value()["future"] == 7);
//! ```

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Unknown fields, kept as they came.
pub type Extra = Map<String, Value>;

/// Unsorted's fixed id: the folder quick saves land in. It can't be deleted, shared or locked.
pub const UNSORTED: &str = "unsorted";

/// A page copy kept for a link.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PageCopy {
    /// The copy's file, by its SHA-256.
    pub hash: String,
    /// `text` (a readable copy) or `pdf` (the file itself).
    pub kind: String,
    /// Its size in bytes.
    pub size: i64,
    /// When it was kept.
    pub at: i64,
    /// How many words (a readable copy).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<i64>,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// A link check's result, kept on the link (it syncs, so one phone checks for the household).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Check {
    /// `working`, `unsure`, `moved` or `broken`.
    pub state: String,
    /// When it was checked.
    pub at: i64,
    /// Where it moved to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moved_to: Option<String>,
    /// Broken since.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<i64>,
    /// Checks in a row with no answer (three make it broken).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub no_answers: u32,
    /// The Wayback Machine's copy, once looked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wayback: Option<String>,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// A saved link.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Link {
    /// The record id.
    #[serde(skip)]
    pub id: String,
    /// The address (cleaned).
    pub url: String,
    /// The address as it came, only when cleaning changed it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_url: Option<String>,
    /// The match key (Plenty Core's `links::matchkey`).
    #[serde(default)]
    pub match_key: String,
    /// The title.
    #[serde(default)]
    pub title: String,
    /// The page's description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The site's own name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site: Option<String>,
    /// The site icon, by hash.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// The preview picture, by hash.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// The folder it's in (`unsorted` for Unsorted).
    #[serde(default = "unsorted")]
    pub folder: String,
    /// Its tags.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Its note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Where it sits when arranged by hand.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<f64>,
    /// How it came: `share`, `form`, `extension`, `import` or `rule`.
    #[serde(default)]
    pub source: String,
    /// Who added it (their person id).
    #[serde(default)]
    pub added_by: String,
    /// When it was added.
    #[serde(default)]
    pub added: i64,
    /// Its page copy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy: Option<PageCopy>,
    /// Its last link check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check: Option<Check>,
    /// Where it sits in a browser's bookmarks (the extension's release).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub browser: Option<Value>,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

fn unsorted() -> String {
    UNSORTED.to_string()
}

impl Link {
    /// The site to show: its own name, else the host without `www.`.
    pub fn site_words(&self) -> String {
        plenty_links::details::site_words(None, &self.url)
    }

    /// Whether the last check found it broken.
    pub fn is_broken(&self) -> bool {
        self.check.as_ref().is_some_and(|c| c.state == "broken")
    }

    /// Whether the last check found it moved.
    pub fn moved_to(&self) -> Option<&str> {
        self.check
            .as_ref()
            .filter(|c| c.state == "moved")
            .and_then(|c| c.moved_to.as_deref())
    }
}

/// Page copies for one folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Copies {
    /// As Settings › Page copies says.
    #[default]
    Inherit,
    /// Keep copies.
    Keep,
    /// Don't keep copies.
    None,
}

/// A folder's public link.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Public {
    /// The public view-only page is on.
    #[serde(default)]
    pub on: bool,
    /// With an RSS feed.
    #[serde(default = "yes")]
    pub rss: bool,
    /// Fields this version doesn't know (the server's token is never kept in the record).
    #[serde(flatten)]
    pub extra: Extra,
}

fn yes() -> bool {
    true
}

/// A folder.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    /// The record id (`unsorted` for Unsorted).
    #[serde(skip)]
    pub id: String,
    /// Its name.
    #[serde(default)]
    pub name: String,
    /// The folder it's in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// Where it sits among its neighbours.
    #[serde(default)]
    pub order: f64,
    /// Its icon (a name from Plenty Core's folder icons).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Its colour (`#RRGGBB` from the chart palette).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colour: Option<String>,
    /// Page copies for this folder.
    #[serde(default)]
    pub copies: Copies,
    /// Locked: needs the fingerprint or PIN, hidden from search, its links sealed.
    #[serde(default)]
    pub locked: bool,
    /// Its public link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public: Option<Public>,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

impl Folder {
    /// Unsorted, as it is before anyone changes it.
    pub fn unsorted() -> Folder {
        Folder {
            id: UNSORTED.into(),
            name: crate::words::w("bm_unsorted"),
            order: -1.0,
            ..Default::default()
        }
    }

    /// Whether this is Unsorted.
    pub fn is_unsorted(&self) -> bool {
        self.id == UNSORTED
    }
}

/// A smart folder: a saved search.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Smart {
    /// The record id.
    #[serde(skip)]
    pub id: String,
    /// Its name.
    #[serde(default)]
    pub name: String,
    /// Its search, in the search words (§8.6).
    #[serde(default)]
    pub search: String,
    /// Its icon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Where it sits.
    #[serde(default)]
    pub order: f64,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// One "When" of a rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct When {
    /// `url`, `site`, `title` or `source`.
    pub field: String,
    /// `contains` or `is`.
    #[serde(default)]
    pub op: String,
    /// What to look for.
    #[serde(default)]
    pub value: String,
}

/// A rule's "Then".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Then {
    /// Put it in this folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
    /// Add these tags.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Add it to the reading list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reading_list: Option<bool>,
    /// Add it to favourites.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub favourite: Option<bool>,
    /// Keep a copy of the page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy: Option<bool>,
}

/// A rule: tags and sorts new links by itself (§7.3, §8.7).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Rule {
    /// The record id.
    #[serde(skip)]
    pub id: String,
    /// Its name.
    #[serde(default)]
    pub name: String,
    /// Switched on.
    #[serde(default = "yes")]
    pub on: bool,
    /// Where it sits in the list (rules run in this order).
    #[serde(default)]
    pub order: f64,
    /// Every one of these must match.
    #[serde(default)]
    pub when: Vec<When>,
    /// What it does.
    #[serde(default)]
    pub then: Then,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// A person's own things about a link, private to them even in a shared folder (§9.2 `mine`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Mine {
    /// The record id, `<personId>.<linkId>`.
    #[serde(skip)]
    pub id: String,
    /// On the reading list.
    #[serde(default)]
    pub reading_list: bool,
    /// When it went on the reading list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reading_list_added: Option<i64>,
    /// Read.
    #[serde(default)]
    pub read: bool,
    /// When it was read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read_at: Option<i64>,
    /// Where you're up to, 0 to 100.
    #[serde(default)]
    pub progress: i64,
    /// A favourite.
    #[serde(default)]
    pub favourite: bool,
    /// Pinned under the bar (a favourite pill).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned: Option<bool>,
    /// When it was last opened.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_opened: Option<i64>,
    /// A reminder to read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remind_at: Option<i64>,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

impl Mine {
    /// The id of a person's own record for a link.
    pub fn id_for(person: &str, link: &str) -> String {
        format!("{person}.{link}")
    }

    /// The link this is about.
    pub fn link_id(&self) -> &str {
        self.id.split_once('.').map(|(_, l)| l).unwrap_or("")
    }

    /// The person it belongs to.
    pub fn person(&self) -> &str {
        self.id.split_once('.').map(|(p, _)| p).unwrap_or("")
    }

    /// Whether there's nothing in it worth keeping.
    pub fn is_empty(&self) -> bool {
        !self.reading_list
            && !self.read
            && self.progress == 0
            && !self.favourite
            && self.last_opened.is_none()
            && self.remind_at.is_none()
            && self.extra.is_empty()
    }
}

/// A browser separator (kept so a browser's order survives).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Separator {
    /// The record id.
    #[serde(skip)]
    pub id: String,
    /// The folder it's in.
    #[serde(default)]
    pub folder: String,
    /// Where it sits.
    #[serde(default)]
    pub order: f64,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// One record of the collection.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq)]
pub enum Record {
    /// A link.
    Link(Link),
    /// A folder.
    Folder(Folder),
    /// A smart folder.
    Smart(Smart),
    /// A rule.
    Rule(Rule),
    /// A person's own things about a link.
    Mine(Mine),
    /// A browser separator.
    Separator(Separator),
    /// A kind this version doesn't know, kept whole: (id, data).
    Other(String, Value),
}

/// A record that couldn't be read (it's kept as [`Record::Other`] by callers that must keep it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unreadable;

fn with_kind(kind: &str, v: Value) -> Value {
    let mut m = Map::new();
    m.insert("kind".into(), Value::String(kind.into()));
    if let Value::Object(o) = v {
        for (k, x) in o {
            if k != "kind" {
                m.insert(k, x);
            }
        }
    }
    Value::Object(m)
}

fn strip_kind(v: &Value) -> Value {
    let mut v = v.clone();
    if let Value::Object(m) = &mut v {
        m.remove("kind");
    }
    v
}

impl Record {
    /// Reads a record's data.
    pub fn from_value(id: &str, v: Value) -> Result<Record, Unreadable> {
        let kind = v
            .get("kind")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let body = strip_kind(&v);
        let r = match kind.as_str() {
            "link" => {
                let mut l: Link = serde_json::from_value(body).map_err(|_| Unreadable)?;
                l.id = id.into();
                Record::Link(l)
            }
            "folder" => {
                let mut f: Folder = serde_json::from_value(body).map_err(|_| Unreadable)?;
                f.id = id.into();
                Record::Folder(f)
            }
            "smart" => {
                let mut s: Smart = serde_json::from_value(body).map_err(|_| Unreadable)?;
                s.id = id.into();
                Record::Smart(s)
            }
            "rule" => {
                let mut r: Rule = serde_json::from_value(body).map_err(|_| Unreadable)?;
                r.id = id.into();
                Record::Rule(r)
            }
            "mine" => {
                let mut m: Mine = serde_json::from_value(body).map_err(|_| Unreadable)?;
                m.id = id.into();
                Record::Mine(m)
            }
            "separator" => {
                let mut s: Separator = serde_json::from_value(body).map_err(|_| Unreadable)?;
                s.id = id.into();
                Record::Separator(s)
            }
            _ => Record::Other(id.into(), v),
        };
        Ok(r)
    }

    /// Reads a record, keeping one it can't read as [`Record::Other`].
    pub fn read_or_keep(id: &str, v: Value) -> Record {
        Record::from_value(id, v.clone()).unwrap_or(Record::Other(id.into(), v))
    }

    /// The record's id.
    pub fn id(&self) -> &str {
        match self {
            Record::Link(x) => &x.id,
            Record::Folder(x) => &x.id,
            Record::Smart(x) => &x.id,
            Record::Rule(x) => &x.id,
            Record::Mine(x) => &x.id,
            Record::Separator(x) => &x.id,
            Record::Other(id, _) => id,
        }
    }

    /// The record's data, `kind` first.
    pub fn to_value(&self) -> Value {
        let (kind, v) = match self {
            Record::Link(x) => ("link", serde_json::to_value(x)),
            Record::Folder(x) => ("folder", serde_json::to_value(x)),
            Record::Smart(x) => ("smart", serde_json::to_value(x)),
            Record::Rule(x) => ("rule", serde_json::to_value(x)),
            Record::Mine(x) => ("mine", serde_json::to_value(x)),
            Record::Separator(x) => ("separator", serde_json::to_value(x)),
            Record::Other(_, v) => return v.clone(),
        };
        with_kind(kind, v.unwrap_or(Value::Null))
    }
}

/// Every record of a collection, sorted into kinds.
#[derive(Debug, Clone, Default)]
pub struct All {
    /// Links.
    pub links: Vec<Link>,
    /// Folders (Unsorted always among them).
    pub folders: Vec<Folder>,
    /// Smart folders.
    pub smart: Vec<Smart>,
    /// Rules, in their order.
    pub rules: Vec<Rule>,
    /// This person's own records (others' are never read).
    pub mine: Vec<Mine>,
    /// Separators.
    pub separators: Vec<Separator>,
}

impl All {
    /// Sorts records into kinds; `me` picks whose `mine` records count. Unsorted is added when missing.
    pub fn from_records(records: impl IntoIterator<Item = Record>, me: &str) -> All {
        let mut a = All::default();
        for r in records {
            match r {
                Record::Link(l) => a.links.push(l),
                Record::Folder(f) => a.folders.push(f),
                Record::Smart(s) => a.smart.push(s),
                Record::Rule(r) => a.rules.push(r),
                Record::Mine(m) if m.person() == me => a.mine.push(m),
                Record::Separator(s) => a.separators.push(s),
                _ => {}
            }
        }
        if !a.folders.iter().any(Folder::is_unsorted) {
            a.folders.push(Folder::unsorted());
        }
        a.rules.sort_by(|x, y| {
            x.order
                .partial_cmp(&y.order)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        a
    }

    /// A link by id.
    pub fn link(&self, id: &str) -> Option<&Link> {
        self.links.iter().find(|l| l.id == id)
    }

    /// A folder by id.
    pub fn folder(&self, id: &str) -> Option<&Folder> {
        self.folders.iter().find(|f| f.id == id)
    }

    /// This person's own record for a link (an empty one when there's none yet).
    pub fn mine_for(&self, me: &str, link: &str) -> Mine {
        let id = Mine::id_for(me, link);
        self.mine
            .iter()
            .find(|m| m.id == id)
            .cloned()
            .unwrap_or(Mine {
                id,
                ..Default::default()
            })
    }

    /// A folder's name (Unsorted's own word when it has none).
    pub fn folder_name(&self, id: &str) -> String {
        match self.folder(id) {
            Some(f) if !f.name.is_empty() => f.name.clone(),
            _ if id == UNSORTED => crate::words::w("bm_unsorted"),
            _ => String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn unknown_fields_and_kinds_are_kept() {
        let v = json!({"kind":"link","url":"https://e.com/","title":"E","folder":"f1","tags":["a"],"added":5,"later":{"x":1},
            "copy":{"hash":"h","kind":"text","size":3,"at":4,"newer":true}});
        let r = Record::from_value("l1", v).unwrap();
        let out = r.to_value();
        assert_eq!(out["later"]["x"], 1);
        assert_eq!(out["copy"]["newer"], true);
        assert_eq!(out["kind"], "link");
        let odd = json!({"kind":"hologram","beam":3});
        assert_eq!(Record::read_or_keep("h1", odd.clone()).to_value(), odd);
        let bad = json!({"kind":"link","url":5});
        assert!(matches!(Record::read_or_keep("b", bad), Record::Other(..)));
    }

    #[test]
    fn mine_ids() {
        let m = Mine {
            id: Mine::id_for("per_sam", "d1_abc"),
            ..Default::default()
        };
        assert_eq!(m.person(), "per_sam");
        assert_eq!(m.link_id(), "d1_abc");
        assert!(m.is_empty());
    }

    #[test]
    fn unsorted_is_always_there_and_others_mine_is_never_read() {
        let a = All::from_records(
            vec![
                Record::Mine(Mine {
                    id: "me.l1".into(),
                    favourite: true,
                    ..Default::default()
                }),
                Record::Mine(Mine {
                    id: "them.l1".into(),
                    favourite: true,
                    ..Default::default()
                }),
            ],
            "me",
        );
        assert!(a.folder(UNSORTED).is_some());
        assert_eq!(a.mine.len(), 1);
        assert!(a.mine_for("me", "l1").favourite);
        assert!(!a.mine_for("me", "l2").favourite);
    }

    #[test]
    fn defaults() {
        let r = Record::from_value("f", json!({"kind":"folder","name":"Home"})).unwrap();
        let Record::Folder(f) = r else { panic!() };
        assert_eq!(f.copies, Copies::Inherit);
        assert!(!f.locked);
        let r = Record::from_value("l", json!({"kind":"link","url":"https://e.com"})).unwrap();
        let Record::Link(l) = r else { panic!() };
        assert_eq!(l.folder, UNSORTED);
    }
}
