//! Your data and Backups (design handover §7.9, §9.4): the Plenty Bookmarks file (backups are this file, with
//! everything, page copies included; a backup a day kept 7, family answer 20), browser bookmarks, XBEL and CSV out,
//! a folder as a web page, and bringing in every format: the Plenty Bookmarks file, browser bookmarks, XBEL,
//! Karakeep's and Linkwarden's files, Pocket's CSV (servers are in `crate::server`).

use std::collections::HashSet;

use bookmarks::bookfile::{self, Book, Parts};
use bookmarks::imports::{Found, Plan};
use bookmarks::model::Record;
use serde_json::Value;

use crate::keep::Kept;
use crate::phone::{tz, Phone};

/// The kinds of file Your data exports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The Plenty Bookmarks file.
    Plenty,
    /// Browser bookmarks (HTML).
    Html,
    /// XBEL.
    Xbel,
    /// CSV.
    Csv,
}

/// Folders left out of exports: locked ones that aren't open on this phone.
pub fn hidden(k: &Kept) -> HashSet<String> {
    let all = k.all();
    if k.key.is_some() {
        HashSet::new()
    } else {
        bookmarks::search::hidden_folders(&all, &HashSet::new(), true)
    }
}

/// Today as `YYYY-MM-DD`.
pub fn today(phone: &dyn Phone) -> String {
    bookmarks::time::day_key(phone.now(), &tz(phone))
}

/// An export: (file name, type, bytes).
pub fn export(
    k: &Kept,
    phone: &dyn Phone,
    kind: Kind,
    parts: Parts,
    password: Option<&str>,
) -> Result<(String, String, Vec<u8>), String> {
    let all = k.all();
    let me = k.me();
    let hide = hidden(k);
    let day = today(phone);
    Ok(match kind {
        Kind::Plenty => {
            let bytes = book_bytes(k, parts, password)?;
            (
                bookmarks::exports::file_name("plenty", &day),
                "application/zip".into(),
                bytes,
            )
        }
        Kind::Html => (
            bookmarks::exports::file_name("html", &day),
            "text/html".into(),
            bookmarks::exports::html(&all, &me, None, &hide).into_bytes(),
        ),
        Kind::Xbel => (
            bookmarks::exports::file_name("xbel", &day),
            "application/xml".into(),
            bookmarks::exports::xbel(&all, &me, None, &hide).into_bytes(),
        ),
        Kind::Csv => (
            bookmarks::exports::file_name("csv", &day),
            "text/csv".into(),
            bookmarks::exports::csv(&all, &me, &hide, &tz(phone)).into_bytes(),
        ),
    })
}

/// The Plenty Bookmarks file's bytes for the chosen parts.
pub fn book_bytes(k: &Kept, parts: Parts, password: Option<&str>) -> Result<Vec<u8>, String> {
    let records = k.records();
    let me = k.me();
    let picked = bookfile::pick(&records, parts, &me);
    let mut files = Vec::new();
    if parts.copies || parts.links {
        for r in &records {
            if let Record::Link(l) = r {
                let mut hashes: Vec<&str> = Vec::new();
                if parts.copies {
                    if let Some(c) = &l.copy {
                        hashes.push(&c.hash);
                    }
                }
                hashes.extend(l.icon.as_deref());
                hashes.extend(l.image.as_deref());
                for h in hashes {
                    if files.iter().any(|(x, _): &(String, Vec<u8>)| x == h) {
                        continue;
                    }
                    if let Some(b) = k.file_bytes(h) {
                        files.push((h.to_string(), b));
                    }
                }
            }
        }
    }
    let settings = if parts.settings {
        k.settings.to_sync()
    } else {
        Default::default()
    };
    // the bin goes too, with when each was deleted (Declan, 17 December 2026: every app's backup carries the bin)
    let bin = k
        .bin()
        .into_iter()
        .filter_map(|(id, r, at)| {
            bookfile::pick(std::slice::from_ref(&r), parts, &me)
                .into_iter()
                .next()
                .map(|(_, v)| (id, v, at))
        })
        .collect();
    let book = Book {
        records: picked,
        settings,
        files,
        bin,
    };
    bookfile::write(&book, password, plenty_crypto::locked::ROUNDS)
}

/// A folder as one web page: (file name, bytes).
pub fn folder_page(k: &Kept, folder: &str) -> (String, Vec<u8>) {
    let all = k.all();
    let icon = |h: &str| {
        let b = k.file_bytes(h)?;
        let kind = if b.starts_with(b"\x89PNG") {
            "png"
        } else {
            "jpeg"
        };
        use plenty_crypto::encoding::b64u;
        // a data: address needs plain base64
        let std = b64u(&b).replace('-', "+").replace('_', "/");
        let pad = "=".repeat((4 - std.len() % 4) % 4);
        Some(format!("data:image/{kind};base64,{std}{pad}"))
    };
    let html = bookmarks::exports::folder_page(&all, folder, &icon);
    let name = format!(
        "{}.html",
        all.folder_name(folder).replace(['/', '\\', ':'], " ")
    );
    (name, html.into_bytes())
}

/// What a file brought in holds, by looking at it.
#[derive(Debug, Clone)]
pub enum Opened {
    /// A Plenty Bookmarks file.
    Book(Book),
    /// Links from another app or a browser.
    Links(Found),
}

/// Reads a file the person picked (any of the formats); `password` for a locked Plenty Bookmarks file.
pub fn open_file(bytes: &[u8], password: Option<&str>) -> Result<Opened, String> {
    if bookfile::is_locked(bytes) || bytes.starts_with(b"PK") {
        return bookfile::read(bytes, password)
            .map(Opened::Book)
            .map_err(|p| p.words());
    }
    let text = String::from_utf8_lossy(bytes);
    let head: String = text
        .chars()
        .take(2000)
        .collect::<String>()
        .to_ascii_lowercase();
    let found = if head.contains("<xbel") {
        bookmarks::imports::from_xbel(&text)
    } else if head.contains("netscape-bookmark")
        || head.contains("<dl")
        || head.contains("<dt>")
        || head.contains("<ul")
    {
        bookmarks::imports::from_html(&text)
    } else if head.trim_start().starts_with('{') {
        let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        if v.get("collections").is_some() {
            bookmarks::imports::from_linkwarden(&text)
        } else {
            bookmarks::imports::from_karakeep(&text)
        }
    } else if head.starts_with("title,") || head.contains(",url,") || head.contains("time_added") {
        bookmarks::imports::from_pocket(&text)
    } else {
        return Err(crate::w("bm_file_not_ours"));
    };
    if found.entries.is_empty() && found.folders.is_empty() {
        return Err(crate::w("bm_file_nothing"));
    }
    Ok(Opened::Links(found))
}

/// Brings links in: the plan, done. `under`: a folder to put them all in.
pub fn bring_in(
    k: &mut Kept,
    phone: &dyn Phone,
    prefix: &str,
    found: &Found,
    under: Option<&str>,
) -> Plan {
    let all = k.all();
    let me = k.me();
    let mut ids = || crate::act::next_id(k, phone, prefix);
    let plan = bookmarks::imports::plan(&all, found, under, &me, phone.now(), &mut ids);
    crate::act::take_in(k, phone, &plan);
    plan
}

/// Brings a Plenty Bookmarks file (or a backup) back: records not here are added; links already here keep theirs
/// with the file's tags and notes merged in; the file's bin goes back to the bin; settings are taken in when chosen.
/// How many records came in.
pub fn bring_back(k: &mut Kept, phone: &dyn Phone, book: &Book, settings: bool) -> usize {
    let mut n = 0;
    let all = k.all();
    for (id, data) in &book.records {
        if k.store
            .get(bookmarks::COLLECTION, id)
            .ok()
            .flatten()
            .is_some()
        {
            continue;
        }
        let r = Record::read_or_keep(id, data.clone());
        if let Record::Link(l) = &r {
            let key = plenty_links::matchkey::match_key(&l.url);
            if let Some(mut here) = all.links.iter().find(|x| x.match_key == key).cloned() {
                bookmarks::rules::add_tags(&mut here, &l.tags);
                let _ = k.put(&Record::Link(here), phone.now());
                continue;
            }
        }
        if k.put(&r, phone.now()).is_ok() {
            n += 1;
        }
    }
    // the bin's go back to the bin with the day they were deleted; what has waited 30 days stays out
    for (id, data, at) in &book.bin {
        let here = k
            .store
            .get(bookmarks::COLLECTION, id)
            .ok()
            .flatten()
            .is_some();
        if here || phone.now() - at >= 30 * 86_400_000 {
            continue;
        }
        let r = Record::read_or_keep(id, data.clone());
        if k.put(&r, phone.now()).is_ok() && k.store.delete(bookmarks::COLLECTION, id, *at).is_ok()
        {
            n += 1;
        }
    }
    for (_, bytes) in &book.files {
        let _ = k.keep_bytes(bytes);
    }
    if settings {
        k.settings.take_synced(&book.settings);
        let _ = k.save();
    }
    phone.run_job(crate::phone::jobs::SYNC, true);
    n
}

/// The backup file's name for now ("plenty-bookmarks-2026-12-16-0302.plentybookmarks").
pub fn backup_name(phone: &dyn Phone) -> String {
    let z = jiff::Timestamp::from_millisecond(phone.now())
        .map(|t| t.to_zoned(tz(phone)))
        .ok();
    let stamp = z
        .map(|z| z.strftime("%Y-%m-%d-%H%M").to_string())
        .unwrap_or_default();
    format!("plenty-bookmarks-{stamp}.plentybookmarks")
}

/// Whether a backup is due (one a day).
pub fn backup_due(last: i64, now: i64) -> bool {
    now - last >= 23 * bookmarks::time::HOUR
}

/// A backup into the app's own `backups` folder, the newest 7 kept.
pub fn daily_backup(k: &Kept, phone: &dyn Phone, dir: &std::path::Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let bytes = book_bytes(k, Parts::default(), None)?;
    std::fs::write(dir.join(backup_name(phone)), bytes).map_err(|e| e.to_string())?;
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.starts_with("plenty-bookmarks-"))
        .collect();
    names.sort();
    while names.len() > 7 {
        let old = names.remove(0);
        let _ = std::fs::remove_file(dir.join(old));
    }
    Ok(())
}

/// What's stored: (links, folders, page copies kept on this phone and their bytes).
pub fn stored(k: &Kept) -> (usize, usize, usize, i64) {
    let all = k.all();
    let copies: Vec<&bookmarks::model::PageCopy> = all
        .links
        .iter()
        .filter_map(|l| l.copy.as_ref())
        .filter(|c| k.has_file(&c.hash))
        .collect();
    let bytes = copies.iter().map(|c| c.size).sum();
    (
        all.links.len(),
        all.folders.len().saturating_sub(1),
        copies.len(),
        bytes,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use bookmarks::save::{Input, Source};

    #[test]
    fn a_backup_comes_back() {
        let (_d, mut k, p) = Fake::kept();
        crate::act::save(
            &mut k,
            &p,
            "",
            &Input {
                url: "https://e.com/".into(),
                tags: vec!["x".into()],
                ..Default::default()
            },
            Source::Form,
            false,
        )
        .unwrap();
        let (name, _, bytes) =
            export(&k, &p, Kind::Plenty, Parts::default(), Some("kettle reef")).unwrap();
        assert!(name.ends_with(".plentybookmarks"));
        let (_d2, mut k2, p2) = Fake::kept();
        let Opened::Book(b) = open_file(&bytes, Some("kettle reef")).unwrap() else {
            panic!()
        };
        assert_eq!(bring_back(&mut k2, &p2, &b, true), 1);
        assert_eq!(k2.all().links[0].tags, vec!["x"]);
        assert_eq!(bring_back(&mut k2, &p2, &b, true), 0, "never twice");
        assert!(open_file(&bytes, None).is_err());
    }

    #[test]
    fn the_bin_goes_in_the_backup_and_comes_back_to_the_bin() {
        let (_d, mut k, p) = Fake::kept();
        for url in ["https://kept.example/", "https://gone.example/"] {
            crate::act::save(
                &mut k,
                &p,
                "",
                &Input {
                    url: url.into(),
                    ..Default::default()
                },
                Source::Form,
                false,
            )
            .unwrap();
        }
        let gone: Vec<String> = k
            .all()
            .links
            .iter()
            .filter(|l| l.url.contains("gone"))
            .map(|l| l.id.clone())
            .collect();
        assert_eq!(crate::act::delete(&k, &p, &gone).len(), 1);
        let (_, _, bytes) = export(&k, &p, Kind::Plenty, Parts::default(), None).unwrap();
        let (_d2, mut k2, p2) = Fake::kept();
        let Opened::Book(b) = open_file(&bytes, None).unwrap() else {
            panic!()
        };
        assert_eq!(bring_back(&mut k2, &p2, &b, true), 2, "the bin's too");
        assert_eq!(k2.all().links.len(), 1, "not back in the list");
        let bin = k2.bin();
        assert_eq!(bin.len(), 1, "back in the bin");
        assert_eq!(bin[0].0, gone[0]);
        assert_eq!(bin[0].2, p.now.get());
        assert_eq!(bring_back(&mut k2, &p2, &b, true), 0, "never twice");
    }

    #[test]
    fn every_format_comes_in() {
        let (_d, mut k, p) = Fake::kept();
        let html = b"<!DOCTYPE NETSCAPE-Bookmark-file-1><DL><p><DT><H3>Bar</H3><DL><p><DT><A HREF=\"https://a.com/\">A</A></DL><p></DL><p>";
        let Opened::Links(f) = open_file(html, None).unwrap() else {
            panic!()
        };
        let plan = bring_in(&mut k, &p, "", &f, None);
        assert_eq!(plan.links.len(), 1);
        assert_eq!(plan.words(), "Added 1 link and 1 folder.");
        let csv = b"title,url,time_added,tags,status\nB,https://b.com/,1700000000,x|y,unread\n";
        let Opened::Links(f) = open_file(csv, None).unwrap() else {
            panic!()
        };
        bring_in(&mut k, &p, "", &f, None);
        let xbel = b"<?xml version=\"1.0\"?><xbel><bookmark href=\"https://c.com/\"><title>C</title></bookmark></xbel>";
        let Opened::Links(f) = open_file(xbel, None).unwrap() else {
            panic!()
        };
        bring_in(&mut k, &p, "", &f, None);
        assert_eq!(k.all().links.len(), 3);
        assert!(open_file(b"just words", None).is_err());
        let (_, _, out) = export(&k, &p, Kind::Csv, Parts::default(), None).unwrap();
        assert!(String::from_utf8_lossy(&out).contains("https://b.com/"));
    }

    #[test]
    fn backups_keep_seven() {
        let (d, k, p) = Fake::kept();
        let dir = d.path().join("backups");
        for i in 0..9 {
            p.now.set(1_797_375_600_000 + i * 60_000);
            daily_backup(&k, &p, &dir).unwrap();
        }
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 7);
        assert!(backup_due(0, 1_797_375_600_000));
    }
}
