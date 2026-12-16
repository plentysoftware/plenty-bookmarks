//! Bringing links in (design handover §7.9, §8.11, §9.4): browser bookmarks (Netscape HTML), floccus's XBEL, Karakeep
//! and Linkwarden (their export files, or a page at a time from their servers), and Pocket's CSV. Every format reads
//! into [`Entry`]s; [`plan`] turns them into new records, never adding a link twice (tags and notes merged into the
//! one already there), and says what it did ("Added 1,204 links and 86 folders. 14 were already here."). Every entry
//! is checked; nothing in a file can crash the app.

use serde_json::Value;

use crate::model::{All, Folder, Link, Mine, UNSORTED};
use crate::words::fill;

/// Links one person may keep at most.
pub const MAX_LINKS: usize = 200_000;

/// One link from another app or file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Entry {
    /// The address.
    pub url: String,
    /// The title.
    pub title: String,
    /// Its tags.
    pub tags: Vec<String>,
    /// Its note.
    pub note: Option<String>,
    /// When it was added there.
    pub added: Option<i64>,
    /// The folders it was in, from the top.
    pub path: Vec<String>,
    /// On the reading list.
    pub reading_list: bool,
    /// Read already.
    pub read: bool,
    /// A favourite.
    pub favourite: bool,
}

/// What a file or server gave: links, and folders that may be empty.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Found {
    /// The links.
    pub entries: Vec<Entry>,
    /// Every folder path, so empty folders come in too.
    pub folders: Vec<Vec<String>>,
}

fn tree_into(f: &plenty_links::bookmark_files::Folder, path: &mut Vec<String>, out: &mut Found) {
    use plenty_links::bookmark_files::Item;
    for c in &f.children {
        match c {
            Item::Folder(sub) => {
                path.push(if sub.title.trim().is_empty() {
                    crate::words::w("bm_untitled_folder")
                } else {
                    sub.title.clone()
                });
                out.folders.push(path.clone());
                tree_into(sub, path, out);
                path.pop();
            }
            Item::Link(l) => out.entries.push(Entry {
                url: l.url.clone(),
                title: l.title.clone(),
                tags: l.tags.clone(),
                note: l.note.clone(),
                added: l.added,
                path: path.clone(),
                reading_list: l.to_read,
                ..Default::default()
            }),
            Item::Separator => {}
        }
    }
}

/// Browser bookmarks (Netscape HTML).
pub fn from_html(text: &str) -> Found {
    let r = plenty_links::bookmark_files::netscape::read(text);
    let mut out = Found::default();
    tree_into(&r.root, &mut Vec::new(), &mut out);
    out
}

/// floccus's XBEL.
pub fn from_xbel(text: &str) -> Found {
    let r = plenty_links::bookmark_files::xbel::read(text);
    let mut out = Found::default();
    tree_into(&r.root, &mut Vec::new(), &mut out);
    out
}

fn s(v: &Value, k: &str) -> Option<String> {
    v.get(k)
        .and_then(Value::as_str)
        .map(str::to_string)
        .filter(|x| !x.trim().is_empty())
}

/// A time given as seconds, ms or ISO 8601.
fn time(v: Option<&Value>) -> Option<i64> {
    match v? {
        Value::Number(n) => plenty_links::bookmark_files::time_of(&n.to_string()),
        Value::String(x) => plenty_links::bookmark_files::xbel::iso_ms(x)
            .or_else(|| plenty_links::bookmark_files::time_of(x)),
        _ => None,
    }
}

fn tag_list(v: Option<&Value>) -> Vec<String> {
    let Some(Value::Array(a)) = v else {
        return Vec::new();
    };
    let names: Vec<String> = a
        .iter()
        .filter_map(|t| match t {
            Value::String(x) => Some(x.clone()),
            Value::Object(_) => s(t, "name"),
            _ => None,
        })
        .collect();
    crate::tags::tidy(&names)
}

/// Lists or collections with parents, as paths by id.
fn paths_by_id(items: &[Value], parent_key: &str) -> Vec<(String, Vec<String>)> {
    let id_of = |v: &Value| match v.get("id") {
        Some(Value::String(x)) => Some(x.clone()),
        Some(Value::Number(n)) => Some(n.to_string()),
        _ => None,
    };
    let parent_of = |v: &Value| match v.get(parent_key) {
        Some(Value::String(x)) => Some(x.clone()),
        Some(Value::Number(n)) => Some(n.to_string()),
        _ => None,
    };
    let mut out = Vec::new();
    for it in items {
        let Some(id) = id_of(it) else { continue };
        let mut path = Vec::new();
        let mut cur = Some(it);
        let mut hops = 0;
        while let Some(c) = cur {
            path.push(s(c, "name").unwrap_or_else(|| crate::words::w("bm_untitled_folder")));
            hops += 1;
            if hops > crate::folders::MAX_DEPTH {
                break;
            }
            cur = parent_of(c).and_then(|p| {
                items
                    .iter()
                    .find(|x| id_of(x).as_deref() == Some(p.as_str()))
            });
        }
        path.reverse();
        out.push((id, path));
    }
    out
}

fn karakeep_entry(b: &Value, path: Vec<String>) -> Option<Entry> {
    let content = b.get("content");
    let url = content.and_then(|c| s(c, "url")).or_else(|| s(b, "url"))?;
    Some(Entry {
        title: s(b, "title")
            .or_else(|| content.and_then(|c| s(c, "title")))
            .unwrap_or_default(),
        url,
        tags: tag_list(b.get("tags")),
        note: s(b, "note"),
        added: time(b.get("createdAt")),
        path,
        favourite: b
            .get("favourited")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        ..Default::default()
    })
}

/// Karakeep's export file (`bookmarks`, with `lists` when it has them).
pub fn from_karakeep(text: &str) -> Found {
    let mut out = Found::default();
    let Ok(v) = serde_json::from_str::<Value>(text) else {
        return out;
    };
    let lists: Vec<Value> = v
        .get("lists")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let paths = paths_by_id(&lists, "parentId");
    out.folders = paths.iter().map(|(_, p)| p.clone()).collect();
    for b in v
        .get("bookmarks")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let path = b
            .get("lists")
            .or_else(|| b.get("listIds"))
            .and_then(Value::as_array)
            .and_then(|a| a.first())
            .and_then(|first| {
                let key = match first {
                    Value::String(x) => x.clone(),
                    Value::Object(_) => s(first, "id")
                        .or_else(|| s(first, "name"))
                        .unwrap_or_default(),
                    _ => String::new(),
                };
                paths
                    .iter()
                    .find(|(id, p)| *id == key || p.last() == Some(&key))
                    .map(|(_, p)| p.clone())
                    .or(Some(vec![key]))
            })
            .filter(|p| p.iter().all(|x| !x.is_empty()))
            .unwrap_or_default();
        if let Some(e) = karakeep_entry(b, path) {
            out.entries.push(e);
        }
    }
    out
}

/// One page of Karakeep's API (`GET /api/v1/bookmarks` or a list's bookmarks): its links (into `path`) and the
/// next page's cursor.
pub fn karakeep_page(text: &str, path: &[String]) -> (Vec<Entry>, Option<String>) {
    let Ok(v) = serde_json::from_str::<Value>(text) else {
        return (Vec::new(), None);
    };
    let entries = v
        .get("bookmarks")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|b| karakeep_entry(b, path.to_vec()))
        .collect();
    (entries, s(&v, "nextCursor"))
}

/// Karakeep's lists (`GET /api/v1/lists`): (id, path) each.
pub fn karakeep_lists(text: &str) -> Vec<(String, Vec<String>)> {
    let lists = serde_json::from_str::<Value>(text)
        .ok()
        .and_then(|v| v.get("lists").and_then(Value::as_array).cloned())
        .unwrap_or_default();
    paths_by_id(&lists, "parentId")
}

/// The address of a page of Karakeep's API.
pub fn karakeep_url(server: &str, list: Option<&str>, cursor: Option<&str>) -> String {
    let base = server.trim().trim_end_matches('/');
    let mut u = match list {
        Some(l) => format!("{base}/api/v1/lists/{l}/bookmarks?limit=100"),
        None => format!("{base}/api/v1/bookmarks?limit=100"),
    };
    if let Some(c) = cursor {
        let c: String = url_encode(c);
        u.push_str(&format!("&cursor={c}"));
    }
    u
}

fn url_encode(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

fn linkwarden_entry(l: &Value, path: Vec<String>) -> Option<Entry> {
    let url = s(l, "url")?;
    Some(Entry {
        title: s(l, "name").or_else(|| s(l, "title")).unwrap_or_default(),
        url,
        tags: tag_list(l.get("tags")),
        note: s(l, "description"),
        added: time(l.get("createdAt")),
        path,
        ..Default::default()
    })
}

/// Linkwarden's export file (`collections` with their `links`, sub-collections by `parentId`).
pub fn from_linkwarden(text: &str) -> Found {
    let mut out = Found::default();
    let Ok(v) = serde_json::from_str::<Value>(text) else {
        return out;
    };
    let cols: Vec<Value> = v
        .get("collections")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let paths = paths_by_id(&cols, "parentId");
    out.folders = paths.iter().map(|(_, p)| p.clone()).collect();
    for (i, c) in cols.iter().enumerate() {
        let path = paths.get(i).map(|(_, p)| p.clone()).unwrap_or_default();
        for l in c
            .get("links")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if let Some(e) = linkwarden_entry(l, path.clone()) {
                out.entries.push(e);
            }
        }
    }
    out
}

/// Linkwarden's collections (`GET /api/v1/collections`): (id, path) each.
pub fn linkwarden_collections(text: &str) -> Vec<(String, Vec<String>)> {
    let v = serde_json::from_str::<Value>(text).unwrap_or(Value::Null);
    let cols = v
        .get("response")
        .or_else(|| v.get("data"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    paths_by_id(&cols, "parentId")
}

/// One page of Linkwarden's links (`GET /api/v1/links?collectionId=…&cursor=…`, or the newer search answer): its
/// links and the next cursor (the last link's id, while a page came back full).
pub fn linkwarden_page(text: &str, path: &[String]) -> (Vec<Entry>, Option<String>) {
    let Ok(v) = serde_json::from_str::<Value>(text) else {
        return (Vec::new(), None);
    };
    let (links, next) = match v.get("data") {
        Some(d) if d.get("links").is_some() => (
            d.get("links")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default(),
            d.get("nextCursor").and_then(|c| match c {
                Value::Number(n) => Some(n.to_string()),
                Value::String(x) => Some(x.clone()),
                _ => None,
            }),
        ),
        _ => {
            let links = v
                .get("response")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let next = if links.len() >= 50 {
                links.last().and_then(|l| l.get("id")).map(|id| match id {
                    Value::String(x) => x.clone(),
                    other => other.to_string(),
                })
            } else {
                None
            };
            (links, next)
        }
    };
    let entries = links
        .iter()
        .filter_map(|l| linkwarden_entry(l, path.to_vec()))
        .collect();
    (entries, next)
}

/// The address of a page of Linkwarden's links.
pub fn linkwarden_url(server: &str, collection: &str, cursor: Option<&str>) -> String {
    let base = server.trim().trim_end_matches('/');
    let mut u = format!(
        "{base}/api/v1/links?collectionId={}&sort=0",
        url_encode(collection)
    );
    if let Some(c) = cursor {
        u.push_str(&format!("&cursor={}", url_encode(c)));
    }
    u
}

/// Pocket's CSV (`title, url, time_added, tags, status`; tags split by `|`; `unread` goes on the reading list).
pub fn from_pocket(text: &str) -> Found {
    let mut out = Found::default();
    let mut r = csv::ReaderBuilder::new()
        .flexible(true)
        .from_reader(text.as_bytes());
    let headers: Vec<String> = r
        .headers()
        .map(|h| h.iter().map(|x| x.trim().to_ascii_lowercase()).collect())
        .unwrap_or_default();
    let col = |name: &str| headers.iter().position(|h| h == name);
    let (ti, ui, ai, gi, si) = (
        col("title"),
        col("url"),
        col("time_added"),
        col("tags"),
        col("status"),
    );
    for rec in r.records().flatten() {
        let get = |i: Option<usize>| i.and_then(|i| rec.get(i)).unwrap_or("").to_string();
        let url = get(ui);
        if url.trim().is_empty() {
            continue;
        }
        let tags: Vec<String> = get(gi).split(['|', ',']).map(str::to_string).collect();
        let status = get(si).to_ascii_lowercase();
        out.entries.push(Entry {
            title: get(ti),
            url,
            tags: crate::tags::tidy(&tags),
            added: plenty_links::bookmark_files::time_of(&get(ai)),
            reading_list: true,
            read: status == "archive" || status == "read",
            ..Default::default()
        });
    }
    out
}

/// What an import will do.
#[derive(Debug, Clone, Default)]
pub struct Plan {
    /// New folders.
    pub folders: Vec<Folder>,
    /// New links.
    pub links: Vec<Link>,
    /// The person's own records for new links (reading list, favourites).
    pub mine: Vec<Mine>,
    /// Links already here, with the tags and notes from the file merged in.
    pub changed: Vec<Link>,
    /// How many were already here.
    pub already: usize,
    /// How many couldn't come in (not a web address, or over the limit).
    pub skipped: usize,
}

impl Plan {
    /// "Added 1,204 links and 86 folders. 14 were already here."
    pub fn words(&self) -> String {
        let links = self.links.len();
        let folders = self.folders.len();
        let mut out = fill(
            match (links == 1, folders) {
                (_, 0) if links == 1 => "bm_added_one_link",
                (_, 0) => "bm_added_links",
                (true, 1) => "bm_added_one_link_one_folder",
                (true, _) => "bm_added_one_link_folders",
                (false, 1) => "bm_added_links_one_folder",
                (false, _) => "bm_added_links_folders",
            },
            &[&thousands(links), &thousands(folders)],
        );
        if self.already == 1 {
            out.push(' ');
            out.push_str(&crate::words::w("bm_one_already"));
        } else if self.already > 1 {
            out.push(' ');
            out.push_str(&fill("bm_n_already", &[&thousands(self.already)]));
        }
        if self.skipped > 0 {
            out.push(' ');
            out.push_str(&fill("bm_n_skipped", &[&thousands(self.skipped)]));
        }
        out
    }
}

/// A number with thousands marks ("1,204").
pub fn thousands(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// How deep a folder is among `folders` (1 at the top), stopping at a loop.
fn depth_in(folders: &[Folder], id: &str) -> usize {
    let mut d = 0;
    let mut cur = folders.iter().find(|f| f.id == id);
    while let Some(f) = cur {
        d += 1;
        if d > crate::folders::MAX_DEPTH * 2 {
            break;
        }
        cur = f
            .parent
            .as_deref()
            .and_then(|p| folders.iter().find(|x| x.id == p));
    }
    d
}

fn importable(url: &str) -> bool {
    url::Url::parse(url.trim())
        .map(|u| {
            matches!(u.scheme(), "http" | "https" | "ftp")
                && u.host_str().is_some_and(|h| !h.is_empty())
        })
        .unwrap_or(false)
}

/// Turns what was found into new records. `under`: the folder it all goes into (`None`: the top, with top-level
/// links into Unsorted). `new_id` makes each new record's id.
pub fn plan(
    all: &All,
    found: &Found,
    under: Option<&str>,
    me: &str,
    now: i64,
    new_id: &mut dyn FnMut() -> String,
) -> Plan {
    let mut p = Plan::default();
    let mut folders: Vec<Folder> = all.folders.clone();
    let mut keys: Vec<(String, usize, bool)> = all
        .links
        .iter()
        .enumerate()
        .map(|(i, l)| (l.match_key.clone(), i, false))
        .collect();
    let mut changed: Vec<Option<Link>> = vec![None; all.links.len()];
    let room = MAX_LINKS.saturating_sub(all.links.len());
    let folder_for = |path: &[String],
                      folders: &mut Vec<Folder>,
                      new: &mut Vec<Folder>,
                      new_id: &mut dyn FnMut() -> String|
     -> String {
        let mut parent: Option<String> = under.map(str::to_string);
        for (depth, name) in path.iter().enumerate() {
            let base_depth = parent.as_deref().map(|x| depth_in(folders, x)).unwrap_or(0);
            if base_depth >= crate::folders::MAX_DEPTH || depth >= crate::folders::MAX_DEPTH {
                break;
            }
            let name: String = name.trim().chars().take(200).collect();
            let found = folders
                .iter()
                .find(|f| {
                    f.parent == parent && f.name.eq_ignore_ascii_case(&name) && !f.is_unsorted()
                })
                .map(|f| f.id.clone());
            let id = match found {
                Some(id) => id,
                None => {
                    let order = folders
                        .iter()
                        .filter(|f| f.parent == parent)
                        .map(|f| f.order + 1.0)
                        .fold(0.0, f64::max);
                    let f = Folder {
                        id: new_id(),
                        name,
                        parent: parent.clone(),
                        order,
                        ..Default::default()
                    };
                    folders.push(f.clone());
                    new.push(f.clone());
                    f.id
                }
            };
            parent = Some(id);
        }
        parent.unwrap_or_else(|| UNSORTED.to_string())
    };
    for path in &found.folders {
        let _ = folder_for(path, &mut folders, &mut p.folders, new_id);
    }
    for e in &found.entries {
        if !importable(&e.url) {
            p.skipped += 1;
            continue;
        }
        let url = e.url.trim().to_string();
        let key = plenty_links::matchkey::match_key(&url);
        let tags = crate::tags::tidy(&e.tags);
        let note = e
            .note
            .as_deref()
            .map(|n| n.chars().take(crate::NOTE_MAX).collect::<String>())
            .filter(|n| !n.trim().is_empty());
        if let Some((_, i, is_new)) = keys.iter().find(|(k, _, _)| *k == key).cloned() {
            p.already += 1;
            let target: &mut Link = if is_new {
                match p.links.get_mut(i) {
                    Some(l) => l,
                    None => continue,
                }
            } else {
                let slot = match changed.get_mut(i) {
                    Some(s) => s,
                    None => continue,
                };
                if slot.is_none() {
                    *slot = all.links.get(i).cloned();
                }
                match slot.as_mut() {
                    Some(l) => l,
                    None => continue,
                }
            };
            crate::rules::add_tags(target, &tags);
            if let Some(n) = note {
                let has = target.note.as_deref().is_some_and(|x| x.contains(n.trim()));
                if !has {
                    target.note = Some(match target.note.take() {
                        Some(x) if !x.trim().is_empty() => format!("{x}\n\n{n}"),
                        _ => n,
                    });
                }
            }
            continue;
        }
        if p.links.len() >= room {
            p.skipped += 1;
            continue;
        }
        let folder = folder_for(&e.path, &mut folders, &mut p.folders, new_id);
        let id = new_id();
        let title = plenty_links::details::tidy(&e.title, plenty_links::details::TITLE_MAX);
        let link = Link {
            id: id.clone(),
            title: if title.is_empty() { url.clone() } else { title },
            url,
            match_key: key.clone(),
            folder,
            tags,
            note,
            source: "import".into(),
            added_by: me.into(),
            added: e.added.unwrap_or(now),
            ..Default::default()
        };
        if e.reading_list || e.favourite || e.read {
            p.mine.push(Mine {
                id: Mine::id_for(me, &id),
                reading_list: e.reading_list,
                reading_list_added: e.reading_list.then_some(e.added.unwrap_or(now)),
                read: e.read,
                read_at: e.read.then_some(now),
                favourite: e.favourite,
                ..Default::default()
            });
        }
        keys.push((key, p.links.len(), true));
        p.links.push(link);
    }
    p.changed = changed.into_iter().flatten().collect();
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids() -> impl FnMut() -> String {
        let mut n = 0;
        move || {
            n += 1;
            format!("n{n}")
        }
    }

    const KARAKEEP: &str = r#"{"bookmarks":[
        {"createdAt":1702339200,"title":"Zigbee","tags":["zigbee","home"],"content":{"type":"link","url":"https://www.home-assistant.io/integrations/zha/"},"note":"Use the stick","archived":false,"favourited":true,"lists":["l2"]},
        {"createdAt":1702339200,"title":null,"tags":[],"content":{"type":"text","text":"just a note"},"note":null},
        {"createdAt":"2023-12-12T00:00:00.000Z","title":null,"tags":[{"name":"rust"}],"content":{"type":"link","url":"https://rust-lang.org/","title":"Rust"}}
    ],"lists":[{"id":"l1","name":"Home","parentId":null},{"id":"l2","name":"Smart home","parentId":"l1"}]}"#;

    const LINKWARDEN: &str = r#"{"id":1,"name":"Declan","collections":[
        {"id":1,"name":"Unorganized","parentId":null,"links":[{"name":"Dan Luu","url":"https://danluu.com/","description":"Essays","tags":[{"name":"reading"}],"createdAt":"2023-12-12T00:00:00.000Z"}]},
        {"id":2,"name":"Recipes","parentId":null,"links":[]},
        {"id":3,"name":"Dinners","parentId":2,"links":[{"name":"Ragu","url":"https://taste.com.au/ragu","tags":[]},{"name":"Bad","url":"javascript:alert(1)"}]}
    ]}"#;

    const POCKET: &str = "title,url,time_added,tags,status\nAsync Rust,https://rust-lang.github.io/async-book/,1702339200,rust|reading,unread\nOld one,https://example.com/old,1600000000,,archive\n,,,,\n";

    #[test]
    fn karakeep_file_and_api() {
        let f = from_karakeep(KARAKEEP);
        assert_eq!(f.entries.len(), 2, "text notes aren't links");
        assert_eq!(f.entries[0].path, vec!["Home", "Smart home"]);
        assert!(f.entries[0].favourite);
        assert_eq!(f.entries[0].note.as_deref(), Some("Use the stick"));
        assert_eq!(f.entries[1].title, "Rust");
        assert_eq!(f.entries[1].tags, vec!["rust"]);
        assert_eq!(f.entries[1].added, Some(1_702_339_200_000));
        let (page, next) = karakeep_page(
            r#"{"bookmarks":[{"createdAt":"2024-01-01T00:00:00Z","title":"A","tags":[],"content":{"type":"link","url":"https://a.com"}}],"nextCursor":"abc=="}"#,
            &["Lists".into()],
        );
        assert_eq!(page.len(), 1);
        assert_eq!(next.as_deref(), Some("abc=="));
        assert_eq!(
            karakeep_url("https://k.example/", None, Some("abc==")),
            "https://k.example/api/v1/bookmarks?limit=100&cursor=abc%3D%3D"
        );
        assert_eq!(
            karakeep_lists(
                r#"{"lists":[{"id":"a","name":"A"},{"id":"b","name":"B","parentId":"a"}]}"#
            )[1]
            .1,
            vec!["A", "B"]
        );
    }

    #[test]
    fn linkwarden_file_and_api() {
        let f = from_linkwarden(LINKWARDEN);
        assert_eq!(f.entries.len(), 3);
        assert_eq!(f.entries[1].path, vec!["Recipes", "Dinners"]);
        assert_eq!(f.entries[0].note.as_deref(), Some("Essays"));
        assert!(f.folders.contains(&vec!["Recipes".to_string()]));
        let full: Vec<String> = (0..50)
            .map(|i| format!(r#"{{"id":{i},"name":"L{i}","url":"https://e.com/{i}"}}"#))
            .collect();
        let (page, next) = linkwarden_page(&format!(r#"{{"response":[{}]}}"#, full.join(",")), &[]);
        assert_eq!(page.len(), 50);
        assert_eq!(next.as_deref(), Some("49"));
        let (_, next) = linkwarden_page(r#"{"data":{"links":[],"nextCursor":null}}"#, &[]);
        assert_eq!(next, None);
        assert_eq!(
            linkwarden_url("https://lw.example", "3", Some("49")),
            "https://lw.example/api/v1/links?collectionId=3&sort=0&cursor=49"
        );
    }

    #[test]
    fn pocket() {
        let f = from_pocket(POCKET);
        assert_eq!(f.entries.len(), 2);
        assert!(f.entries[0].reading_list);
        assert!(!f.entries[0].read);
        assert_eq!(f.entries[0].tags, vec!["rust", "reading"]);
        assert!(f.entries[1].read);
    }

    #[test]
    fn planning_never_adds_twice() {
        let mut all = All::from_records(vec![], "me");
        all.folders.push(Folder {
            id: "rec".into(),
            name: "Recipes".into(),
            ..Default::default()
        });
        all.links.push(Link {
            id: "old".into(),
            url: "https://taste.com.au/ragu".into(),
            match_key: plenty_links::matchkey::match_key("https://taste.com.au/ragu"),
            tags: vec!["dinner".into()],
            ..Default::default()
        });
        let mut f = from_linkwarden(LINKWARDEN);
        f.entries[1].tags = vec!["slow".into()];
        f.entries[1].note = Some("Double it".into());
        f.entries.push(Entry {
            url: "https://danluu.com".into(),
            title: "again".into(),
            tags: vec!["essays".into()],
            ..Default::default()
        });
        let p = plan(&all, &f, None, "me", 5, &mut ids());
        assert_eq!(p.links.len(), 1, "only Dan Luu is new");
        assert_eq!(p.already, 2);
        assert_eq!(p.skipped, 1);
        assert_eq!(p.changed.len(), 1);
        assert_eq!(p.changed[0].tags, vec!["dinner", "slow"]);
        assert_eq!(p.changed[0].note.as_deref(), Some("Double it"));
        assert_eq!(p.links[0].tags, vec!["reading", "essays"]);
        // Recipes is reused; Unorganized and Dinners are new
        let names: Vec<&str> = p.folders.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, vec!["Unorganized", "Dinners"]);
        assert_eq!(p.folders[1].parent.as_deref(), Some("rec"));
        assert_eq!(
            p.words(),
            "Added 1 link and 2 folders. 2 were already here. 1 couldn't come in."
        );
    }

    #[test]
    fn browsers_and_under_a_folder() {
        let html = r#"<DL><p><DT><A HREF="https://top.example/">Top</A><DT><H3>Bar</H3><DL><p><DT><A HREF="https://bar.example/" TOREAD="1">Bar link</A></DL><p></DL><p>"#;
        let all = All::from_records(vec![], "me");
        let p = plan(&all, &from_html(html), None, "me", 5, &mut ids());
        assert_eq!(p.links[0].folder, UNSORTED);
        assert_eq!(p.links[1].folder, p.folders[0].id);
        assert!(p.mine[0].reading_list);
        let mut all2 = All::from_records(vec![], "me");
        all2.folders.push(Folder {
            id: "imp".into(),
            name: "Imported".into(),
            ..Default::default()
        });
        let p = plan(&all2, &from_html(html), Some("imp"), "me", 5, &mut ids());
        assert_eq!(p.links[0].folder, "imp");
        assert_eq!(p.folders[0].parent.as_deref(), Some("imp"));
        let x = r#"<xbel><folder><title>F</title><bookmark href="https://x.example/"><title>X</title></bookmark></folder></xbel>"#;
        assert_eq!(from_xbel(x).entries[0].path, vec!["F"]);
    }

    #[test]
    fn words_and_numbers() {
        assert_eq!(thousands(1204), "1,204");
        assert_eq!(thousands(1_000_000), "1,000,000");
        assert_eq!(thousands(12), "12");
        let p = Plan {
            links: vec![Link::default(); 1204],
            folders: vec![Folder::default(); 86],
            already: 14,
            ..Default::default()
        };
        assert_eq!(
            p.words(),
            "Added 1,204 links and 86 folders. 14 were already here."
        );
    }

    #[test]
    fn junk_never_crashes() {
        for t in [
            "",
            "{",
            "[]",
            "null",
            r#"{"bookmarks":5}"#,
            r#"{"collections":[{"links":[{"url":7}]}]}"#,
            "\u{0}",
        ] {
            let _ = from_karakeep(t);
            let _ = from_linkwarden(t);
            let _ = from_pocket(t);
            let _ = karakeep_page(t, &[]);
            let _ = linkwarden_page(t, &[]);
        }
    }
}
