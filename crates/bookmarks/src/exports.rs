//! Sending links out (design handover §7.9, §9.4): browser bookmarks (Netscape HTML) and XBEL (Plenty Core's
//! `bookmark_files`), CSV (title, address, folder path, tags, note, added, reading list, read; with Plenty Core's
//! formula guard), and a folder as one self-contained web page (no scripts).

use std::collections::HashSet;

use jiff::tz::TimeZone;
use plenty_backup::csv::{line, Quote};
use plenty_links::bookmark_files::{escape, exportable, Folder as BFolder, Item, Link as BLink};

use crate::model::{All, Link, UNSORTED};

fn blink(all: &All, me: &str, l: &Link) -> BLink {
    let m = all.mine_for(me, &l.id);
    BLink {
        url: l.url.clone(),
        title: l.title.clone(),
        added: Some(l.added).filter(|a| *a > 0),
        modified: None,
        tags: l.tags.clone(),
        note: l.note.clone(),
        icon: None,
        shortcut: None,
        to_read: m.reading_list && !m.read,
    }
}

fn fill_folder(
    all: &All,
    me: &str,
    id: &str,
    hidden: &HashSet<String>,
    out: &mut BFolder,
    depth: usize,
) {
    if depth > crate::folders::MAX_DEPTH {
        return;
    }
    for f in crate::folders::children(all, Some(id)) {
        if hidden.contains(&f.id) {
            continue;
        }
        let mut sub = BFolder {
            title: f.name.clone(),
            ..Default::default()
        };
        fill_folder(all, me, &f.id, hidden, &mut sub, depth + 1);
        out.children.push(Item::Folder(sub));
    }
    let mut links = crate::folders::links_in(all, id);
    links.sort_by(|a, b| crate::lists::by_order_then_newest(a, b));
    for l in links {
        out.children.push(Item::Link(blink(all, me, l)));
    }
}

/// Everything as a tree (`folder`: one folder and what's inside it), leaving out `hidden` folders.
pub fn tree(all: &All, me: &str, folder: Option<&str>, hidden: &HashSet<String>) -> BFolder {
    match folder {
        Some(id) => {
            let mut root = BFolder {
                title: all.folder_name(id),
                ..Default::default()
            };
            fill_folder(all, me, id, hidden, &mut root, 1);
            root
        }
        None => {
            let mut root = BFolder {
                title: crate::words::w("app_name"),
                ..Default::default()
            };
            for f in crate::folders::children(all, None) {
                if hidden.contains(&f.id) {
                    continue;
                }
                let mut sub = BFolder {
                    title: f.name.clone(),
                    ..Default::default()
                };
                fill_folder(all, me, &f.id, hidden, &mut sub, 1);
                root.children.push(Item::Folder(sub));
            }
            let mut loose: Vec<&Link> = all
                .links
                .iter()
                .filter(|l| l.folder == UNSORTED || all.folder(&l.folder).is_none())
                .collect();
            loose.sort_by(|a, b| crate::lists::by_order_then_newest(a, b));
            for l in loose {
                root.children.push(Item::Link(blink(all, me, l)));
            }
            root
        }
    }
}

/// Browser bookmarks (Netscape HTML).
pub fn html(all: &All, me: &str, folder: Option<&str>, hidden: &HashSet<String>) -> String {
    plenty_links::bookmark_files::netscape::write(&tree(all, me, folder, hidden))
}

/// XBEL.
pub fn xbel(all: &All, me: &str, folder: Option<&str>, hidden: &HashSet<String>) -> String {
    plenty_links::bookmark_files::xbel::write(&tree(all, me, folder, hidden))
}

/// CSV: title, address, folder path, tags, note, added, reading list, read.
pub fn csv(all: &All, me: &str, hidden: &HashSet<String>, tz: &TimeZone) -> String {
    let w = crate::words::w;
    let mut out = line(
        &[
            w("bm_csv_title"),
            w("bm_csv_address"),
            w("bm_csv_folder"),
            w("bm_csv_tags"),
            w("bm_csv_note"),
            w("bm_csv_added"),
            w("bm_csv_reading"),
            w("bm_csv_read"),
        ],
        Quote::WhenNeeded,
    );
    let mut links: Vec<&Link> = all
        .links
        .iter()
        .filter(|l| !hidden.contains(&l.folder))
        .collect();
    links.sort_by_key(|l| l.added);
    for l in links {
        let m = all.mine_for(me, &l.id);
        let yes_no = |b: bool| if b { w("bm_yes") } else { w("bm_no") };
        out.push_str(&line(
            &[
                l.title.clone(),
                l.url.clone(),
                crate::folders::path_words(all, &l.folder),
                l.tags.join(", "),
                l.note.clone().unwrap_or_default(),
                crate::time::day_key(l.added, tz),
                yes_no(m.reading_list),
                yes_no(m.read),
            ],
            Quote::WhenNeeded,
        ));
    }
    out
}

fn page_links(
    all: &All,
    id: &str,
    icon: &dyn Fn(&str) -> Option<String>,
    out: &mut String,
    depth: usize,
) {
    let mut links = crate::folders::links_in(all, id);
    links.sort_by(|a, b| crate::lists::by_order_then_newest(a, b));
    if !links.is_empty() {
        out.push_str("<ul>\n");
    }
    for l in &links {
        if !exportable(&l.url) {
            continue;
        }
        out.push_str("<li>");
        match l.icon.as_deref().and_then(icon) {
            Some(data) if data.starts_with("data:image/") => {
                out.push_str(&format!(
                    "<img src=\"{}\" alt=\"\" width=\"16\" height=\"16\"> ",
                    escape(&data)
                ));
            }
            _ => {}
        }
        out.push_str(&format!(
            "<a href=\"{}\">{}</a><br><small>{}",
            escape(&l.url),
            escape(if l.title.is_empty() { &l.url } else { &l.title }),
            escape(&l.url)
        ));
        if !l.tags.is_empty() {
            out.push_str(&format!(" · {}", escape(&l.tags.join(", "))));
        }
        out.push_str("</small>");
        if let Some(n) = l.note.as_deref().filter(|n| !n.trim().is_empty()) {
            out.push_str(&format!("<p>{}</p>", escape(n).replace('\n', "<br>")));
        }
        out.push_str("</li>\n");
    }
    if !links.is_empty() {
        out.push_str("</ul>\n");
    }
    if depth >= crate::folders::MAX_DEPTH {
        return;
    }
    for f in crate::folders::children(all, Some(id)) {
        let h = (depth + 2).min(6);
        out.push_str(&format!("<h{h}>{}</h{h}>\n", escape(&f.name)));
        page_links(all, &f.id, icon, out, depth + 1);
    }
}

/// A folder as one self-contained web page: its name, its links grouped by the folders inside it, each with its site
/// icon (inline), title, address, tags and note. No scripts, nothing fetched.
pub fn folder_page(all: &All, id: &str, icon: &dyn Fn(&str) -> Option<String>) -> String {
    let name = escape(&all.folder_name(id));
    let mut out = format!(
        "<!DOCTYPE html>\n<html lang=\"en-AU\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data:; style-src 'unsafe-inline'\">\n<title>{name}</title>\n<style>body{{font-family:system-ui,sans-serif;max-width:760px;margin:2em auto;padding:0 16px;color:#1b1b1b;background:#fff}}h1{{color:#0F766E}}a{{color:#0F766E}}li{{margin:.6em 0;list-style:none}}small{{color:#555}}img{{vertical-align:middle}}p{{margin:.3em 0}}@media (prefers-color-scheme:dark){{body{{background:#000;color:#eee}}small{{color:#aaa}}a,h1{{color:#5EC4B6}}}}</style></head>\n<body>\n<h1>{name}</h1>\n"
    );
    page_links(all, id, icon, &mut out, 0);
    out.push_str(&format!(
        "<footer><small>{}</small></footer>\n</body></html>\n",
        escape(&crate::words::w("bm_page_footer"))
    ));
    out
}

/// The file name for an export ("Plenty Bookmarks 2026-12-16.html").
pub fn file_name(kind: &str, day: &str) -> String {
    let ext = match kind {
        "html" | "page" => "html",
        "xbel" => "xbel",
        "csv" => "csv",
        _ => "plentybookmarks",
    };
    format!("Plenty Bookmarks {day}.{ext}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Folder, Mine};

    fn all() -> All {
        let mut a = All::from_records(vec![], "me");
        a.folders.push(Folder {
            id: "rec".into(),
            name: "Recipes".into(),
            ..Default::default()
        });
        a.folders.push(Folder {
            id: "din".into(),
            name: "Dinners".into(),
            parent: Some("rec".into()),
            ..Default::default()
        });
        a.folders.push(Folder {
            id: "lock".into(),
            name: "Private".into(),
            locked: true,
            ..Default::default()
        });
        let mk = |id: &str, title: &str, url: &str, folder: &str| Link {
            id: id.into(),
            title: title.into(),
            url: url.into(),
            folder: folder.into(),
            added: 1_702_339_200_000,
            ..Default::default()
        };
        let mut ragu = mk("1", "Ragu & pasta", "https://taste.com.au/ragu", "din");
        ragu.tags = vec!["dinner".into(), "=cmd".into()];
        ragu.note = Some("=SUM(A1)".into());
        ragu.icon = Some("h1".into());
        a.links.push(ragu);
        a.links
            .push(mk("2", "Loose", "https://loose.example/", UNSORTED));
        a.links
            .push(mk("3", "Bank", "https://bank.example/", "lock"));
        a.links
            .push(mk("4", "Script", "javascript:alert(1)", "rec"));
        a.mine.push(Mine {
            id: "me.2".into(),
            reading_list: true,
            ..Default::default()
        });
        a
    }

    #[test]
    fn browser_files_both_ways() {
        let a = all();
        let hidden: HashSet<String> = ["lock".to_string()].into();
        let h = html(&a, "me", None, &hidden);
        assert!(!h.contains("bank.example"));
        assert!(!h.contains("javascript:"));
        let back = crate::imports::from_html(&h);
        assert_eq!(back.entries.len(), 2);
        let ragu = back
            .entries
            .iter()
            .find(|e| e.url.contains("ragu"))
            .unwrap();
        assert_eq!(ragu.path, vec!["Recipes", "Dinners"]);
        assert_eq!(ragu.title, "Ragu & pasta");
        assert_eq!(ragu.tags, vec!["dinner", "=cmd"]);
        assert!(
            back.entries
                .iter()
                .find(|e| e.url.contains("loose"))
                .unwrap()
                .reading_list
        );
        let x = xbel(&a, "me", Some("rec"), &hidden);
        let back = crate::imports::from_xbel(&x);
        assert_eq!(back.entries.len(), 1);
        assert_eq!(back.entries[0].path, vec!["Dinners"]);
    }

    #[test]
    fn csv_is_guarded() {
        let a = all();
        let t = TimeZone::get("Australia/Brisbane").unwrap();
        let c = csv(&a, "me", &HashSet::new(), &t);
        let mut lines = c.lines();
        assert_eq!(
            lines.next(),
            Some("Title,Address,Folder,Tags,Note,Added,Reading list,Read")
        );
        assert!(c.contains("'=SUM(A1)"));
        assert!(c.contains("Recipes › Dinners"));
        assert!(c.contains("2023-12-12"));
        assert!(c.contains("\"dinner, =cmd\""));
    }

    #[test]
    fn a_folder_as_a_web_page() {
        let a = all();
        let p = folder_page(&a, "rec", &|h| {
            (h == "h1").then(|| "data:image/png;base64,AAAA".to_string())
        });
        assert!(p.contains("<h1>Recipes</h1>"));
        assert!(p.contains("<h2>Dinners</h2>"));
        assert!(p.contains("Ragu &amp; pasta"));
        assert!(p.contains("data:image/png;base64,AAAA"));
        assert!(!p.contains("<script"));
        assert!(!p.contains("javascript:"));
        assert_eq!(
            file_name("csv", "2026-12-16"),
            "Plenty Bookmarks 2026-12-16.csv"
        );
    }
}
