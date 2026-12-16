//! Folders (design handover §5.3, §5.4, §8.9, §8.11): folders inside folders up to 20 deep, moving without loops,
//! arranging (Move earlier, Move later), what goes to the bin with a folder, and Open all.

use std::collections::HashSet;

use crate::model::{All, Folder, Link, UNSORTED};

/// Folders nest at most this deep.
pub const MAX_DEPTH: usize = 20;

fn by_order(a: &Folder, b: &Folder) -> std::cmp::Ordering {
    a.order
        .partial_cmp(&b.order)
        .unwrap_or(std::cmp::Ordering::Equal)
        .then_with(|| crate::search::fold(&a.name).cmp(&crate::search::fold(&b.name)))
}

/// The folders directly inside `parent` (`None`: the top), in their order. Unsorted is never listed here.
pub fn children<'a>(all: &'a All, parent: Option<&str>) -> Vec<&'a Folder> {
    let mut out: Vec<&Folder> = all
        .folders
        .iter()
        .filter(|f| !f.is_unsorted() && f.parent.as_deref() == parent)
        .filter(|f| parent.is_some() || f.parent.is_none())
        .collect();
    // a folder whose parent is gone shows at the top
    if parent.is_none() {
        for f in &all.folders {
            if let Some(p) = &f.parent {
                if all.folder(p).is_none() && !f.is_unsorted() {
                    out.push(f);
                }
            }
        }
    }
    out.sort_by(|a, b| by_order(a, b));
    out
}

/// The folders from the top down to `id` (itself last). Stops at a loop.
pub fn path<'a>(all: &'a All, id: &str) -> Vec<&'a Folder> {
    let mut out: Vec<&Folder> = Vec::new();
    let mut seen = HashSet::new();
    let mut cur = all.folder(id);
    while let Some(f) = cur {
        if !seen.insert(f.id.clone()) || out.len() > MAX_DEPTH * 2 {
            break;
        }
        out.push(f);
        cur = f.parent.as_deref().and_then(|p| all.folder(p));
    }
    out.reverse();
    out
}

/// A folder's path in words ("Recipes › Dinners").
pub fn path_words(all: &All, id: &str) -> String {
    path(all, id)
        .iter()
        .map(|f| all.folder_name(&f.id))
        .collect::<Vec<_>>()
        .join(" › ")
}

/// How deep a folder is (1 at the top).
pub fn depth(all: &All, id: &str) -> usize {
    path(all, id).len()
}

/// How many levels a folder's own tree has (1 for a folder with nothing inside).
pub fn height(all: &All, id: &str) -> usize {
    1 + all
        .folders
        .iter()
        .filter(|f| f.parent.as_deref() == Some(id))
        .map(|f| height(all, &f.id))
        .max()
        .unwrap_or(0)
        .min(MAX_DEPTH + 1)
}

/// Whether a folder may move into `to` (`None`: the top): never into itself or a folder inside it, never deeper
/// than [`MAX_DEPTH`], never into a locked folder unless it's locked too; Unsorted never moves.
pub fn can_move(all: &All, id: &str, to: Option<&str>) -> bool {
    if id == UNSORTED || to == Some(UNSORTED) {
        return false;
    }
    let Some(f) = all.folder(id) else {
        return false;
    };
    let Some(to) = to else {
        return true;
    };
    if crate::search::folder_and_inside(all, id).contains(to) {
        return false;
    }
    let Some(target) = all.folder(to) else {
        return false;
    };
    if target.locked && !f.locked {
        return false;
    }
    depth(all, to) + height(all, id) <= MAX_DEPTH
}

/// Whether a folder (or one it's in) is locked.
pub fn is_locked(all: &All, id: &str) -> bool {
    path(all, id).iter().any(|f| f.locked)
}

/// Whether a folder can be shared or have a public link: not Unsorted, not locked.
pub fn can_share(all: &All, id: &str) -> bool {
    id != UNSORTED && !is_locked(all, id)
}

/// Everything that goes to the bin with a folder: (folders, links), the folder itself first.
pub fn with_everything(all: &All, id: &str) -> (Vec<String>, Vec<String>) {
    if id == UNSORTED {
        return (Vec::new(), Vec::new());
    }
    let inside = crate::search::folder_and_inside(all, id);
    let mut folders: Vec<String> = vec![id.to_string()];
    folders.extend(
        all.folders
            .iter()
            .filter(|f| f.id != id && inside.contains(&f.id))
            .map(|f| f.id.clone()),
    );
    let links = all
        .links
        .iter()
        .filter(|l| inside.contains(&l.folder))
        .map(|l| l.id.clone())
        .collect();
    (folders, links)
}

/// The links in a folder (not those in folders inside it).
pub fn links_in<'a>(all: &'a All, id: &str) -> Vec<&'a Link> {
    all.links.iter().filter(|l| l.folder == id).collect()
}

/// How many links a folder holds, all the way down.
pub fn count_all(all: &All, id: &str) -> usize {
    let inside = crate::search::folder_and_inside(all, id);
    all.links
        .iter()
        .filter(|l| inside.contains(&l.folder))
        .count()
}

/// Open all: the folder's own links' addresses, in order.
pub fn open_all(all: &All, id: &str) -> Vec<String> {
    let mut links = links_in(all, id);
    links.sort_by(|a, b| crate::lists::by_order_then_newest(a, b));
    links.into_iter().map(|l| l.url.clone()).collect()
}

/// An order between two neighbours (`None` at either end).
pub fn order_between(before: Option<f64>, after: Option<f64>) -> f64 {
    match (before, after) {
        (Some(a), Some(b)) => (a + b) / 2.0,
        (Some(a), None) => a + 1.0,
        (None, Some(b)) => b - 1.0,
        (None, None) => 0.0,
    }
}

/// Move earlier (`up`) or later among its neighbours: the folder's new order, or `None` at the end already.
pub fn step(all: &All, id: &str, up: bool) -> Option<f64> {
    let f = all.folder(id)?;
    let sibs = children(all, f.parent.as_deref());
    let i = sibs.iter().position(|s| s.id == id)?;
    if up {
        let prev = sibs.get(i.checked_sub(1)?)?;
        let before = i.checked_sub(2).and_then(|j| sibs.get(j)).map(|s| s.order);
        Some(order_between(before, Some(prev.order)))
    } else {
        let next = sibs.get(i + 1)?;
        let after = sibs.get(i + 2).map(|s| s.order);
        Some(order_between(Some(next.order), after))
    }
}

/// The order for a new folder at the end of `parent`.
pub fn next_order(all: &All, parent: Option<&str>) -> f64 {
    children(all, parent)
        .last()
        .map(|f| f.order + 1.0)
        .unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(id: &str, parent: Option<&str>, order: f64) -> Folder {
        Folder {
            id: id.into(),
            name: id.to_uppercase(),
            parent: parent.map(str::to_string),
            order,
            ..Default::default()
        }
    }

    fn all() -> All {
        let mut a = All::from_records(vec![], "me");
        a.folders.push(folder("a", None, 0.0));
        a.folders.push(folder("b", None, 1.0));
        a.folders.push(folder("c", None, 2.0));
        a.folders.push(folder("a1", Some("a"), 0.0));
        a.folders.push(folder("a2", Some("a1"), 0.0));
        a.links.push(Link {
            id: "l1".into(),
            folder: "a2".into(),
            url: "https://1".into(),
            ..Default::default()
        });
        a.links.push(Link {
            id: "l2".into(),
            folder: "a".into(),
            url: "https://2".into(),
            ..Default::default()
        });
        a.links.push(Link {
            id: "l3".into(),
            folder: "b".into(),
            ..Default::default()
        });
        a
    }

    #[test]
    fn tree() {
        let a = all();
        assert_eq!(
            children(&a, None)
                .iter()
                .map(|f| f.id.as_str())
                .collect::<Vec<_>>(),
            vec!["a", "b", "c"]
        );
        assert_eq!(path_words(&a, "a2"), "A › A1 › A2");
        assert_eq!(depth(&a, "a2"), 3);
        assert_eq!(height(&a, "a"), 3);
        assert_eq!(count_all(&a, "a"), 2);
        assert_eq!(open_all(&a, "a"), vec!["https://2"]);
    }

    #[test]
    fn moving_without_loops() {
        let a = all();
        assert!(!can_move(&a, "a", Some("a2")), "into itself");
        assert!(!can_move(&a, "a", Some("a")));
        assert!(can_move(&a, "a2", Some("b")));
        assert!(can_move(&a, "a1", None));
        assert!(!can_move(&a, UNSORTED, Some("a")));
        assert!(!can_move(&a, "b", Some(UNSORTED)));
        let mut deep = All::from_records(vec![], "me");
        for i in 0..MAX_DEPTH {
            deep.folders.push(folder(
                &format!("d{i}"),
                if i == 0 {
                    None
                } else {
                    Some(Box::leak(format!("d{}", i - 1).into_boxed_str()))
                },
                0.0,
            ));
        }
        deep.folders.push(folder("x", None, 1.0));
        assert!(!can_move(&deep, "x", Some(&format!("d{}", MAX_DEPTH - 1))));
        assert!(can_move(&deep, "x", Some(&format!("d{}", MAX_DEPTH - 2))));
    }

    #[test]
    fn locked_folders() {
        let mut a = all();
        if let Some(f) = a.folders.iter_mut().find(|f| f.id == "a") {
            f.locked = true;
        }
        assert!(is_locked(&a, "a2"));
        assert!(!can_share(&a, "a1"));
        assert!(!can_share(&a, UNSORTED));
        assert!(can_share(&a, "b"));
        assert!(
            !can_move(&a, "b", Some("a")),
            "an open folder can't go into a locked one"
        );
    }

    #[test]
    fn deleting_takes_everything() {
        let a = all();
        let (f, l) = with_everything(&a, "a");
        assert_eq!(f, vec!["a", "a1", "a2"]);
        assert_eq!(l, vec!["l1", "l2"]);
        assert_eq!(with_everything(&a, UNSORTED), (vec![], vec![]));
    }

    #[test]
    fn arranging() {
        let a = all();
        assert_eq!(step(&a, "b", true), Some(-1.0));
        assert_eq!(step(&a, "b", false), Some(3.0));
        assert_eq!(step(&a, "a", true), None);
        assert_eq!(step(&a, "c", false), None);
        assert_eq!(order_between(Some(1.0), Some(2.0)), 1.5);
        assert_eq!(next_order(&a, None), 3.0);
    }
}
