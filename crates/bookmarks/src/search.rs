//! Search (design handover §5.11, §8.6). Words match titles, addresses, notes, tags and page copies: whole words, in
//! any order, accents ignored. Also `tag:cooking`, `folder:Recipes`, `site:taste.com.au`, `is:reading`, `is:read`,
//! `is:favourite`, `is:broken`, `is:copy`, `is:shared`, `added:2026-12` (a month), `added:>2026-12-01` or
//! `added:<2026-12-01`, and `-` before any of them to leave it out. A smart folder saves one of these searches.
//! Locked folders are left out unless they're open and Settings › Locked folders › Hide locked folders from search
//! is off.

use std::collections::HashSet;

use jiff::tz::TimeZone;

use crate::model::{All, Link};

/// Lower case with accents taken off ("Café" → "cafe").
pub fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars().flat_map(char::to_lowercase) {
        let r = match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => "a",
            'ç' | 'ć' | 'č' | 'ĉ' => "c",
            'ď' | 'đ' => "d",
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' => "e",
            'ğ' | 'ĝ' => "g",
            'ì' | 'í' | 'î' | 'ï' | 'ī' | 'į' | 'ı' => "i",
            'ł' | 'ľ' => "l",
            'ñ' | 'ń' | 'ň' => "n",
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' => "o",
            'ř' => "r",
            'ś' | 'š' | 'ş' => "s",
            'ť' | 'ţ' => "t",
            'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' => "u",
            'ý' | 'ÿ' => "y",
            'ź' | 'ż' | 'ž' => "z",
            'ß' => "ss",
            'æ' => "ae",
            'œ' => "oe",
            'þ' => "th",
            _ => {
                out.push(c);
                continue;
            }
        };
        out.push_str(r);
    }
    out
}

/// The whole words of a text, folded.
pub fn words_of(s: &str) -> Vec<String> {
    fold(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// One part of a search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Term {
    /// A word.
    Word(String),
    /// `tag:`.
    Tag(String),
    /// `folder:`.
    Folder(String),
    /// `site:`.
    Site(String),
    /// `is:`.
    Is(String),
    /// `added:2026-12` or `added:2026-12-01`.
    AddedIn(String),
    /// `added:>…`.
    AddedAfter(String),
    /// `added:<…`.
    AddedBefore(String),
}

/// A search, read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Query {
    /// Every part, with whether it's left out (`-`).
    pub terms: Vec<(bool, Term)>,
}

/// Reads a search. Words in quotes stay together (`folder:"Recipes to try"`).
///
/// ```
/// let q = bookmarks::search::parse("cooking -tag:pans is:reading");
/// assert_eq!(q.terms.len(), 3);
/// ```
pub fn parse(s: &str) -> Query {
    let mut parts: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    for c in s.chars() {
        match c {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => {
                if !cur.is_empty() {
                    parts.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        parts.push(cur);
    }
    let mut terms = Vec::new();
    for p in parts {
        let (not, p) = match p.strip_prefix('-') {
            Some(rest) if !rest.is_empty() => (true, rest.to_string()),
            _ => (false, p),
        };
        let term = match p.split_once(':') {
            Some((k, v)) if !v.is_empty() => match k.to_ascii_lowercase().as_str() {
                "tag" => Term::Tag(v.to_string()),
                "folder" => Term::Folder(v.to_string()),
                "site" => Term::Site(v.to_ascii_lowercase()),
                "is" => Term::Is(v.to_ascii_lowercase()),
                "added" => match (v.strip_prefix('>'), v.strip_prefix('<')) {
                    (Some(d), _) => Term::AddedAfter(d.to_string()),
                    (_, Some(d)) => Term::AddedBefore(d.to_string()),
                    _ => Term::AddedIn(v.to_string()),
                },
                _ => {
                    for w in words_of(&p) {
                        terms.push((not, Term::Word(w)));
                    }
                    continue;
                }
            },
            _ => {
                for w in words_of(&p) {
                    terms.push((not, Term::Word(w)));
                }
                continue;
            }
        };
        terms.push((not, term));
    }
    Query { terms }
}

/// What a link search can see besides the records: page copies' text, the person's own records, the folders that
/// are shared, and which folders are hidden (locked).
pub struct Seen<'a> {
    /// Everything.
    pub all: &'a All,
    /// The person on this phone.
    pub me: &'a str,
    /// A link's page copy text, if kept.
    pub copy_text: &'a dyn Fn(&str) -> Option<String>,
    /// Shared folders' ids.
    pub shared: &'a HashSet<String>,
    /// Folders left out of search (locked ones, and those inside them).
    pub hidden: &'a HashSet<String>,
    /// The phone's time zone.
    pub tz: &'a TimeZone,
}

/// A folder and every folder inside it.
pub fn folder_and_inside(all: &All, id: &str) -> HashSet<String> {
    let mut out: HashSet<String> = HashSet::new();
    out.insert(id.to_string());
    let mut grew = true;
    let mut rounds = 0;
    while grew && rounds < 64 {
        grew = false;
        rounds += 1;
        for f in &all.folders {
            if let Some(p) = &f.parent {
                if out.contains(p) && out.insert(f.id.clone()) {
                    grew = true;
                }
            }
        }
    }
    out
}

/// The folders left out of search: locked ones (with what's inside them) unless open and the setting allows.
pub fn hidden_folders(all: &All, open: &HashSet<String>, hide_even_open: bool) -> HashSet<String> {
    let mut out = HashSet::new();
    for f in all.folders.iter().filter(|f| f.locked) {
        if hide_even_open || !open.contains(&f.id) {
            out.extend(folder_and_inside(all, &f.id));
        }
    }
    out
}

fn host_matches(url: &str, site: &str) -> bool {
    let host = plenty_links::clean::host_of(url);
    let site = site.strip_prefix("www.").unwrap_or(site);
    host == site || host.ends_with(&format!(".{site}"))
}

fn term_matches(t: &Term, l: &Link, seen: &Seen<'_>, text: &dyn Fn() -> Vec<String>) -> bool {
    match t {
        Term::Word(w) => text().iter().any(|x| x == w),
        Term::Tag(tag) => {
            let want = fold(tag);
            l.tags.iter().any(|x| fold(x) == want)
        }
        Term::Folder(name) => {
            let want = fold(name);
            seen.all
                .folders
                .iter()
                .filter(|f| fold(&f.name) == want || f.id == *name)
                .any(|f| folder_and_inside(seen.all, &f.id).contains(&l.folder))
        }
        Term::Site(s) => host_matches(&l.url, s),
        Term::Is(what) => {
            let m = seen.all.mine_for(seen.me, &l.id);
            match what.as_str() {
                "reading" => m.reading_list && !m.read,
                "read" => m.read,
                "favourite" | "favorite" => m.favourite,
                "broken" => l.is_broken(),
                "copy" => l.copy.is_some(),
                "shared" => seen.shared.contains(&l.folder),
                "moved" => l.moved_to().is_some(),
                _ => false,
            }
        }
        Term::AddedIn(d) => {
            let start = crate::time::parse_day(d, seen.tz);
            let end = if d.len() <= 7 {
                crate::time::next_month(d, seen.tz)
            } else {
                start.map(|s| s + crate::time::DAY)
            };
            matches!((start, end), (Some(s), Some(e)) if l.added >= s && l.added < e)
        }
        Term::AddedAfter(d) => crate::time::parse_day(d, seen.tz).is_some_and(|s| l.added >= s),
        Term::AddedBefore(d) => crate::time::parse_day(d, seen.tz).is_some_and(|s| l.added < s),
    }
}

/// Whether a link matches a search (words in its title, address, note, tags or page copy).
pub fn matches(q: &Query, l: &Link, seen: &Seen<'_>) -> bool {
    if seen.hidden.contains(&l.folder) {
        return false;
    }
    let cache: std::cell::RefCell<Option<Vec<String>>> = std::cell::RefCell::new(None);
    let text = || {
        if let Some(c) = cache.borrow().as_ref() {
            return c.clone();
        }
        let mut words = words_of(&l.title);
        words.extend(words_of(&l.url));
        words.extend(words_of(l.note.as_deref().unwrap_or("")));
        for t in &l.tags {
            words.extend(words_of(t));
        }
        if let Some(c) = (seen.copy_text)(&l.id) {
            words.extend(words_of(&c));
        }
        *cache.borrow_mut() = Some(words.clone());
        words
    };
    q.terms
        .iter()
        .all(|(not, t)| term_matches(t, l, seen, &text) != *not)
}

/// A short piece of a page copy around the first word found: (before, the word, after).
pub fn snippet(text: &str, word: &str) -> Option<(String, String, String)> {
    let want = fold(word);
    if want.is_empty() {
        return None;
    }
    let mut at = 0usize;
    for w in text.split_inclusive(|c: char| !c.is_alphanumeric()) {
        let core = w.trim_end_matches(|c: char| !c.is_alphanumeric());
        if fold(core) == want {
            let before: String = text
                .get(..at)
                .unwrap_or("")
                .chars()
                .rev()
                .take(40)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            let after: String = text
                .get(at + core.len()..)
                .unwrap_or("")
                .chars()
                .take(60)
                .collect();
            let before = match before.find(' ') {
                Some(i) if at > 40 => format!("…{}", before.get(i + 1..).unwrap_or("")),
                _ => before,
            };
            return Some((before, core.to_string(), format!("{}…", after.trim_end())));
        }
        at += w.len();
    }
    None
}

/// The search screen's groups (§5.11).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Found {
    /// Tags whose names match the words, with counts.
    pub tags: Vec<(String, usize)>,
    /// Links tagged with a matching tag.
    pub tagged: Vec<String>,
    /// Other links that match.
    pub links: Vec<String>,
    /// Folders whose names match.
    pub folders: Vec<String>,
    /// Links found only in their page copies, with a piece of the text.
    pub in_copies: Vec<(String, (String, String, String))>,
}

impl Found {
    /// How many things were found.
    pub fn total(&self) -> usize {
        self.tags.len()
            + self.tagged.len()
            + self.links.len()
            + self.folders.len()
            + self.in_copies.len()
    }
}

/// Runs a search for the search screen.
pub fn find(q: &str, seen: &Seen<'_>) -> Found {
    let query = parse(q);
    let mut out = Found::default();
    if query.terms.is_empty() {
        return out;
    }
    let plain: Vec<&String> = query
        .terms
        .iter()
        .filter_map(|(not, t)| match t {
            Term::Word(w) if !not => Some(w),
            _ => None,
        })
        .collect();
    let visible: Vec<&Link> = seen
        .all
        .links
        .iter()
        .filter(|l| !seen.hidden.contains(&l.folder))
        .collect();
    if !plain.is_empty() {
        let phrase: String = plain
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        out.tags = crate::tags::counts(visible.iter().copied(), false)
            .into_iter()
            .filter(|(t, _)| {
                let f = fold(t);
                f.contains(&phrase) || plain.iter().all(|w| words_of(t).contains(w))
            })
            .collect();
        out.folders = seen
            .all
            .folders
            .iter()
            .filter(|f| !seen.hidden.contains(&f.id))
            .filter(|f| {
                plain
                    .iter()
                    .all(|w| words_of(&seen.all.folder_name(&f.id)).contains(w))
            })
            .map(|f| f.id.clone())
            .collect();
    }
    let tag_names: Vec<String> = out.tags.iter().map(|(t, _)| fold(t)).collect();
    for l in visible {
        let tagged = !tag_names.is_empty() && l.tags.iter().any(|t| tag_names.contains(&fold(t)));
        if tagged
            && query.terms.iter().all(|(not, t)| {
                matches!(t, Term::Word(_)) || (term_matches(t, l, seen, &Vec::new) != *not)
            })
        {
            out.tagged.push(l.id.clone());
            continue;
        }
        if !matches(&query, l, seen) {
            continue;
        }
        // found without the page copy, or only in it?
        let without = Seen {
            all: seen.all,
            me: seen.me,
            copy_text: &|_| None,
            shared: seen.shared,
            hidden: seen.hidden,
            tz: seen.tz,
        };
        if matches(&query, l, &without) {
            out.links.push(l.id.clone());
        } else if let (Some(text), Some(w)) = ((seen.copy_text)(&l.id), plain.first()) {
            let piece = snippet(&text, w).unwrap_or_default();
            out.in_copies.push((l.id.clone(), piece));
        } else {
            out.links.push(l.id.clone());
        }
    }
    out
}

/// The links a search finds, in the order given (a smart folder, the Links tab's own search).
pub fn filter<'a>(q: &str, seen: &Seen<'a>) -> Vec<&'a Link> {
    let query = parse(q);
    seen.all
        .links
        .iter()
        .filter(|l| matches(&query, l, seen))
        .collect()
}

/// A search in words, for a smart folder's line ("tag:cooking is:reading" → "Tagged cooking · on the reading list").
pub fn in_words(q: &str) -> String {
    let parts: Vec<String> = parse(q)
        .terms
        .iter()
        .map(|(not, t)| {
            let s = match t {
                Term::Word(w) => format!("“{w}”"),
                Term::Tag(x) => crate::words::fill("bm_q_tag", &[x]),
                Term::Folder(x) => crate::words::fill("bm_q_folder", &[x]),
                Term::Site(x) => crate::words::fill("bm_q_site", &[x]),
                Term::Is(x) => crate::words::w(&format!("bm_q_is_{x}")),
                Term::AddedIn(x) => crate::words::fill("bm_q_added_in", &[x]),
                Term::AddedAfter(x) => crate::words::fill("bm_q_added_after", &[x]),
                Term::AddedBefore(x) => crate::words::fill("bm_q_added_before", &[x]),
            };
            if *not {
                crate::words::fill("bm_q_not", &[&s])
            } else {
                s
            }
        })
        .collect();
    parts.join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Check, Folder, Mine, PageCopy};

    fn tz() -> TimeZone {
        TimeZone::get("Australia/Brisbane").unwrap()
    }

    fn link(id: &str, title: &str, url: &str, folder: &str, tags: &[&str], added: i64) -> Link {
        Link {
            id: id.into(),
            title: title.into(),
            url: url.into(),
            folder: folder.into(),
            tags: tags.iter().map(|t| t.to_string()).collect(),
            added,
            ..Default::default()
        }
    }

    /// 1 Dec 2026 and 1 Nov 2026, midday in Brisbane.
    const DEC: i64 = 1_796_090_400_000;
    const NOV: i64 = 1_793_498_400_000;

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
        a.folders.push(Folder {
            id: "in".into(),
            name: "Inside".into(),
            parent: Some("lock".into()),
            ..Default::default()
        });
        a.links.push(link(
            "1",
            "Slow cooker beef ragù",
            "https://www.taste.com.au/ragu",
            "din",
            &["cooking", "dinner"],
            DEC,
        ));
        a.links.push(link(
            "2",
            "Cast iron pans",
            "https://shop.example.com/pans",
            "unsorted",
            &["Cooking"],
            NOV,
        ));
        let mut z = link(
            "3",
            "Setting up a Zigbee coordinator",
            "https://home-assistant.io/zha",
            "unsorted",
            &["zigbee"],
            DEC,
        );
        z.note = Some("Use the SkyConnect stick".into());
        z.copy = Some(PageCopy {
            hash: "h".into(),
            kind: "text".into(),
            ..Default::default()
        });
        a.links.push(z);
        let mut b = link(
            "4",
            "Paluma camping",
            "https://parks.qld.gov.au/paluma",
            "unsorted",
            &[],
            NOV,
        );
        b.check = Some(Check {
            state: "broken".into(),
            ..Default::default()
        });
        a.links.push(b);
        a.links.push(link(
            "5",
            "Bank passwords",
            "https://bank.example/",
            "in",
            &["cooking"],
            DEC,
        ));
        a.mine.push(Mine {
            id: "me.3".into(),
            reading_list: true,
            favourite: true,
            ..Default::default()
        });
        a.mine.push(Mine {
            id: "me.1".into(),
            read: true,
            ..Default::default()
        });
        a
    }

    fn run(q: &str, a: &All, hidden: &HashSet<String>) -> Vec<String> {
        let shared: HashSet<String> = ["rec".to_string(), "din".to_string()].into();
        let t = tz();
        let copy = |id: &str| {
            (id == "3").then(|| "A coordinator is the radio that starts your network. Put it on a USB extension lead.".to_string())
        };
        let seen = Seen {
            all: a,
            me: "me",
            copy_text: &copy,
            shared: &shared,
            hidden,
            tz: &t,
        };
        filter(q, &seen).into_iter().map(|l| l.id.clone()).collect()
    }

    #[test]
    fn words_whole_any_order_no_accents() {
        let a = all();
        let h = hidden_folders(&a, &HashSet::new(), true);
        assert_eq!(run("ragu beef", &a, &h), vec!["1"]);
        assert_eq!(run("RAGÙ", &a, &h), vec!["1"]);
        assert!(run("rag", &a, &h).is_empty(), "whole words only");
        assert_eq!(run("skyconnect", &a, &h), vec!["3"], "notes");
        assert_eq!(run("extension lead", &a, &h), vec!["3"], "page copies");
        assert_eq!(run("taste", &a, &h), vec!["1"], "addresses");
    }

    #[test]
    fn every_search_word() {
        let a = all();
        let h = hidden_folders(&a, &HashSet::new(), true);
        assert_eq!(run("tag:cooking", &a, &h), vec!["1", "2"]);
        assert_eq!(run("-tag:cooking", &a, &h), vec!["3", "4"]);
        assert_eq!(
            run("folder:Recipes", &a, &h),
            vec!["1"],
            "folders inside count"
        );
        assert_eq!(run("folder:dinners", &a, &h), vec!["1"]);
        assert_eq!(run("site:taste.com.au", &a, &h), vec!["1"]);
        assert_eq!(run("site:example.com", &a, &h), vec!["2"]);
        assert_eq!(run("is:reading", &a, &h), vec!["3"]);
        assert_eq!(run("is:read", &a, &h), vec!["1"]);
        assert_eq!(run("is:favourite", &a, &h), vec!["3"]);
        assert_eq!(run("is:broken", &a, &h), vec!["4"]);
        assert_eq!(run("is:copy", &a, &h), vec!["3"]);
        assert_eq!(run("is:shared", &a, &h), vec!["1"]);
        assert_eq!(run("added:2026-12", &a, &h), vec!["1", "3"]);
        assert_eq!(run("added:2026-11-01", &a, &h), vec!["2", "4"]);
        assert_eq!(run("added:>2026-11-15", &a, &h), vec!["1", "3"]);
        assert_eq!(run("added:<2026-11-15", &a, &h), vec!["2", "4"]);
        assert_eq!(run("-added:2026-12 -is:broken", &a, &h), vec!["2"]);
        assert_eq!(run("folder:\"Recipes\" tag:dinner", &a, &h), vec!["1"]);
    }

    #[test]
    fn locked_folders_are_left_out() {
        let a = all();
        let none: HashSet<String> = HashSet::new();
        let open: HashSet<String> = ["lock".to_string()].into();
        assert!(!run("bank", &a, &hidden_folders(&a, &none, false)).contains(&"5".to_string()));
        assert!(!run("bank", &a, &hidden_folders(&a, &open, true)).contains(&"5".to_string()));
        assert_eq!(
            run("bank", &a, &hidden_folders(&a, &open, false)),
            vec!["5"]
        );
    }

    #[test]
    fn the_search_screen() {
        let a = all();
        let h = hidden_folders(&a, &HashSet::new(), true);
        let shared = HashSet::new();
        let t = tz();
        let copy = |id: &str| {
            (id == "3").then(|| "A coordinator is the radio that starts your network.".to_string())
        };
        let seen = Seen {
            all: &a,
            me: "me",
            copy_text: &copy,
            shared: &shared,
            hidden: &h,
            tz: &t,
        };
        let f = find("cooking", &seen);
        assert_eq!(f.tags, vec![("cooking".to_string(), 2)]);
        assert_eq!(f.tagged, vec!["1", "2"]);
        let f = find("radio", &seen);
        assert_eq!(f.in_copies.len(), 1);
        assert_eq!(f.in_copies[0].1 .1, "radio");
        let f = find("recipes", &seen);
        assert_eq!(f.folders, vec!["rec"]);
        assert_eq!(find("", &seen).total(), 0);
    }

    #[test]
    fn snippets_and_words() {
        let (b, w, a) = snippet("The quick brown fox jumps over the lazy dog", "FOX").unwrap();
        assert_eq!(w, "fox");
        assert!(b.ends_with("brown "));
        assert!(a.starts_with(" jumps"));
        assert_eq!(snippet("nothing", "fox"), None);
        assert_eq!(
            in_words("tag:cooking -is:read"),
            "Tagged cooking · not read"
        );
        assert_eq!(fold("Œuvre Straße Ångström"), "oeuvre strasse angstrom");
    }
}
