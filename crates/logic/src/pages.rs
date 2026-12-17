//! Plenty Bookmarks' Settings (design handover §7): the main page's own sections, **Links** (Saving links, Rules,
//! Link checks, Locked folders) and **Reading** (Reading list, Page copies), in the family order; those pages,
//! Notifications, Your data's own rows, Going online and the widgets, built from Plenty Core's rows. Browsers comes
//! with the extension's release (Declan, 16 December 2026). Every other page is Plenty Core's.

use bookmarks::model::Rule;
use bookmarks::settings::Settings;
use plenty_ui::settings::make::{action, choice, note, opens, page, section, toggle};
use plenty_ui::settings::{ids, App, Page, Row, Section, Value};

use crate::{fill, w};

/// Saving links.
pub const SAVING: &str = "bm_saving";
/// Rules.
pub const RULES: &str = "bm_rules";
/// Link checks.
pub const CHECKS: &str = "bm_checks";
/// Locked folders.
pub const LOCKED: &str = "bm_locked";
/// Reading list.
pub const READING: &str = "bm_reading";
/// Page copies.
pub const COPIES: &str = "bm_copies";

/// The app, as Plenty Core's Settings sees it.
pub fn app() -> App {
    App {
        name: w("app_home_name"),
        description: w("bm_settings_line"),
        connect: true,
        other_sync: true,
        backups: true,
        bin: true,
        own: vec![
            section(
                Some(&w("bm_label_links")),
                vec![
                    opens(&w("bm_set_saving"), "download", SAVING),
                    opens(&w("bm_set_rules"), "rules", RULES),
                    opens(&w("bm_set_checks"), "check-circle", CHECKS),
                    opens(&w("bm_set_locked"), "lock", LOCKED),
                ],
            ),
            section(
                Some(&w("bm_label_reading")),
                vec![
                    opens(&w("bm_set_reading"), "book", READING),
                    opens(&w("bm_set_copies"), "page", COPIES),
                ],
            ),
        ],
        notifications: true,
        permissions: true,
        advanced: false,
        help_page: Some("https://github.com/plentysoftware/plenty-bookmarks#help".into()),
        version: crate::VERSION.into(),
        home_assistant: false,
        widgets: widgets(),
        bottom_bar: true,
        export: Default::default(),
    }
}

/// The crates and projects About thanks (handover §7.9).
pub fn credits() -> Vec<String> {
    [
        "Plenty Core (GPL-3.0)",
        "Slint (GPL-3.0)",
        "url (MIT or Apache-2.0)",
        "scraper and html5ever (ISC, MIT or Apache-2.0)",
        "libreadability (MIT), a port of readeck's readability and Mozilla's Readability",
        "ammonia (MIT or Apache-2.0)",
        "quick-xml (MIT)",
        "serde, serde_json, csv, zip and jiff (MIT, Apache-2.0 or Unlicense)",
        "rusqlite and SQLite (MIT, public domain)",
        "Ideas from Karakeep, Linkwarden, linkding, Linkora and Wallabag (ideas only, no code)",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

/// Make it yours' widget rows.
pub fn widgets() -> Vec<Row> {
    vec![
        action(
            &w("bm_widget_folder_add"),
            None,
            "add_widget_folder",
            None,
            false,
        ),
        action(
            &w("bm_widget_reading_add"),
            None,
            "add_widget_reading",
            None,
            false,
        ),
        action(
            &w("bm_tile_add"),
            Some(&w("bm_tile_line")),
            "add_tile",
            None,
            false,
        ),
        note(&w("bm_shortcuts_line")),
    ]
}

fn t(s: &Settings, title: &str, key: &'static str, info: Option<&str>) -> Row {
    toggle(&w(title), info.map(w).as_deref(), key, s.on(key), None)
}

fn c(s: &Settings, title: &str, key: &'static str, options: &[(&str, &str)]) -> Row {
    choice(
        &w(title),
        None,
        key,
        options
            .iter()
            .map(|(v, words)| (Value::Text((*v).into()), w(words)))
            .collect(),
        Value::Text(s.text(key)),
    )
}

fn n(s: &Settings, title: &str, key: &'static str, options: &[(i64, &str)]) -> Row {
    choice(
        &w(title),
        None,
        key,
        options
            .iter()
            .map(|(v, words)| (Value::Int(*v), w(words)))
            .collect(),
        Value::Int(s.num(key)),
    )
}

/// What the own pages need besides the settings.
pub struct Extra<'a> {
    /// The rules, in order, with their words.
    pub rules: &'a [(Rule, String)],
    /// Folders by id and name (Save to · a folder you choose).
    pub folders: &'a [(String, String)],
    /// "Page copies use 412 MB".
    pub space: String,
    /// Last checked, in words ("14 December 2026"), or "".
    pub last_check: String,
    /// A locked folders password is set.
    pub has_password: bool,
}

/// Bookmarks' own pages (and Notifications), or None for Plenty Core's.
pub fn own_page(id: &str, s: &Settings, x: &Extra<'_>) -> Option<Page> {
    Some(match id {
        SAVING => {
            let target = s.text("save.target");
            let folder_name = x
                .folders
                .iter()
                .find(|(i, _)| *i == s.text("save.targetFolder"))
                .map(|(_, n)| n.clone());
            let mut save_to = c(
                s,
                "bm_save_to",
                "save.target",
                &[
                    ("last", "bm_save_last"),
                    ("unsorted", "bm_unsorted"),
                    ("folder", "bm_save_chosen"),
                ],
            );
            if target == "folder" {
                if let (Row::Choice { options, .. }, Some(name)) = (&mut save_to, folder_name) {
                    if let Some(o) = options.get_mut(2) {
                        o.1 = name;
                    }
                }
            }
            page(
                SAVING,
                &w("bm_set_saving"),
                &w("bm_saving_line"),
                vec![
                    section(
                        Some(&w("bm_g_share_button")),
                        vec![
                            save_to,
                            toggle(
                                &w("bm_ask_before"),
                                None,
                                "save.ask",
                                s.on("save.ask"),
                                Some(&w("bm_ask_before_line")),
                            ),
                        ],
                    ),
                    section(
                        Some(&w("bm_g_tidying")),
                        vec![
                            toggle(
                                &w("bm_clean_tracking"),
                                None,
                                "save.cleanTracking",
                                s.on("save.cleanTracking"),
                                Some(&w("bm_clean_tracking_line")),
                            ),
                            t(s, "bm_fetch_details", "save.fetchDetails", None),
                            t(s, "bm_new_to_reading", "save.toReadingList", None),
                        ],
                    ),
                    section(
                        Some(&w("bm_g_already")),
                        vec![c(
                            s,
                            "bm_when_saved",
                            "save.duplicates",
                            &[
                                ("tell", "bm_dup_tell"),
                                ("again", "bm_dup_again"),
                                ("open", "bm_dup_open"),
                            ],
                        )],
                    ),
                    section(
                        Some(&w("bm_g_opening")),
                        vec![c(
                            s,
                            "bm_open_in",
                            "open.with",
                            &[
                                ("browser", "bm_open_browser"),
                                ("ask", "bm_open_ask"),
                                ("copy", "bm_open_copy"),
                            ],
                        )],
                    ),
                ],
            )
        }
        RULES => {
            let mut rows: Vec<Row> = x
                .rules
                .iter()
                .map(|(r, words)| {
                    let title = if r.name.is_empty() {
                        words.clone()
                    } else {
                        r.name.clone()
                    };
                    action(
                        &title,
                        None,
                        "bm_rule",
                        Some(&w(if r.on { "bm_on" } else { "bm_off" })),
                        false,
                    )
                    .lined(words)
                })
                .collect();
            if rows.is_empty() {
                rows.push(note(&w("bm_no_rules")));
            }
            page(
                RULES,
                &w("bm_set_rules"),
                &w("bm_rules_line"),
                vec![
                    section(None, rows),
                    section(
                        None,
                        vec![action(&w("bm_new_rule"), None, "bm_new_rule", None, false)],
                    ),
                ],
            )
        }
        CHECKS => page(
            CHECKS,
            &w("bm_set_checks"),
            &w("bm_checks_line"),
            vec![
                section(
                    None,
                    vec![
                        c(
                            s,
                            "bm_check_links",
                            "checks.every",
                            &[
                                ("off", "bm_off"),
                                ("week", "bm_every_week"),
                                ("month", "bm_every_month"),
                            ],
                        ),
                        t(s, "bm_only_wifi", "checks.wifiOnly", None),
                        t(s, "bm_only_charging", "checks.charging", None),
                        c(
                            s,
                            "bm_when_moved",
                            "checks.moved",
                            &[("ask", "bm_moved_ask"), ("update", "bm_moved_update")],
                        ),
                        t(
                            s,
                            "bm_wayback_look",
                            "checks.wayback",
                            Some("bm_wayback_look_info"),
                        ),
                    ],
                ),
                section(
                    None,
                    vec![action(
                        &w("bm_check_now"),
                        None,
                        "bm_check_now",
                        (!x.last_check.is_empty())
                            .then(|| fill("bm_last_checked", &[&x.last_check]))
                            .as_deref(),
                        false,
                    )],
                ),
            ],
        ),
        LOCKED => page(
            LOCKED,
            &w("bm_set_locked"),
            &w("bm_locked_page_line"),
            vec![
                section(
                    None,
                    vec![
                        n(
                            s,
                            "bm_lock_after",
                            "lock.after",
                            &[
                                (0, "plenty_core_lock_straight_away"),
                                (60, "plenty_core_lock_1_minute"),
                                (300, "plenty_core_lock_5_minutes"),
                            ],
                        ),
                        t(s, "bm_hide_from_search", "lock.hideFromSearch", None),
                        t(s, "bm_hide_until", "lock.hideFolders", None),
                    ],
                ),
                section(
                    None,
                    vec![
                        action(
                            &w(if x.has_password {
                                "bm_lock_password_set"
                            } else {
                                "bm_lock_password_new"
                            }),
                            None,
                            "bm_lock_password",
                            None,
                            false,
                        ),
                        note(&w("bm_locked_note")),
                    ],
                ),
            ],
        ),
        READING => {
            let mut reminders = vec![c(
                s,
                "bm_reminders",
                "reading.reminders",
                &[
                    ("off", "bm_off"),
                    ("day", "bm_every_day"),
                    ("week", "bm_every_week"),
                ],
            )];
            if s.text("reading.reminders") != "off" {
                let at = s.text("reading.reminderAt");
                let words =
                    bookmarks::reading::reminder_words(&s.text("reading.reminders"), &at, 0)
                        .map(|x| x.split(" · ").next().unwrap_or("").to_string())
                        .unwrap_or_default();
                reminders.push(action(
                    &w("bm_day_and_time"),
                    None,
                    "bm_reminder_at",
                    Some(&words),
                    false,
                ));
            }
            reminders.push(n(
                s,
                "bm_nudge_after",
                "reading.nudgeAfter",
                &[
                    (0, "bm_off"),
                    (30, "bm_days_30"),
                    (60, "bm_days_60"),
                    (90, "bm_days_90"),
                ],
            ));
            page(
                READING,
                &w("bm_set_reading"),
                &w("bm_reading_line"),
                vec![
                    section(
                        Some(&w("bm_g_offline")),
                        vec![
                            c(
                                s,
                                "bm_download",
                                "reading.download",
                                &[
                                    ("off", "bm_off"),
                                    ("wifi", "bm_on_wifi"),
                                    ("always", "bm_always"),
                                ],
                            ),
                            c(
                                s,
                                "bm_keep_downloads",
                                "reading.keep",
                                &[
                                    ("untilRead", "bm_until_read"),
                                    ("30days", "bm_30_after"),
                                    ("always", "bm_always"),
                                ],
                            ),
                        ],
                    ),
                    section(
                        Some(&w("bm_g_reading")),
                        vec![
                            t(s, "bm_mark_at_end", "reading.markAtEnd", None),
                            c(
                                s,
                                "bm_after_reading",
                                "reading.afterRead",
                                &[("keep", "bm_keep_under_read"), ("bin", "bm_move_to_bin")],
                            ),
                            n(
                                s,
                                "plenty_core_text_size",
                                "reader.size",
                                &[
                                    (1, "bm_size_1"),
                                    (2, "bm_size_2"),
                                    (3, "bm_size_3"),
                                    (4, "bm_size_4"),
                                    (5, "bm_size_5"),
                                ],
                            ),
                            n(
                                s,
                                "plenty_core_line_spacing",
                                "reader.spacing",
                                &[
                                    (1, "bm_size_1"),
                                    (2, "bm_size_2"),
                                    (3, "bm_size_3"),
                                    (4, "bm_size_4"),
                                    (5, "bm_size_5"),
                                ],
                            ),
                            c(
                                s,
                                "bm_reader_theme",
                                "reader.theme",
                                &[
                                    ("app", "bm_same_as_app"),
                                    ("light", "plenty_core_light"),
                                    ("dark", "plenty_core_dark"),
                                    ("black", "plenty_core_true_black"),
                                ],
                            ),
                            c(
                                s,
                                "plenty_core_font",
                                "reader.font",
                                &[("sans", "plenty_core_sans"), ("serif", "plenty_core_serif")],
                            ),
                        ],
                    ),
                    section(Some(&w("bm_g_reminders")), reminders),
                ],
            )
        }
        COPIES => page(
            COPIES,
            &w("bm_set_copies"),
            &w("bm_copies_line"),
            vec![
                section(
                    None,
                    vec![
                        c(
                            s,
                            "bm_keep_copies",
                            "copies.keep",
                            &[
                                ("off", "bm_off"),
                                ("reading", "bm_reading_only"),
                                ("every", "bm_every_link"),
                            ],
                        ),
                        t(s, "bm_keep_pdfs", "copies.pdfs", None),
                        t(
                            s,
                            "bm_send_wayback",
                            "copies.wayback",
                            Some("bm_send_wayback_info"),
                        ),
                    ],
                ),
                section(
                    None,
                    vec![
                        action(&w("bm_space_used"), None, "bm_space", Some(&x.space), false),
                        action(
                            &w("bm_remove_read_copies"),
                            None,
                            "bm_remove_read_copies",
                            None,
                            false,
                        ),
                    ],
                ),
            ],
        ),
        ids::NOTIFICATIONS => page(
            ids::NOTIFICATIONS,
            &w("bm_notifications_title"),
            &w("bm_notifications_line"),
            vec![
                section(
                    None,
                    vec![
                        toggle(
                            &w("bm_ch_reminders"),
                            None,
                            "notify.reminders",
                            s.on("notify.reminders"),
                            None,
                        ),
                        toggle(
                            &w("bm_ch_broken"),
                            None,
                            "notify.broken",
                            s.on("notify.broken"),
                            Some(&w("bm_broken_example")),
                        ),
                    ],
                ),
                section(
                    None,
                    vec![action(
                        &w("bm_android_notifications"),
                        None,
                        "android_notifications",
                        None,
                        false,
                    )],
                ),
            ],
        ),
        _ => return None,
    })
}

/// Your data's own section (handover §7.9): other apps and files, and what's stored.
pub fn your_data() -> Vec<Section> {
    vec![
        section(
            Some(&w("bm_g_other_apps")),
            vec![
                action(&w("bm_in_browser"), None, "bm_in_file", None, false),
                action(&w("bm_in_karakeep"), None, "bm_in_karakeep", None, false),
                action(
                    &w("bm_in_linkwarden"),
                    None,
                    "bm_in_linkwarden",
                    None,
                    false,
                ),
                action(&w("bm_in_pocket"), None, "bm_in_file", None, false),
                action(&w("bm_in_floccus"), None, "bm_in_file", None, false),
                action(&w("bm_out_html"), None, "bm_out_html", None, false),
                action(&w("bm_out_xbel"), None, "bm_out_xbel", None, false),
                action(&w("bm_out_csv"), None, "bm_out_csv", None, false),
                action(
                    &w("bm_out_folder_page"),
                    None,
                    "bm_out_folder_page",
                    None,
                    false,
                ),
            ],
        ),
        section(
            Some(&w("bm_g_on_phone")),
            vec![action(
                &w("bm_whats_stored"),
                None,
                "bm_stored",
                None,
                false,
            )],
        ),
    ]
}

/// Going online's rows (Privacy and security; family answer 27): a switch per place reached.
pub fn online(s: &Settings) -> Vec<Row> {
    vec![
        toggle(
            &w("bm_online_websites"),
            None,
            "online.websites",
            s.on("online.websites"),
            Some(&w("bm_online_websites_line")),
        ),
        toggle(
            &w("bm_online_archive"),
            None,
            "online.archive",
            s.on("online.archive"),
            Some(&w("bm_online_archive_line")),
        ),
        note(&w("bm_online_import_note")),
    ]
}

/// Sets one of Bookmarks' own settings from a row; false when it isn't one.
pub fn set(s: &mut Settings, key: &str, v: &Value) -> bool {
    if !bookmarks::settings::KEYS.iter().any(|k| k.key == key) {
        return false;
    }
    let json = match v {
        Value::Bool(b) => serde_json::Value::Bool(*b),
        Value::Int(i) => serde_json::Value::from(*i),
        Value::Text(t) => serde_json::Value::String(t.clone()),
    };
    s.set(key, json);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_pages_build_and_keep() {
        let mut s = Settings::default();
        let x = Extra {
            rules: &[],
            folders: &[],
            space: "0 MB".into(),
            last_check: String::new(),
            has_password: false,
        };
        for id in [
            SAVING,
            RULES,
            CHECKS,
            LOCKED,
            READING,
            COPIES,
            ids::NOTIFICATIONS,
        ] {
            assert!(own_page(id, &s, &x).is_some(), "{id}");
        }
        assert!(own_page(ids::ABOUT, &s, &x).is_none());
        assert!(set(&mut s, "save.ask", &Value::Bool(true)));
        assert!(s.on("save.ask"));
        assert!(
            !set(&mut s, "plenty_bold", &Value::Bool(true)),
            "Plenty Core's own"
        );
        let a = app();
        assert_eq!(a.own.len(), 2, "Links and Reading; no Browsers yet");
        for key in [
            "bm_set_saving",
            "bm_set_rules",
            "bm_set_checks",
            "bm_set_locked",
            "bm_set_reading",
            "bm_set_copies",
        ] {
            assert!(bookmarks::words::has(key), "{key}");
        }
    }
}
