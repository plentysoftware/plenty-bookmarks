//! What each tab shows (design handover §5.2–§5.5): the Links tab's rows grouped by when they were saved, its chips,
//! sorts and pinned favourites; the Folders tab's cards and their lines; a folder's own screen; and the Reading list
//! tab with its chips, progress and the "still want these?" card.

use std::collections::HashSet;

use jiff::tz::TimeZone;

use crate::model::{All, Folder, Link, Mine, UNSORTED};
use crate::words::{fill, w};

/// A row for one link.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Row {
    /// The link's id.
    pub id: String,
    /// The title.
    pub title: String,
    /// "site · folder · tags", or "⚠ Can't be reached · folder".
    pub line: String,
    /// The site's first letter (the round tile when there's no icon).
    pub letter: String,
    /// The tile's colour, from the site.
    pub colour: u32,
    /// The site icon's hash, if kept.
    pub icon: Option<String>,
    /// Its folder is shared (a people icon after the folder name).
    pub shared: bool,
    /// On your reading list (a book on the right).
    pub reading: bool,
    /// Can't be reached.
    pub broken: bool,
    /// Where you're up to, 0 to 100 (the reading list).
    pub progress: i64,
    /// "8 min read" (the reading list).
    pub minutes: Option<usize>,
    /// "Added by Sam" (shared folders).
    pub added_by: Option<String>,
}

/// A group of rows under a heading.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Group {
    /// The heading ("Today").
    pub title: String,
    /// The rows.
    pub rows: Vec<Row>,
}

/// The tile colours a site's letter can get (Plenty Core's chart palette, dark enough for white text).
pub const TILE_COLOURS: [u32; 8] = [
    0x1E6FD9, 0xC2410C, 0x0F766E, 0x475569, 0x9A3412, 0x6B21A8, 0x15803D, 0xB91C1C,
];

/// A host's main name, the part people know the site by: "wikipedia" for en.wikipedia.org, "kidsafe" for
/// kidsafe.com.au. The ending (.org, .com.au) goes, then anything in front of the name (en., m., www.).
fn main_name(host: &str) -> &str {
    let mut parts: Vec<&str> = host.split('.').filter(|p| !p.is_empty()).collect();
    if parts.len() > 1 {
        parts.pop();
    }
    // a second-level ending, as in .com.au, .co.uk, .gov.au
    const SECOND: [&str; 10] = [
        "com", "net", "org", "gov", "edu", "co", "ac", "asn", "id", "or",
    ];
    if parts.len() > 1 && parts.last().is_some_and(|p| SECOND.contains(p)) {
        parts.pop();
    }
    // an address (192.168.1.2) keeps its first number
    if host
        .split('.')
        .all(|p| p.chars().all(|c| c.is_ascii_digit()))
    {
        return host;
    }
    parts.last().copied().unwrap_or(host)
}

/// A site's tile: the first letter of its main name (W for en.wikipedia.org) and a colour that's always the same
/// for that site.
pub fn tile(url: &str) -> (String, u32) {
    let host = plenty_links::clean::host_of(url);
    let letter = main_name(&host)
        .chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().collect::<String>())
        .unwrap_or_else(|| "?".into());
    let sum = host
        .bytes()
        .fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(u32::from(b)));
    let colour = TILE_COLOURS
        .get((sum % TILE_COLOURS.len() as u32) as usize)
        .copied()
        .unwrap_or(0x475569);
    (letter, colour)
}

/// What the rows need besides the records.
pub struct Ctx<'a> {
    /// Everything.
    pub all: &'a All,
    /// The person on this phone.
    pub me: &'a str,
    /// Shared folders' ids.
    pub shared: &'a HashSet<String>,
    /// Folders hidden (locked and closed, or hidden until unlocked).
    pub hidden: &'a HashSet<String>,
    /// A person's name by id ("Sam").
    pub name_of: &'a dyn Fn(&str) -> Option<String>,
    /// Now.
    pub now: i64,
    /// The phone's time zone.
    pub tz: &'a TimeZone,
}

/// One link's row.
pub fn row(c: &Ctx<'_>, l: &Link, in_folder: bool) -> Row {
    let m = c.all.mine_for(c.me, &l.id);
    let (letter, colour) = tile(&l.url);
    let shared = c.shared.contains(&l.folder);
    let mut parts: Vec<String> = Vec::new();
    // a link without a title shows its address, shortly, as the title, and not the site again under it
    // ("https://example.org/one, example.org"): the phone check of 18 Dec
    let untitled = l.title.is_empty();
    if l.is_broken() {
        parts.push(w("bm_cant_reach_line"));
    } else if !untitled {
        parts.push(
            l.site
                .clone()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| l.site_words()),
        );
    }
    if !in_folder {
        parts.push(c.all.folder_name(&l.folder));
    }
    if !l.tags.is_empty() {
        parts.push(l.tags.join(", "));
    }
    let added_by = (shared && in_folder && !l.added_by.is_empty() && l.added_by != c.me)
        .then(|| (c.name_of)(&l.added_by).map(|n| fill("bm_added_by", &[&n])))
        .flatten();
    Row {
        id: l.id.clone(),
        title: if untitled {
            short_address(&l.url)
        } else {
            l.title.clone()
        },
        line: parts.join(" · "),
        letter,
        colour,
        icon: l.icon.clone(),
        shared,
        reading: m.reading_list && !m.read,
        broken: l.is_broken(),
        progress: m.progress.clamp(0, 100),
        minutes: l
            .copy
            .as_ref()
            .and_then(|p| p.words)
            .map(|n| plenty_links::readable::reading_minutes(n.max(0) as usize)),
        added_by,
    }
}

/// An address without its `https://` and `www.` and a lone trailing `/`: "example.org/one".
pub fn short_address(url: &str) -> String {
    let s = url
        .trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.");
    s.strip_suffix('/').unwrap_or(s).to_string()
}

/// Hand-arranged order first, then newest.
pub fn by_order_then_newest(a: &Link, b: &Link) -> std::cmp::Ordering {
    match (a.order, b.order) {
        (Some(x), Some(y)) => x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => b.added.cmp(&a.added),
    }
}

/// The Links tab's sorts: `newest`, `oldest`, `name`, `site`, `opened`.
pub fn sort_links(links: &mut [&Link], sort: &str, all: &All, me: &str) {
    match sort {
        "oldest" => links.sort_by_key(|l| l.added),
        "name" => links.sort_by_key(|l| crate::search::fold(&l.title)),
        "site" => links.sort_by(|a, b| {
            plenty_links::clean::host_of(&a.url)
                .cmp(&plenty_links::clean::host_of(&b.url))
                .then_with(|| b.added.cmp(&a.added))
        }),
        "opened" => links.sort_by(|a, b| {
            let oa = all.mine_for(me, &a.id).last_opened.unwrap_or(0);
            let ob = all.mine_for(me, &b.id).last_opened.unwrap_or(0);
            ob.cmp(&oa).then_with(|| b.added.cmp(&a.added))
        }),
        _ => links.sort_by_key(|l| std::cmp::Reverse(l.added)),
    }
}

/// The Links tab's chips.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinksChip {
    /// Every link.
    All,
    /// Favourites.
    Favourites,
    /// Can't be reached.
    Broken,
    /// In Unsorted.
    Unsorted,
}

/// How many links can't be reached (the Broken chip shows only while there are some).
pub fn broken_count(c: &Ctx<'_>) -> usize {
    c.all
        .links
        .iter()
        .filter(|l| l.is_broken() && !c.hidden.contains(&l.folder))
        .count()
}

/// The Links tab: groups by when saved for the newest and oldest sorts, one group otherwise.
pub fn links_tab(c: &Ctx<'_>, chip: LinksChip, sort: &str) -> Vec<Group> {
    let mut links: Vec<&Link> = c
        .all
        .links
        .iter()
        .filter(|l| !c.hidden.contains(&l.folder))
        .filter(|l| match chip {
            LinksChip::All => true,
            LinksChip::Favourites => c.all.mine_for(c.me, &l.id).favourite,
            LinksChip::Broken => l.is_broken(),
            LinksChip::Unsorted => l.folder == UNSORTED,
        })
        .collect();
    sort_links(&mut links, sort, c.all, c.me);
    if !matches!(sort, "newest" | "oldest") {
        return if links.is_empty() {
            Vec::new()
        } else {
            vec![Group {
                title: String::new(),
                rows: links.iter().map(|l| row(c, l, false)).collect(),
            }]
        };
    }
    let mut out: Vec<Group> = Vec::new();
    let mut last_key: Option<i64> = None;
    for l in links {
        let (key, words) = crate::time::group(l.added, c.now, c.tz);
        if last_key != Some(key) {
            out.push(Group {
                title: words,
                rows: Vec::new(),
            });
            last_key = Some(key);
        }
        if let Some(g) = out.last_mut() {
            g.rows.push(row(c, l, false));
        }
    }
    out
}

/// The favourites pinned under the bar: (link id, its short name).
pub fn pinned(c: &Ctx<'_>) -> Vec<(String, String)> {
    let mut favs: Vec<(&Link, Mine)> = c
        .all
        .links
        .iter()
        .filter(|l| !c.hidden.contains(&l.folder))
        .map(|l| (l, c.all.mine_for(c.me, &l.id)))
        .filter(|(_, m)| m.favourite && m.pinned != Some(false))
        .collect();
    favs.sort_by(|a, b| a.0.title.cmp(&b.0.title));
    favs.into_iter()
        .map(|(l, _)| {
            let name: String = if l.title.is_empty() {
                l.site_words()
            } else {
                l.title.clone()
            };
            (l.id.clone(), name.chars().take(24).collect())
        })
        .collect()
}

/// How a folder is shared, for its line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sharing {
    /// Only you.
    Private,
    /// The household.
    Household,
    /// So many people.
    People(usize),
    /// Someone else's, shared with you: (their name, view only).
    From(String, bool),
}

/// A card on the Folders tab.
#[derive(Debug, Clone, PartialEq)]
pub struct Card {
    /// The folder's (or smart folder's) id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its line.
    pub line: String,
    /// How many links.
    pub count: usize,
    /// Its icon's name.
    pub icon: String,
    /// Its colour.
    pub colour: Option<String>,
    /// A smart folder.
    pub smart: bool,
}

/// A folder's line on the Folders tab.
pub fn folder_line(all: &All, f: &Folder, sharing: &Sharing) -> String {
    if f.is_unsorted() {
        return w("bm_unsorted_line");
    }
    if f.locked {
        return w("bm_locked_line");
    }
    let inside = all
        .folders
        .iter()
        .filter(|x| x.parent.as_deref() == Some(f.id.as_str()))
        .count();
    match sharing {
        Sharing::Household => return w("bm_shared_household"),
        Sharing::People(1) => return w("bm_shared_one"),
        Sharing::People(n) => return fill("bm_shared_people", &[&n.to_string()]),
        Sharing::From(name, view) => {
            return fill(
                if *view {
                    "bm_from_view"
                } else {
                    "bm_from_edit"
                },
                &[name],
            );
        }
        Sharing::Private => {}
    }
    if inside == 1 {
        return w("bm_one_folder_inside");
    }
    if inside > 1 {
        return fill("bm_folders_inside", &[&inside.to_string()]);
    }
    if f.copies == crate::model::Copies::Keep {
        return w("bm_copies_kept_line");
    }
    String::new()
}

/// The Folders tab's sections: (Unsorted, your folders, smart folders, shared with me).
pub fn folders_tab(
    c: &Ctx<'_>,
    sharing: &dyn Fn(&str) -> Sharing,
    hide_locked: bool,
) -> (Card, Vec<Card>, Vec<Card>, Vec<Card>) {
    let unsorted = c
        .all
        .folder(UNSORTED)
        .cloned()
        .unwrap_or_else(Folder::unsorted);
    let card = |f: &Folder, s: &Sharing| Card {
        id: f.id.clone(),
        name: c.all.folder_name(&f.id),
        line: folder_line(c.all, f, s),
        count: crate::folders::count_all(c.all, &f.id),
        icon: f.icon.clone().unwrap_or_else(|| {
            if f.is_unsorted() {
                "inbox".into()
            } else {
                "folder".into()
            }
        }),
        colour: f.colour.clone(),
        smart: false,
    };
    let u = card(&unsorted, &Sharing::Private);
    let mut mine = Vec::new();
    let mut theirs = Vec::new();
    for f in crate::folders::children(c.all, None) {
        if hide_locked && f.locked && c.hidden.contains(&f.id) {
            continue;
        }
        let s = sharing(&f.id);
        match s {
            Sharing::From(..) => theirs.push(card(f, &s)),
            _ => mine.push(card(f, &s)),
        }
    }
    let mut smart: Vec<Card> = c
        .all
        .smart
        .iter()
        .map(|s| {
            let seen = crate::search::Seen {
                all: c.all,
                me: c.me,
                copy_text: &|_| None,
                shared: c.shared,
                hidden: c.hidden,
                tz: c.tz,
            };
            Card {
                id: s.id.clone(),
                name: s.name.clone(),
                line: crate::search::in_words(&s.search),
                count: crate::search::filter(&s.search, &seen).len(),
                icon: s.icon.clone().unwrap_or_else(|| "layers".into()),
                colour: None,
                smart: true,
            }
        })
        .collect();
    smart.sort_by(|a, b| a.name.cmp(&b.name));
    (u, mine, smart, theirs)
}

/// A folder's own screen: (the line under the title, folders inside, its links, the tags used in it).
pub fn folder_screen(
    c: &Ctx<'_>,
    id: &str,
    sharing: &Sharing,
    sort: &str,
) -> (String, Vec<Card>, Vec<Row>, Vec<String>) {
    let count = crate::folders::count_all(c.all, id);
    let who = match sharing {
        Sharing::Household => w("bm_shared_household"),
        Sharing::People(1) => w("bm_shared_one"),
        Sharing::People(n) => fill("bm_shared_people", &[&n.to_string()]),
        Sharing::From(name, true) => fill("bm_from_view", &[name]),
        Sharing::From(name, false) => fill("bm_from_edit", &[name]),
        Sharing::Private => w("bm_only_you"),
    };
    let line = fill(
        if count == 1 {
            "bm_line_one_link"
        } else {
            "bm_line_links"
        },
        &[&who, &count.to_string()],
    );
    let inside: Vec<Card> = crate::folders::children(c.all, Some(id))
        .into_iter()
        .map(|f| Card {
            id: f.id.clone(),
            name: f.name.clone(),
            line: folder_line(c.all, f, &Sharing::Private),
            count: crate::folders::count_all(c.all, &f.id),
            icon: f.icon.clone().unwrap_or_else(|| "folder".into()),
            colour: f.colour.clone(),
            smart: false,
        })
        .collect();
    let mut links = crate::folders::links_in(c.all, id);
    if sort == "manual" {
        links.sort_by(|a, b| by_order_then_newest(a, b));
    } else {
        sort_links(&mut links, sort, c.all, c.me);
    }
    let tags: Vec<String> = crate::tags::counts(links.iter().copied(), true)
        .into_iter()
        .map(|(t, _)| t)
        .collect();
    let rows = links.iter().map(|l| row(c, l, true)).collect();
    (line, inside, rows, tags)
}

/// The Reading list tab's chips.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadingChip {
    /// Not read yet.
    Unread,
    /// Read.
    Read,
    /// Downloaded for offline.
    Downloaded,
}

/// The Reading list tab: rows (with "site · 8 min read", progress) for the chip; `downloaded` says whether a link's
/// copy is on this phone.
pub fn reading_tab(
    c: &Ctx<'_>,
    chip: ReadingChip,
    downloaded: &dyn Fn(&str) -> bool,
    sort: &str,
) -> Vec<Row> {
    let mut items: Vec<(&Link, Mine)> = c
        .all
        .links
        .iter()
        .filter(|l| !c.hidden.contains(&l.folder))
        .map(|l| (l, c.all.mine_for(c.me, &l.id)))
        .filter(|(l, m)| {
            m.reading_list
                && match chip {
                    ReadingChip::Unread => !m.read,
                    ReadingChip::Read => m.read,
                    ReadingChip::Downloaded => downloaded(&l.id),
                }
        })
        .collect();
    match sort {
        "oldest" => items.sort_by_key(|(l, m)| m.reading_list_added.unwrap_or(l.added)),
        "name" => items.sort_by_key(|(l, _)| crate::search::fold(&l.title)),
        "shortest" => {
            items.sort_by_key(|(l, _)| l.copy.as_ref().and_then(|p| p.words).unwrap_or(i64::MAX))
        }
        _ => items.sort_by(|a, b| {
            b.1.reading_list_added
                .unwrap_or(b.0.added)
                .cmp(&a.1.reading_list_added.unwrap_or(a.0.added))
        }),
    }
    items
        .into_iter()
        .map(|(l, _)| {
            let mut r = row(c, l, true);
            let site = l
                .site
                .clone()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| l.site_words());
            r.line = match r.minutes {
                Some(m) => fill("bm_site_minutes", &[&site, &m.to_string()]),
                None => site,
            };
            r
        })
        .collect()
}

/// How many links are unread on the reading list.
pub fn unread_count(c: &Ctx<'_>) -> usize {
    c.all
        .links
        .iter()
        .filter(|l| !c.hidden.contains(&l.folder))
        .filter(|l| {
            let m = c.all.mine_for(c.me, &l.id);
            m.reading_list && !m.read
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Check, PageCopy};
    use crate::time::{DAY, HOUR};

    const NOW: i64 = 1_797_375_600_000;

    #[test]
    fn an_untitled_link_shows_its_address_shortly() {
        assert_eq!(
            short_address("https://www.example.org/one"),
            "example.org/one"
        );
        assert_eq!(short_address("http://example.org/"), "example.org");
    }

    fn tz() -> TimeZone {
        TimeZone::get("Australia/Brisbane").unwrap()
    }

    fn all() -> All {
        let mut a = All::from_records(vec![], "me");
        a.folders.push(Folder {
            id: "rec".into(),
            name: "Recipes to try".into(),
            order: 1.0,
            ..Default::default()
        });
        a.folders.push(Folder {
            id: "home".into(),
            name: "Home".into(),
            order: 0.0,
            ..Default::default()
        });
        a.folders.push(Folder {
            id: "in".into(),
            name: "Inside".into(),
            parent: Some("home".into()),
            ..Default::default()
        });
        let mk = |id: &str, title: &str, url: &str, folder: &str, tags: &[&str], added: i64| Link {
            id: id.into(),
            title: title.into(),
            url: url.into(),
            folder: folder.into(),
            tags: tags.iter().map(|t| t.to_string()).collect(),
            added,
            added_by: "sam".into(),
            ..Default::default()
        };
        a.links.push(mk(
            "1",
            "Setting up a Zigbee coordinator",
            "https://www.home-assistant.io/z",
            "home",
            &["zigbee"],
            NOW - HOUR,
        ));
        a.links.push(mk(
            "2",
            "Slow cooker beef ragu",
            "https://www.taste.com.au/r",
            "rec",
            &[],
            NOW - 2 * HOUR,
        ));
        a.links.push(mk(
            "3",
            "Bin collection days",
            "https://cityservices.canberra.example/b",
            "in",
            &[],
            NOW - 3 * DAY,
        ));
        let mut broken = mk(
            "4",
            "Paluma camping area",
            "https://parks.qld.gov.au/p",
            "unsorted",
            &[],
            NOW - 40 * DAY,
        );
        broken.check = Some(Check {
            state: "broken".into(),
            ..Default::default()
        });
        a.links.push(broken);
        let mut copy = mk(
            "5",
            "Asynchronous programming in Rust",
            "https://rust-lang.github.io/a",
            "unsorted",
            &["rust"],
            NOW - 4 * DAY,
        );
        copy.copy = Some(PageCopy {
            words: Some(1800),
            ..Default::default()
        });
        a.links.push(copy);
        a.mine.push(Mine {
            id: "me.1".into(),
            reading_list: true,
            reading_list_added: Some(NOW - HOUR),
            favourite: true,
            ..Default::default()
        });
        a.mine.push(Mine {
            id: "me.5".into(),
            reading_list: true,
            reading_list_added: Some(NOW - DAY),
            progress: 40,
            ..Default::default()
        });
        a.mine.push(Mine {
            id: "me.2".into(),
            reading_list: true,
            read: true,
            ..Default::default()
        });
        a
    }

    fn with<T>(f: impl FnOnce(&Ctx<'_>) -> T) -> T {
        let a = all();
        let shared: HashSet<String> = ["rec".to_string()].into();
        let hidden = HashSet::new();
        let t = tz();
        let names = |id: &str| (id == "sam").then(|| "Sam".to_string());
        let c = Ctx {
            all: &a,
            me: "me",
            shared: &shared,
            hidden: &hidden,
            name_of: &names,
            now: NOW,
            tz: &t,
        };
        f(&c)
    }

    #[test]
    fn the_links_tab() {
        with(|c| {
            let g = links_tab(c, LinksChip::All, "newest");
            let titles: Vec<&str> = g.iter().map(|g| g.title.as_str()).collect();
            assert_eq!(titles, vec!["Today", "This week", "November"]);
            let first = &g[0].rows[0];
            assert_eq!(first.line, "home-assistant.io · Home · zigbee");
            assert_eq!(first.letter, "H");
            assert!(first.reading);
            assert!(g[0].rows[1].shared);
            let paluma = &g[2].rows[0];
            assert!(paluma.broken);
            assert_eq!(paluma.line, "⚠ Can't be reached · Unsorted");
            assert_eq!(broken_count(c), 1);
            assert_eq!(
                links_tab(c, LinksChip::Favourites, "newest")[0].rows.len(),
                1
            );
            assert_eq!(
                links_tab(c, LinksChip::Unsorted, "newest")
                    .iter()
                    .map(|g| g.rows.len())
                    .sum::<usize>(),
                2
            );
            let by_name = links_tab(c, LinksChip::All, "name");
            assert_eq!(by_name.len(), 1);
            assert_eq!(by_name[0].rows[0].title, "Asynchronous programming in Rust");
            assert_eq!(
                pinned(c),
                vec![(
                    "1".to_string(),
                    "Setting up a Zigbee coord".chars().take(24).collect()
                )]
            );
        });
    }

    #[test]
    fn the_folders_tab() {
        with(|c| {
            let sharing = |id: &str| {
                if id == "rec" {
                    Sharing::People(2)
                } else {
                    Sharing::Private
                }
            };
            let (u, mine, smart, theirs) = folders_tab(c, &sharing, true);
            assert_eq!(u.name, "Unsorted");
            assert_eq!(u.line, "Quick saves land here");
            assert_eq!(u.count, 2);
            assert_eq!(
                mine.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(),
                vec!["Home", "Recipes to try"]
            );
            assert_eq!(mine[0].line, "1 folder inside");
            assert_eq!(mine[0].count, 2);
            assert_eq!(mine[1].line, "Shared with 2 people");
            assert!(smart.is_empty());
            assert!(theirs.is_empty());
        });
    }

    #[test]
    fn a_folder() {
        with(|c| {
            let (line, inside, rows, _) = folder_screen(c, "rec", &Sharing::Household, "manual");
            assert_eq!(line, "Shared with the household · 1 link");
            assert!(inside.is_empty());
            assert_eq!(rows[0].added_by.as_deref(), Some("Added by Sam"));
            let (line, inside, _, _) = folder_screen(c, "home", &Sharing::Private, "manual");
            assert_eq!(line, "Only you · 2 links");
            assert_eq!(inside.len(), 1);
        });
    }

    #[test]
    fn the_reading_list() {
        with(|c| {
            let rows = reading_tab(c, ReadingChip::Unread, &|id| id == "5", "newest");
            assert_eq!(
                rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
                vec!["1", "5"]
            );
            assert_eq!(rows[1].line, "rust-lang.github.io · 8 min read");
            assert_eq!(rows[1].progress, 40);
            assert_eq!(
                reading_tab(c, ReadingChip::Read, &|_| false, "newest").len(),
                1
            );
            assert_eq!(
                reading_tab(c, ReadingChip::Downloaded, &|id| id == "5", "newest").len(),
                1
            );
            assert_eq!(unread_count(c), 2);
        });
    }

    #[test]
    fn tiles_stay_the_same() {
        assert_eq!(
            tile("https://www.kidsafe.com.au/x"),
            tile("https://kidsafe.com.au/y")
        );
        assert_eq!(tile("https://kidsafe.com.au").0, "K");
        assert_eq!(tile("nonsense").0, "?");
        assert_eq!(tile("https://en.wikipedia.org/wiki/Koala").0, "W");
        assert_eq!(tile("https://m.de.wikipedia.org/").0, "W");
        assert_eq!(tile("https://www.openstreetmap.org/").0, "O");
        assert_eq!(tile("https://lwn.net/").0, "L");
        assert_eq!(tile("https://www.abc.net.au/news").0, "A");
        assert_eq!(tile("https://bbc.co.uk/").0, "B");
    }
}
