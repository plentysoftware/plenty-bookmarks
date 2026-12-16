//! Rules (design handover §7.3, §8.7): they run on every new link, in the order they're listed, after cleaning and
//! fetching, before saving. Every rule that matches applies; a later folder choice wins over an earlier one; tags
//! add up. Rules never run on edits, only on new links and on "Run on links I already have".

use crate::model::{Link, Rule, When};
use crate::words::{fill, w};

/// What the matching rules do to one new link.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Applied {
    /// The folder the last matching rule chose.
    pub folder: Option<String>,
    /// Tags from every matching rule, each once, in order.
    pub tags: Vec<String>,
    /// Onto the reading list.
    pub reading_list: bool,
    /// Onto favourites.
    pub favourite: bool,
    /// Keep a page copy.
    pub copy: bool,
    /// The rules that matched (ids).
    pub matched: Vec<String>,
}

fn contains(hay: &str, needle: &str) -> bool {
    !needle.trim().is_empty() && hay.to_lowercase().contains(&needle.trim().to_lowercase())
}

/// Whether one "When" matches a link.
pub fn when_matches(when: &When, link: &Link) -> bool {
    match when.field.as_str() {
        "url" => contains(&link.url, &when.value),
        "title" => contains(&link.title, &when.value),
        "site" => {
            let host = plenty_links::clean::host_of(&link.url);
            let want = when.value.trim().to_lowercase();
            let want = want.strip_prefix("www.").unwrap_or(&want);
            !want.is_empty() && (host == want || host.ends_with(&format!(".{want}")))
        }
        "source" => link.source.eq_ignore_ascii_case(when.value.trim()),
        _ => false,
    }
}

/// Whether a rule matches a link: it's on, it has at least one "When", and every one matches.
pub fn matches(rule: &Rule, link: &Link) -> bool {
    rule.on && !rule.when.is_empty() && rule.when.iter().all(|x| when_matches(x, link))
}

/// What the rules do to a new link (rules in their listed order).
pub fn apply(rules: &[Rule], link: &Link) -> Applied {
    let mut ordered: Vec<&Rule> = rules.iter().collect();
    ordered.sort_by(|a, b| {
        a.order
            .partial_cmp(&b.order)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut out = Applied::default();
    for r in ordered {
        if !matches(r, link) {
            continue;
        }
        out.matched.push(r.id.clone());
        if let Some(f) = r.then.folder.as_ref().filter(|f| !f.is_empty()) {
            out.folder = Some(f.clone());
        }
        for t in r.then.tags.iter().flatten() {
            let t = t.trim();
            if !t.is_empty() && !out.tags.iter().any(|x| x.eq_ignore_ascii_case(t)) {
                out.tags.push(t.to_string());
            }
        }
        out.reading_list |= r.then.reading_list.unwrap_or(false);
        out.favourite |= r.then.favourite.unwrap_or(false);
        out.copy |= r.then.copy.unwrap_or(false);
    }
    out
}

/// Adds tags to a link's own, each once (case doesn't make a new tag).
pub fn add_tags(link: &mut Link, tags: &[String]) {
    for t in tags {
        if !link.tags.iter().any(|x| x.eq_ignore_ascii_case(t)) {
            link.tags.push(t.clone());
        }
    }
}

/// "Run on links I already have": the links one rule changes, as they'd be after (folder and tags; reading list
/// and favourites are the person's own and handled by the caller from [`Applied`]).
pub fn run_on(rule: &Rule, links: &[Link]) -> Vec<(Link, Applied)> {
    let mut out = Vec::new();
    for l in links {
        if !matches(rule, l) {
            continue;
        }
        let a = apply(std::slice::from_ref(rule), l);
        let mut changed = l.clone();
        if let Some(f) = &a.folder {
            changed.folder = f.clone();
        }
        add_tags(&mut changed, &a.tags);
        if changed != *l || a.reading_list || a.favourite || a.copy {
            out.push((changed, a));
        }
    }
    out
}

fn when_words(x: &When) -> String {
    let v = x.value.trim();
    match x.field.as_str() {
        "url" => fill("bm_rule_when_url", &[v]),
        "site" => fill("bm_rule_when_site", &[v]),
        "title" => fill("bm_rule_when_title", &[v]),
        "source" => fill("bm_rule_when_source", &[&w(&format!("bm_source_{v}"))]),
        _ => String::new(),
    }
}

/// A rule in words: "When the website is taste.com.au, put it in Recipes and add cooking".
pub fn words(rule: &Rule, folder_name: &dyn Fn(&str) -> String) -> String {
    let whens: Vec<String> = rule
        .when
        .iter()
        .map(when_words)
        .filter(|s| !s.is_empty())
        .collect();
    let mut thens = Vec::new();
    if let Some(f) = rule.then.folder.as_ref().filter(|f| !f.is_empty()) {
        thens.push(fill("bm_rule_then_folder", &[&folder_name(f)]));
    }
    if let Some(t) = rule.then.tags.as_ref().filter(|t| !t.is_empty()) {
        thens.push(fill("bm_rule_then_tags", &[&t.join(", ")]));
    }
    if rule.then.reading_list == Some(true) {
        thens.push(w("bm_rule_then_reading"));
    }
    if rule.then.favourite == Some(true) {
        thens.push(w("bm_rule_then_favourite"));
    }
    if rule.then.copy == Some(true) {
        thens.push(w("bm_rule_then_copy"));
    }
    fill(
        "bm_rule_words",
        &[
            &whens.join(&w("bm_and_join")),
            &thens.join(&w("bm_and_join")),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Then;

    fn rule(id: &str, order: f64, when: Vec<(&str, &str)>, then: Then) -> Rule {
        Rule {
            id: id.into(),
            name: id.into(),
            on: true,
            order,
            when: when
                .into_iter()
                .map(|(f, v)| When {
                    field: f.into(),
                    op: "contains".into(),
                    value: v.into(),
                })
                .collect(),
            then,
            extra: Default::default(),
        }
    }

    fn link(url: &str, title: &str, source: &str) -> Link {
        Link {
            id: "l".into(),
            url: url.into(),
            title: title.into(),
            source: source.into(),
            folder: "unsorted".into(),
            ..Default::default()
        }
    }

    #[test]
    fn order_and_adding_up() {
        let rules = vec![
            rule(
                "b",
                2.0,
                vec![("site", "taste.com.au")],
                Then {
                    folder: Some("recipes".into()),
                    tags: Some(vec!["dinner".into()]),
                    ..Default::default()
                },
            ),
            rule(
                "a",
                1.0,
                vec![("title", "ragu")],
                Then {
                    folder: Some("italian".into()),
                    tags: Some(vec!["Dinner".into(), "pasta".into()]),
                    reading_list: Some(true),
                    ..Default::default()
                },
            ),
            rule(
                "c",
                3.0,
                vec![("url", "nothing")],
                Then {
                    folder: Some("never".into()),
                    ..Default::default()
                },
            ),
        ];
        let l = link(
            "https://www.taste.com.au/recipes/ragu",
            "Slow cooker beef ragu",
            "share",
        );
        let a = apply(&rules, &l);
        assert_eq!(a.matched, vec!["a", "b"]);
        // the later rule's folder wins; tags add up, once each
        assert_eq!(a.folder.as_deref(), Some("recipes"));
        assert_eq!(a.tags, vec!["Dinner", "pasta"]);
        assert!(a.reading_list);
        assert!(!a.favourite);
    }

    #[test]
    fn every_when() {
        let l = link(
            "https://blog.example.com/Zigbee-guide",
            "Setting up ZHA",
            "extension",
        );
        let on = |f: &str, v: &str| {
            when_matches(
                &When {
                    field: f.into(),
                    op: String::new(),
                    value: v.into(),
                },
                &l,
            )
        };
        assert!(on("url", "zigbee"));
        assert!(on("site", "example.com"));
        assert!(on("site", "www.blog.example.com"));
        assert!(!on("site", "ample.com"));
        assert!(on("title", "zha"));
        assert!(on("source", "extension"));
        assert!(!on("source", "share"));
        assert!(!on("url", " "));
        assert!(!on("colour", "red"));
    }

    #[test]
    fn off_and_empty_rules_never_match() {
        let mut r = rule("x", 0.0, vec![("url", "e")], Then::default());
        r.on = false;
        assert!(!matches(&r, &link("https://e.com", "", "share")));
        let empty = rule(
            "y",
            0.0,
            vec![],
            Then {
                tags: Some(vec!["t".into()]),
                ..Default::default()
            },
        );
        assert!(!matches(&empty, &link("https://e.com", "", "share")));
    }

    #[test]
    fn running_on_links_already_there() {
        let r = rule(
            "x",
            0.0,
            vec![("site", "e.com")],
            Then {
                tags: Some(vec!["e".into()]),
                ..Default::default()
            },
        );
        let mut tagged = link("https://e.com/1", "", "form");
        tagged.tags = vec!["e".into()];
        let links = vec![
            link("https://e.com/2", "", "form"),
            tagged,
            link("https://other.org", "", "form"),
        ];
        let changed = run_on(&r, &links);
        assert_eq!(changed.len(), 1);
        assert_eq!(changed[0].0.tags, vec!["e"]);
    }

    #[test]
    fn in_words() {
        let r = rule(
            "x",
            0.0,
            vec![("site", "taste.com.au")],
            Then {
                folder: Some("f1".into()),
                tags: Some(vec!["cooking".into()]),
                ..Default::default()
            },
        );
        assert_eq!(
            words(&r, &|_| "Recipes".into()),
            "When the website is taste.com.au, put it in Recipes and add cooking"
        );
    }
}
