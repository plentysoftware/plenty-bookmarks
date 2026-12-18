//! Settings (Plenty Core's pages with Bookmarks' own), the bin, Plenty Connect's page and joining, Backups,
//! Permissions, Sync with another device (as Little Joey's), and Your data's actions: every export and import, the
//! servers, What's stored, Check now.

use bookmarks::bookfile::Parts;
use bookmarks::model::Record;
use bookmarks_logic::data::{self, Kind, Opened};
use bookmarks_logic::phone::{jobs, Net};
use bookmarks_logic::{fill, w};
use plenty_ui::settings::{ids, Page, Row, Section, Value};
use plenty_ui::shared::Tapped;
use slint::SharedString;

use crate::{
    ask, later, model, prefix, refresh, say, settings_header_icon, settings_sections, strings,
    type_words, AppPhone, BinItem, BookmarksWindow, Ui, APP_ICON,
};

/// Shows the Settings page Nav is on.
pub fn show_settings(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let p = st.page(phone);
    let main = st.nav.depth() == 0;
    win.set_settings_title(p.title.clone().into());
    win.set_settings_header(if main {
        w("app_home_name").into()
    } else {
        p.title.clone().into()
    });
    win.set_settings_line(p.description.clone().into());
    let s = &st.k.settings;
    let x = bookmarks_logic::pages::Extra {
        rules: &[],
        folders: &[],
        space: String::new(),
        last_check: String::new(),
        has_password: false,
    };
    let icon = st.nav.header_icon(&st.shared, &st.ctx(phone), &|id| {
        bookmarks_logic::pages::own_page(id, s, &x)
    });
    let (img, has, is_app) = settings_header_icon(&icon, APP_ICON);
    win.set_settings_header_icon(img);
    win.set_settings_has_header_icon(has);
    win.set_settings_header_is_app(is_app);
    win.set_settings_sections(settings_sections(&p));
}

/// A Settings row tapped.
pub fn settings_tapped(
    win: &BookmarksWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    s: usize,
    r: usize,
) {
    let Some(row) = st
        .page(phone)
        .sections
        .get(s)
        .and_then(|x| x.rows.get(r))
        .cloned()
    else {
        return;
    };
    if let Row::Action { id: "bm_rule", .. } = row.base() {
        // the rules' rows are in order: the r-th rule
        let rules = st.k.all().rules;
        if let Some(rule) = rules.get(r) {
            crate::forms::open_rule(win, st, phone, Some(&rule.id.clone()));
        }
        return;
    }
    match st.nav.tap(&row) {
        Tapped::Opened => show_settings(win, st, phone),
        Tapped::Choose {
            title,
            options,
            chosen,
        } => {
            win.set_choice_title(title.into());
            win.set_choice_options(strings(options));
            win.set_choice_index(chosen as i32);
            win.set_dialog(1);
        }
        Tapped::Set(key, v) => set_value(win, st, phone, &key, &v),
        Tapped::Action(id) if other_sync_action(win, st, phone, &id, r) => {}
        Tapped::Action(id) => settings_action(win, st, phone, &id),
        Tapped::Colour => {
            if let Row::Colour {
                title,
                key,
                palette,
                chosen,
                ..
            } = row.base().clone()
            {
                crate::open_colour(win, &title, key, &palette, chosen);
            }
        }
        Tapped::Open(url) => phone.open_link(&url),
        Tapped::Join => open_join(win, phone),
        Tapped::Move(m) => moved(win, st, phone, m),
        Tapped::Nothing => {}
    }
}

/// A setting changed.
pub fn set_value(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, key: &str, v: &Value) {
    if key == "sync_minutes" {
        if let Value::Int(m) = v {
            if let Some(d) = phone.data_dir() {
                bookmarks_logic::keep::SyncInfo::change(&d, |i| i.minutes = *m);
            }
            phone.every(jobs::SYNC, *m);
        }
        show_settings(win, st, phone);
        return;
    }
    if st.shared.set(key, v) {
        st.keep_prefs(None);
        if key == "plenty_offline" || key == "plenty_proxy" {
            if let Some(problem) = phone.privacy_apply(&st.shared) {
                say(win, &problem, false);
            }
        }
        if key == "plenty_secure_screen" {
            phone.secure_screen(matches!(v, Value::Bool(true)));
        }
    } else if bookmarks_logic::pages::set(&mut st.k.settings, key, v) {
        if key.starts_with("reading.remind") || key == "notify.reminders" {
            bookmarks_logic::jobs::reminders(&st.k, phone);
            phone.ask("notifications");
        }
        if key == "checks.every" {
            phone.every(
                jobs::CHECKS,
                if st.k.settings.check_days() > 0 {
                    24 * 60
                } else {
                    0
                },
            );
        }
        if key == "reading.download" {
            phone.every(
                jobs::DOWNLOADS,
                if st.k.settings.text("reading.download") == "off" {
                    0
                } else {
                    6 * 60
                },
            );
        }
    }
    let _ = st.k.save();
    crate::apply_look(win, st, phone);
    show_settings(win, st, phone);
}

fn settings_action(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    match id {
        // Plenty Core 0.33.0's own Help and Send feedback pages (Help opened the GitHub README, Send feedback the mail
        // chooser straight away)
        "help" => open_help(win),
        x if x == plenty_ui::privacy::CLEAR_SENT => {
            phone.clear_sent();
            show_settings(win, st, phone);
        }
        "android_notifications" => phone.open_system("notifications"),
        "plenty_bin" | "bin" | "recycle_bin" => show_bin(win, st),
        // every way in to joining opens Plenty Core's one flow (Use Plenty Connect, or Scan and Paste)
        "paste" | "join" => open_join(win, phone),
        "add_widget_folder" | "add_widget_reading" => {
            if !phone.add_widget(if id == "add_widget_folder" {
                "folder"
            } else {
                "reading"
            }) {
                say(win, &w("bm_widgets_line"), false);
            }
        }
        "add_tile" => say(win, &w("bm_tile_line"), false),
        "app_lock" => {
            let lock = st.lock();
            let purpose = if lock.on {
                plenty_ui::lock::Purpose::TurnOff
            } else {
                plenty_ui::lock::Purpose::TurnOn
            };
            crate::open_lock(win, purpose, &lock);
        }
        "sync_now" => {
            say(win, &w("plenty_connect_syncing"), false);
            phone.run_job(jobs::SYNC, true);
        }
        "leave" | "leave_all" => leave_ask(win, st, id == "leave_all"),
        "notifications" => {
            if phone.notifications_allowed() {
                phone.open_system("notifications");
            } else {
                phone.ask("notifications");
            }
        }
        "android_permissions" => phone.open_system("app"),
        "feedback" => {
            win.set_fb_details(feedback_details(phone).into());
            win.set_screen(12);
        }
        "privacy_link" => phone.open_link("https://apps.plentysoftware.org/privacy/"),
        // Help's Plenty Software row (Plenty Core before housekeeping-core passes it here)
        "plenty_software" => phone.open_link(plenty_ui::actions::WEBSITE),
        "made_by" | "source" => {
            phone.open_link("https://github.com/plentysoftware/plenty-bookmarks")
        }
        "reset_settings" => {
            st.k.settings.reset();
            let _ = st.k.save();
            show_settings(win, st, phone);
        }
        "bm_new_rule" => crate::forms::open_rule(win, st, phone, None),
        "bm_check_now" => check_now(win, st, phone),
        "bm_lock_password" => {
            st.typing = "set_password".into();
            win.set_pw_title(w("bm_lock_password_new").into());
            win.set_pw_line(w("bm_lock_password_line").into());
            win.set_pw_first(SharedString::new());
            win.set_pw_second(SharedString::new());
            win.set_pw_two(true);
            win.set_pw_problem(SharedString::new());
            win.set_dialog(15);
        }
        "bm_reminder_at" => {
            let days: Vec<String> = (1..=7).map(bookmarks::time::weekday_name).collect();
            let now = st.k.settings.text("reading.reminderAt");
            let d: usize = now
                .split(' ')
                .next()
                .and_then(|x| x.parse().ok())
                .unwrap_or(6);
            crate::choose(
                win,
                st,
                "reminder_day",
                &w("bm_day_and_time"),
                days,
                d.saturating_sub(1),
            );
        }
        "bm_space" => {
            let (links, folders, copies, bytes) = data::stored(&st.k);
            say(
                win,
                &fill(
                    "bm_stored_words",
                    &[
                        &links.to_string(),
                        &folders.to_string(),
                        &copies.to_string(),
                        &format!("{:.1}", bytes as f64 / 1_048_576.0),
                    ],
                ),
                false,
            );
        }
        "bm_remove_read_copies" => {
            let me = st.k.me();
            let all = st.k.all();
            let mut n = 0;
            for l in &all.links {
                if all.mine_for(&me, &l.id).read && l.copy.is_some() {
                    let mut l2 = l.clone();
                    l2.copy = None;
                    let _ = bookmarks_logic::act::change(&st.k, phone, &l2);
                    n += 1;
                }
            }
            say(win, &fill("bm_copies_removed", &[&n.to_string()]), false);
            show_settings(win, st, phone);
        }
        "backup_folder" | "choose_folder" => pick_backup_folder(win, phone),
        other if data_action(win, st, phone, other) => {}
        _ => phone.log(&format!("settings: {id} not here yet")),
    }
}

/// The bin.
pub fn show_bin(win: &BookmarksWindow, st: &mut Ui) {
    let all = st.k.all();
    let items: Vec<BinItem> =
        st.k.bin()
            .into_iter()
            .map(|(_, r, _)| {
                let (title, line) = match r {
                    Record::Link(l) => (l.title.clone(), l.site_words()),
                    Record::Folder(f) => (f.name.clone(), w("bm_folder")),
                    Record::Smart(s) => (s.name.clone(), w("bm_smart_folder")),
                    Record::Rule(r) => (r.name.clone(), w("bm_rule")),
                    _ => (String::new(), String::new()),
                };
                let _ = &all;
                BinItem {
                    title: title.into(),
                    line: line.into(),
                }
            })
            .collect();
    win.set_bin_title(w("plenty_bin").into());
    win.set_bin_items(model(items));
    win.set_screen(6);
}

/// Join Plenty Connect: Plenty Core's one flow over everything (Plenty Core 0.33.0).
pub fn open_join(win: &BookmarksWindow, phone: &dyn AppPhone) {
    if let Some(host) = phone.join_host() {
        crate::join_open(win, host);
    }
}

/// Joined through Plenty Core's flow: a first sync, and on from first open.
pub fn joined_now(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if let Some(client) = phone.client() {
        let _ = client.hello();
    }
    phone.every(jobs::SYNC, 15);
    phone.run_job(jobs::SYNC, true);
    if !st.k.state.welcomed {
        bookmarks_logic::act::welcomed(&mut st.k);
        win.set_screen(0);
    }
    if win.get_screen() == 1 {
        show_settings(win, st, phone);
    } else {
        refresh(win, st, phone);
    }
}

/// Opened with a join link (`plentyconnect://join?…`): Join Plenty Connect opens with the link in its box. Each link
/// once.
pub fn join_link_opened(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(link) = phone.join_link_opened() else {
        return;
    };
    if st.join_link_seen == link || plenty_sync::link::JoinLink::read(&link).is_none() {
        return;
    }
    st.join_link_seen = link.clone();
    open_join(win, phone);
    crate::plenty_join_with(|f| f.typed(&link));
    crate::plenty_join_show(win);
}

/// Help: Bookmarks' own questions, then the family's.
fn open_help(win: &BookmarksWindow) {
    let own: Vec<(String, String)> = (1..=5)
        .map(|i| (w(&format!("bm_help_q{i}")), w(&format!("bm_help_a{i}"))))
        .collect();
    let items: Vec<crate::HelpItem> = plenty_ui::help::items(&own)
        .into_iter()
        .map(|(q, a)| crate::HelpItem {
            question: q.into(),
            answer: a.into(),
        })
        .collect();
    win.set_help_items(model(items));
    win.set_screen(11);
}

/// Android's version from its API level ("16" for 36), for Send feedback's details.
pub fn android_version(sdk: i32) -> String {
    match sdk {
        36 => "16",
        35 => "15",
        34 => "14",
        33 => "13",
        31 | 32 => "12",
        30 => "11",
        29 => "10",
        28 => "9",
        26 | 27 => "8",
        _ => "?",
    }
    .into()
}

/// What Send feedback's tick box adds.
pub fn feedback_details(phone: &dyn AppPhone) -> String {
    let (android, sdk, phone_name) = phone.about_phone();
    plenty_ui::feedback::details(
        &w("app_name"),
        Some(bookmarks_logic::VERSION),
        None,
        &android,
        sdk,
        "",
        &phone_name,
    )
}

fn leave_ask(win: &BookmarksWindow, st: &mut Ui, all: bool) {
    let (title, text) = if all {
        (
            w("plenty_connect_leave_all"),
            w("plenty_connect_leave_all_info"),
        )
    } else {
        (
            w("plenty_connect_leave"),
            w("plenty_connect_leave_one_confirm").replace("%1$s", &w("plenty_connect")),
        )
    };
    ask(
        win,
        st,
        if all { "leave_all" } else { "leave_one" },
        &title,
        &text,
        &title,
        &w("bm_cancel"),
        true,
    );
}

/// Questions from Settings answered.
pub fn asked(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, about: &str, yes: bool) {
    match about {
        "leave_all" | "leave_one" if yes => leave(win, phone, about == "leave_all"),
        "pair" => pair_answered(yes),
        "reminder_day" => {}
        _ => {}
    }
    let _ = st;
}

fn leave(win: &BookmarksWindow, phone: &dyn AppPhone, all: bool) {
    let Some(c) = phone.client() else { return };
    let _ = win;
    std::thread::spawn(move || {
        let r = c.leave(all).map_err(|e| e.message);
        later(move |win, st, phone| {
            if r.is_ok() {
                phone.every(jobs::SYNC, 0);
            }
            let said = r
                .map(|_| w("plenty_connect_left_keep"))
                .unwrap_or_else(|e| e);
            say(win, &said, false);
            show_settings(win, st, phone);
        });
    });
}

/// Settings › Plenty Connect, with what Bookmarks sends and what stays on this phone (§7.9).
pub fn connect_page(phone: &dyn AppPhone) -> Page {
    use plenty_ui::settings::{Connect, Encrypted, SyncNow};
    let c = phone.client();
    let joined = c.as_ref().is_some_and(|c| c.is_joined());
    let info = phone
        .data_dir()
        .map(|d| bookmarks_logic::keep::SyncInfo::read(&d))
        .unwrap_or_default();
    let encrypted = match c.as_ref() {
        Some(c) if c.needs_rejoin() => Encrypted::Rejoin,
        Some(c) if c.is_key_checked() => Encrypted::Yes,
        Some(c) if c.is_encrypted() => Encrypted::Unchecked,
        _ => Encrypted::No,
    };
    let mut p = plenty_ui::settings::connect(&Connect {
        description: None,
        note: None,
        joined,
        needs_rejoin: c.as_ref().is_some_and(|c| c.needs_rejoin()),
        server: c.as_ref().and_then(|c| c.server_name()),
        person: c.as_ref().and_then(|c| c.person_name()),
        device: c.as_ref().and_then(|c| c.device_name()),
        home: c.as_ref().and_then(|c| c.home()),
        away: c.as_ref().and_then(|c| c.away()),
        encrypted,
        last_sync: info.last,
        now: phone.now(),
        last_problem: Some(info.problem).filter(|p| !p.is_empty()),
        sync_now: SyncNow::Idle,
        waiting_for: None,
        every: if info.minutes > 0 { info.minutes } else { 15 },
        kinds: Vec::new(),
        stays_here: Vec::new(),
        welcome_back: None,
    });
    // its Join Plenty Connect row opens Plenty Core's one flow (Tapped::Join)
    p.sections.push(Section {
        label: Some(w("bm_what_sends")),
        rows: vec![
            plenty_ui::settings::make::note(&w("bm_sends_list")),
            plenty_ui::settings::make::note(&w("bm_stays_here")),
        ],
    });
    p
}

/// Settings › Backups: a backup a day, the newest 7 kept, Back up now, a folder the person picks.
pub fn backups_page(st: &Ui, phone: &dyn AppPhone) -> Page {
    let last = phone
        .data_dir()
        .and_then(|d| std::fs::read_dir(d.join("backups")).ok())
        .and_then(|d| {
            d.filter_map(|e| e.ok()?.metadata().ok()?.modified().ok())
                .max()
        })
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let tree = &st.k.state.backup_tree;
    let mut p = plenty_ui::settings::backups(&plenty_ui::settings::Backups {
        folder: (!tree.is_empty()).then(|| w("bm_picked_folder")),
        every: "DAILY".into(),
        password: false,
        joined: false,
        to_connect: false,
        last,
        now: phone.now(),
        problem: None,
        keep: 7,
    });
    p.description = w("bm_backups_desc");
    for s in &mut p.sections {
        s.rows.retain(|r| matches!(r, Row::Action { .. }));
    }
    p
}

/// Settings › Permissions: notifications only (§7.9).
pub fn permissions_page(phone: &dyn AppPhone) -> Page {
    plenty_ui::settings::permissions(
        &[plenty_ui::settings::Need {
            id: "notifications",
            title: w("plenty_perm_notifications"),
            why: w("bm_perm_notifications_why"),
            allowed: phone.notifications_allowed(),
        }],
        Vec::new(),
    )
}

fn pick_backup_folder(win: &BookmarksWindow, phone: &dyn AppPhone) {
    let _ = win;
    phone.pick_folder(Box::new(|got| {
        let Some(tree) = got else { return };
        later(move |win, st, phone| {
            st.k.state.backup_tree = tree.clone();
            let _ = st.k.save();
            let r = phone.backup_to_folder(&st.k, &tree);
            if let Err(e) = r {
                say(win, &e, false);
            }
            show_settings(win, st, phone);
        });
    }));
}

/// Check now (Settings › Link checks, Clean up's ⋮).
pub fn check_now(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(net) = phone.net() else { return };
    say(win, &w("bm_checking"), false);
    let _ = st;
    std::thread::spawn(move || {
        let n = crate::with_kept_mut(|k, p| {
            bookmarks_logic::jobs::checks(k, p, net.as_ref(), true, true, true)
        })
        .unwrap_or(0);
        later(move |win, st, phone| {
            say(win, &fill("bm_checked_n", &[&n.to_string()]), false);
            refresh(win, st, phone);
        });
    });
}

/// Bringing links in from a server, a page at a time, away from the screen.
pub fn import_server(
    win: &BookmarksWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    karakeep: bool,
    server: &str,
    key: &str,
) {
    let Some(net) = phone.net() else { return };
    say(win, &w("bm_bringing_in"), false);
    let (server, key) = (server.trim_end_matches('/').to_string(), key.to_string());
    let pre = prefix(phone);
    let _ = st;
    std::thread::spawn(move || {
        let found = fetch_server(net.as_ref(), karakeep, &server, &key);
        later(move |win, st, phone| match found {
            Ok(f) => {
                let plan = data::bring_in(&mut st.k, phone, &pre, &f, None);
                say(win, &plan.words(), false);
                refresh(win, st, phone);
            }
            Err(e) => say(win, &e, false),
        });
    });
}

fn get_json(net: &dyn Net, url: &str, key: &str) -> Result<String, String> {
    let auth = format!("Bearer {key}");
    let host = plenty_web::host_of(url);
    let plain = url.starts_with("http://").then_some(host.as_str());
    match net.hop(
        url,
        32 * 1024 * 1024,
        plain,
        &[("Authorization", &auth), ("Accept", "application/json")],
    ) {
        bookmarks_logic::phone::Hop::Page(b, _) => Ok(String::from_utf8_lossy(&b).to_string()),
        bookmarks_logic::phone::Hop::Status(401) | bookmarks_logic::phone::Hop::Status(403) => {
            Err(w("bm_server_key_wrong"))
        }
        _ => Err(w("bm_server_unreachable")),
    }
}

fn fetch_server(
    net: &dyn Net,
    karakeep: bool,
    server: &str,
    key: &str,
) -> Result<bookmarks::imports::Found, String> {
    let mut found = bookmarks::imports::Found::default();
    if karakeep {
        let lists = bookmarks::imports::karakeep_lists(&get_json(
            net,
            &format!("{server}/api/v1/lists"),
            key,
        )?);
        found.folders = lists.iter().map(|(_, p)| p.clone()).collect();
        let mut wanted: Vec<(Option<String>, Vec<String>)> = vec![(None, Vec::new())];
        wanted.extend(lists.into_iter().map(|(id, p)| (Some(id), p)));
        for (list, path) in wanted {
            let mut cursor: Option<String> = None;
            for _ in 0..2000 {
                let url =
                    bookmarks::imports::karakeep_url(server, list.as_deref(), cursor.as_deref());
                let (entries, next) =
                    bookmarks::imports::karakeep_page(&get_json(net, &url, key)?, &path);
                found.entries.extend(entries);
                match next {
                    Some(n) => cursor = Some(n),
                    None => break,
                }
            }
        }
    } else {
        let cols = bookmarks::imports::linkwarden_collections(&get_json(
            net,
            &format!("{server}/api/v1/collections"),
            key,
        )?);
        found.folders = cols.iter().map(|(_, p)| p.clone()).collect();
        for (id, path) in cols {
            let mut cursor: Option<String> = None;
            for _ in 0..4000 {
                let url = bookmarks::imports::linkwarden_url(server, &id, cursor.as_deref());
                let (entries, next) =
                    bookmarks::imports::linkwarden_page(&get_json(net, &url, key)?, &path);
                let empty = entries.is_empty();
                found.entries.extend(entries);
                match next {
                    Some(n) if !empty => cursor = Some(n),
                    _ => break,
                }
            }
        }
    }
    Ok(found)
}

/// Your data's actions; true when it was one of them.
pub fn data_action(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) -> bool {
    let export = |kind: Kind| -> bool {
        match data::export(&st.k, phone, kind, Parts::default(), None) {
            Ok((name, mime, bytes)) => {
                let _ = phone.share_files(&[(name, mime, bytes)]);
            }
            Err(e) => say(win, &e, false),
        }
        true
    };
    match id {
        "backup_now" | "choose_export" => export(Kind::Plenty),
        "bm_out_html" => export(Kind::Html),
        "bm_out_xbel" => export(Kind::Xbel),
        "bm_out_csv" => export(Kind::Csv),
        "bm_out_folder_page" => {
            crate::screens::choose_folder(win, st, "page_folder");
            true
        }
        "bm_in_karakeep" => {
            crate::forms::open_server(win, st, phone, true);
            true
        }
        "bm_in_linkwarden" => {
            crate::forms::open_server(win, st, phone, false);
            true
        }
        "choose_import" | "bm_in_file" => {
            phone.pick_file(
                "*/*",
                Box::new(move |got| {
                    let Some(bytes) = got else { return };
                    later(move |win, st, phone| bring_in_file(win, st, phone, &bytes, None));
                }),
            );
            true
        }
        _ => false,
    }
}

/// Transfer between devices' buttons and Your data's What's stored (Plenty Core 0.32.0's `Tapped::Move`): each does
/// what it says (they did nothing before: the alignment findings, 17 Dec 2026).
pub fn moved(
    win: &BookmarksWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    m: plenty_ui::transfer::Move,
) {
    use plenty_ui::transfer::Move;
    let everything = |st: &Ui| data::export(&st.k, phone, Kind::Plenty, Parts::default(), None);
    match m {
        Move::Save => match everything(st) {
            Ok((name, mime, bytes)) => phone.save_file(
                &name,
                &mime,
                bytes,
                Box::new(|ok| {
                    later(move |win, _st, _phone| {
                        if ok {
                            say(win, &w("bm_move_saved"), false);
                        }
                    });
                }),
            ),
            Err(e) => say(win, &e, false),
        },
        Move::Share => match everything(st) {
            Ok((name, mime, bytes)) => {
                if let Err(e) = phone.share_files(&[(name, mime, bytes)]) {
                    say(win, &e, false);
                }
            }
            Err(e) => say(win, &e, false),
        },
        Move::Nearby => {
            let Some((host, package)) = phone.nearby() else {
                say(win, &w("plenty_move_no_wifi"), false);
                return;
            };
            let bytes = match everything(st) {
                Ok((_, _, b)) => b,
                Err(e) => {
                    say(win, &e, false);
                    return;
                }
            };
            let app = w("app_home_name");
            match bookmarks_logic::plenty_backup::lan::send(&host, &package, &app, bytes) {
                Ok((offer, sender)) => {
                    crate::screens::show_qr(
                        win,
                        &w("plenty_move_nearby"),
                        &offer.link(),
                        &fill("plenty_move_nearby_hint", &[&app]),
                    );
                    std::thread::spawn(move || {
                        let sent = sender.join().unwrap_or(false);
                        later(move |win, _st, _phone| {
                            if win.get_dialog() == 12
                                && win.get_qr_title().as_str() == w("plenty_move_nearby")
                            {
                                win.set_dialog(0);
                            }
                            if sent {
                                say(win, &w("plenty_move_nearby_done"), false);
                            }
                        });
                    });
                }
                Err(_) => say(win, &w("plenty_move_no_wifi"), false),
            }
        }
        Move::FromFile => {
            let _ = data_action(win, st, phone, "choose_import");
        }
        Move::Scan => phone.scan_code(
            &w("plenty_move_scan"),
            Box::new(|code| {
                let Some(code) = code else { return };
                later(move |win, _st, _phone| {
                    let Some(offer) =
                        bookmarks_logic::plenty_backup::lan::Offer::parse(code.trim())
                    else {
                        say(win, &w("bm_move_failed"), false);
                        return;
                    };
                    say(win, &w("bm_move_receiving"), false);
                    std::thread::spawn(move || {
                        let mut got = Vec::new();
                        let ok =
                            bookmarks_logic::plenty_backup::lan::receive(&offer, &mut got).is_ok();
                        later(move |win, st, phone| {
                            if ok && !got.is_empty() {
                                bring_in_file(win, st, phone, &got, None);
                            } else {
                                say(win, &w("bm_move_failed"), false);
                            }
                        });
                    });
                });
            }),
        ),
        Move::WhatsStored => {
            let (links, folders, copies, bytes) = data::stored(&st.k);
            let own = vec![
                fill("bm_stored_links", &[&links.to_string()]),
                fill("bm_stored_folders", &[&folders.to_string()]),
                fill(
                    "bm_stored_copies",
                    &[
                        &copies.to_string(),
                        &format!("{:.1}", bytes as f64 / 1_048_576.0),
                    ],
                ),
            ];
            let dir = phone.data_dir();
            let (title, text) = plenty_ui::transfer::whats_stored(dir.as_deref(), &own);
            crate::ask(win, st, "stored", &title, &text, &w("ok"), "", false);
        }
    }
}

thread_local! {
    /// A locked file waiting for its password.
    static WAITING: std::cell::RefCell<Option<Vec<u8>>> = const { std::cell::RefCell::new(None) };
}

/// A file picked to bring in: any of the formats (a locked one asks for its password).
pub fn bring_in_file(
    win: &BookmarksWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    bytes: &[u8],
    password: Option<&str>,
) {
    if bookmarks::bookfile::is_locked(bytes) && password.is_none() {
        WAITING.with(|w| *w.borrow_mut() = Some(bytes.to_vec()));
        st.typing = "file_password".into();
        win.set_pw_title(w("bm_file_password_title").into());
        win.set_pw_line(w("bm_file_password").into());
        win.set_pw_first(SharedString::new());
        win.set_pw_two(false);
        win.set_pw_problem(SharedString::new());
        win.set_dialog(15);
        return;
    }
    match data::open_file(bytes, password) {
        Ok(Opened::Book(b)) => {
            let n = data::bring_back(&mut st.k, phone, &b, true);
            say(win, &fill("bm_restored", &[&n.to_string()]), false);
        }
        Ok(Opened::Links(f)) => {
            let plan = data::bring_in(&mut st.k, phone, &prefix(phone), &f, None);
            say(win, &plan.words(), false);
            crate::screens::fetch_details(
                phone,
                &plan
                    .links
                    .iter()
                    .take(50)
                    .map(|l| l.id.clone())
                    .collect::<Vec<_>>(),
                true,
                true,
            );
        }
        Err(e) => say(win, &e, false),
    }
    refresh(win, st, phone);
}

/// The waiting locked file's password.
pub fn file_password(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, password: &str) {
    let Some(bytes) = WAITING.with(|w| w.borrow_mut().take()) else {
        return;
    };
    if data::open_file(&bytes, Some(password)).is_err() {
        WAITING.with(|w| *w.borrow_mut() = Some(bytes));
        win.set_pw_problem(w("bm_password_wrong").into());
        return;
    }
    win.set_dialog(0);
    bring_in_file(win, st, phone, &bytes, Some(password));
}

// ---------------------------------------------------------------- Sync with another device (as Little Joey's)

/// Pairing: stops the code being shown, and the person's answer to "Check the code".
#[derive(Default)]
pub struct Pairing {
    stop: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    answer: Option<std::sync::mpsc::Sender<bool>>,
    running: bool,
}

thread_local! {
    static PAIRING: std::cell::RefCell<Pairing> = std::cell::RefCell::new(Pairing::default());
}

fn pairing<R>(f: impl FnOnce(&mut Pairing) -> R) -> R {
    PAIRING.with(|p| f(&mut p.borrow_mut()))
}

/// Other ways to sync's pages (Plenty Core's), or None.
pub fn other_sync_page(phone: &dyn AppPhone, id: &str) -> Option<Page> {
    use plenty_ui::settings;
    if ![ids::OTHER_SYNC, settings::PHONE, "pair"].contains(&id) {
        return None;
    }
    let mut o = phone.other_sync_status()?;
    o.running = o.running || pairing(|p| p.running);
    Some(match id {
        ids::OTHER_SYNC => settings::other_sync(&o),
        settings::PHONE => settings::phone_sync(&o),
        _ => settings::pair_page(&w("app_name")),
    })
}

fn other_sync_action(
    win: &BookmarksWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: &str,
    row: usize,
) -> bool {
    match id {
        "phone_sync_now" => sync_now(win, st, phone),
        "pair" => {
            st.nav.open("pair");
            show_settings(win, st, phone);
        }
        "pair_show" => pair(phone, None),
        "pair_scan" => {
            phone.scan_code(
                &w("plenty_sync_scan_prompt"),
                Box::new(move |code| {
                    let Some(code) = code else { return };
                    later(move |win, _st, phone| {
                        say(win, &w("plenty_sync_connecting"), false);
                        pair(phone, Some(code));
                    });
                }),
            );
        }
        "unpair" => {
            phone.unpair(row);
            show_settings(win, st, phone);
        }
        _ => return false,
    }
    true
}

fn sync_now(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if pairing(|p| p.running) {
        return;
    }
    pairing(|p| p.running = true);
    say(win, &w("plenty_sync_syncing"), false);
    show_settings(win, st, phone);
    phone.other_sync(
        true,
        Box::new(move |problem| {
            later(move |win, st, phone| {
                pairing(|p| p.running = false);
                say(
                    win,
                    &problem.unwrap_or_else(|| w("plenty_sync_done")),
                    false,
                );
                if win.get_screen() == 1 {
                    show_settings(win, st, phone);
                }
                refresh(win, st, phone);
            });
        }),
    );
}

fn pair(phone: &dyn AppPhone, scanned: Option<String>) {
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    if scanned.is_none() {
        if let Some(old) = pairing(|p| p.stop.replace(stop.clone())) {
            old.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }
    let check: Box<dyn Fn(String, String) -> bool + Send + Sync> = Box::new(|name, code| {
        let (tx, rx) = std::sync::mpsc::channel::<bool>();
        later(move |win, st, _phone| {
            pairing(|p| p.answer = Some(tx));
            win.set_dialog(0);
            let (title, body, yes, no) = plenty_ui::settings::pair_check(&name, &code);
            ask(win, st, "pair", &title, &body, &yes, &no, false);
        });
        rx.recv_timeout(std::time::Duration::from_secs(180))
            .unwrap_or(false)
    });
    phone.pair(
        scanned,
        Box::new(|link| {
            later(move |win, _st, _phone| {
                crate::screens::show_qr(
                    win,
                    &w("plenty_sync_pair_title"),
                    &link,
                    &fill("plenty_sync_qr_hint", &[&w("app_name")]),
                );
            });
        }),
        check,
        stop,
        Box::new(|r| {
            later(move |win, st, phone| {
                pairing(|p| {
                    p.stop = None;
                    p.answer = None;
                });
                if win.get_dialog() == 12 {
                    win.set_dialog(0);
                }
                match r {
                    Ok(name) => {
                        if st.nav.stack.last().map(String::as_str) == Some("pair") {
                            st.nav.stack.pop();
                        }
                        say(win, &fill("plenty_sync_paired_with", &[&name]), false);
                        show_settings(win, st, phone);
                        sync_now(win, st, phone);
                    }
                    Err(problem) if problem.is_empty() => {}
                    Err(problem) => say(win, &problem, false),
                }
            });
        }),
    );
}

/// The code was closed: nobody can use it any more.
pub fn code_closed() {
    if let Some(stop) = pairing(|p| p.stop.take()) {
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// The answer to "Check the code".
pub fn pair_answered(yes: bool) {
    if let Some(tx) = pairing(|p| p.answer.take()) {
        let _ = tx.send(yes);
    }
}
