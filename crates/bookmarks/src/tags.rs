//! Tags (design handover §5.3, §5.7, §8.11): many labels a link can have. Counted for the Folders tab's Tags chip,
//! suggested as you type, renamed or deleted on every link at once. A tag is at most 60 characters; case doesn't
//! make a new tag ("Cooking" and "cooking" are one).

use crate::model::Link;
use crate::search::fold;

/// The longest a tag may be.
pub const TAG_MAX: usize = 60;

/// Tags trimmed, cut to [`TAG_MAX`], empty ones dropped, each once.
pub fn tidy(tags: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in tags {
        let t: String = t
            .trim()
            .trim_start_matches('#')
            .chars()
            .take(TAG_MAX)
            .collect();
        let t = t.trim().to_string();
        if !t.is_empty() && !out.iter().any(|o| o.eq_ignore_ascii_case(&t)) {
            out.push(t);
        }
    }
    out
}

/// Every tag with how many links have it, by name (`by_count`: most first, then by name).
pub fn counts<'a>(
    links: impl IntoIterator<Item = &'a Link>,
    by_count: bool,
) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = Vec::new();
    for l in links {
        for t in &l.tags {
            match out.iter_mut().find(|(n, _)| n.eq_ignore_ascii_case(t)) {
                Some((_, c)) => *c += 1,
                None => out.push((t.clone(), 1)),
            }
        }
    }
    out.sort_by(|a, b| {
        if by_count {
            b.1.cmp(&a.1).then_with(|| fold(&a.0).cmp(&fold(&b.0)))
        } else {
            fold(&a.0).cmp(&fold(&b.0))
        }
    });
    out
}

/// Renames a tag on every link that has it: the links changed. Renaming onto a tag a link already has merges them.
pub fn rename(links: &[Link], from: &str, to: &str) -> Vec<Link> {
    let to = to.trim();
    if to.is_empty() || from.trim().is_empty() {
        return Vec::new();
    }
    let to: String = to.chars().take(TAG_MAX).collect();
    let mut out = Vec::new();
    for l in links {
        if !l.tags.iter().any(|t| t.eq_ignore_ascii_case(from)) {
            continue;
        }
        let mut c = l.clone();
        let mut tags = Vec::new();
        for t in &l.tags {
            let next = if t.eq_ignore_ascii_case(from) {
                to.clone()
            } else {
                t.clone()
            };
            if !tags.iter().any(|x: &String| x.eq_ignore_ascii_case(&next)) {
                tags.push(next);
            }
        }
        c.tags = tags;
        if c != *l {
            out.push(c);
        }
    }
    out
}

/// Takes a tag off every link: the links changed.
pub fn delete(links: &[Link], tag: &str) -> Vec<Link> {
    links
        .iter()
        .filter(|l| l.tags.iter().any(|t| t.eq_ignore_ascii_case(tag)))
        .map(|l| {
            let mut c = l.clone();
            c.tags.retain(|t| !t.eq_ignore_ascii_case(tag));
            c
        })
        .collect()
}

/// Suggestions as a tag is typed (the tag picker): tags starting with it first, then tags containing it, leaving
/// out those already chosen; and whether to offer "Add '…'" (nothing the same already exists).
pub fn suggest(
    all_tags: &[(String, usize)],
    typed: &str,
    chosen: &[String],
    at_most: usize,
) -> (Vec<String>, bool) {
    let t = fold(typed.trim());
    let free = |n: &String| !chosen.iter().any(|c| c.eq_ignore_ascii_case(n));
    let mut starts: Vec<String> = Vec::new();
    let mut has: Vec<String> = Vec::new();
    for (n, _) in all_tags {
        if !free(n) {
            continue;
        }
        let f = fold(n);
        if t.is_empty() || f.starts_with(&t) {
            starts.push(n.clone());
        } else if f.contains(&t) {
            has.push(n.clone());
        }
    }
    starts.extend(has);
    starts.truncate(at_most);
    let exists = all_tags.iter().any(|(n, _)| fold(n) == t) || chosen.iter().any(|c| fold(c) == t);
    (starts, !t.is_empty() && !exists)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(id: &str, tags: &[&str]) -> Link {
        Link {
            id: id.into(),
            tags: tags.iter().map(|t| t.to_string()).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn tidying() {
        let t = tidy(&[
            " #cooking ".into(),
            "Cooking".into(),
            "".into(),
            "x".repeat(80),
        ]);
        assert_eq!(t.len(), 2);
        assert_eq!(t[0], "cooking");
        assert_eq!(t[1].chars().count(), TAG_MAX);
    }

    #[test]
    fn counting() {
        let links = vec![
            link("a", &["cooking", "pans"]),
            link("b", &["Cooking"]),
            link("c", &["zigbee"]),
        ];
        assert_eq!(
            counts(&links, false),
            vec![
                ("cooking".into(), 2),
                ("pans".into(), 1),
                ("zigbee".into(), 1)
            ]
        );
        assert_eq!(counts(&links, true)[0], ("cooking".into(), 2));
    }

    #[test]
    fn renaming_and_deleting() {
        let links = vec![
            link("a", &["cooking", "food"]),
            link("b", &["Cooking"]),
            link("c", &["x"]),
        ];
        let r = rename(&links, "cooking", "food");
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].tags, vec!["food"]);
        assert_eq!(r[1].tags, vec!["food"]);
        assert!(rename(&links, "cooking", " ").is_empty());
        let d = delete(&links, "COOKING");
        assert_eq!(d.len(), 2);
        assert_eq!(d[0].tags, vec!["food"]);
    }

    #[test]
    fn suggestions() {
        let all = vec![
            ("cooking".to_string(), 3),
            ("slow cooker".to_string(), 1),
            ("café".to_string(), 1),
        ];
        let (s, add) = suggest(&all, "coo", &[], 5);
        assert_eq!(s, vec!["cooking", "slow cooker"]);
        assert!(add);
        let (s, add) = suggest(&all, "Cooking", &[], 5);
        assert_eq!(s, vec!["cooking"]);
        assert!(!add);
        let (s, _) = suggest(&all, "cafe", &[], 5);
        assert_eq!(s, vec!["café"]);
        let (s, _) = suggest(&all, "", &["cooking".into()], 5);
        assert_eq!(s.len(), 2);
    }
}
