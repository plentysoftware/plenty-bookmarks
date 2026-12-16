//! Clean up (design handover §5.12): Saved twice (Merge), Broken links (Fix), Moved links (Update), Not opened in a
//! year (Review), Unread for 60 days (Review). A row only shows when it has something.

use crate::model::{All, Link};
use crate::time::DAY;
use crate::words::{fill, w};

/// Links saved more than once: each group's link ids, oldest first.
pub fn saved_twice(all: &All) -> Vec<Vec<String>> {
    let mut groups: Vec<(String, Vec<&Link>)> = Vec::new();
    for l in &all.links {
        if l.match_key.is_empty() {
            continue;
        }
        match groups.iter_mut().find(|(k, _)| *k == l.match_key) {
            Some((_, g)) => g.push(l),
            None => groups.push((l.match_key.clone(), vec![l])),
        }
    }
    groups
        .into_iter()
        .filter(|(_, g)| g.len() > 1)
        .map(|(_, mut g)| {
            g.sort_by_key(|l| l.added);
            g.into_iter().map(|l| l.id.clone()).collect()
        })
        .collect()
}

/// Merging keeps one link (`keep`) with every tag and note from the others; the others go to the bin. Returns the
/// kept link as it is after.
pub fn merge(keep: &Link, others: &[&Link]) -> Link {
    let mut k = keep.clone();
    for o in others {
        crate::rules::add_tags(&mut k, &o.tags);
        if let Some(n) = o.note.as_deref().map(str::trim).filter(|n| !n.is_empty()) {
            k.note = match k.note.as_deref().map(str::trim).filter(|x| !x.is_empty()) {
                Some(mine) if mine.contains(n) => Some(mine.to_string()),
                Some(mine) => Some(format!("{mine}\n\n{n}")),
                None => Some(n.to_string()),
            };
        }
        if k.copy.is_none() {
            k.copy = o.copy.clone();
        }
        if k.description.is_none() {
            k.description = o.description.clone();
        }
        k.added = k.added.min(o.added);
    }
    k
}

/// Links not opened in a year (never opened counts from when they were saved).
pub fn not_opened(all: &All, me: &str, now: i64) -> Vec<String> {
    all.links
        .iter()
        .filter(|l| {
            let opened = all.mine_for(me, &l.id).last_opened.unwrap_or(l.added);
            now - opened >= 365 * DAY
        })
        .map(|l| l.id.clone())
        .collect()
}

/// Links unread on the reading list for 60 days.
pub fn unread_long(all: &All, me: &str, now: i64) -> Vec<String> {
    all.links
        .iter()
        .filter(|l| {
            let m = all.mine_for(me, &l.id);
            m.reading_list && !m.read && now - m.reading_list_added.unwrap_or(l.added) >= 60 * DAY
        })
        .map(|l| l.id.clone())
        .collect()
}

/// Broken links.
pub fn broken(all: &All) -> Vec<String> {
    all.links
        .iter()
        .filter(|l| l.is_broken())
        .map(|l| l.id.clone())
        .collect()
}

/// Moved links.
pub fn moved(all: &All) -> Vec<String> {
    all.links
        .iter()
        .filter(|l| l.moved_to().is_some())
        .map(|l| l.id.clone())
        .collect()
}

/// One row on the Clean up screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// `twice`, `broken`, `moved`, `old` or `unread`.
    pub key: &'static str,
    /// The title ("Saved twice").
    pub title: String,
    /// The line ("3 links").
    pub line: String,
    /// Its one button (Merge, Fix, Update, Review).
    pub button: String,
}

fn count_line(n: usize) -> String {
    if n == 1 {
        w("bm_one_link")
    } else {
        fill("bm_n_links", &[&n.to_string()])
    }
}

/// The rows to show (only those with something), in the screen's order.
pub fn rows(all: &All, me: &str, now: i64) -> Vec<Row> {
    let mut out = Vec::new();
    let twice: usize = saved_twice(all).iter().map(Vec::len).sum();
    let parts: [(&'static str, usize, &str, &str); 5] = [
        ("twice", twice, "bm_clean_twice", "bm_merge"),
        ("broken", broken(all).len(), "bm_clean_broken", "bm_fix"),
        ("moved", moved(all).len(), "bm_clean_moved", "bm_update"),
        (
            "old",
            not_opened(all, me, now).len(),
            "bm_clean_old",
            "bm_review",
        ),
        (
            "unread",
            unread_long(all, me, now).len(),
            "bm_clean_unread",
            "bm_review",
        ),
    ];
    for (key, n, title, button) in parts {
        if n > 0 {
            out.push(Row {
                key,
                title: w(title),
                line: count_line(n),
                button: w(button),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Check, Mine};

    const NOW: i64 = 1_797_375_600_000;

    fn link(id: &str, url: &str, added: i64) -> Link {
        Link {
            id: id.into(),
            url: url.into(),
            match_key: plenty_links::matchkey::match_key(url),
            added,
            ..Default::default()
        }
    }

    #[test]
    fn twice_and_merging() {
        let mut a = All::from_records(vec![], "me");
        let mut first = link("a", "https://e.com/x", 2);
        first.tags = vec!["house".into()];
        first.note = Some("Ring first.".into());
        first.folder = "house".into();
        let mut second = link("b", "http://www.e.com/x/?utm_source=t", 1);
        second.tags = vec!["House".into(), "bins".into()];
        second.note = Some("Tuesday".into());
        a.links.push(first.clone());
        a.links.push(second.clone());
        a.links.push(link("c", "https://other.org/", 3));
        assert_eq!(saved_twice(&a), vec![vec!["b", "a"]]);
        let m = merge(&first, &[&second]);
        assert_eq!(m.tags, vec!["house", "bins"]);
        assert_eq!(m.note.as_deref(), Some("Ring first.\n\nTuesday"));
        assert_eq!(m.folder, "house");
        assert_eq!(m.added, 1);
        let r = rows(&a, "me", NOW);
        assert_eq!(r[0].title, "Saved twice");
        assert_eq!(r[0].line, "2 links");
        assert_eq!(r[0].button, "Merge");
    }

    #[test]
    fn rows_only_with_something() {
        let mut a = All::from_records(vec![], "me");
        assert!(rows(&a, "me", NOW).is_empty());
        let mut b = link("b", "https://e.com/b", NOW);
        b.check = Some(Check {
            state: "broken".into(),
            ..Default::default()
        });
        a.links.push(b);
        let mut m = link("m", "https://e.com/m", NOW);
        m.check = Some(Check {
            state: "moved".into(),
            moved_to: Some("https://e.com/n".into()),
            ..Default::default()
        });
        a.links.push(m);
        a.links
            .push(link("old", "https://e.com/old", NOW - 400 * DAY));
        let opened = link("opened", "https://e.com/opened", NOW - 400 * DAY);
        a.links.push(opened);
        a.mine.push(Mine {
            id: "me.opened".into(),
            last_opened: Some(NOW - DAY),
            ..Default::default()
        });
        a.links.push(link("r", "https://e.com/r", NOW - 70 * DAY));
        a.mine.push(Mine {
            id: "me.r".into(),
            reading_list: true,
            reading_list_added: Some(NOW - 61 * DAY),
            last_opened: Some(NOW),
            ..Default::default()
        });
        let keys: Vec<&str> = rows(&a, "me", NOW).iter().map(|r| r.key).collect();
        assert_eq!(keys, vec!["broken", "moved", "old", "unread"]);
        assert_eq!(not_opened(&a, "me", NOW), vec!["old"]);
        assert_eq!(unread_long(&a, "me", NOW), vec!["r"]);
    }
}
