//! Saving a link (design handover §5.8, §5.9, §7.2, §8.1, §8.2, §8.7): cleaning, the match key, the duplicate check,
//! where it goes (the folder chosen, else Settings › Saving links › Save to), Rules, and whether a page copy is kept.

use crate::model::{All, Copies, Folder, Link, Mine, UNSORTED};
use crate::rules::{add_tags, apply};
use crate::settings::Settings;

/// How a link came in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// The share button.
    Share,
    /// Add a link.
    Form,
    /// The browser extension.
    Extension,
    /// An import.
    Import,
}

impl Source {
    /// The word kept in `source`.
    pub fn key(self) -> &'static str {
        match self {
            Source::Share => "share",
            Source::Form => "form",
            Source::Extension => "extension",
            Source::Import => "import",
        }
    }
}

/// What the person (or the share) gave.
#[derive(Debug, Clone, Default)]
pub struct Input {
    /// The address as typed or shared.
    pub url: String,
    /// The title, if known (typed, or from the page).
    pub title: Option<String>,
    /// The folder the person chose (the form, a folder's +), if any.
    pub folder: Option<String>,
    /// Tags chosen.
    pub tags: Vec<String>,
    /// A note.
    pub note: Option<String>,
    /// Onto the reading list (the form's switch, the "Add to reading list" share entry).
    pub reading_list: Option<bool>,
    /// Keep a copy of the page (the form's switch).
    pub copy: Option<bool>,
}

/// A link ready to keep.
#[derive(Debug, Clone)]
pub struct Prepared {
    /// The link record.
    pub link: Link,
    /// The person's own record for it (reading list, favourite).
    pub mine: Mine,
    /// Keep a copy of the page.
    pub copy: bool,
    /// Tracking bits were taken out ("Tracking bits taken out").
    pub cleaned: bool,
    /// Already saved: the link it matches.
    pub duplicate: Option<String>,
}

/// The address after Settings › Saving links › Remove tracking from links: (address, changed).
pub fn clean_if_on(url: &str, settings: &Settings) -> (String, bool) {
    let u = url.trim();
    if settings.on("save.cleanTracking") {
        let c = plenty_links::clean::clean(u);
        (c.url, c.changed)
    } else {
        (u.to_string(), false)
    }
}

/// The link already saved with the same match key, if any.
pub fn duplicate_of<'a>(all: &'a All, key: &str, except: Option<&str>) -> Option<&'a Link> {
    all.links
        .iter()
        .find(|l| l.match_key == key && Some(l.id.as_str()) != except)
}

/// The folder a quick save goes to (Settings › Saving links › Save to).
pub fn quick_target(all: &All, settings: &Settings) -> String {
    let want = match settings.text("save.target").as_str() {
        "unsorted" => UNSORTED.to_string(),
        "folder" => settings.text("save.targetFolder"),
        _ => settings.text("save.lastFolder"),
    };
    if all.folder(&want).is_some_and(|f| !f.locked) {
        want
    } else {
        UNSORTED.to_string()
    }
}

/// Whether a link in this folder keeps a page copy by itself (Settings › Page copies, or the folder's own choice).
pub fn copies_for(folder: Option<&Folder>, settings: &Settings, reading_list: bool) -> bool {
    match folder.map(|f| f.copies).unwrap_or_default() {
        Copies::Keep => true,
        Copies::None => false,
        Copies::Inherit => match settings.text("copies.keep").as_str() {
            "every" => true,
            "off" => false,
            _ => reading_list,
        },
    }
}

/// Prepares a new link: `id` is its new record id, `me` the person adding it.
pub fn prepare(
    all: &All,
    settings: &Settings,
    input: &Input,
    source: Source,
    id: &str,
    me: &str,
    now: i64,
) -> Prepared {
    let (url, cleaned) = clean_if_on(&input.url, settings);
    let key = plenty_links::matchkey::match_key(&url);
    let duplicate = duplicate_of(all, &key, None).map(|l| l.id.clone());
    let chosen = input.folder.clone().filter(|f| all.folder(f).is_some());
    let mut link = Link {
        id: id.into(),
        original_url: cleaned.then(|| input.url.trim().to_string()),
        url,
        match_key: key,
        title: input
            .title
            .as_deref()
            .map(|t| plenty_links::details::tidy(t, plenty_links::details::TITLE_MAX))
            .filter(|t| !t.is_empty())
            .unwrap_or_default(),
        folder: chosen
            .clone()
            .unwrap_or_else(|| quick_target(all, settings)),
        tags: Vec::new(),
        note: input
            .note
            .as_deref()
            .map(|n| n.chars().take(crate::NOTE_MAX).collect::<String>())
            .filter(|n| !n.trim().is_empty()),
        source: source.key().into(),
        added_by: me.into(),
        added: now,
        ..Default::default()
    };
    if link.title.is_empty() {
        link.title = link.url.clone();
    }
    add_tags(&mut link, &crate::tags::tidy(&input.tags));
    let applied = apply(&all.rules, &link);
    if chosen.is_none() {
        if let Some(f) = applied.folder.as_ref().filter(|f| all.folder(f).is_some()) {
            link.folder = f.clone();
        }
    }
    add_tags(&mut link, &applied.tags);
    let reading = input
        .reading_list
        .unwrap_or(settings.on("save.toReadingList"))
        || applied.reading_list;
    let mut mine = all.mine_for(me, id);
    if reading {
        mine.reading_list = true;
        mine.reading_list_added = Some(now);
    }
    if applied.favourite {
        mine.favourite = true;
    }
    let copy = input
        .copy
        .unwrap_or_else(|| copies_for(all.folder(&link.folder), settings, reading))
        || applied.copy;
    Prepared {
        link,
        mine,
        copy,
        cleaned,
        duplicate,
    }
}

/// When the page's details arrive after a quick save: the title (unless the person gave one), the site, and the
/// rules again for what the title adds (a folder only if nobody chose one; tags add up).
pub fn with_details(
    link: &mut Link,
    d: &plenty_links::details::Details,
    title_given: bool,
    folder_chosen: bool,
    all: &All,
) {
    if !title_given {
        if let Some(t) = &d.title {
            link.title = t.clone();
        }
    }
    if link.description.is_none() {
        link.description = d.description.clone();
    }
    if link.site.is_none() {
        link.site = d.site.clone();
    }
    let applied = apply(&all.rules, link);
    if !folder_chosen {
        if let Some(f) = applied.folder.as_ref().filter(|f| all.folder(f).is_some()) {
            link.folder = f.clone();
        }
    }
    add_tags(link, &applied.tags);
}

/// Every link in a shared piece of text: one address, or several in a message (each saved).
pub fn shared_links(text: &str) -> Vec<String> {
    let found = plenty_links::clean::links_in(text);
    if found.is_empty() {
        let t = text.trim();
        if !t.contains(char::is_whitespace) && t.contains('.') && !t.is_empty() {
            return vec![format!("https://{}", t.trim_start_matches("//"))];
        }
    }
    found
}

/// "Saved to Recipes · Change".
pub fn saved_words(all: &All, folder: &str, how_many: usize) -> String {
    let name = all.folder_name(folder);
    if how_many > 1 {
        crate::words::fill("bm_saved_many_to", &[&how_many.to_string(), &name])
    } else {
        crate::words::fill("bm_saved_to", &[&name])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Rule, Then, When};
    use serde_json::json;

    fn all() -> All {
        let mut a = All::from_records(vec![], "me");
        a.folders.push(Folder {
            id: "recipes".into(),
            name: "Recipes to try".into(),
            ..Default::default()
        });
        a.folders.push(Folder {
            id: "kept".into(),
            name: "Kept".into(),
            copies: Copies::Keep,
            ..Default::default()
        });
        a.folders.push(Folder {
            id: "locked".into(),
            name: "Private".into(),
            locked: true,
            ..Default::default()
        });
        a
    }

    fn input(url: &str) -> Input {
        Input {
            url: url.into(),
            ..Default::default()
        }
    }

    #[test]
    fn cleaning_and_the_original() {
        let a = all();
        let s = Settings::default();
        let p = prepare(
            &a,
            &s,
            &input("https://e.com/a?utm_source=x&id=1"),
            Source::Share,
            "l1",
            "me",
            5,
        );
        assert_eq!(p.link.url, "https://e.com/a?id=1");
        assert_eq!(
            p.link.original_url.as_deref(),
            Some("https://e.com/a?utm_source=x&id=1")
        );
        assert!(p.cleaned);
        assert_eq!(p.link.title, "https://e.com/a?id=1");
        let mut off = Settings::default();
        off.set("save.cleanTracking", json!(false));
        let p = prepare(
            &a,
            &off,
            &input("https://e.com/a?utm_source=x"),
            Source::Share,
            "l1",
            "me",
            5,
        );
        assert_eq!(p.link.url, "https://e.com/a?utm_source=x");
        assert!(p.link.original_url.is_none());
    }

    #[test]
    fn quick_saves_go_to_the_last_folder() {
        let a = all();
        let mut s = Settings::default();
        s.set("save.lastFolder", json!("recipes"));
        assert_eq!(quick_target(&a, &s), "recipes");
        s.set("save.lastFolder", json!("gone"));
        assert_eq!(quick_target(&a, &s), UNSORTED);
        s.set("save.lastFolder", json!("locked"));
        assert_eq!(quick_target(&a, &s), UNSORTED);
        s.set("save.target", json!("unsorted"));
        assert_eq!(quick_target(&a, &s), UNSORTED);
        s.set("save.target", json!("folder"));
        s.set("save.targetFolder", json!("kept"));
        assert_eq!(quick_target(&a, &s), "kept");
        assert_eq!(saved_words(&a, "recipes", 1), "Saved to Recipes to try");
        assert_eq!(
            saved_words(&a, "recipes", 3),
            "Saved 3 links to Recipes to try"
        );
    }

    #[test]
    fn duplicates_are_found() {
        let mut a = all();
        a.links.push(Link {
            id: "old".into(),
            url: "https://www.e.com/a/".into(),
            match_key: plenty_links::matchkey::match_key("https://www.e.com/a/"),
            ..Default::default()
        });
        let p = prepare(
            &a,
            &Settings::default(),
            &input("http://e.com/a?fbclid=1"),
            Source::Share,
            "l2",
            "me",
            5,
        );
        assert_eq!(p.duplicate.as_deref(), Some("old"));
    }

    #[test]
    fn rules_and_the_chosen_folder() {
        let mut a = all();
        a.rules.push(Rule {
            id: "r".into(),
            on: true,
            when: vec![When {
                field: "site".into(),
                op: "is".into(),
                value: "taste.com.au".into(),
            }],
            then: Then {
                folder: Some("recipes".into()),
                tags: Some(vec!["dinner".into()]),
                favourite: Some(true),
                ..Default::default()
            },
            ..Default::default()
        });
        let p = prepare(
            &a,
            &Settings::default(),
            &input("https://taste.com.au/r/1"),
            Source::Share,
            "l",
            "me",
            5,
        );
        assert_eq!(p.link.folder, "recipes");
        assert_eq!(p.link.tags, vec!["dinner"]);
        assert!(p.mine.favourite);
        // a folder the person chose beats a rule's
        let mut i = input("https://taste.com.au/r/1");
        i.folder = Some("kept".into());
        i.tags = vec!["Mine".into()];
        let p = prepare(&a, &Settings::default(), &i, Source::Form, "l", "me", 5);
        assert_eq!(p.link.folder, "kept");
        assert_eq!(p.link.tags, vec!["Mine", "dinner"]);
        assert!(p.copy, "Kept keeps copies");
    }

    #[test]
    fn reading_list_and_copies() {
        let a = all();
        let s = Settings::default();
        let mut i = input("https://e.com/");
        i.reading_list = Some(true);
        let p = prepare(&a, &s, &i, Source::Share, "l", "me", 9);
        assert!(p.mine.reading_list);
        assert_eq!(p.mine.reading_list_added, Some(9));
        assert!(
            p.copy,
            "reading list only: a reading-list link keeps a copy"
        );
        let p = prepare(
            &a,
            &s,
            &input("https://e.com/"),
            Source::Share,
            "l",
            "me",
            9,
        );
        assert!(!p.mine.reading_list);
        assert!(!p.copy);
        let mut every = Settings::default();
        every.set("copies.keep", json!("every"));
        assert!(
            prepare(
                &a,
                &every,
                &input("https://e.com/"),
                Source::Share,
                "l",
                "me",
                9
            )
            .copy
        );
    }

    #[test]
    fn details_after_a_quick_save() {
        let a = all();
        let mut p = prepare(
            &a,
            &Settings::default(),
            &input("https://e.com/x"),
            Source::Share,
            "l",
            "me",
            9,
        );
        let d = plenty_links::details::read(
            "https://e.com/x",
            "<title>Bin days</title><meta property='og:site_name' content='Council'>",
        );
        with_details(&mut p.link, &d, false, false, &a);
        assert_eq!(p.link.title, "Bin days");
        assert_eq!(p.link.site.as_deref(), Some("Council"));
    }

    #[test]
    fn shared_text() {
        assert_eq!(shared_links("https://a.com/x"), vec!["https://a.com/x"]);
        assert_eq!(
            shared_links("Two: https://a.com/x and https://b.com/y").len(),
            2
        );
        assert_eq!(
            shared_links("taste.com.au/recipes/ragu"),
            vec!["https://taste.com.au/recipes/ragu"]
        );
        assert!(shared_links("just some words").is_empty());
    }
}
