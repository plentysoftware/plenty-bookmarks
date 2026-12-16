//! Plenty Bookmarks' words (`words/en.json`, plain Australian English). Every word the engine or the app gives a person
//! comes from here. `%1$s`, `%2$s`… are filled in order.
//!
//! ```
//! assert_eq!(bookmarks::words::fill("bm_saved_to", &["Recipes"]), "Saved to Recipes");
//! ```

use std::collections::HashMap;
use std::sync::OnceLock;

fn table() -> &'static HashMap<String, String> {
    static T: OnceLock<HashMap<String, String>> = OnceLock::new();
    T.get_or_init(|| {
        serde_json::from_str::<serde_json::Value>(include_str!("../words/en.json"))
            .ok()
            .and_then(|v| v.get("words").and_then(|w| w.as_object()).cloned())
            .map(|o| {
                o.into_iter()
                    .filter_map(|(k, v)| v.as_str().map(|s| (k, s.to_string())))
                    .collect()
            })
            .unwrap_or_default()
    })
}

/// Whether there's a word for `key`.
pub fn has(key: &str) -> bool {
    table().contains_key(key)
}

/// A word by its key. A missing key gives the key itself (a mistake a test catches, never a crash).
pub fn w(key: &str) -> String {
    table().get(key).cloned().unwrap_or_else(|| key.to_string())
}

/// A word with its blanks filled: `%1$s` is the first, `%2$s` the second…
pub fn fill(key: &str, args: &[&str]) -> String {
    let mut s = w(key);
    for (i, a) in args.iter().enumerate() {
        s = s.replace(&format!("%{}$s", i + 1), a);
    }
    s
}

/// Every key (for tests and the app's checks).
pub fn keys() -> Vec<String> {
    let mut k: Vec<String> = table().keys().cloned().collect();
    k.sort();
    k
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_file_reads() {
        assert!(keys().len() > 100);
        for k in keys() {
            assert!(k.starts_with("bm_") || k.starts_with("app_"), "{k}");
        }
        assert_eq!(w("no_such_word"), "no_such_word");
    }

    #[test]
    fn plain_words_people_not_users() {
        for k in keys() {
            let v = w(&k).to_lowercase();
            assert!(!v.contains(" user"), "{k}: say people");
            assert!(!v.contains("error code"), "{k}");
        }
    }
}
