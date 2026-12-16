//! Link checks (design handover §7.4, §8.5): which links are due, what an outcome does to a link (three no-answers in
//! a row make it broken; a move is offered, or made when Settings says so), and keeping to at most 4 checks at once
//! and 1 a second to the same website. The outcome itself is Plenty Core's (`plenty_links::check`).

use std::collections::HashMap;

use plenty_links::check::{Outcome, AT_ONCE, NO_ANSWERS_TO_BROKEN, SAME_SITE_GAP_MS};

use crate::model::{All, Check, Link};
use crate::settings::Settings;
use crate::time::DAY;

/// The links due a check, oldest check first (never-checked first of all); none when checks are off.
pub fn due(all: &All, settings: &Settings, now: i64) -> Vec<String> {
    let days = settings.check_days();
    if days <= 0 {
        return Vec::new();
    }
    let mut out: Vec<(i64, String)> = all
        .links
        .iter()
        .filter(|l| l.url.starts_with("http://") || l.url.starts_with("https://"))
        .filter(|l| {
            let at = l.check.as_ref().map(|c| c.at).unwrap_or(0);
            now - at >= days * DAY - crate::time::HOUR
        })
        .map(|l| (l.check.as_ref().map(|c| c.at).unwrap_or(0), l.id.clone()))
        .collect();
    out.sort();
    out.into_iter().map(|(_, id)| id).collect()
}

/// Whether a check round may run now (Only on Wi-Fi, Only while charging).
pub fn may_run(settings: &Settings, on_wifi: bool, charging: bool) -> bool {
    settings.check_days() > 0
        && (on_wifi || !settings.on("checks.wifiOnly"))
        && (charging || !settings.on("checks.charging"))
}

/// What an outcome does to a link: the link as it is after, and whether it just became broken (for the
/// notification). A move is kept as `moved` for the person to Update, unless Settings › Link checks › When a link has
/// moved says Update it.
pub fn apply(link: &Link, outcome: &Outcome, settings: &Settings, now: i64) -> (Link, bool) {
    let mut l = link.clone();
    let before = link.check.clone().unwrap_or_default();
    let was_broken = before.state == "broken";
    let mut c = Check {
        state: before.state.clone(),
        at: now,
        moved_to: None,
        since: before.since,
        no_answers: 0,
        wayback: before.wayback.clone(),
        extra: before.extra.clone(),
    };
    match outcome {
        Outcome::NoAnswer => {
            c.no_answers = before.no_answers.saturating_add(1);
            if c.no_answers >= NO_ANSWERS_TO_BROKEN {
                c.state = "broken".into();
                c.since = c.since.or(Some(now));
            } else if c.state.is_empty() {
                c.state = "unsure".into();
            }
        }
        Outcome::Broken => {
            c.state = "broken".into();
            c.since = if was_broken {
                before.since.or(Some(now))
            } else {
                Some(now)
            };
        }
        Outcome::Moved(to) => {
            if settings.text("checks.moved") == "update" {
                update_address(&mut l, to);
                c.state = "working".into();
            } else {
                c.state = "moved".into();
                c.moved_to = Some(to.clone());
            }
            c.since = None;
        }
        Outcome::Working | Outcome::Unsure => {
            c.state = outcome.state().unwrap_or("working").into();
            c.since = None;
            c.wayback = None;
        }
    }
    let now_broken = c.state == "broken";
    l.check = Some(c);
    (l, now_broken && !was_broken)
}

/// Update the link: the moved address replaces the old one (cleaned, with a new match key); the check is cleared.
pub fn update_address(l: &mut Link, to: &str) {
    let c = plenty_links::clean::clean(to);
    l.url = c.url;
    l.match_key = plenty_links::matchkey::match_key(&l.url);
    if let Some(ch) = l.check.as_mut() {
        ch.state = "working".into();
        ch.moved_to = None;
    }
}

/// Keeps a check round to [`AT_ONCE`] at a time and one request a second to each website.
#[derive(Debug, Default)]
pub struct Pacer {
    last: HashMap<String, i64>,
    running: usize,
}

impl Pacer {
    /// How long to wait before checking `url` (0: go now). Call [`Pacer::started`] when it starts.
    pub fn wait(&self, url: &str, now: i64) -> i64 {
        if self.running >= AT_ONCE {
            return SAME_SITE_GAP_MS;
        }
        let host = plenty_links::clean::host_of(url);
        match self.last.get(&host) {
            Some(t) if now - t < SAME_SITE_GAP_MS => SAME_SITE_GAP_MS - (now - t),
            _ => 0,
        }
    }

    /// A check started.
    pub fn started(&mut self, url: &str, now: i64) {
        self.running += 1;
        self.last.insert(plenty_links::clean::host_of(url), now);
    }

    /// A check finished.
    pub fn finished(&mut self) {
        self.running = self.running.saturating_sub(1);
    }
}

/// The Link check row's words on a link's screen.
pub fn words(link: &Link, tz: &jiff::tz::TimeZone) -> String {
    use crate::words::fill;
    let Some(c) = &link.check else {
        return crate::words::w("bm_check_never");
    };
    let day = crate::time::day_words(c.at, tz);
    match c.state.as_str() {
        "broken" => fill(
            "bm_check_broken",
            &[&crate::time::day_words(c.since.unwrap_or(c.at), tz)],
        ),
        "moved" => fill("bm_check_moved", &[c.moved_to.as_deref().unwrap_or("")]),
        "unsure" => fill("bm_check_unsure", &[&day]),
        _ => fill("bm_check_working", &[&day]),
    }
}

/// The notification after a round: "2 links stopped working" (`None` when none did).
pub fn broken_notice(newly_broken: usize) -> Option<String> {
    match newly_broken {
        0 => None,
        1 => Some(crate::words::w("bm_one_stopped")),
        n => Some(crate::words::fill("bm_n_stopped", &[&n.to_string()])),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const NOW: i64 = 1_797_375_600_000;

    fn link(id: &str, checked: Option<i64>) -> Link {
        Link {
            id: id.into(),
            url: format!("https://e.com/{id}"),
            check: checked.map(|at| Check {
                state: "working".into(),
                at,
                ..Default::default()
            }),
            ..Default::default()
        }
    }

    #[test]
    fn whats_due() {
        let mut a = All::from_records(vec![], "me");
        a.links.push(link("old", Some(NOW - 8 * DAY)));
        a.links.push(link("new", Some(NOW - DAY)));
        a.links.push(link("never", None));
        let mut ftp = link("ftp", None);
        ftp.url = "ftp://e.com/x".into();
        a.links.push(ftp);
        let s = Settings::default();
        assert_eq!(due(&a, &s, NOW), vec!["never", "old"]);
        let mut monthly = Settings::default();
        monthly.set("checks.every", json!("month"));
        assert_eq!(due(&a, &monthly, NOW), vec!["never"]);
        let mut off = Settings::default();
        off.set("checks.every", json!("off"));
        assert!(due(&a, &off, NOW).is_empty());
        assert!(may_run(&s, true, false));
        assert!(!may_run(&s, false, true));
    }

    #[test]
    fn outcomes() {
        let s = Settings::default();
        let l = link("a", Some(1));
        let (b, newly) = apply(&l, &Outcome::Broken, &s, NOW);
        assert!(newly);
        assert!(b.is_broken());
        assert_eq!(b.check.as_ref().unwrap().since, Some(NOW));
        let (b2, newly) = apply(&b, &Outcome::Broken, &s, NOW + DAY);
        assert!(!newly);
        assert_eq!(
            b2.check.as_ref().unwrap().since,
            Some(NOW),
            "broken since the first time"
        );
        let (w, _) = apply(&b2, &Outcome::Working, &s, NOW + 2 * DAY);
        assert_eq!(w.check.as_ref().unwrap().state, "working");
        let (u, _) = apply(&l, &Outcome::Unsure, &s, NOW);
        assert_eq!(u.check.as_ref().unwrap().state, "unsure");
    }

    #[test]
    fn three_no_answers_make_it_broken() {
        let s = Settings::default();
        let mut l = link("a", Some(1));
        let mut newly_any = false;
        for i in 0..3 {
            let (n, newly) = apply(&l, &Outcome::NoAnswer, &s, NOW + i);
            newly_any |= newly;
            l = n;
            assert_eq!(l.is_broken(), i == 2, "{i}");
        }
        assert!(newly_any);
        let (back, _) = apply(&l, &Outcome::Working, &s, NOW + 9);
        assert_eq!(back.check.unwrap().no_answers, 0);
    }

    #[test]
    fn moves() {
        let l = link("a", Some(1));
        let (m, _) = apply(
            &l,
            &Outcome::Moved("https://new.example/a?utm_source=x".into()),
            &Settings::default(),
            NOW,
        );
        assert_eq!(m.moved_to(), Some("https://new.example/a?utm_source=x"));
        assert_eq!(m.url, l.url);
        let mut s = Settings::default();
        s.set("checks.moved", json!("update"));
        let (m, _) = apply(
            &l,
            &Outcome::Moved("https://new.example/a?utm_source=x".into()),
            &s,
            NOW,
        );
        assert_eq!(m.url, "https://new.example/a");
        assert_eq!(m.match_key, "new.example/a");
        assert_eq!(m.moved_to(), None);
    }

    #[test]
    fn pacing() {
        let mut p = Pacer::default();
        assert_eq!(p.wait("https://e.com/1", 0), 0);
        p.started("https://e.com/1", 0);
        assert_eq!(p.wait("https://www.e.com/2", 400), 600);
        assert_eq!(p.wait("https://other.org/", 400), 0);
        for i in 0..3 {
            p.started(&format!("https://s{i}.org/"), 0);
        }
        assert_eq!(p.wait("https://fifth.org/", 0), SAME_SITE_GAP_MS);
        p.finished();
        assert_eq!(p.wait("https://fifth.org/", 0), 0);
        assert_eq!(broken_notice(2).as_deref(), Some("2 links stopped working"));
        assert_eq!(broken_notice(0), None);
    }
}
