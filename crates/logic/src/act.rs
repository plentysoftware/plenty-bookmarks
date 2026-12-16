//! The changes people make (design handover §5, §8): saving links (from the share sheet, Add a link, the tile),
//! changing and moving them, favourites and the reading list (each person's own), tags on many links at once,
//! folders and smart folders, Rules, merging, sharing a folder, deleting to the bin with Undo and bringing back. After
//! each change a sync is asked for soon and the widgets are drawn again.

use bookmarks::model::{All, Copies, Folder, Link, Mine, Record, Rule, Smart, UNSORTED};
use bookmarks::save::{Input, Prepared, Source};
use bookmarks::COLLECTION;
use serde_json::json;

use crate::keep::{Kept, Problem};
use crate::phone::{jobs, Phone};

/// A new id for a record made on this phone: `prefix` (the server's device prefix once joined) and random letters.
pub fn next_id(k: &mut Kept, phone: &dyn Phone, prefix: &str) -> String {
    k.state.n += 1;
    let mut x = phone.seed()
        ^ (phone.now() as u64).rotate_left(17)
        ^ k.state.n.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let alphabet = b"abcdefghijkmnpqrstuvwxyz23456789";
    let mut tail = String::new();
    for _ in 0..12 {
        let i = (x % alphabet.len() as u64) as usize;
        tail.push(alphabet.get(i).copied().map(char::from).unwrap_or('a'));
        x /= alphabet.len() as u64;
        if x == 0 {
            x = phone.seed() ^ k.state.n;
        }
    }
    let _ = k.save();
    if prefix.is_empty() {
        format!("bm_{tail}")
    } else {
        format!("{prefix}{tail}")
    }
}

/// The person on this phone (Plenty Connect's id once joined, else this phone's own, made the first time).
pub fn me(k: &mut Kept, phone: &dyn Phone, joined: Option<String>) -> String {
    if let Some(id) = joined.filter(|i| !i.is_empty()) {
        if k.state.person != id {
            let before = k.me();
            k.state.person = id.clone();
            let _ = k.save();
            // what was this phone's own (reading list, favourites, the lock) becomes the person's
            if !before.is_empty() && before != id {
                rekey(k, phone, &before, &id);
            }
        }
        return k.state.person.clone();
    }
    if k.state.me.is_empty() {
        k.state.me = format!("me{}", phone.seed() % 1_000_000_000);
        let _ = k.save();
    }
    k.me()
}

/// A person's own records made before joining, moved to their Plenty Connect id.
fn rekey(k: &Kept, phone: &dyn Phone, from: &str, to: &str) {
    let prefix = format!("{from}.");
    for s in k.store.list(COLLECTION).unwrap_or_default() {
        let Some(rest) = s.id.strip_prefix(&prefix) else {
            continue;
        };
        if s.deleted {
            continue;
        }
        let new_id = format!("{to}.{rest}");
        if k.store
            .put(COLLECTION, &new_id, s.data.clone(), phone.now())
            .is_ok()
        {
            let _ = k.store.forget(COLLECTION, &s.id);
        }
    }
}

fn changed(phone: &dyn Phone) {
    phone.run_job(jobs::SYNC, true);
    phone.widgets_changed();
}

/// Keeps a person's own record, or takes it away when there's nothing in it.
pub fn put_mine(k: &Kept, phone: &dyn Phone, m: &Mine) {
    if m.is_empty() {
        let _ = k.store.forget(COLLECTION, &m.id);
    } else {
        let _ = k.put(&Record::Mine(m.clone()), phone.now());
    }
}

/// What saving a link did.
#[derive(Debug, Clone, PartialEq)]
pub enum Saved {
    /// Kept: its id, the folder it went to, whether tracking bits were taken out, and whether to keep a copy.
    Kept {
        /// The new link's id.
        id: String,
        /// Its folder.
        folder: String,
        /// Tracking bits were taken out.
        cleaned: bool,
        /// Keep a page copy.
        copy: bool,
    },
    /// Already saved (Settings › When a link is already saved › Tell me or Open the saved one): the link it matches.
    Already(String),
}

/// Saves a new link. `again`: the person said to save it again although it's saved already.
pub fn save(
    k: &mut Kept,
    phone: &dyn Phone,
    prefix: &str,
    input: &Input,
    source: Source,
    again: bool,
) -> Result<Saved, Problem> {
    let all = k.all();
    let id = next_id(k, phone, prefix);
    let me = k.me();
    let p: Prepared =
        bookmarks::save::prepare(&all, &k.settings, input, source, &id, &me, phone.now());
    if let Some(d) = &p.duplicate {
        if !again && k.settings.text("save.duplicates") != "again" {
            return Ok(Saved::Already(d.clone()));
        }
    }
    k.put(&Record::Link(p.link.clone()), phone.now())?;
    put_mine(k, phone, &p.mine);
    if input.folder.is_some() || source == Source::Share {
        k.settings.set("save.lastFolder", json!(p.link.folder));
        let _ = k.save();
    }
    changed(phone);
    Ok(Saved::Kept {
        id,
        folder: p.link.folder,
        cleaned: p.cleaned,
        copy: p.copy,
    })
}

/// Every link in a shared text, each saved (the share sheet): the ids kept, the folder, and how many were already
/// saved.
pub fn save_shared(
    k: &mut Kept,
    phone: &dyn Phone,
    prefix: &str,
    text: &str,
    subject: Option<&str>,
    reading: bool,
) -> (Vec<String>, String, usize) {
    let links = bookmarks::save::shared_links(text);
    let mut kept = Vec::new();
    let mut folder = String::new();
    let mut already = 0;
    let one = links.len() == 1;
    for url in links {
        let input = Input {
            url,
            title: if one {
                subject.map(str::to_string)
            } else {
                None
            },
            reading_list: reading.then_some(true),
            ..Default::default()
        };
        match save(k, phone, prefix, &input, Source::Share, false) {
            Ok(Saved::Kept { id, folder: f, .. }) => {
                kept.push(id);
                folder = f;
            }
            Ok(Saved::Already(id)) => {
                already += 1;
                if reading {
                    set_reading(k, phone, &id, true);
                }
            }
            Err(_) => {}
        }
    }
    (kept, folder, already)
}

/// Changes a link (Change link, a moved address updated, a merge): kept as given.
pub fn change(k: &Kept, phone: &dyn Phone, link: &Link) -> Result<(), Problem> {
    let mut l = link.clone();
    l.match_key = plenty_links::matchkey::match_key(&l.url);
    k.put(&Record::Link(l), phone.now())?;
    changed(phone);
    Ok(())
}

/// Moves links into a folder.
pub fn move_links(k: &mut Kept, phone: &dyn Phone, ids: &[String], folder: &str) {
    let all = k.all();
    if all.folder(folder).is_none() {
        return;
    }
    for id in ids {
        if let Some(l) = all.link(id) {
            let mut l = l.clone();
            l.folder = folder.to_string();
            let _ = k.put(&Record::Link(l), phone.now());
        }
    }
    k.settings.set("save.lastFolder", json!(folder));
    let _ = k.save();
    changed(phone);
}

/// Adds tags to links (selecting several, the tag picker).
pub fn add_tags(k: &Kept, phone: &dyn Phone, ids: &[String], tags: &[String]) {
    let all = k.all();
    let tags = bookmarks::tags::tidy(tags);
    for id in ids {
        if let Some(l) = all.link(id) {
            let mut l = l.clone();
            bookmarks::rules::add_tags(&mut l, &tags);
            let _ = k.put(&Record::Link(l), phone.now());
        }
    }
    changed(phone);
}

/// Sets a link's tags (its screen's tag picker).
pub fn set_tags(k: &Kept, phone: &dyn Phone, id: &str, tags: &[String]) {
    if let Some(Record::Link(mut l)) = k.record(id) {
        l.tags = bookmarks::tags::tidy(tags);
        let _ = k.put(&Record::Link(l), phone.now());
        changed(phone);
    }
}

/// Renames a tag on every link (the Tags list).
pub fn rename_tag(k: &Kept, phone: &dyn Phone, from: &str, to: &str) -> usize {
    let changed_links = bookmarks::tags::rename(&k.all().links, from, to);
    for l in &changed_links {
        let _ = k.put(&Record::Link(l.clone()), phone.now());
    }
    changed(phone);
    changed_links.len()
}

/// Takes a tag off every link.
pub fn delete_tag(k: &Kept, phone: &dyn Phone, tag: &str) -> usize {
    let changed_links = bookmarks::tags::delete(&k.all().links, tag);
    for l in &changed_links {
        let _ = k.put(&Record::Link(l.clone()), phone.now());
    }
    changed(phone);
    changed_links.len()
}

/// A person's own record for a link, changed by `f`.
pub fn mine(k: &Kept, phone: &dyn Phone, link: &str, f: impl FnOnce(&mut Mine)) -> Mine {
    let me = k.me();
    let mut m = k.all().mine_for(&me, link);
    f(&mut m);
    put_mine(k, phone, &m);
    changed(phone);
    m
}

/// Favourite or not.
pub fn set_favourite(k: &Kept, phone: &dyn Phone, link: &str, on: bool) {
    mine(k, phone, link, |m| {
        m.favourite = on;
        if !on {
            m.pinned = None;
        }
    });
}

/// Unpins a favourite from under the bar (it stays a favourite).
pub fn unpin(k: &Kept, phone: &dyn Phone, link: &str) {
    mine(k, phone, link, |m| m.pinned = Some(false));
}

/// On the reading list or not.
pub fn set_reading(k: &Kept, phone: &dyn Phone, link: &str, on: bool) {
    let now = phone.now();
    let me = k.me();
    let m = bookmarks::reading::set_on_list(&k.all().mine_for(&me, link), on, now);
    put_mine(k, phone, &m);
    changed(phone);
}

/// Opened (Last opened, Not opened in a year).
pub fn opened(k: &Kept, phone: &dyn Phone, link: &str) {
    let now = phone.now();
    mine(k, phone, link, |m| m.last_opened = Some(now));
}

/// Where you're up to in the reader: whether it was just read, and whether the link then goes to the bin.
pub fn progress(k: &Kept, phone: &dyn Phone, link: &str, at: i64) -> bool {
    let me = k.me();
    let (m, read) =
        bookmarks::reading::progress(&k.all().mine_for(&me, link), at, &k.settings, phone.now());
    put_mine(k, phone, &m);
    if read {
        after_read(k, phone, link);
    }
    read
}

/// Mark as read (or unread again).
pub fn mark_read(k: &Kept, phone: &dyn Phone, link: &str, read: bool) {
    let me = k.me();
    let m = bookmarks::reading::mark(&k.all().mine_for(&me, link), read, phone.now());
    put_mine(k, phone, &m);
    if read {
        after_read(k, phone, link);
    }
    changed(phone);
}

fn after_read(k: &Kept, phone: &dyn Phone, link: &str) {
    if bookmarks::reading::bin_after_reading(&k.settings) {
        let _ = k.store.delete(COLLECTION, link, phone.now());
    }
}

/// A reminder to read one link.
pub fn remind(k: &Kept, phone: &dyn Phone, link: &str, at: i64, title: &str) {
    mine(k, phone, link, |m| m.remind_at = Some(at));
    phone.remind_at(
        crate::notes::link_number(link),
        at,
        &crate::w("bm_remind_title"),
        title,
    );
}

/// Deletes links, folders, smart folders or rules: to the bin (a folder with everything in it). The ids that went,
/// for Undo.
pub fn delete(k: &Kept, phone: &dyn Phone, ids: &[String]) -> Vec<String> {
    let all = k.all();
    let mut gone = Vec::new();
    for id in ids {
        if id == UNSORTED {
            continue;
        }
        if all.folder(id).is_some() {
            let (folders, links) = bookmarks::folders::with_everything(&all, id);
            for x in links.into_iter().chain(folders.into_iter().rev()) {
                if !gone.contains(&x) {
                    gone.push(x);
                }
            }
        } else if !gone.contains(id) {
            gone.push(id.clone());
        }
    }
    let now = phone.now();
    for id in &gone {
        let _ = k.store.delete(COLLECTION, id, now);
    }
    changed(phone);
    gone
}

/// Undo a delete: everything that went comes back.
pub fn undelete(k: &Kept, phone: &dyn Phone, ids: &[String]) {
    for id in ids {
        let _ = k.store.put_back(COLLECTION, id);
    }
    changed(phone);
}

/// Undo a save straight after it: a link never sent goes without a trace; one already sent goes to the bin.
pub fn unsave(k: &Kept, phone: &dyn Phone, id: &str) {
    let sent = k
        .store
        .get(COLLECTION, id)
        .ok()
        .flatten()
        .is_some_and(|s| s.rev > 0);
    if sent {
        let _ = k.store.delete(COLLECTION, id, phone.now());
    } else {
        let _ = k.store.forget(COLLECTION, id);
    }
    let me = k.me();
    let _ = k.store.forget(COLLECTION, &Mine::id_for(&me, id));
    changed(phone);
}

/// Brings one thing back from the bin; a folder comes back with whatever went with it (and its folder, if that's
/// in the bin too).
pub fn put_back(k: &Kept, phone: &dyn Phone, id: &str) {
    let bin = k.bin();
    let when = bin.iter().find(|(i, _, _)| i == id).map(|(_, _, t)| *t);
    let mut back = vec![id.to_string()];
    if let (Some(t), Some((_, Record::Folder(_), _))) = (when, bin.iter().find(|(i, _, _)| i == id))
    {
        back.extend(
            bin.iter()
                .filter(|(i, _, at)| *at == t && i != id)
                .map(|(i, _, _)| i.clone()),
        );
    }
    if let Some((_, Record::Link(l), _)) = bin.iter().find(|(i, _, _)| i == id) {
        if bin
            .iter()
            .any(|(i, r, _)| *i == l.folder && matches!(r, Record::Folder(_)))
        {
            back.push(l.folder.clone());
        }
    }
    for x in back {
        let _ = k.store.put_back(COLLECTION, &x);
    }
    changed(phone);
}

/// A new folder at the end of `parent`.
pub fn new_folder(
    k: &mut Kept,
    phone: &dyn Phone,
    prefix: &str,
    name: &str,
    parent: Option<&str>,
) -> Result<String, Problem> {
    let all = k.all();
    let parent = parent.filter(|p| all.folder(p).is_some() && *p != UNSORTED);
    if let Some(p) = parent {
        if bookmarks::folders::depth(&all, p) >= bookmarks::folders::MAX_DEPTH {
            return Err(Problem(crate::w("bm_too_deep")));
        }
    }
    let id = next_id(k, phone, prefix);
    let f = Folder {
        id: id.clone(),
        name: name.trim().chars().take(200).collect(),
        parent: parent.map(str::to_string),
        order: bookmarks::folders::next_order(&all, parent),
        locked: parent.is_some_and(|p| bookmarks::folders::is_locked(&all, p)),
        ..Default::default()
    };
    k.put(&Record::Folder(f), phone.now())?;
    changed(phone);
    Ok(id)
}

/// Changes a folder (rename, icon and colour, page copies, arranging): kept as given.
pub fn put_folder(k: &Kept, phone: &dyn Phone, f: &Folder) {
    let _ = k.put(&Record::Folder(f.clone()), phone.now());
    changed(phone);
}

/// Moves a folder into another (or to the top), when that's allowed.
pub fn move_folder(k: &Kept, phone: &dyn Phone, id: &str, to: Option<&str>) -> bool {
    let all = k.all();
    if !bookmarks::folders::can_move(&all, id, to) {
        return false;
    }
    if let Some(f) = all.folder(id) {
        let mut f = f.clone();
        f.parent = to.map(str::to_string);
        f.order = bookmarks::folders::next_order(&all, to);
        put_folder(k, phone, &f);
    }
    true
}

/// Page copies for one folder.
pub fn set_copies(k: &Kept, phone: &dyn Phone, id: &str, copies: Copies) {
    if let Some(f) = k.all().folder(id) {
        let mut f = f.clone();
        f.copies = copies;
        put_folder(k, phone, &f);
    }
}

/// Shares a folder (Plenty Core's share string); its links follow it on the server.
pub fn share_folder(k: &Kept, phone: &dyn Phone, id: &str, share: &str) -> bool {
    let all = k.all();
    if !bookmarks::folders::can_share(&all, id) {
        return false;
    }
    let ok = k.store.set_share(COLLECTION, id, share).is_ok();
    changed(phone);
    ok
}

/// A smart folder kept (new or changed).
pub fn put_smart(
    k: &mut Kept,
    phone: &dyn Phone,
    prefix: &str,
    id: Option<&str>,
    name: &str,
    search: &str,
) -> String {
    let id = id
        .map(str::to_string)
        .unwrap_or_else(|| next_id(k, phone, prefix));
    let order = k.all().smart.len() as f64;
    let s = Smart {
        id: id.clone(),
        name: name.trim().to_string(),
        search: search.trim().to_string(),
        order,
        ..Default::default()
    };
    let _ = k.put(&Record::Smart(s), phone.now());
    changed(phone);
    id
}

/// A rule kept (new or changed).
pub fn put_rule(k: &mut Kept, phone: &dyn Phone, prefix: &str, rule: &Rule) -> String {
    let mut r = rule.clone();
    if r.id.is_empty() {
        r.id = next_id(k, phone, prefix);
        r.order = k
            .all()
            .rules
            .iter()
            .map(|x| x.order + 1.0)
            .fold(0.0, f64::max);
    }
    let _ = k.put(&Record::Rule(r.clone()), phone.now());
    changed(phone);
    r.id
}

/// "Run on links I already have": how many links changed.
pub fn run_rule(k: &Kept, phone: &dyn Phone, rule: &Rule) -> usize {
    let all = k.all();
    let me = k.me();
    let out = bookmarks::rules::run_on(rule, &all.links);
    for (l, a) in &out {
        let _ = k.put(&Record::Link(l.clone()), phone.now());
        if a.reading_list || a.favourite {
            let mut m = all.mine_for(&me, &l.id);
            if a.reading_list && !m.reading_list {
                m = bookmarks::reading::set_on_list(&m, true, phone.now());
            }
            m.favourite |= a.favourite;
            put_mine(k, phone, &m);
        }
    }
    changed(phone);
    out.len()
}

/// Merges links saved twice: `keep` stays with every tag and note; the others go to the bin.
pub fn merge(k: &Kept, phone: &dyn Phone, keep: &str, others: &[String]) -> Vec<String> {
    let all = k.all();
    let Some(kept) = all.link(keep) else {
        return Vec::new();
    };
    let rest: Vec<&Link> = others
        .iter()
        .filter(|o| *o != keep)
        .filter_map(|o| all.link(o))
        .collect();
    let merged = bookmarks::cleanup::merge(kept, &rest);
    let _ = k.put(&Record::Link(merged), phone.now());
    let ids: Vec<String> = rest.iter().map(|l| l.id.clone()).collect();
    delete(k, phone, &ids)
}

/// Brings everything in `plan` in (an import).
pub fn take_in(k: &Kept, phone: &dyn Phone, plan: &bookmarks::imports::Plan) {
    let now = phone.now();
    for f in &plan.folders {
        let _ = k.put(&Record::Folder(f.clone()), now);
    }
    for l in plan.links.iter().chain(plan.changed.iter()) {
        let _ = k.put(&Record::Link(l.clone()), now);
    }
    for m in &plan.mine {
        put_mine(k, phone, m);
    }
    changed(phone);
}

/// Ends first open.
pub fn welcomed(k: &mut Kept) {
    k.state.welcomed = true;
    let _ = k.save();
}

/// Everything, for the person on this phone.
pub fn all(k: &Kept) -> All {
    k.all()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    #[test]
    fn saving_from_the_share_sheet() {
        let (_d, mut k, p) = Fake::kept();
        let (ids, folder, already) = save_shared(
            &mut k,
            &p,
            "d1_",
            "Two: https://a.com/x?utm_source=t and https://b.com/y",
            None,
            false,
        );
        assert_eq!(ids.len(), 2);
        assert_eq!(folder, UNSORTED);
        assert_eq!(already, 0);
        let (ids2, _, already2) =
            save_shared(&mut k, &p, "d1_", "https://a.com/x", Some("A"), true);
        assert!(ids2.is_empty());
        assert_eq!(already2, 1);
        let all = k.all();
        let a = all
            .links
            .iter()
            .find(|l| l.url == "https://a.com/x")
            .unwrap();
        assert!(
            all.mine_for(&k.me(), &a.id).reading_list,
            "Add to reading list on a saved link puts it on the list"
        );
        assert!(p.jobs().contains(&"sync".to_string()));
    }

    #[test]
    fn delete_undo_and_the_bin() {
        let (_d, mut k, p) = Fake::kept();
        let f = new_folder(&mut k, &p, "d1_", "Recipes", None).unwrap();
        let Saved::Kept { id, .. } = save(
            &mut k,
            &p,
            "d1_",
            &Input {
                url: "https://e.com/".into(),
                folder: Some(f.clone()),
                ..Default::default()
            },
            Source::Form,
            false,
        )
        .unwrap() else {
            panic!()
        };
        let gone = delete(&k, &p, std::slice::from_ref(&f));
        assert_eq!(gone.len(), 2);
        assert!(k.all().links.is_empty());
        assert_eq!(k.bin().len(), 2);
        put_back(&k, &p, &f);
        assert_eq!(
            k.all().links[0].id,
            id,
            "a folder comes back with its links"
        );
        assert!(delete(&k, &p, &[UNSORTED.into()]).is_empty());
        unsave(&k, &p, &id);
        assert!(k.all().links.is_empty());
    }

    #[test]
    fn reading_and_favourites_are_mine() {
        let (_d, mut k, p) = Fake::kept();
        let Saved::Kept { id, .. } = save(
            &mut k,
            &p,
            "",
            &Input {
                url: "https://e.com/".into(),
                ..Default::default()
            },
            Source::Form,
            false,
        )
        .unwrap() else {
            panic!()
        };
        set_reading(&k, &p, &id, true);
        set_favourite(&k, &p, &id, true);
        assert!(progress(&k, &p, &id, 97));
        let m = k.all().mine_for(&k.me(), &id);
        assert!(m.read && m.favourite);
        set_favourite(&k, &p, &id, false);
        mark_read(&k, &p, &id, false);
        set_reading(&k, &p, &id, false);
        let m = k.all().mine_for(&k.me(), &id);
        assert!(!m.favourite && !m.read && !m.reading_list);
    }

    #[test]
    fn tags_moves_and_rules() {
        let (_d, mut k, p) = Fake::kept();
        let f = new_folder(&mut k, &p, "", "Home", None).unwrap();
        let Saved::Kept { id, .. } = save(
            &mut k,
            &p,
            "",
            &Input {
                url: "https://home-assistant.io/z".into(),
                tags: vec!["zigbee".into()],
                ..Default::default()
            },
            Source::Form,
            false,
        )
        .unwrap() else {
            panic!()
        };
        move_links(&mut k, &p, std::slice::from_ref(&id), &f);
        assert_eq!(k.all().links[0].folder, f);
        assert_eq!(rename_tag(&k, &p, "zigbee", "zha"), 1);
        add_tags(&k, &p, std::slice::from_ref(&id), &["home".into()]);
        assert_eq!(k.all().links[0].tags, vec!["zha", "home"]);
        assert_eq!(delete_tag(&k, &p, "HOME"), 1);
        let rule = Rule {
            on: true,
            when: vec![bookmarks::model::When {
                field: "site".into(),
                op: "is".into(),
                value: "home-assistant.io".into(),
            }],
            then: bookmarks::model::Then {
                tags: Some(vec!["smart-home".into()]),
                ..Default::default()
            },
            ..Default::default()
        };
        let rid = put_rule(&mut k, &p, "", &rule);
        assert!(!rid.is_empty());
        assert_eq!(run_rule(&k, &p, &rule), 1);
        assert!(k.all().links[0].tags.contains(&"smart-home".to_string()));
    }

    #[test]
    fn joining_keeps_my_own() {
        let (_d, mut k, p) = Fake::kept();
        let before = me(&mut k, &p, None);
        let Saved::Kept { id, .. } = save(
            &mut k,
            &p,
            "",
            &Input {
                url: "https://e.com/".into(),
                ..Default::default()
            },
            Source::Form,
            false,
        )
        .unwrap() else {
            panic!()
        };
        set_favourite(&k, &p, &id, true);
        assert_eq!(me(&mut k, &p, Some("per_aaaaaaaa".into())), "per_aaaaaaaa");
        assert!(k.all().mine_for("per_aaaaaaaa", &id).favourite);
        assert!(!before.is_empty());
    }

    #[test]
    fn folders_move_without_loops() {
        let (_d, mut k, p) = Fake::kept();
        let a = new_folder(&mut k, &p, "", "A", None).unwrap();
        let b = new_folder(&mut k, &p, "", "B", Some(&a)).unwrap();
        assert!(!move_folder(&k, &p, &a, Some(&b)));
        assert!(move_folder(&k, &p, &b, None));
        assert!(share_folder(&k, &p, &a, "household"));
        assert!(!share_folder(&k, &p, UNSORTED, "household"));
    }
}
