//! The reading list (design handover §5.5, §7.7, §8.8): where you're up to (0–100, kept on leaving and every 10
//! seconds), marked read at 95 % when Settings says so, what happens after reading, the "still want these?" card,
//! reading reminders' next time, and which downloaded copies to let go.

use jiff::tz::TimeZone;

use crate::model::{All, Mine};
use crate::settings::Settings;
use crate::time::DAY;

/// Where you're up to that counts as the end.
pub const END: i64 = 95;
/// How often progress is kept while reading, in ms.
pub const KEEP_EVERY_MS: i64 = 10_000;

/// What reading to `progress` does to a person's own record: the new record, and whether it was just read.
pub fn progress(m: &Mine, progress: i64, settings: &Settings, now: i64) -> (Mine, bool) {
    let mut n = m.clone();
    n.progress = progress.clamp(0, 100);
    n.last_opened = Some(now);
    let mut just_read = false;
    if n.progress >= END && settings.on("reading.markAtEnd") && !n.read && n.reading_list {
        n.read = true;
        n.read_at = Some(now);
        just_read = true;
    }
    (n, just_read)
}

/// Marks read (or unread again).
pub fn mark(m: &Mine, read: bool, now: i64) -> Mine {
    let mut n = m.clone();
    n.read = read;
    n.read_at = read.then_some(now);
    if !read {
        n.progress = 0;
    }
    n
}

/// Puts a link on the reading list or takes it off.
pub fn set_on_list(m: &Mine, on: bool, now: i64) -> Mine {
    let mut n = m.clone();
    n.reading_list = on;
    if on && n.reading_list_added.is_none() {
        n.reading_list_added = Some(now);
        n.read = false;
        n.read_at = None;
    }
    if !on {
        n.reading_list_added = None;
    }
    n
}

/// Whether a just-read link goes to the bin (Settings › Reading list › After reading).
pub fn bin_after_reading(settings: &Settings) -> bool {
    settings.text("reading.afterRead") == "bin"
}

/// The "still want these?" card: the links unread on the reading list for the set days (0: the card is off), not
/// counting those the person said to keep since.
pub fn still_want(all: &All, me: &str, settings: &Settings, now: i64) -> Vec<String> {
    let days = settings.nudge_days();
    if days <= 0 {
        return Vec::new();
    }
    let kept = settings.num("reading.nudgeKept");
    all.mine
        .iter()
        .filter(|m| m.person() == me && m.reading_list && !m.read)
        .filter(|m| {
            let since = m.reading_list_added.unwrap_or(now).max(kept);
            now - since >= days * DAY
        })
        .filter(|m| all.link(m.link_id()).is_some())
        .map(|m| m.link_id().to_string())
        .collect()
}

/// When reading reminders next ring: `every` is `off`, `day` or `week`; `at` is "D HH:MM" (D 1 Monday to 7 Sunday,
/// used for weekly reminders).
pub fn next_reminder(every: &str, at: &str, now: i64, tz: &TimeZone) -> Option<i64> {
    if every == "off" {
        return None;
    }
    let (d, hm) = at.split_once(' ').unwrap_or(("6", at));
    let (h, m) = hm.split_once(':').unwrap_or(("8", "0"));
    let (day, h, m): (i64, i8, i8) = (d.parse().ok()?, h.parse().ok()?, m.parse().ok()?);
    let today = crate::time::date_of(now, tz);
    for ahead in 0..15i64 {
        let date = today.checked_add(jiff::Span::new().days(ahead)).ok()?;
        if every == "week" && i64::from(date.weekday().to_monday_one_offset()) != day {
            continue;
        }
        let t = date
            .at(h, m, 0, 0)
            .to_zoned(tz.clone())
            .ok()?
            .timestamp()
            .as_millisecond();
        if t > now {
            return Some(t);
        }
    }
    None
}

/// The reminder card's words ("Reminder Saturday at 8:00 am · 3 links to read").
pub fn reminder_words(every: &str, at: &str, unread: usize) -> Option<String> {
    if every == "off" {
        return None;
    }
    let (d, hm) = at.split_once(' ').unwrap_or(("6", at));
    let (h, m) = hm.split_once(':').unwrap_or(("8", "0"));
    let clock = crate::time::clock_words(h.parse().unwrap_or(8), m.parse().unwrap_or(0));
    let when = if every == "week" {
        crate::words::fill(
            "bm_reminder_week",
            &[&crate::time::weekday_name(d.parse().unwrap_or(6)), &clock],
        )
    } else {
        crate::words::fill("bm_reminder_day", &[&clock])
    };
    let count = if unread == 1 {
        crate::words::w("bm_one_to_read")
    } else {
        crate::words::fill("bm_n_to_read", &[&unread.to_string()])
    };
    Some(format!("{when} · {count}"))
}

/// The downloaded copies to let go of now (Settings › Reading list › Keep downloads): link ids.
pub fn copies_to_drop(all: &All, me: &str, settings: &Settings, now: i64) -> Vec<String> {
    let keep = settings.text("reading.keep");
    if keep == "always" {
        return Vec::new();
    }
    all.mine
        .iter()
        .filter(|m| m.person() == me && m.read)
        .filter(|m| keep == "untilRead" || now - m.read_at.unwrap_or(now) >= 30 * DAY)
        .map(|m| m.link_id().to_string())
        .collect()
}

/// Whether reading-list downloads may run now (Settings › Reading list › Download for offline).
pub fn may_download(settings: &Settings, on_wifi: bool) -> bool {
    match settings.text("reading.download").as_str() {
        "off" => false,
        "always" => true,
        _ => on_wifi,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const NOW: i64 = 1_797_375_600_000;

    fn tz() -> TimeZone {
        TimeZone::get("Australia/Brisbane").unwrap()
    }

    #[test]
    fn progress_and_marking_read() {
        let s = Settings::default();
        let m = set_on_list(&Mine::default(), true, 1);
        let (m, read) = progress(&m, 50, &s, 2);
        assert!(!read);
        assert_eq!(m.progress, 50);
        let (m2, read) = progress(&m, 96, &s, 3);
        assert!(read);
        assert!(m2.read);
        assert_eq!(m2.read_at, Some(3));
        let (m3, read) = progress(&m2, 100, &s, 4);
        assert!(!read, "already read");
        assert!(m3.read);
        let mut off = Settings::default();
        off.set("reading.markAtEnd", json!(false));
        assert!(!progress(&m, 100, &off, 3).1);
        assert_eq!(progress(&m, 400, &s, 3).0.progress, 100);
        assert_eq!(progress(&m, -4, &s, 3).0.progress, 0);
        let again = mark(&m2, false, 9);
        assert!(!again.read);
        assert_eq!(again.progress, 0);
        assert!(!bin_after_reading(&s));
    }

    #[test]
    fn the_still_want_card() {
        let mut all = All::from_records(vec![], "me");
        all.links.push(crate::model::Link {
            id: "a".into(),
            ..Default::default()
        });
        all.links.push(crate::model::Link {
            id: "b".into(),
            ..Default::default()
        });
        all.mine.push(Mine {
            id: "me.a".into(),
            reading_list: true,
            reading_list_added: Some(NOW - 61 * DAY),
            ..Default::default()
        });
        all.mine.push(Mine {
            id: "me.b".into(),
            reading_list: true,
            reading_list_added: Some(NOW - 10 * DAY),
            ..Default::default()
        });
        let mut s = Settings::default();
        assert!(
            still_want(&all, "me", &s, NOW).is_empty(),
            "off to start with"
        );
        s.set("reading.nudgeAfter", json!(60));
        assert_eq!(still_want(&all, "me", &s, NOW), vec!["a"]);
        s.set("reading.nudgeKept", json!(NOW - DAY));
        assert!(
            still_want(&all, "me", &s, NOW).is_empty(),
            "Keep them starts the count again"
        );
    }

    #[test]
    fn reminders() {
        let t = tz();
        // Wednesday 16 December 2026, 9 am: next Saturday 8 am is the 19th
        let next = next_reminder("week", "6 08:00", NOW, &t).unwrap();
        assert_eq!(crate::time::day_key(next, &t), "2026-12-19");
        let daily = next_reminder("day", "6 08:00", NOW, &t).unwrap();
        assert_eq!(crate::time::day_key(daily, &t), "2026-12-17");
        let later_today = next_reminder("day", "6 20:30", NOW, &t).unwrap();
        assert_eq!(crate::time::day_key(later_today, &t), "2026-12-16");
        assert_eq!(next_reminder("off", "6 08:00", NOW, &t), None);
        assert_eq!(
            reminder_words("week", "6 08:00", 3).as_deref(),
            Some("Reminder Saturday at 8:00 am · 3 links to read")
        );
    }

    #[test]
    fn downloads() {
        let mut all = All::from_records(vec![], "me");
        all.mine.push(Mine {
            id: "me.a".into(),
            reading_list: true,
            read: true,
            read_at: Some(NOW - 40 * DAY),
            ..Default::default()
        });
        all.mine.push(Mine {
            id: "me.b".into(),
            reading_list: true,
            read: true,
            read_at: Some(NOW - DAY),
            ..Default::default()
        });
        all.mine.push(Mine {
            id: "me.c".into(),
            reading_list: true,
            ..Default::default()
        });
        let mut s = Settings::default();
        assert_eq!(copies_to_drop(&all, "me", &s, NOW), vec!["a", "b"]);
        s.set("reading.keep", json!("30days"));
        assert_eq!(copies_to_drop(&all, "me", &s, NOW), vec!["a"]);
        s.set("reading.keep", json!("always"));
        assert!(copies_to_drop(&all, "me", &s, NOW).is_empty());
        assert!(may_download(&Settings::default(), true));
        assert!(!may_download(&Settings::default(), false));
    }
}
