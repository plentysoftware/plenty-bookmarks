//! What each screen shows and what its taps do: the three tabs, a link, the reader, a folder (and a smart folder),
//! search, Clean up and the app's other pages, selecting, menus and questions, sharing a folder and its public link.

use std::cell::RefCell;
use std::collections::HashMap;

use bookmarks::lists::{self, LinksChip, ReadingChip, Sharing};
use bookmarks::model::{All, Copies, Record, UNSORTED};
use bookmarks::save::{Input, Source};
use bookmarks_logic::act::{self, Saved};
use bookmarks_logic::phone::tz;
use bookmarks_logic::{fill, w};
use slint::{Color, ComponentHandle, Model, SharedString};

use crate::{
    ask, choose, icon, menu, model, open, prefix, refresh, say, say_with, show_place, strings,
    type_words, AppPhone, BookmarksWindow, CardGroup, FolderCard, LinkGroup, LinkRow, MdBlock,
    PageItem, Pinned, Place, TagRow, Ui, Undo,
};

thread_local! {
    /// Site icons and pictures read once.
    static PICTURES: RefCell<HashMap<String, slint::Image>> = RefCell::new(HashMap::new());
}

fn colour(c: u32) -> Color {
    Color::from_rgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

/// A kept picture (a site icon, a preview) as an image, read once.
fn picture(st: &Ui, hash: &str) -> Option<slint::Image> {
    if let Some(i) = PICTURES.with(|p| p.borrow().get(hash).cloned()) {
        return Some(i);
    }
    let bytes = st.k.file_bytes(hash)?;
    let p = plenty_ui::picture::decode(
        &bytes,
        &plenty_ui::picture::Read {
            max_side: 512,
            upright: true,
        },
    )
    .ok()?;
    let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
        &p.to_rgba(),
        p.width,
        p.height,
    );
    let img = slint::Image::from_rgba8(buf);
    PICTURES.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 400 {
            c.clear();
        }
        c.insert(hash.to_string(), img.clone());
    });
    Some(img)
}

fn link_row(st: &Ui, r: &lists::Row) -> LinkRow {
    let img = r.icon.as_deref().and_then(|h| picture(st, h));
    LinkRow {
        id: r.id.clone().into(),
        title: r.title.clone().into(),
        line: r.line.clone().into(),
        letter: r.letter.clone().into(),
        colour: colour(r.colour),
        has_icon: img.is_some(),
        icon: img.unwrap_or_default(),
        shared: r.shared,
        reading: r.reading,
        broken: r.broken,
        downloaded: false,
        waiting: SharedString::new(),
        progress: r.progress as i32,
        selected: st.selected.contains(&r.id),
    }
}

fn people(phone: &dyn AppPhone) -> Vec<(String, String)> {
    phone.client().map(|c| c.people()).unwrap_or_default()
}

fn with_ctx<T>(st: &mut Ui, phone: &dyn AppPhone, f: impl FnOnce(&lists::Ctx<'_>, &Ui) -> T) -> T {
    let me = st.me(phone);
    let all = st.k.all();
    let shared = st.shared_folders();
    let hidden = st.hidden(phone, false);
    let ppl = people(phone);
    let names = |id: &str| ppl.iter().find(|(p, _)| p == id).map(|(_, n)| n.clone());
    let zone = tz(phone);
    let c = lists::Ctx {
        all: &all,
        me: &me,
        shared: &shared,
        hidden: &hidden,
        name_of: &names,
        now: phone.now(),
        tz: &zone,
    };
    f(&c, st)
}

/// How a folder is shared, as its line says.
fn sharing_of(st: &Ui, phone: &dyn AppPhone, id: &str) -> Sharing {
    let (owner, share) = st.k.share_of(id);
    let me = st.k.me();
    if !owner.is_empty() && owner != me && owner != "household" {
        let name = people(phone)
            .into_iter()
            .find(|(p, _)| *p == owner)
            .map(|(_, n)| n)
            .unwrap_or_default();
        let view = !plenty_ui::share::can_edit(Some(&share), Some(&owner), Some(&me));
        return Sharing::From(name, view);
    }
    let s = plenty_model::share::Share::parse(Some(&share));
    match s.kind {
        plenty_model::share::Kind::Household => Sharing::Household,
        plenty_model::share::Kind::People if !s.people.is_empty() => {
            Sharing::People(s.people.len())
        }
        _ => Sharing::Private,
    }
}

/// Every word that doesn't change.
pub fn words(win: &BookmarksWindow) {
    let fo = plenty_ui::first_open::one_screen_join(&w("app_name"), &w("bm_promise"));
    win.set_fo_title(fo.title.into());
    win.set_fo_body(fo.body.into());
    win.set_fo_main(w("bm_start_fresh").into());
    win.set_fo_second(w("bm_bring_in_backup").into());
    win.set_fo_third(w("bm_join_connect").into());
    win.set_fo_link(w("bm_privacy_link").into());
    win.set_links_title(w("bm_tab_links").into());
    win.set_links_hint(w("bm_search_links").into());
    win.set_links_chips(strings(vec![
        w("bm_all"),
        w("bm_favourites"),
        w("bm_broken_chip"),
        w("bm_unsorted"),
    ]));
    win.set_folders_title(w("bm_tab_folders").into());
    win.set_folders_hint(w("bm_search_folders").into());
    win.set_folders_chips(strings(vec![
        w("bm_all"),
        w("bm_mine"),
        w("bm_shared_with_me"),
        w("bm_tags"),
    ]));
    win.set_reading_title(w("bm_tab_reading").into());
    win.set_reading_hint(w("bm_search_reading").into());
    win.set_w_save(w("bm_save").into());
    win.set_w_add(w("bm_add").into());
    win.set_w_more(w("bm_more").into());
    win.set_w_sort(w("bm_sort").into());
    win.set_w_filter(w("bm_filter").into());
    win.set_w_share(w("bm_share").into());
    win.set_w_open_browser(w("bm_open_in_browser").into());
    win.set_w_favourite(w("bm_favourite").into());
    win.set_w_search(w("bm_search").into());
    win.set_w_reading_word(w("bm_on_reading_list").into());
    win.set_w_shared_word(w("bm_shared").into());
    win.set_w_downloaded_word(w("bm_downloaded").into());
    win.set_w_selected_word(w("bm_selected").into());
    win.set_w_text_theme(w("plenty_core_text_and_theme").into());
    win.set_w_done(w("bm_done").into());
    win.set_w_move(w("bm_move").into());
    win.set_w_tag(w("bm_tag").into());
    win.set_w_to_reading(w("bm_add_to_reading").into());
    win.set_w_delete(w("bm_delete").into());
    win.set_w_earlier(w("bm_time_earlier").into());
    win.set_w_later(w("bm_time_later").into());
    win.set_w_close(w("bm_close").into());
    win.set_w_cancel(w("bm_cancel").into());
    win.set_w_use(w("bm_use").into());
    win.set_w_password(w("plenty_protect_password").into());
    win.set_w_password_again(w("plenty_protect_again").into());
    win.set_w_settings(w("bm_settings").into());
    win.set_ln_open(w("bm_open").into());
    win.set_ln_read_copy(w("bm_read_copy").into());
    win.set_ln_tags_label(w("bm_tags").into());
    win.set_ln_add_tags(w("plenty_core_add_tags").into());
    win.set_ln_note_label(w("bm_note").into());
    win.set_ln_reading_label(w("bm_on_reading_list").into());
    win.set_ln_folder_label(w("bm_folder").into());
    win.set_ln_copy_label(w("bm_page_copy").into());
    win.set_ln_check_label(w("bm_link_check").into());
    win.set_ln_address_label(w("bm_address").into());
    win.set_rd_size_label(w("plenty_core_text_size").into());
    win.set_rd_spacing_label(w("plenty_core_line_spacing").into());
    win.set_rd_theme_label(w("plenty_core_theme").into());
    win.set_rd_font_label(w("plenty_core_font").into());
    win.set_rd_themes(strings(vec![
        w("plenty_core_light"),
        w("plenty_core_dark"),
        w("plenty_core_true_black"),
    ]));
    win.set_rd_fonts(strings(vec![w("plenty_core_sans"), w("plenty_core_serif")]));
    win.set_rd_main(w("plenty_core_mark_as_read").into());
    win.set_tp_title(w("bm_tags").into());
    win.set_tp_hint(w("plenty_core_search_tags").into());
    win.set_sr_chips(strings(vec![
        w("bm_all"),
        w("bm_links"),
        w("bm_folders"),
        w("bm_tags"),
        w("bm_page_copies"),
    ]));
    win.set_nudge_keep(w("bm_keep_them").into());
    win.set_nudge_review(w("bm_review").into());
    win.set_bin_explain(plenty_ui::bin::words().explain.into());
    win.set_bin_nothing(w("plenty_bin_nothing").into());
    win.set_bin_empty_label(w("plenty_bin_empty").into());
    win.set_bin_restore(w("plenty_bin_restore").into());
    win.set_sh_info(w("bm_share_info").into());
    win.set_sh_off(w("bm_chip_none").into());
    win.set_sh_view(w("bm_chip_view").into());
    win.set_sh_edit(w("bm_chip_edit").into());
}

/// The three tabs.
pub fn show_tabs(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let sort = st.sort.clone();
    let links_chip = match win.get_links_chip() {
        1 => LinksChip::Favourites,
        2 => LinksChip::Broken,
        3 => LinksChip::Unsorted,
        _ => LinksChip::All,
    };
    let (groups, pinned, broken) = with_ctx(st, phone, |c, st| {
        let groups: Vec<LinkGroup> = lists::links_tab(c, links_chip, &sort)
            .into_iter()
            .map(|g| LinkGroup {
                title: g.title.into(),
                rows: model(g.rows.iter().map(|r| link_row(st, r)).collect()),
            })
            .collect();
        let pinned: Vec<Pinned> = lists::pinned(c)
            .into_iter()
            .map(|(id, t)| Pinned {
                id: id.into(),
                title: t.into(),
            })
            .collect();
        (groups, pinned, lists::broken_count(c))
    });
    let mut chips = vec![w("bm_all"), w("bm_favourites")];
    if broken > 0 {
        chips.push(fill("bm_broken_n", &[&broken.to_string()]));
    }
    chips.push(w("bm_unsorted"));
    if broken == 0 && win.get_links_chip() == 3 {
        win.set_links_chip(2);
    }
    win.set_links_chips(strings(chips));
    win.set_groups(model(groups));
    win.set_pinned(model(pinned));
    // Folders
    let chip = win.get_folders_chip();
    let groups = with_ctx(st, phone, |c, st| {
        if chip == 3 {
            let by_count = st.k.settings.text("tags.sort") == "count";
            let visible: Vec<&bookmarks::model::Link> = c
                .all
                .links
                .iter()
                .filter(|l| !c.hidden.contains(&l.folder))
                .collect();
            let tags = bookmarks::tags::counts(visible, by_count);
            return vec![CardGroup {
                title: SharedString::new(),
                cards: model(
                    tags.into_iter()
                        .map(|(t, n)| FolderCard {
                            id: t.clone().into(),
                            name: t.into(),
                            line: SharedString::new(),
                            count: n.to_string().into(),
                            icon: icon("tag"),
                            colour: Color::default(),
                            has_colour: false,
                            kind: 2,
                        })
                        .collect(),
                ),
            }];
        }
        let sharing = |id: &str| sharing_of(st, phone, id);
        let hide = st.k.settings.on("lock.hideFolders");
        let (u, mine, smart, theirs) = lists::folders_tab(c, &sharing, hide);
        let card = |x: &lists::Card, kind: i32| FolderCard {
            id: x.id.clone().into(),
            name: x.name.clone().into(),
            line: x.line.clone().into(),
            count: x.count.to_string().into(),
            icon: icon(&x.icon),
            colour: x
                .colour
                .as_deref()
                .and_then(plenty_ui::folders::parse_hex)
                .map(colour)
                .unwrap_or_default(),
            has_colour: x.colour.is_some(),
            kind,
        };
        let mut out = Vec::new();
        if chip == 0 || chip == 1 {
            out.push(CardGroup {
                title: SharedString::new(),
                cards: model(vec![card(&u, 3)]),
            });
            if !mine.is_empty() {
                out.push(CardGroup {
                    title: w("bm_your_folders").into(),
                    cards: model(mine.iter().map(|x| card(x, 0)).collect()),
                });
            }
            if !smart.is_empty() {
                out.push(CardGroup {
                    title: w("bm_smart_folders").into(),
                    cards: model(smart.iter().map(|x| card(x, 1)).collect()),
                });
            }
        }
        if (chip == 0 || chip == 2) && !theirs.is_empty() {
            out.push(CardGroup {
                title: w("bm_shared_with_me").into(),
                cards: model(theirs.iter().map(|x| card(x, 0)).collect()),
            });
        }
        out
    });
    win.set_card_groups(model(groups));
    // Reading list
    let rchip = match win.get_reading_chip() {
        1 => ReadingChip::Read,
        2 => ReadingChip::Downloaded,
        _ => ReadingChip::Unread,
    };
    let wifi = phone.on_wifi();
    let (rows, unread) = with_ctx(st, phone, |c, st| {
        let here = |id: &str| {
            c.all
                .link(id)
                .and_then(|l| l.copy.as_ref())
                .is_some_and(|p| st.k.has_file(&p.hash))
        };
        let rows: Vec<LinkRow> =
            lists::reading_tab(c, rchip, &here, &st.k.settings.text("reading.sort"))
                .iter()
                .map(|r| {
                    let mut x = link_row(st, r);
                    x.downloaded = here(&r.id);
                    if !x.downloaded && !wifi && st.k.settings.text("reading.download") == "wifi" {
                        x.waiting = w("bm_waiting_wifi").into();
                    }
                    x
                })
                .collect();
        (rows, lists::unread_count(c))
    });
    win.set_reading_chips(strings(vec![
        fill("bm_unread_n", &[&unread.to_string()]),
        w("bm_read"),
        w("bm_downloaded_chip"),
    ]));
    win.set_reading_rows(model(rows));
    let s = &st.k.settings;
    win.set_reminder_card(
        bookmarks::reading::reminder_words(
            &s.text("reading.reminders"),
            &s.text("reading.reminderAt"),
            unread,
        )
        .unwrap_or_default()
        .into(),
    );
    let me = st.k.me();
    let nudge = bookmarks::reading::still_want(&st.k.all(), &me, &st.k.settings, phone.now());
    if nudge.is_empty() {
        win.set_nudge_title(SharedString::new());
    } else {
        win.set_nudge_title(
            fill(
                "bm_nudge_title",
                &[
                    &nudge.len().to_string(),
                    &st.k.settings.nudge_days().to_string(),
                ],
            )
            .into(),
        );
        win.set_nudge_line(w("bm_nudge_line").into());
    }
    win.set_empty_line(
        w(match win.get_tab() {
            1 => "bm_empty_folders",
            2 => "bm_empty_reading",
            _ => "bm_empty_links",
        })
        .into(),
    );
}

/// Opens a link the way Settings › Saving links › Open links in says.
pub fn open_link(st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let Some(l) = st.k.all().link(id).cloned() else {
        return;
    };
    act::opened(&st.k, phone, id);
    match st.k.settings.text("open.with").as_str() {
        "copy" if l.copy.as_ref().is_some_and(|c| st.k.has_file(&c.hash)) => {
            if let Some(win) = crate::window() {
                read_copy(&win, st, phone, id);
            }
        }
        "ask" => {
            if let Some(win) = crate::window() {
                st.selected = vec![id.to_string()];
                menu(
                    &win,
                    st,
                    vec![
                        ("open_browser", w("bm_open_in_browser"), false, false),
                        ("open_copy", w("bm_read_copy"), false, false),
                    ],
                    false,
                );
            }
        }
        _ => phone.open_link(&l.url),
    }
}

/// Opens a link in the browser, whatever the setting says.
pub fn open_in_browser(st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    if let Some(l) = st.k.all().link(id) {
        act::opened(&st.k, phone, id);
        phone.open_link(&l.url);
    }
}

/// Shares a link's address (Android's share sheet).
pub fn share_link(st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    if let Some(l) = st.k.all().link(id) {
        phone.share_text(&l.title, &l.url);
    }
}

/// A link's own screen.
pub fn show_link(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let all = st.k.all();
    let Some(l) = all.link(id).cloned() else {
        crate::back(win, st, phone);
        return;
    };
    let me = st.me(phone);
    let m = all.mine_for(&me, id);
    let zone = tz(phone);
    let (letter, c) = lists::tile(&l.url);
    win.set_ln_id(id.into());
    win.set_ln_letter(letter.into());
    win.set_ln_colour(colour(c));
    let pic = l.image.as_deref().and_then(|h| picture(st, h));
    win.set_ln_has_picture(pic.is_some());
    win.set_ln_picture(pic.unwrap_or_default());
    win.set_ln_site(l.site.clone().unwrap_or_else(|| l.site_words()).into());
    win.set_ln_title(l.title.clone().into());
    win.set_ln_saved(
        fill(
            "bm_saved_on",
            &[
                &bookmarks::time::day_words(l.added, &zone),
                &all.folder_name(&l.folder),
            ],
        )
        .into(),
    );
    win.set_ln_favourite(m.favourite);
    let has_copy = l.copy.as_ref().is_some_and(|c| st.k.has_file(&c.hash));
    win.set_ln_has_copy(has_copy);
    let rows: Vec<TagRow> = plenty_ui::tags::pack(&l.tags, 372.0, 12.5, 54.0)
        .into_iter()
        .map(|(tags, first)| TagRow {
            tags: strings(tags),
            first: first as i32,
        })
        .collect();
    win.set_ln_tags(model(rows));
    win.set_ln_note(l.note.clone().unwrap_or_default().into());
    win.set_ln_reading(m.reading_list && !m.read);
    win.set_ln_folder(all.folder_name(&l.folder).into());
    win.set_ln_copy(
        match &l.copy {
            Some(c) => fill(
                "bm_copy_kept",
                &[
                    &bookmarks::time::day_words(c.at, &zone),
                    &size_words(c.size),
                ],
            ),
            None => w("bm_no_copy"),
        }
        .into(),
    );
    win.set_ln_check(bookmarks::checks::words(&l, &zone).into());
    win.set_ln_check_bad(l.is_broken());
    win.set_ln_check_ok(l.check.as_ref().is_some_and(|c| c.state == "working"));
    let mut buttons = Vec::new();
    if l.is_broken() {
        if has_copy {
            buttons.push(w("bm_open_page_copy"));
        }
        if l.check.as_ref().and_then(|c| c.wayback.as_ref()).is_some() {
            buttons.push(w("bm_open_wayback"));
        }
    }
    if l.moved_to().is_some() {
        buttons.push(w("bm_update_link"));
    }
    win.set_ln_check_buttons(strings(buttons));
    win.set_ln_address(l.url.clone().into());
}

fn size_words(bytes: i64) -> String {
    if bytes >= 1_048_576 {
        format!("{:.1} MB", bytes as f64 / 1_048_576.0)
    } else {
        format!("{} KB", (bytes / 1024).max(1))
    }
}

/// The Page copy row: Read it · Get a new copy · Remove the copy.
pub fn copy_row(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let _ = phone;
    let mut rows = Vec::new();
    if win.get_ln_has_copy() {
        rows.push(("copy_read", w("bm_read_it"), false, false));
    }
    rows.push(("copy_new", w("bm_new_copy"), false, false));
    if win.get_ln_has_copy() {
        rows.push(("copy_remove", w("bm_remove_copy"), false, true));
    }
    menu(win, st, rows, false);
}

/// The Link check row's buttons: (0) check now, then Open the page copy, Open the Wayback copy, Update the link.
pub fn check_button(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, i: i32) {
    let Some(Place::Link(id)) = st.places.last().cloned() else {
        return;
    };
    let Some(l) = st.k.all().link(&id).cloned() else {
        return;
    };
    let labels: Vec<String> = win
        .get_ln_check_buttons()
        .iter()
        .map(|s| s.to_string())
        .collect();
    let which = if i <= 0 {
        String::new()
    } else {
        labels.get((i - 1) as usize).cloned().unwrap_or_default()
    };
    if which == w("bm_open_page_copy") {
        read_copy(win, st, phone, &id);
    } else if which == w("bm_open_wayback") {
        if let Some(u) = l.check.as_ref().and_then(|c| c.wayback.clone()) {
            phone.open_link(&u);
        }
    } else if which == w("bm_update_link") {
        let mut l2 = l.clone();
        if let Some(to) = l.moved_to() {
            bookmarks::checks::update_address(&mut l2, to);
            let _ = act::change(&st.k, phone, &l2);
            say(win, &w("bm_link_updated"), false);
            show_link(win, st, phone, &id);
        }
    } else {
        // check it now, away from the screen
        let Some(net) = phone.net() else { return };
        say(win, &w("bm_checking"), false);
        let url = l.url.clone();
        std::thread::spawn(move || {
            let o = bookmarks_logic::net::check(net.as_ref(), &url);
            crate::later(move |win, st, phone| {
                if let Some(Record::Link(now)) = st.k.record(&id) {
                    let (after, _) =
                        bookmarks::checks::apply(&now, &o, &st.k.settings, phone.now());
                    let _ = act::change(&st.k, phone, &after);
                }
                show_link(win, st, phone, &id);
            });
        });
    }
}

/// Opens a link's page copy: the reader for a readable copy, the phone's PDF viewer for a PDF.
pub fn read_copy(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let Some(l) = st.k.all().link(id).cloned() else {
        return;
    };
    let Some(c) = l.copy.clone() else {
        return;
    };
    if c.kind == "pdf" {
        if let Some(b) = st.k.file_bytes(&c.hash) {
            phone.open_file(
                &format!("{}.pdf", l.title.chars().take(60).collect::<String>()),
                "application/pdf",
                &b,
            );
        }
        return;
    }
    act::opened(&st.k, phone, id);
    open(win, st, phone, Place::Reader(id.to_string()));
}

/// The reader.
pub fn show_reader(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let Some(l) = st.k.all().link(id).cloned() else {
        crate::back(win, st, phone);
        return;
    };
    let html = l
        .copy
        .as_ref()
        .and_then(|c| st.k.copy_html(&c.hash))
        .unwrap_or_default();
    // the copy starts with its title as <h1>; the reader shows the title itself
    let body = match html.find("</h1>") {
        Some(i) if html.starts_with("<h1>") => html.get(i + 5..).unwrap_or("").to_string(),
        _ => html.clone(),
    };
    let md = plenty_links::readable::markdown(&body);
    let blocks: Vec<MdBlock> = plenty_ui::markdown::blocks(&md)
        .iter()
        .map(|b| md_block(st, b))
        .collect();
    let zone = tz(phone);
    let minutes = l
        .copy
        .as_ref()
        .and_then(|c| c.words)
        .map(|n| plenty_links::readable::reading_minutes(n.max(0) as usize))
        .unwrap_or(0);
    let kept = l
        .copy
        .as_ref()
        .map(|c| bookmarks::time::day_words(c.at, &zone))
        .unwrap_or_default();
    win.set_rd_meta(
        plenty_ui::reader::meta_line(
            &l.site.clone().unwrap_or_else(|| l.site_words()),
            minutes,
            &kept,
        )
        .into(),
    );
    win.set_rd_title(l.title.clone().into());
    win.set_rd_blocks(model(blocks));
    apply_reader_look(win, st, phone);
    let me = st.me(phone);
    let m = st.k.all().mine_for(&me, id);
    win.set_rd_start(m.progress as i32);
    win.set_rd_go(win.get_rd_go() + 1);
    st.read_kept = phone.now();
}

fn md_block(st: &Ui, b: &plenty_ui::markdown::Block) -> MdBlock {
    use plenty_ui::markdown::{unmark, Block, Marker};
    let styled = |s: &str| slint::StyledText::from_markdown(s).unwrap_or_default();
    let mut m = MdBlock::default();
    match b {
        Block::Heading { level, inline } => {
            m.kind = 0;
            m.level = i32::from(*level);
            m.text = styled(&format!("**{}**", inline.trim()));
            m.plain = unmark(inline).into();
        }
        Block::Paragraph { inline } => {
            m.kind = 1;
            m.text = styled(inline);
            m.plain = unmark(inline).into();
        }
        Block::Item {
            depth,
            marker,
            inline,
        } => {
            m.kind = 2;
            m.depth = i32::from(*depth);
            m.marker = match marker {
                Marker::Bullet => "•".into(),
                Marker::Number(n) => format!("{n}.").into(),
                Marker::Check(_) => "•".into(),
            };
            m.text = styled(inline);
            m.plain = unmark(inline).into();
        }
        Block::Quote { inline } => {
            m.kind = 3;
            m.text = styled(inline);
            m.plain = unmark(inline).into();
        }
        Block::Code { text } => {
            m.kind = 4;
            m.plain = text.as_str().into();
        }
        Block::Rule => m.kind = 5,
        Block::Row { head, cells } => {
            m.kind = 6;
            m.head = *head;
            m.cells = model(
                cells
                    .iter()
                    .map(|c| {
                        if *head {
                            styled(&format!("**{c}**"))
                        } else {
                            styled(c)
                        }
                    })
                    .collect(),
            );
        }
        Block::Picture { alt, src, .. } => {
            m.kind = 7;
            m.alt = alt.as_str().into();
            if let Some(h) = src.strip_prefix("plenty-file:") {
                if let Some(img) = picture(st, h) {
                    m.picture = img;
                    m.has_picture = true;
                }
            }
        }
    }
    m
}

fn apply_reader_look(win: &BookmarksWindow, st: &Ui, phone: &dyn AppPhone) {
    let s = &st.k.settings;
    let theme = plenty_ui::reader::ReadTheme::from_key(&s.text("reader.theme"));
    let t = plenty_ui::theme::Theme::from(&st.shared.choices, phone.phone_dark());
    let app_light = !t.dark;
    let page = t.page;
    let look = plenty_ui::reader::look(
        s.num("reader.size").max(1),
        s.num("reader.spacing").max(1),
        theme,
        s.text("reader.font") == "serif",
        app_light,
        page,
    );
    win.set_rd_scale(look.scale);
    win.set_rd_gap(look.gap);
    win.set_rd_page(colour(look.page));
    win.set_rd_words(colour(look.text));
    win.set_rd_quiet(colour(look.quiet));
    win.set_rd_serif(look.serif);
    win.set_rd_size(s.num("reader.size").clamp(1, 5) as f32);
    win.set_rd_spacing(s.num("reader.spacing").clamp(1, 5) as f32);
    win.set_rd_theme(match theme {
        plenty_ui::reader::ReadTheme::Light => 0,
        plenty_ui::reader::ReadTheme::Dark => 1,
        plenty_ui::reader::ReadTheme::Black => 2,
        // as the app: the chip says what the page actually looks like
        plenty_ui::reader::ReadTheme::App => {
            if app_light {
                0
            } else {
                1
            }
        }
    });
    win.set_rd_font(if look.serif { 1 } else { 0 });
}

/// Text and theme changed.
pub fn reader_look(
    win: &BookmarksWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    size: f32,
    spacing: f32,
    theme: i32,
    font: i32,
) {
    let s = &mut st.k.settings;
    s.set("reader.size", serde_json::json!(size.round() as i64));
    s.set("reader.spacing", serde_json::json!(spacing.round() as i64));
    s.set(
        "reader.theme",
        serde_json::json!(["light", "dark", "black"]
            .get(theme.max(0) as usize)
            .copied()
            .unwrap_or("app")),
    );
    s.set(
        "reader.font",
        serde_json::json!(if font == 1 { "serif" } else { "sans" }),
    );
    let _ = st.k.save();
    apply_reader_look(win, st, phone);
}

/// Where you're up to as the page scrolls: kept every 10 seconds (and on leaving).
pub fn reading_at(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str, at: i64) {
    win.set_rd_start(at as i32);
    if phone.now() - st.read_kept >= bookmarks::reading::KEEP_EVERY_MS
        || at >= bookmarks::reading::END
    {
        keep_progress(win, st, phone, id, false);
    }
}

/// Keeps where you're up to now.
pub fn keep_progress(
    win: &BookmarksWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: &str,
    leaving: bool,
) {
    let at = i64::from(win.get_rd_start());
    st.read_kept = phone.now();
    if act::progress(&st.k, phone, id, at) && !leaving {
        say(win, &w("bm_marked_read"), false);
    }
}

/// A folder's own screen.
pub fn show_folder(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let all = st.k.all();
    if all.folder(id).is_none() {
        crate::back(win, st, phone);
        return;
    }
    let sharing = sharing_of(st, phone, id);
    let tag = win.get_fd_tag();
    let (line, inside, rows, tags) = with_ctx(st, phone, |c, _| {
        lists::folder_screen(c, id, &sharing, "manual")
    });
    let chosen_tag = (tag >= 0)
        .then(|| tags.get(tag as usize).cloned())
        .flatten();
    let rows: Vec<LinkRow> = rows
        .iter()
        .filter(|r| {
            chosen_tag.as_ref().is_none_or(|t| {
                all.link(&r.id)
                    .is_some_and(|l| l.tags.iter().any(|x| x.eq_ignore_ascii_case(t)))
            })
        })
        .map(|r| link_row(st, r))
        .collect();
    win.set_fd_title(all.folder_name(id).into());
    win.set_fd_line(line.into());
    let shared = !matches!(sharing, Sharing::Private);
    win.set_fd_shared(shared);
    win.set_fd_can_share(
        bookmarks::folders::can_share(&all, id) && !matches!(sharing, Sharing::From(..)),
    );
    win.set_fd_share_title(
        match &sharing {
            Sharing::Household => w("bm_household_edit"),
            Sharing::People(n) => fill("bm_n_people", &[&n.to_string()]),
            Sharing::From(n, _) => n.clone(),
            Sharing::Private => String::new(),
        }
        .into(),
    );
    win.set_fd_share_line(w("bm_who_can").into());
    win.set_fd_public_title(w("bm_public_link").into());
    win.set_fd_public_line(w("bm_public_line").into());
    win.set_fd_public(
        all.folder(id)
            .and_then(|f| f.public.as_ref())
            .is_some_and(|p| p.on),
    );
    win.set_fd_tags(strings(tags));
    win.set_fd_inside(model(
        inside
            .iter()
            .map(|x| FolderCard {
                id: x.id.clone().into(),
                name: x.name.clone().into(),
                line: x.line.clone().into(),
                count: x.count.to_string().into(),
                icon: icon(&x.icon),
                colour: x
                    .colour
                    .as_deref()
                    .and_then(plenty_ui::folders::parse_hex)
                    .map(colour)
                    .unwrap_or_default(),
                has_colour: x.colour.is_some(),
                kind: 0,
            })
            .collect(),
    ));
    win.set_fd_rows(model(rows));
    win.set_empty_line(w("bm_empty_folder").into());
}

/// A smart folder: its search's links, on the folder screen.
pub fn show_smart(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let all = st.k.all();
    let Some(s) = all.smart.iter().find(|x| x.id == id).cloned() else {
        crate::back(win, st, phone);
        return;
    };
    let rows: Vec<LinkRow> = with_ctx(st, phone, |c, st| {
        let copy = |_: &str| None;
        let seen = bookmarks::search::Seen {
            all: c.all,
            me: c.me,
            copy_text: &copy,
            shared: c.shared,
            hidden: c.hidden,
            tz: c.tz,
        };
        bookmarks::search::filter(&s.search, &seen)
            .iter()
            .map(|l| link_row(st, &lists::row(c, l, false)))
            .collect()
    });
    win.set_fd_title(s.name.clone().into());
    win.set_fd_line(bookmarks::search::in_words(&s.search).into());
    win.set_fd_shared(false);
    win.set_fd_can_share(false);
    win.set_fd_tags(strings(Vec::new()));
    win.set_fd_inside(model(Vec::new()));
    win.set_fd_rows(model(rows));
    win.set_empty_line(w("bm_empty_smart").into());
}

/// Search (§5.11): tags, links tagged, other links, folders, found in page copies.
pub fn show_search(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let q = st.search.clone();
    let chip = win.get_sr_chip();
    let hidden = st.hidden(phone, true);
    let shared = st.shared_folders();
    let me = st.me(phone);
    let all = st.k.all();
    let zone = tz(phone);
    let copy = |id: &str| {
        let l = all.link(id)?;
        let c = l.copy.as_ref().filter(|c| c.kind == "text")?;
        st.k.copy_html(&c.hash).map(|h| plenty_web::plain(&h))
    };
    let seen = bookmarks::search::Seen {
        all: &all,
        me: &me,
        copy_text: &copy,
        shared: &shared,
        hidden: &hidden,
        tz: &zone,
    };
    let f = bookmarks::search::find(&q, &seen);
    let mut items: Vec<PageItem> = Vec::new();
    let item = |kind: i32, id: &str, title: &str, line: &str, value: &str| PageItem {
        kind,
        id: id.into(),
        title: title.into(),
        line: line.into(),
        value: value.into(),
        button: SharedString::new(),
    };
    let link_item = |id: &str, line: Option<String>| {
        let l = all.link(id)?;
        let (letter, _) = lists::tile(&l.url);
        let line = line.unwrap_or_else(|| {
            let mut parts = vec![
                l.site.clone().unwrap_or_else(|| l.site_words()),
                all.folder_name(&l.folder),
            ];
            if !l.tags.is_empty() {
                parts.push(l.tags.join(", "));
            }
            parts.join(" · ")
        });
        Some(item(6, &format!("link:{id}"), &l.title, &line, &letter))
    };
    let total = f.total();
    win.set_sr_chips(strings(vec![
        fill("bm_all_n", &[&total.to_string()]),
        w("bm_links"),
        w("bm_folders"),
        w("bm_tags"),
        w("bm_page_copies"),
    ]));
    if (chip == 0 || chip == 3) && !f.tags.is_empty() {
        items.push(item(0, "", &w("bm_tags"), "", ""));
        for (t, n) in &f.tags {
            items.push(item(1, &format!("tag:{t}"), t, "", &n.to_string()));
        }
    }
    if (chip == 0 || chip == 1) && !f.tagged.is_empty() {
        let names: Vec<String> = f.tags.iter().map(|(t, _)| t.clone()).collect();
        items.push(item(
            0,
            "",
            &fill("bm_links_tagged", &[&names.join(", ")]),
            "",
            "",
        ));
        items.extend(f.tagged.iter().filter_map(|id| link_item(id, None)));
    }
    if (chip == 0 || chip == 1) && !f.links.is_empty() {
        items.push(item(0, "", &w("bm_links"), "", ""));
        items.extend(f.links.iter().filter_map(|id| link_item(id, None)));
    }
    if (chip == 0 || chip == 2) && !f.folders.is_empty() {
        items.push(item(0, "", &w("bm_folders"), "", ""));
        for id in &f.folders {
            items.push(item(
                2,
                &format!("folder:{id}"),
                &all.folder_name(id),
                "",
                &bookmarks::folders::count_all(&all, id).to_string(),
            ));
        }
    }
    if (chip == 0 || chip == 4) && !f.in_copies.is_empty() {
        items.push(item(0, "", &w("bm_found_in_copies"), "", ""));
        for (id, (b, word, a)) in &f.in_copies {
            items.extend(link_item(id, Some(format!("{b}{word}{a}"))));
        }
    }
    if items.is_empty() && !q.trim().is_empty() {
        items.push(item(8, "", "", &w("bm_nothing_found"), ""));
    }
    win.set_sr_items(model(items));
}

/// A search result tapped.
pub fn search_tapped(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    if let Some(l) = id.strip_prefix("link:") {
        open(win, st, phone, Place::Link(l.to_string()));
    } else if let Some(t) = id.strip_prefix("tag:") {
        st.search = format!(
            "tag:{}",
            if t.contains(' ') {
                format!("\"{t}\"")
            } else {
                t.to_string()
            }
        );
        win.set_sr_text(st.search.clone().into());
        show_search(win, st, phone);
    } else if let Some(f) = id.strip_prefix("folder:") {
        open(win, st, phone, Place::Folder(f.to_string()));
    }
}

/// The tag picker's screen.
pub fn show_tag_picker(win: &BookmarksWindow, st: &mut Ui) {
    let all = st.k.all();
    let counts = bookmarks::tags::counts(&all.links, true);
    let typed = win.get_tp_text().to_string();
    let s = plenty_ui::tags::suggest(&counts, &typed, &st.tags, 12);
    let rows: Vec<TagRow> = plenty_ui::tags::pack(&st.tags, 372.0, 12.5, 70.0)
        .into_iter()
        .map(|(tags, first)| TagRow {
            tags: strings(tags),
            first: first as i32,
        })
        .collect();
    win.set_tp_chosen(model(rows));
    win.set_tp_suggestions(strings(s.tags));
    win.set_tp_add(s.add.unwrap_or_default().into());
}

/// A link row tapped: selecting, or its own screen.
pub fn row_tapped(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    if win.get_selecting() {
        toggle_selected(win, st, id);
        return;
    }
    // the reading list opens the reader when there's a copy, else the browser (§5.5)
    if win.get_screen() == 0 && win.get_tab() == 2 {
        let has =
            st.k.all()
                .link(id)
                .and_then(|l| l.copy.clone())
                .is_some_and(|c| st.k.has_file(&c.hash));
        if has {
            read_copy(win, st, phone, id);
        } else {
            open_in_browser(st, phone, id);
        }
        return;
    }
    // beside the list on a tablet or sideways; its own page upright on a phone
    if win.get_screen() == 0 && win.get_tab() == 0 && win.get_list_wide() {
        st.places.clear();
        st.beside = true;
    }
    open(win, st, phone, Place::Link(id.to_string()));
}

fn toggle_selected(win: &BookmarksWindow, st: &mut Ui, id: &str) {
    if let Some(i) = st.selected.iter().position(|s| s == id) {
        st.selected.remove(i);
    } else {
        st.selected.push(id.to_string());
    }
    if st.selected.is_empty() {
        win.set_selecting(false);
    }
    win.set_select_count(fill("bm_n_selected", &[&st.selected.len().to_string()]).into());
    with_state_refresh(win, st);
}

fn with_state_refresh(win: &BookmarksWindow, st: &mut Ui) {
    // the selected tick shows at once: draw the rows again from what's kept
    let _ = slint::invoke_from_event_loop({
        let weak = win.as_weak();
        move || {
            let Some(win) = weak.upgrade() else { return };
            crate::with_state(|st, phone| {
                let sel = win.get_selecting();
                crate::refresh(&win, st, phone);
                win.set_selecting(sel);
            });
        }
    });
    let _ = st;
}

/// A link row held: selecting starts.
pub fn row_held(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let _ = phone;
    if !win.get_selecting() {
        st.selected.clear();
        win.set_selecting(true);
    }
    toggle_selected(win, st, id);
}

/// The selecting bar's actions.
pub fn select_action(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str) {
    let _ = phone;
    match what {
        "move" => choose_folder(win, st, "move"),
        "tag" => {
            let ids = st.selected.clone();
            crate::forms::open_tags(
                win,
                st,
                phone,
                &format!("many:{}", ids.join(",")),
                Vec::new(),
            );
        }
        "delete" => delete_selected(win, st, phone),
        _ => menu(
            win,
            st,
            vec![
                ("sel_reading", w("bm_add_to_reading"), false, false),
                ("sel_share", w("bm_share"), false, false),
                ("sel_all", w("bm_select_all"), false, false),
                ("sel_delete", w("bm_delete"), false, true),
            ],
            false,
        ),
    }
}

fn delete_selected(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let ids = std::mem::take(&mut st.selected);
    let gone = act::delete(&st.k, phone, &ids);
    win.set_selecting(false);
    st.undo = Some(Undo::Deleted(gone.clone()));
    say(
        win,
        &fill("bm_moved_to_bin", &[&gone.len().to_string()]),
        true,
    );
    refresh(win, st, phone);
}

/// Chooses a folder (Move, or which folder to export as a web page): the answer comes to [`chose_own`].
pub fn choose_folder(win: &BookmarksWindow, st: &mut Ui, about: &str) {
    let all = st.k.all();
    let mut options = vec![all.folder_name(UNSORTED)];
    let mut ids = vec![UNSORTED.to_string()];
    add_tree(&all, None, 0, &mut options, &mut ids);
    st.typing = ids.join("\u{1f}");
    // the export's own words over its list; "Move to" only where something moves
    let title = if about == "page_folder" {
        w("bm_out_folder_page")
    } else {
        w("bm_move_to")
    };
    choose(win, st, about, &title, options, 0);
}

fn add_tree(
    all: &All,
    parent: Option<&str>,
    depth: usize,
    options: &mut Vec<String>,
    ids: &mut Vec<String>,
) {
    for f in bookmarks::folders::children(all, parent) {
        options.push(format!("{}{}", "  ".repeat(depth), f.name));
        ids.push(f.id.clone());
        if depth < bookmarks::folders::MAX_DEPTH {
            add_tree(all, Some(&f.id), depth + 1, options, ids);
        }
    }
}

/// A choice of the app's own (Move to, sort).
pub fn chose_own(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, i: usize) {
    let about = st.asking.clone();
    match about.as_str() {
        "move" | "move_folder" => {
            let ids: Vec<String> = st.typing.split('\u{1f}').map(str::to_string).collect();
            let Some(to) = ids.get(i).cloned() else {
                return;
            };
            if about == "move_folder" {
                let id = st.selected.first().cloned().unwrap_or_default();
                let target = (to != UNSORTED).then_some(to.as_str());
                if !act::move_folder(&st.k, phone, &id, target) {
                    say(win, &w("bm_cant_move_there"), false);
                }
            } else {
                let sel = std::mem::take(&mut st.selected);
                act::move_links(&mut st.k, phone, &sel, &to);
                let name = st.k.all().folder_name(&to);
                say(win, &fill("bm_moved_to", &[&name]), false);
            }
            win.set_selecting(false);
            refresh(win, st, phone);
        }
        "form_folder" => crate::forms::folder_chosen(win, st, i),
        "page_folder" => {
            let ids: Vec<String> = st.typing.split('\u{1f}').map(str::to_string).collect();
            if let Some(id) = ids.get(i) {
                let (name, bytes) = bookmarks_logic::data::folder_page(&st.k, id);
                let _ = phone.share_files(&[(name, "text/html".into(), bytes)]);
            }
        }
        "reminder_day" => {
            let now = st.k.settings.text("reading.reminderAt");
            let time = now.split(' ').nth(1).unwrap_or("08:00").to_string();
            st.k.settings.set(
                "reading.reminderAt",
                serde_json::json!(format!("{} {time}", i + 1)),
            );
            let _ = st.k.save();
            bookmarks_logic::jobs::reminders(&st.k, phone);
            crate::settings::show_settings(win, st, phone);
        }
        "sort" => {
            let keys = ["newest", "oldest", "name", "site", "opened"];
            if let Some(k) = keys.get(i) {
                st.sort = (*k).to_string();
                st.k.settings.set("links.sort", serde_json::json!(k));
                let _ = st.k.save();
            }
            refresh(win, st, phone);
        }
        "reading_sort" => {
            let keys = ["newest", "oldest", "name", "shortest"];
            if let Some(k) = keys.get(i) {
                st.k.settings.set("reading.sort", serde_json::json!(k));
                let _ = st.k.save();
            }
            refresh(win, st, phone);
        }
        "tags_sort" => {
            st.k.settings.set(
                "tags.sort",
                serde_json::json!(if i == 1 { "count" } else { "name" }),
            );
            let _ = st.k.save();
            refresh(win, st, phone);
        }
        "copies" => {
            if let Some(Place::Folder(id)) = st.places.last().cloned() {
                let c = match i {
                    1 => Copies::Keep,
                    2 => Copies::None,
                    _ => Copies::Inherit,
                };
                act::set_copies(&st.k, phone, &id, c);
            }
            refresh(win, st, phone);
        }
        "folder_icon" => {
            if let Some(Place::Folder(id)) = st.places.last().cloned() {
                if let Some(f) = st.k.all().folder(&id) {
                    let mut f = f.clone();
                    f.icon = plenty_ui::folders::FOLDER_ICONS
                        .get(i)
                        .map(|s| s.to_string());
                    act::put_folder(&st.k, phone, &f);
                }
                let palette: Vec<u32> = plenty_ui::folders::colours(phone.phone_dark()).to_vec();
                open_colour(
                    win,
                    &w("bm_folder_colour"),
                    "bm_folder_colour",
                    &palette,
                    palette.first().copied().unwrap_or(0),
                );
            }
        }
        _ => {}
    }
}

/// The folder's colour from the colour picker.
pub fn folder_colour(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, c: u32) {
    if let Some(Place::Folder(id)) = st.places.last().cloned() {
        if let Some(f) = st.k.all().folder(&id) {
            let mut f = f.clone();
            f.colour = Some(plenty_ui::folders::hex(c));
            act::put_folder(&st.k, phone, &f);
        }
    }
    refresh(win, st, phone);
}

fn open_colour(
    win: &BookmarksWindow,
    title: &str,
    key: &'static str,
    palette: &[u32],
    chosen: u32,
) {
    crate::open_colour(win, title, key, palette, chosen);
}

/// The + on each screen.
pub fn add_tapped(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    match (win.get_screen(), st.places.last().cloned()) {
        (5, Some(Place::Folder(id))) => {
            crate::forms::open_add(win, st, phone, None, Some(id), false)
        }
        (0, _) if win.get_tab() == 1 => menu(
            win,
            st,
            vec![
                ("new_folder", w("bm_new_folder"), false, false),
                ("new_smart", w("bm_new_smart"), false, false),
            ],
            true,
        ),
        (0, _) if win.get_tab() == 2 => crate::forms::open_add(win, st, phone, None, None, true),
        _ => crate::forms::open_add(win, st, phone, None, None, false),
    }
}

/// ⋮ on each screen.
pub fn more_tapped(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let _ = phone;
    // the link beside the list (a wide screen) has its own ⋮: the link's menu
    let screen = if st.side_more { 3 } else { win.get_screen() };
    match (screen, st.places.last().cloned()) {
        (3, Some(Place::Link(_))) => menu(
            win,
            st,
            vec![
                ("ln_change", w("bm_change"), false, false),
                ("ln_copy", w("bm_copy_link"), false, false),
                ("ln_qr", w("bm_show_qr"), false, false),
                ("ln_nearby", w("bm_send_nearby"), false, false),
                ("ln_remind", w("bm_remind_me"), false, false),
                ("ln_move", w("bm_move"), false, false),
                ("ln_delete", w("bm_delete"), false, true),
            ],
            false,
        ),
        (4, Some(Place::Reader(_))) => menu(
            win,
            st,
            vec![
                ("rd_unread", w("bm_mark_unread"), false, false),
                ("rd_new_copy", w("bm_new_copy"), false, false),
            ],
            false,
        ),
        (5, Some(Place::Folder(id))) => {
            // Unsorted is every person's own and never a record on the server: it can't be renamed or changed
            let mut rows = if id == UNSORTED {
                Vec::new()
            } else {
                vec![
                    ("fd_rename", w("bm_rename"), false, false),
                    ("fd_icon", w("bm_icon_colour"), false, false),
                    ("fd_copies", w("bm_copies_for_folder"), false, false),
                ]
            };
            rows.push(("fd_open_all", w("bm_open_all"), false, false));
            rows.push(("fd_page", w("bm_export_page"), false, false));
            let all = st.k.all();
            if id != UNSORTED {
                let locked = all.folder(&id).is_some_and(|f| f.locked);
                rows.push((
                    "fd_lock",
                    w(if locked {
                        "bm_unlock_folder"
                    } else {
                        "bm_lock_folder"
                    }),
                    false,
                    false,
                ));
                rows.push(("fd_move", w("bm_move"), false, false));
                rows.push(("fd_delete", w("bm_delete"), false, true));
            }
            menu(win, st, rows, false);
        }
        (5, Some(Place::Smart(_))) => menu(
            win,
            st,
            vec![
                ("sm_change", w("bm_change"), false, false),
                ("sm_delete", w("bm_delete"), false, true),
            ],
            false,
        ),
        (7, Some(Place::Page(p))) if p == "cleanup" => menu(
            win,
            st,
            vec![("check_now", w("bm_check_now"), false, false)],
            false,
        ),
        (0, _) if win.get_tab() == 0 => menu(
            win,
            st,
            vec![
                ("select", w("bm_select"), false, false),
                ("cleanup", w("bm_clean_up"), false, false),
                ("import", w("bm_import_links"), false, false),
                ("export", w("bm_export"), false, false),
            ],
            false,
        ),
        (0, _) if win.get_tab() == 1 => menu(
            win,
            st,
            vec![
                ("new_folder", w("bm_new_folder"), false, false),
                ("new_smart", w("bm_new_smart"), false, false),
                ("tags", w("bm_tags"), false, false),
            ],
            false,
        ),
        _ => menu(
            win,
            st,
            vec![
                ("select", w("bm_select"), false, false),
                ("cleanup", w("bm_clean_up"), false, false),
            ],
            false,
        ),
    }
}

/// Sort and show-as.
pub fn sort_tapped(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let _ = phone;
    match win.get_tab() {
        1 if win.get_folders_chip() == 3 => {
            let i = usize::from(st.k.settings.text("tags.sort") == "count");
            choose(
                win,
                st,
                "tags_sort",
                &w("bm_sort"),
                vec![w("bm_sort_name"), w("bm_sort_count")],
                i,
            );
        }
        2 => {
            let keys = ["newest", "oldest", "name", "shortest"];
            let now = st.k.settings.text("reading.sort");
            let i = keys.iter().position(|k| *k == now).unwrap_or(0);
            choose(
                win,
                st,
                "reading_sort",
                &w("bm_sort"),
                vec![
                    w("bm_sort_newest"),
                    w("bm_sort_oldest"),
                    w("bm_sort_name"),
                    w("bm_sort_shortest"),
                ],
                i,
            );
        }
        _ => {
            let keys = ["newest", "oldest", "name", "site", "opened"];
            let i = keys.iter().position(|k| *k == st.sort).unwrap_or(0);
            choose(
                win,
                st,
                "sort",
                &w("bm_sort"),
                vec![
                    w("bm_sort_newest"),
                    w("bm_sort_oldest"),
                    w("bm_sort_name"),
                    w("bm_sort_site"),
                    w("bm_sort_opened"),
                ],
                i,
            );
        }
    }
}

/// A folder card tapped: a folder, a smart folder, a tag, Unsorted.
pub fn card_tapped(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str, kind: i32) {
    match kind {
        1 => open(win, st, phone, Place::Smart(id.to_string())),
        2 => {
            st.search = format!(
                "tag:{}",
                if id.contains(' ') {
                    format!("\"{id}\"")
                } else {
                    id.to_string()
                }
            );
            win.set_sr_text(st.search.clone().into());
            open(win, st, phone, Place::Search);
        }
        _ => open_folder(win, st, phone, id),
    }
}

/// Opens a folder: a locked one asks for the fingerprint, face or PIN first.
pub fn open_folder(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let all = st.k.all();
    let locked = bookmarks::folders::is_locked(&all, id);
    let open_now = st.opened.is_open(id, phone.now());
    if !locked || (open_now && st.k.key.is_some()) {
        win.set_fd_tag(-1);
        open(win, st, phone, Place::Folder(id.to_string()));
        return;
    }
    let id2 = id.to_string();
    phone.unlock(
        &w("bm_unlock_title"),
        Box::new(move |yes| {
            if !yes {
                return;
            }
            crate::later(move |win, st, phone| {
                if !bookmarks_logic::lock::open_key(&mut st.k, phone) {
                    // this phone hasn't the key yet: the password, once
                    st.typing = format!("unlock:{id2}");
                    password_dialog(
                        win,
                        &w("bm_lock_password_title"),
                        &w("bm_lock_password_type"),
                        false,
                    );
                    return;
                }
                let secs = st.k.settings.lock_after_secs();
                st.opened.open(&id2, phone.now(), secs);
                win.set_fd_tag(-1);
                open(win, st, phone, Place::Folder(id2));
            });
        }),
    );
}

fn password_dialog(win: &BookmarksWindow, title: &str, line: &str, two: bool) {
    win.set_pw_title(title.into());
    win.set_pw_line(line.into());
    win.set_pw_first(SharedString::new());
    win.set_pw_second(SharedString::new());
    win.set_pw_two(two);
    win.set_pw_problem(SharedString::new());
    win.set_dialog(15);
}

/// The locked folders password: set the first time, or typed once on another phone.
pub fn password(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, a: &str, b: &str) {
    let about = st.typing.clone();
    if about == "file_password" {
        crate::settings::file_password(win, st, phone, a);
        return;
    }
    if about == "set_password" || about.starts_with("set_then_lock:") {
        if a.chars().count() < 6 {
            win.set_pw_problem(w("bm_password_short").into());
            return;
        }
        if a != b {
            win.set_pw_problem(w("bm_password_differ").into());
            return;
        }
        if !bookmarks_logic::lock::set_password(&mut st.k, phone, a) {
            win.set_pw_problem(w("bm_password_failed").into());
            return;
        }
        win.set_dialog(0);
        if let Some(id) = about.strip_prefix("set_then_lock:") {
            bookmarks_logic::lock::lock_folder(&st.k, phone, id, true);
            say(win, &w("bm_folder_locked"), false);
        } else {
            say(win, &w("bm_password_set"), false);
        }
        refresh(win, st, phone);
        return;
    }
    if let Some(id) = about.strip_prefix("unlock:") {
        if !bookmarks_logic::lock::with_password(&mut st.k, phone, a) {
            win.set_pw_problem(w("bm_password_wrong").into());
            return;
        }
        win.set_dialog(0);
        let secs = st.k.settings.lock_after_secs();
        st.opened.open(id, phone.now(), secs);
        open(win, st, phone, Place::Folder(id.to_string()));
    }
}

/// A folder card held: a short menu (Move earlier, Move later for arranging; Rename; Delete).
pub fn card_held(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str, kind: i32) {
    let _ = phone;
    st.selected = vec![id.to_string()];
    match kind {
        0 => menu(
            win,
            st,
            vec![
                ("card_earlier", w("bm_move_earlier"), false, false),
                ("card_later", w("bm_move_later"), false, false),
                ("card_move", w("bm_move"), false, false),
                ("card_delete", w("bm_delete"), false, true),
            ],
            false,
        ),
        2 => menu(
            win,
            st,
            vec![
                ("tag_rename", w("bm_rename_tag"), false, false),
                ("tag_delete", w("bm_delete_tag"), false, true),
            ],
            false,
        ),
        1 => menu(
            win,
            st,
            vec![("card_delete", w("bm_delete"), false, true)],
            false,
        ),
        _ => {}
    }
}

/// The "still want these?" card: Keep them, or Review (the list).
pub fn nudge_answered(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, keep: bool) {
    if keep {
        st.k.settings
            .set("reading.nudgeKept", serde_json::json!(phone.now()));
        let _ = st.k.save();
        refresh(win, st, phone);
    } else {
        open(win, st, phone, Place::Page("review_unread".into()));
    }
}

/// Undo (or the message's own button: Change).
pub fn undo(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let button = win.get_message_action().to_string();
    win.set_message(SharedString::new());
    if button == w("bm_change") {
        if let Some(Undo::Saved(ids)) = st.undo.take() {
            if let Some(id) = ids.first() {
                crate::forms::open_change(win, st, phone, id);
            }
        }
        return;
    }
    match st.undo.take() {
        Some(Undo::Saved(ids)) => {
            for id in ids {
                act::unsave(&st.k, phone, &id);
            }
        }
        Some(Undo::Deleted(ids)) => act::undelete(&st.k, phone, &ids),
        None => {}
    }
    refresh(win, st, phone);
}

/// A menu row picked.
pub fn menu_action(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, a: &str) {
    let link = match st.places.last() {
        Some(Place::Link(id)) | Some(Place::Reader(id)) => Some(id.clone()),
        _ => None,
    };
    let folder = match st.places.last() {
        Some(Place::Folder(id)) => Some(id.clone()),
        _ => None,
    };
    match a {
        "select" => {
            win.set_selecting(true);
            st.selected.clear();
            win.set_select_count(fill("bm_n_selected", &["0"]).into());
        }
        "cleanup" => open(win, st, phone, Place::Page("cleanup".into())),
        "tags" => {
            win.set_folders_chip(3);
            refresh(win, st, phone);
        }
        "import" => {
            st.nav = plenty_ui::shared::Nav::default();
            st.nav.open(plenty_ui::settings::ids::YOUR_DATA);
            win.set_screen(1);
            crate::settings::show_settings(win, st, phone);
        }
        "export" => {
            crate::settings::data_action(win, st, phone, "bm_out_html");
        }
        "new_folder" => type_words(
            win,
            st,
            "new_folder",
            &w("bm_new_folder"),
            &w("bm_name"),
            "",
        ),
        "new_smart" => crate::forms::open_smart(win, st, phone, None),
        "open_browser" => {
            if let Some(id) = st.selected.first().cloned() {
                open_in_browser(st, phone, &id);
            }
        }
        "open_copy" => {
            if let Some(id) = st.selected.first().cloned() {
                read_copy(win, st, phone, &id);
            }
        }
        "ln_change" => {
            if let Some(id) = link {
                crate::forms::open_change(win, st, phone, &id);
            }
        }
        "ln_copy" => {
            if let Some(l) = link.and_then(|id| st.k.all().link(&id).cloned()) {
                phone.copy_text(&l.url);
                say(win, &w("bm_copied"), false);
            }
        }
        "ln_qr" => {
            if let Some(l) = link.and_then(|id| st.k.all().link(&id).cloned()) {
                show_qr(win, &l.title, &l.url, &w("bm_qr_hint"));
            }
        }
        // Plenty Core 0.33.0's nearby::send_text: a QR code any phone's camera reads (the link itself), or a one-time
        // Wi-Fi link another Plenty app fetches when it's too long for a code
        "ln_nearby" => {
            if let Some(l) = link.and_then(|id| st.k.all().link(&id).cloned()) {
                match phone.send_nearby(&l.title, &l.url) {
                    Some((qr, line)) => show_qr(win, &w("bm_send_nearby"), &qr, &line),
                    None => say(win, &w("bm_nearby_none"), false),
                }
            }
        }
        "ln_remind" => {
            if let Some(id) = link {
                st.typing = format!("remind:{id}");
                crate::forms::open_remind(win, st, phone, &id);
            }
        }
        "ln_move" => {
            if let Some(id) = link {
                st.selected = vec![id];
                choose_folder(win, st, "move");
            }
        }
        "ln_delete" => {
            if let Some(id) = link {
                let gone = act::delete(&st.k, phone, &[id]);
                st.undo = Some(Undo::Deleted(gone));
                st.places.pop();
                show_place(win, st, phone);
                say(win, &w("bm_link_to_bin"), true);
            }
        }
        "copy_read" => {
            if let Some(id) = link {
                read_copy(win, st, phone, &id);
            }
        }
        "copy_new" | "rd_new_copy" => {
            if let (Some(id), Some(net)) = (link, phone.net()) {
                say(win, &w("bm_getting_copy"), false);
                std::thread::spawn(move || {
                    let ok = crate::with_kept(|k, p| {
                        bookmarks_logic::jobs::new_copy(k, p, net.as_ref(), &id)
                    })
                    .unwrap_or(false);
                    crate::later(move |win, st, phone| {
                        say(
                            win,
                            &w(if ok { "bm_copy_made" } else { "bm_copy_failed" }),
                            false,
                        );
                        refresh(win, st, phone);
                    });
                });
            }
        }
        "copy_remove" => {
            if let Some(Record::Link(mut l)) = link.as_deref().and_then(|id| st.k.record(id)) {
                l.copy = None;
                let _ = act::change(&st.k, phone, &l);
                refresh(win, st, phone);
            }
        }
        "rd_unread" => {
            if let Some(id) = link {
                act::mark_read(&st.k, phone, &id, false);
                say(win, &w("bm_marked_unread"), false);
            }
        }
        "fd_rename" => {
            if let Some(id) = folder {
                let name = st.k.all().folder_name(&id);
                type_words(
                    win,
                    st,
                    "rename_folder",
                    &w("bm_rename"),
                    &w("bm_name"),
                    &name,
                );
            }
        }
        "fd_icon" => {
            let names: Vec<String> = plenty_ui::folders::FOLDER_ICONS
                .iter()
                .map(|n| w(&format!("plenty_core_folder_icon_{n}")))
                .collect();
            choose(win, st, "folder_icon", &w("bm_icon_colour"), names, 0);
        }
        "fd_copies" => {
            let now = folder
                .as_deref()
                .and_then(|id| st.k.all().folder(id).map(|f| f.copies))
                .unwrap_or_default();
            let i = match now {
                Copies::Keep => 1,
                Copies::None => 2,
                Copies::Inherit => 0,
            };
            choose(
                win,
                st,
                "copies",
                &w("bm_copies_for_folder"),
                vec![
                    w("bm_same_as_settings"),
                    w("bm_keep_copies_short"),
                    w("bm_dont_keep"),
                ],
                i,
            );
        }
        "fd_open_all" => {
            if let Some(id) = folder {
                for u in bookmarks::folders::open_all(&st.k.all(), &id) {
                    phone.open_link(&u);
                }
            }
        }
        "fd_page" => {
            if let Some(id) = folder {
                let (name, bytes) = bookmarks_logic::data::folder_page(&st.k, &id);
                let _ = phone.share_files(&[(name, "text/html".into(), bytes)]);
            }
        }
        "fd_lock" => {
            if let Some(id) = folder {
                let locked = st.k.all().folder(&id).is_some_and(|f| f.locked);
                if locked {
                    bookmarks_logic::lock::lock_folder(&st.k, phone, &id, false);
                    say(win, &w("bm_folder_unlocked"), false);
                } else if !bookmarks_logic::lock::has_password(&st.k) {
                    st.typing = format!("set_then_lock:{id}");
                    password_dialog(
                        win,
                        &w("bm_lock_password_new"),
                        &w("bm_lock_password_line"),
                        true,
                    );
                    return;
                } else if bookmarks_logic::lock::open_key(&mut st.k, phone) {
                    bookmarks_logic::lock::lock_folder(&st.k, phone, &id, true);
                    let secs = st.k.settings.lock_after_secs();
                    st.opened.open(&id, phone.now(), secs);
                    say(win, &w("bm_folder_locked"), false);
                } else {
                    st.typing = format!("unlock:{id}");
                    password_dialog(
                        win,
                        &w("bm_lock_password_title"),
                        &w("bm_lock_password_type"),
                        false,
                    );
                    return;
                }
                refresh(win, st, phone);
            }
        }
        "fd_move" | "card_move" => {
            if let Some(id) = folder.clone().or_else(|| st.selected.first().cloned()) {
                st.selected = vec![id];
                choose_folder(win, st, "move_folder");
            }
        }
        "fd_delete" => {
            if let Some(id) = folder {
                let gone = act::delete(&st.k, phone, &[id]);
                st.undo = Some(Undo::Deleted(gone));
                st.places.pop();
                show_place(win, st, phone);
                say(win, &w("bm_folder_to_bin"), true);
            }
        }
        "card_earlier" | "card_later" => {
            if let Some(id) = st.selected.first().cloned() {
                let all = st.k.all();
                if let (Some(order), Some(f)) = (
                    bookmarks::folders::step(&all, &id, a == "card_earlier"),
                    all.folder(&id),
                ) {
                    let mut f = f.clone();
                    f.order = order;
                    act::put_folder(&st.k, phone, &f);
                }
            }
            refresh(win, st, phone);
        }
        "card_delete" => {
            let ids = std::mem::take(&mut st.selected);
            let gone = act::delete(&st.k, phone, &ids);
            st.undo = Some(Undo::Deleted(gone));
            say(win, &w("bm_folder_to_bin"), true);
            refresh(win, st, phone);
        }
        "tag_rename" => {
            let t = st.selected.first().cloned().unwrap_or_default();
            type_words(win, st, "rename_tag", &w("bm_rename_tag"), &w("bm_tag"), &t);
        }
        "tag_delete" => {
            let t = st.selected.first().cloned().unwrap_or_default();
            let n = act::delete_tag(&st.k, phone, &t);
            say(win, &fill("bm_tag_taken_off", &[&n.to_string()]), false);
            refresh(win, st, phone);
        }
        "sm_change" => {
            if let Some(Place::Smart(id)) = st.places.last().cloned() {
                crate::forms::open_smart(win, st, phone, Some(&id));
            }
        }
        "sm_delete" => {
            if let Some(Place::Smart(id)) = st.places.last().cloned() {
                let gone = act::delete(&st.k, phone, &[id]);
                st.undo = Some(Undo::Deleted(gone));
                st.places.pop();
                show_place(win, st, phone);
                say(win, &w("bm_moved_to_bin_one"), true);
            }
        }
        "sel_reading" => {
            for id in std::mem::take(&mut st.selected) {
                act::set_reading(&st.k, phone, &id, true);
            }
            win.set_selecting(false);
            say(win, &w("bm_added_to_reading"), false);
            refresh(win, st, phone);
        }
        "sel_share" => {
            let all = st.k.all();
            let text: Vec<String> = st
                .selected
                .iter()
                .filter_map(|id| all.link(id))
                .map(|l| format!("{}\n{}", l.title, l.url))
                .collect();
            phone.share_text(&w("app_name"), &text.join("\n\n"));
        }
        "sel_all" => {
            st.selected = match st.places.last() {
                Some(Place::Folder(id)) => bookmarks::folders::links_in(&st.k.all(), id)
                    .iter()
                    .map(|l| l.id.clone())
                    .collect(),
                _ => st.k.all().links.iter().map(|l| l.id.clone()).collect(),
            };
            win.set_select_count(fill("bm_n_selected", &[&st.selected.len().to_string()]).into());
            refresh(win, st, phone);
            win.set_selecting(true);
        }
        "sel_delete" => delete_selected(win, st, phone),
        "check_now" => crate::settings::check_now(win, st, phone),
        "pub_copy" | "pub_qr" | "pub_rss" | "pub_new" => public_action(win, st, phone, a),
        _ => {}
    }
}

/// A question answered.
pub fn asked(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, yes: bool) {
    let about = std::mem::take(&mut st.asking);
    match about.as_str() {
        "share_join" => {
            if yes {
                crate::settings::open_link_dialog(win, st);
            }
        }
        "stored" => {}
        "leave_form" => {
            if yes {
                crate::forms::save(win, st, phone);
            } else {
                st.form = None;
                st.places.pop();
                show_place(win, st, phone);
            }
        }
        "duplicate" => {
            // already saved: Open it (yes), or save it again (no)
            if yes {
                if let Some(Undo::Saved(ids)) = st.undo.take() {
                    if let Some(id) = ids.first() {
                        open(win, st, phone, Place::Link(id.clone()));
                    }
                }
            }
        }
        other => crate::settings::asked(win, st, phone, other, yes),
    }
}

/// Typed words done.
pub fn typed(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, text: &str) {
    let about = st.typing.clone();
    let t = text.trim();
    match about.as_str() {
        "new_folder" => {
            if t.is_empty() {
                win.set_type_problem(w("bm_name_needed").into());
                return;
            }
            let parent = match st.places.last() {
                Some(Place::Folder(id)) => Some(id.clone()),
                _ => None,
            };
            match act::new_folder(&mut st.k, phone, &prefix(phone), t, parent.as_deref()) {
                Ok(_) => win.set_dialog(0),
                Err(p) => {
                    win.set_type_problem(p.0.into());
                    return;
                }
            }
        }
        "rename_folder" => {
            if let Some(Place::Folder(id)) = st.places.last().cloned() {
                if let Some(f) = st.k.all().folder(&id) {
                    let mut f = f.clone();
                    f.name = t.to_string();
                    act::put_folder(&st.k, phone, &f);
                }
            }
            win.set_dialog(0);
        }
        "rename_tag" => {
            let from = st.selected.first().cloned().unwrap_or_default();
            let n = act::rename_tag(&st.k, phone, &from, t);
            say(win, &fill("bm_tag_renamed", &[&n.to_string()]), false);
            win.set_dialog(0);
        }
        _ => win.set_dialog(0),
    }
    refresh(win, st, phone);
}

/// Saves links shared to the app (the share sheet, the tile): "Saved to Recipes · Change".
pub fn save_shared(
    win: &BookmarksWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    text: &str,
    subject: Option<&str>,
    reading: bool,
) {
    if st.k.settings.on("save.ask") && !reading {
        let first = bookmarks::save::shared_links(text).into_iter().next();
        if let Some(url) = first {
            crate::forms::open_add(
                win,
                st,
                phone,
                Some((url, subject.map(str::to_string))),
                None,
                false,
            );
            return;
        }
    }
    let (ids, folder, already) =
        act::save_shared(&mut st.k, phone, &prefix(phone), text, subject, reading);
    if ids.is_empty() {
        say(
            win,
            &w(if already > 0 {
                if reading {
                    "bm_already_added_reading"
                } else {
                    "bm_already_saved"
                }
            } else {
                "bm_nothing_to_save"
            }),
            false,
        );
        return;
    }
    fetch_details(phone, &ids, false, false);
    st.undo = Some(Undo::Saved(ids.clone()));
    let all = st.k.all();
    let words = if reading {
        w("bm_added_to_reading")
    } else {
        bookmarks::save::saved_words(&all, &folder, ids.len())
    };
    say_with(win, &words, &w("bm_change"));
    refresh(win, st, phone);
}

/// Fills in details (and copies) for new links, away from the screen.
pub fn fetch_details(phone: &dyn AppPhone, ids: &[String], title_given: bool, folder_chosen: bool) {
    let Some(net) = phone.net() else { return };
    let ids = ids.to_vec();
    std::thread::spawn(move || {
        for id in &ids {
            let copy = crate::with_kept(|k, _| {
                let all = k.all();
                let me = k.me();
                all.link(id).is_some_and(|l| {
                    let m = all.mine_for(&me, id);
                    bookmarks::save::copies_for(all.folder(&l.folder), &k.settings, m.reading_list)
                })
            })
            .unwrap_or(false);
            let _ = crate::with_kept(|k, p| {
                bookmarks_logic::jobs::fill_in(
                    k,
                    p,
                    net.as_ref(),
                    id,
                    title_given,
                    folder_chosen,
                    copy,
                )
            });
        }
        crate::later(|win, st, phone| refresh(win, st, phone));
    });
}

/// Where the app was opened: shared words, the tile ("Save copied link"), a shortcut, a widget, a notification.
pub fn opened(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if let Some((text, subject, reading)) = phone.opened_shared() {
        if !st.k.state.welcomed {
            act::welcomed(&mut st.k);
            win.set_screen(0);
        }
        save_shared(win, st, phone, &text, subject.as_deref(), reading);
        return;
    }
    let Some(place) = phone.opened_at() else {
        return;
    };
    if !st.k.state.welcomed {
        act::welcomed(&mut st.k);
    }
    st.places.clear();
    win.set_screen(0);
    match place.as_str() {
        "tile:save-copied" => match phone
            .paste_text()
            .filter(|t| !bookmarks::save::shared_links(t).is_empty())
        {
            Some(t) => save_shared(win, st, phone, &t, None, true),
            None => say(win, &w("bm_nothing_to_save"), false),
        },
        "new-link" => crate::forms::open_add(win, st, phone, None, None, false),
        "reading" => {
            win.set_tab(2);
            refresh(win, st, phone);
        }
        "cleanup" => open(win, st, phone, Place::Page("cleanup".into())),
        p if p.starts_with("link:") => open(
            win,
            st,
            phone,
            Place::Link(p.trim_start_matches("link:").to_string()),
        ),
        p if p.starts_with("folder:") => {
            open_folder(win, st, phone, p.trim_start_matches("folder:"))
        }
        _ => refresh(win, st, phone),
    }
}

/// Each second: locked folders lock again when their time is up.
pub fn tick(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    crate::settings::join_link_opened(win, st, phone);
    if let Some(Place::Folder(id)) = st.places.last().cloned() {
        let all = st.k.all();
        if bookmarks::folders::is_locked(&all, &id) && !st.opened.is_open(&id, phone.now()) {
            let top = bookmarks::folders::path(&all, &id)
                .into_iter()
                .find(|f| f.locked)
                .map(|f| f.id.clone());
            if top.is_none_or(|t| !st.opened.is_open(&t, phone.now())) {
                st.places
                    .retain(|p| !matches!(p, Place::Folder(x) if *x == id));
                show_place(win, st, phone);
            }
        }
    }
    if st.opened.open_now(phone.now()).is_empty() && st.k.key.is_some() {
        bookmarks_logic::lock::close(&mut st.k);
    }
}

/// A QR code dialog.
pub fn show_qr(win: &BookmarksWindow, title: &str, text: &str, hint: &str) {
    win.set_qr_title(title.into());
    if let Some((wd, ht, px)) = plenty_ui::qr::rgba(text, 6) {
        let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, wd, ht);
        win.set_qr_code(slint::Image::from_rgba8(buf));
    }
    win.set_qr_hint(hint.into());
    win.set_dialog(12);
}

/// The share sheet for the open folder.
pub fn open_share(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(Place::Folder(id)) = st.places.last().cloned() else {
        return;
    };
    let Some((me, _)) = crate::joined(phone) else {
        // the way to join, not a message wall (the phone check of 18 Dec)
        crate::ask(
            win,
            st,
            "share_join",
            &w("bm_share_join_title"),
            &w("bm_share_join_first"),
            &w("bm_join_connect"),
            &w("cancel"),
            false,
        );
        return;
    };
    let (_, share) = st.k.share_of(&id);
    let ppl: Vec<(String, String)> = people(phone)
        .into_iter()
        .filter(|(p, _)| *p != me)
        .collect();
    let sheet = plenty_ui::share::Sheet::new(
        Some(&share),
        plenty_ui::share::Place::Family,
        &ppl,
        true,
        false,
        true,
    );
    st.share = Some(sheet);
    st.share_folder = id.clone();
    win.set_sh_title(fill("bm_share_title", &[&st.k.all().folder_name(&id)]).into());
    win.set_sh_places(model(Vec::new()));
    show_share(win, st);
    win.set_dialog(10);
}

fn show_share(win: &BookmarksWindow, st: &Ui) {
    let Some(s) = &st.share else { return };
    win.set_sh_people(model(
        s.people_rows()
            .into_iter()
            .map(|r| crate::SharePerson {
                name: r.name.into(),
                sub: r.sub.into(),
                right: r.right,
                allow_off: r.allow_off,
            })
            .collect(),
    ));
}

/// A person's right picked on the share sheet.
pub fn share_right(win: &BookmarksWindow, st: &mut Ui, i: usize, r: i32) {
    if let Some(s) = st.share.as_mut() {
        s.set_right(i, r);
    }
    show_share(win, st);
}

/// The share sheet's Save.
pub fn share_done(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(s) = st.share.take() else { return };
    let (share, _) = s.result();
    let id = st.share_folder.clone();
    if act::share_folder(&st.k, phone, &id, &share) {
        say(win, &w("bm_sharing_saved"), false);
    }
    refresh(win, st, phone);
}

/// The public link's switch (a folder shared with the family or people; `public-folders` on the server).
pub fn public_toggled(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, on: bool) {
    let Some(Place::Folder(id)) = st.places.last().cloned() else {
        return;
    };
    let Some(client) = phone.client().filter(|c| c.is_joined()) else {
        win.set_fd_public(false);
        say(win, &w("bm_share_join_first"), false);
        return;
    };
    let id2 = id.clone();
    std::thread::spawn(move || {
        let r = if on {
            if !bookmarks_logic::sync::has_public(&client) {
                Err(crate::w("bm_public_not_here"))
            } else {
                bookmarks_logic::sync::public_link(&client, &id2, false).map(Some)
            }
        } else {
            bookmarks_logic::sync::public_off(&client, &id2).map(|_| None)
        };
        crate::later(move |win, st, phone| {
            match r {
                Ok(link) => {
                    if let Some(f) = st.k.all().folder(&id2) {
                        let mut f = f.clone();
                        f.public = Some(bookmarks::model::Public {
                            on: link.is_some(),
                            rss: true,
                            extra: Default::default(),
                        });
                        act::put_folder(&st.k, phone, &f);
                    }
                    if let Some(l) = link {
                        st.typing = format!("{}\u{1f}{}", l.url, l.rss);
                        say(win, &w("bm_public_on"), false);
                    }
                }
                Err(e) => {
                    win.set_fd_public(!on);
                    say(win, &e, false);
                }
            }
            refresh(win, st, phone);
        });
    });
    let _ = id;
}

/// The public row tapped: Copy the link · Show the QR code · Copy the RSS feed · Make a new link.
pub fn public_menu(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let _ = phone;
    menu(
        win,
        st,
        vec![
            ("pub_copy", w("bm_copy_the_link"), false, false),
            ("pub_qr", w("bm_show_the_qr"), false, false),
            ("pub_rss", w("bm_copy_rss"), false, false),
            ("pub_new", w("bm_make_new_link"), false, true),
        ],
        false,
    );
}

fn public_action(_win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, a: &str) {
    let Some(Place::Folder(id)) = st.places.last().cloned() else {
        return;
    };
    let Some(client) = phone.client().filter(|c| c.is_joined()) else {
        return;
    };
    let fresh = a == "pub_new";
    let what = a.to_string();
    std::thread::spawn(move || {
        let r = bookmarks_logic::sync::public_link(&client, &id, fresh);
        crate::later(move |win, st, phone| {
            let _ = st;
            match r {
                Ok(l) => match what.as_str() {
                    "pub_qr" => show_qr(
                        win,
                        &crate::w("bm_public_link"),
                        &l.url,
                        &crate::w("bm_public_qr_hint"),
                    ),
                    "pub_rss" => {
                        phone.copy_text(&l.rss);
                        say(win, &crate::w("bm_copied"), false);
                    }
                    "pub_new" => {
                        phone.copy_text(&l.url);
                        say(win, &crate::w("bm_new_link_made"), false);
                    }
                    _ => {
                        phone.copy_text(&l.url);
                        say(win, &crate::w("bm_copied"), false);
                    }
                },
                Err(e) => say(win, &e, false),
            }
        });
    });
}

/// The app's own pages: Clean up, its review lists, the rule list's rule.
pub fn show_page(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let all = st.k.all();
    let me = st.me(phone);
    let zone = tz(phone);
    let item = |kind: i32, id: &str, title: &str, line: &str, value: &str, button: &str| PageItem {
        kind,
        id: id.into(),
        title: title.into(),
        line: line.into(),
        value: value.into(),
        button: button.into(),
    };
    let link_item = |l: &bookmarks::model::Link, sel: bool| {
        let (letter, _) = lists::tile(&l.url);
        item(
            6,
            &l.id,
            &l.title,
            &format!("{} · {}", l.site_words(), all.folder_name(&l.folder)),
            &letter,
            if sel { "selected" } else { "" },
        )
    };
    win.set_pg_chips(strings(Vec::new()));
    win.set_pg_main(SharedString::new());
    win.set_pg_has_more(false);
    let mut items = Vec::new();
    match id {
        "cleanup" => {
            win.set_pg_title(w("bm_clean_up").into());
            let last = st.k.settings.num("checks.last");
            win.set_pg_subtitle(
                if last > 0 {
                    fill(
                        "bm_last_checked",
                        &[&bookmarks::time::day_words(last, &zone)],
                    )
                } else {
                    String::new()
                }
                .into(),
            );
            win.set_pg_has_more(true);
            let rows = bookmarks::cleanup::rows(&all, &me, phone.now());
            if rows.is_empty() {
                items.push(item(2, "", &w("bm_clean_nothing"), "", "", ""));
            }
            for r in rows {
                items.push(item(3, r.key, &r.title, &r.line, "", &r.button));
            }
        }
        "twice" => {
            win.set_pg_title(w("bm_clean_twice").into());
            win.set_pg_subtitle(SharedString::new());
            for g in bookmarks::cleanup::saved_twice(&all) {
                let keep = g.last().cloned().unwrap_or_default();
                let keep_folder = all
                    .link(&keep)
                    .map(|l| all.folder_name(&l.folder))
                    .unwrap_or_default();
                for lid in &g {
                    if let Some(l) = all.link(lid) {
                        let line = format!(
                            "{} · {} · {}",
                            all.folder_name(&l.folder),
                            bookmarks::time::day_words(l.added, &zone),
                            l.tags.join(", ")
                        );
                        items.push(item(3, "", &l.title, &line, "", ""));
                    }
                }
                items.push(item(
                    2,
                    "",
                    &fill("bm_merge_explain", &[&keep_folder]),
                    "",
                    "",
                    "",
                ));
                items.push(item(
                    4,
                    &format!("merge:{}", g.join(",")),
                    &w("bm_merge"),
                    "",
                    "",
                    "",
                ));
                items.push(item(
                    7,
                    &format!("keep_both:{}", g.join(",")),
                    &w("bm_keep_both"),
                    "",
                    "",
                    "",
                ));
            }
        }
        "broken" | "moved" | "old" | "review_unread" | "unread" => {
            let (title, ids) = match id {
                "broken" => (w("bm_clean_broken"), bookmarks::cleanup::broken(&all)),
                "moved" => (w("bm_clean_moved"), bookmarks::cleanup::moved(&all)),
                "old" => (
                    w("bm_clean_old"),
                    bookmarks::cleanup::not_opened(&all, &me, phone.now()),
                ),
                "review_unread" => (
                    w("bm_still_want"),
                    bookmarks::reading::still_want(&all, &me, &st.k.settings, phone.now()),
                ),
                _ => (
                    w("bm_clean_unread"),
                    bookmarks::cleanup::unread_long(&all, &me, phone.now()),
                ),
            };
            win.set_pg_title(title.into());
            win.set_pg_subtitle(fill("bm_n_links", &[&ids.len().to_string()]).into());
            if id == "moved" && !ids.is_empty() {
                win.set_pg_main(w("bm_update_all").into());
            }
            items.push(item(2, "", &w("bm_hold_to_select"), "", "", ""));
            for lid in ids {
                if let Some(l) = all.link(&lid) {
                    items.push(link_item(l, st.selected.contains(&lid)));
                }
            }
        }
        _ => {}
    }
    win.set_pg_items(model(items));
}

/// A page's row tapped.
pub fn page_tapped(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    if win.get_selecting() {
        toggle_selected(win, st, id);
        return;
    }
    if let Some(ids) = id.strip_prefix("merge:") {
        let ids: Vec<String> = ids.split(',').map(str::to_string).collect();
        if let Some(keep) = ids.last().cloned() {
            let gone = act::merge(&st.k, phone, &keep, &ids);
            st.undo = Some(Undo::Deleted(gone));
            say(win, &w("bm_merged"), true);
        }
        refresh(win, st, phone);
        return;
    }
    if id.starts_with("keep_both:") {
        crate::back(win, st, phone);
        return;
    }
    if st.k.all().link(id).is_some() {
        open(win, st, phone, Place::Link(id.to_string()));
    }
}

/// A Clean up row's button.
pub fn page_button(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let page = match id {
        "twice" => "twice",
        "broken" => "broken",
        "moved" => "moved",
        "old" => "old",
        _ => "unread",
    };
    open(win, st, phone, Place::Page(page.into()));
}

/// A page's main button (Update all moved links).
pub fn page_main(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let all = st.k.all();
    let mut n = 0;
    for l in all.links.iter().filter(|l| l.moved_to().is_some()) {
        let mut l2 = l.clone();
        if let Some(to) = l.moved_to() {
            bookmarks::checks::update_address(&mut l2, to);
            let _ = act::change(&st.k, phone, &l2);
            n += 1;
        }
    }
    say(win, &fill("bm_n_updated", &[&n.to_string()]), false);
    refresh(win, st, phone);
}

/// Saves a link from the form; the result in words.
pub fn save_link(
    win: &BookmarksWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    input: &Input,
    again: bool,
) -> bool {
    match act::save(&mut st.k, phone, &prefix(phone), input, Source::Form, again) {
        Ok(Saved::Kept { id, folder, .. }) => {
            fetch_details(
                phone,
                std::slice::from_ref(&id),
                input.title.is_some(),
                input.folder.is_some(),
            );
            st.undo = Some(Undo::Saved(vec![id]));
            let all = st.k.all();
            say(win, &bookmarks::save::saved_words(&all, &folder, 1), true);
            true
        }
        Ok(Saved::Already(id)) => {
            st.undo = Some(Undo::Saved(vec![id.clone()]));
            if st.k.settings.text("save.duplicates") == "open" {
                st.places.pop();
                open(win, st, phone, Place::Link(id));
                return false;
            }
            let all = st.k.all();
            let when = all
                .link(&id)
                .map(|l| bookmarks::time::day_words(l.added, &tz(phone)))
                .unwrap_or_default();
            let folder = all
                .link(&id)
                .map(|l| all.folder_name(&l.folder))
                .unwrap_or_default();
            ask(
                win,
                st,
                "duplicate",
                &w("bm_already_saved"),
                &fill("bm_saved_this_on", &[&when, &folder]),
                &w("bm_open_it"),
                &w("bm_keep_editing"),
                false,
            );
            false
        }
        Err(e) => {
            say(win, &e.0, false);
            false
        }
    }
}

/// The ids of every folder, Unsorted first (for a form's folder choice).
pub fn folder_choices(all: &All) -> (Vec<String>, Vec<String>) {
    let mut names = vec![all.folder_name(UNSORTED)];
    let mut ids = vec![UNSORTED.to_string()];
    add_tree(all, None, 0, &mut names, &mut ids);
    (names, ids)
}
