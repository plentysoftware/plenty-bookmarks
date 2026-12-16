//! Dates in words, in the phone's time zone (handed in): "12 December 2026", the Links tab's groups (Today, This
//! week, This month, then month names), and months for search (`added:2026-12`).

use jiff::tz::TimeZone;
use jiff::{civil::Date, Timestamp};

use crate::words::w;

/// A minute in ms.
pub const MINUTE: i64 = 60_000;
/// An hour in ms.
pub const HOUR: i64 = 60 * MINUTE;
/// A day in ms (24 hours).
pub const DAY: i64 = 24 * HOUR;

/// The calendar day a moment falls on, in `tz`.
pub fn date_of(ms: i64, tz: &TimeZone) -> Date {
    Timestamp::from_millisecond(ms)
        .map(|t| t.to_zoned(tz.clone()).date())
        .unwrap_or_default()
}

/// The month's name ("December").
pub fn month_name(m: i8) -> String {
    w(&format!("bm_month_{m}"))
}

/// A day in words: "12 December 2026".
pub fn day_words(ms: i64, tz: &TimeZone) -> String {
    let d = date_of(ms, tz);
    format!("{} {} {}", d.day(), month_name(d.month()), d.year())
}

/// The start of a day, in ms.
pub fn start_of(d: Date, tz: &TimeZone) -> i64 {
    d.to_zoned(tz.clone())
        .map(|z| z.timestamp().as_millisecond())
        .unwrap_or(0)
}

/// The group a link saved at `added` sits in on the Links tab: (a sort key, the words). Today, This week (the six
/// days before), This month, then each month by name ("November", or "November 2025" in another year).
pub fn group(added: i64, now: i64, tz: &TimeZone) -> (i64, String) {
    let today = date_of(now, tz);
    let d = date_of(added, tz);
    if d >= today {
        return (i64::MAX, w("bm_today"));
    }
    let week_start = today
        .checked_sub(jiff::Span::new().days(6))
        .unwrap_or(today);
    if d >= week_start {
        return (i64::MAX - 1, w("bm_this_week"));
    }
    if d.year() == today.year() && d.month() == today.month() {
        return (i64::MAX - 2, w("bm_this_month"));
    }
    let key = i64::from(d.year()) * 100 + i64::from(d.month());
    let words = if d.year() == today.year() {
        month_name(d.month())
    } else {
        format!("{} {}", month_name(d.month()), d.year())
    };
    (key, words)
}

/// A month as `YYYY-MM`.
pub fn month_key(ms: i64, tz: &TimeZone) -> String {
    let d = date_of(ms, tz);
    format!("{:04}-{:02}", d.year(), d.month())
}

/// A day as `YYYY-MM-DD`.
pub fn day_key(ms: i64, tz: &TimeZone) -> String {
    let d = date_of(ms, tz);
    format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day())
}

/// Reads `YYYY-MM-DD` or `YYYY-MM` as the start of that day or month.
pub fn parse_day(s: &str, tz: &TimeZone) -> Option<i64> {
    let parts: Vec<&str> = s.split('-').collect();
    let y: i16 = parts.first()?.parse().ok()?;
    let m: i8 = parts.get(1)?.parse().ok()?;
    let d: i8 = parts.get(2).map(|d| d.parse().ok()).unwrap_or(Some(1))?;
    let date = Date::new(y, m, d).ok()?;
    Some(start_of(date, tz))
}

/// The start of the next month after `YYYY-MM`.
pub fn next_month(s: &str, tz: &TimeZone) -> Option<i64> {
    let parts: Vec<&str> = s.split('-').collect();
    let y: i16 = parts.first()?.parse().ok()?;
    let m: i8 = parts.get(1)?.parse().ok()?;
    let (ny, nm) = if m >= 12 { (y + 1, 1) } else { (y, m + 1) };
    Some(start_of(Date::new(ny, nm, 1).ok()?, tz))
}

/// A clock time in words ("8:00 am").
pub fn clock_words(h: i64, m: i64) -> String {
    let (h12, ap) = match h {
        0 => (12, "am"),
        1..=11 => (h, "am"),
        12 => (12, "pm"),
        _ => (h - 12, "pm"),
    };
    format!("{h12}:{m:02} {ap}")
}

/// A day of the week's name, 1 Monday to 7 Sunday.
pub fn weekday_name(d: i64) -> String {
    w(&format!("bm_weekday_{}", d.clamp(1, 7)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tz() -> TimeZone {
        TimeZone::get("Australia/Brisbane").unwrap()
    }

    /// 16 December 2026, 9:00 am in Brisbane.
    const NOW: i64 = 1_797_375_600_000;

    #[test]
    fn words() {
        assert_eq!(day_words(NOW, &tz()), "16 December 2026");
        assert_eq!(month_key(NOW, &tz()), "2026-12");
        assert_eq!(day_key(NOW, &tz()), "2026-12-16");
        assert_eq!(clock_words(8, 0), "8:00 am");
        assert_eq!(clock_words(0, 5), "12:05 am");
        assert_eq!(clock_words(13, 30), "1:30 pm");
        assert_eq!(weekday_name(6), "Saturday");
    }

    #[test]
    fn groups() {
        let t = tz();
        assert_eq!(group(NOW - HOUR, NOW, &t).1, "Today");
        assert_eq!(group(NOW - 2 * DAY, NOW, &t).1, "This week");
        assert_eq!(group(NOW - 6 * DAY, NOW, &t).1, "This week");
        assert_eq!(group(NOW - 8 * DAY, NOW, &t).1, "This month");
        assert_eq!(group(NOW - 30 * DAY, NOW, &t).1, "November");
        assert_eq!(group(NOW - 400 * DAY, NOW, &t).1, "November 2025");
        assert!(group(NOW - 30 * DAY, NOW, &t).0 > group(NOW - 400 * DAY, NOW, &t).0);
    }

    #[test]
    fn parsing() {
        let t = tz();
        let start = parse_day("2026-12", &t).unwrap();
        assert_eq!(day_key(start, &t), "2026-12-01");
        assert_eq!(
            day_key(next_month("2026-12", &t).unwrap(), &t),
            "2027-01-01"
        );
        assert_eq!(parse_day("2026-13-01", &t), None);
        assert_eq!(parse_day("soon", &t), None);
    }
}
