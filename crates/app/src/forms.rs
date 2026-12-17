//! The full-screen forms (one pinned Save, "Save your changes?" on leaving): Add a link and Change link (§5.8), a
//! smart folder, a rule (§7.3), bringing links in from a Karakeep or Linkwarden server (§7.9), and Remind me to
//! read this; and the tag picker.

use bookmarks::model::{Then, When, UNSORTED};
use bookmarks::save::Input;
use bookmarks_logic::{act, fill, w};
use slint::{Model, SharedString};

use crate::{model, open, say, screens, strings, AppPhone, BookmarksWindow, FormField, Place, Ui};

/// Which form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// Add a link (`reading`: from the Reading list's +).
    Add {
        /// Start on the reading list.
        reading: bool,
    },
    /// Change a link.
    Change(String),
    /// A smart folder (new, or changed).
    Smart(Option<String>),
    /// A rule (new, or changed).
    Rule(Option<String>),
    /// Bring links in from a server (`karakeep`, or Linkwarden).
    Server(bool),
    /// Remind me to read this.
    Remind(String),
}

/// One field.
#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    /// 0 text, 1 a password, 2 chips, 3 a switch, 4 words, 5 a time, 7 a row that opens a choice, 8 long text.
    pub kind: i32,
    /// What it is.
    pub key: &'static str,
    /// Its label.
    pub label: String,
    /// Its value ("on" for a switch).
    pub value: String,
    /// A hint, or a switch's line.
    pub hint: String,
    /// Chips.
    pub options: Vec<String>,
    /// The chip chosen.
    pub chosen: i32,
    /// Words under it ("Tracking bits taken out"), or a row's line.
    pub words: String,
    /// A time's hour and minute.
    pub time: (i64, i64),
}

impl Field {
    fn text(key: &'static str, label: &str, value: &str, hint: &str) -> Field {
        Field {
            kind: 0,
            key,
            label: label.into(),
            value: value.into(),
            hint: hint.into(),
            options: Vec::new(),
            chosen: 0,
            words: String::new(),
            time: (8, 0),
        }
    }
    fn switch(key: &'static str, label: &str, on: bool, line: &str) -> Field {
        Field {
            kind: 3,
            value: if on { "on".into() } else { String::new() },
            hint: line.into(),
            ..Field::text(key, label, "", "")
        }
    }
    fn chips(key: &'static str, label: &str, options: Vec<String>, chosen: i32) -> Field {
        Field {
            kind: 2,
            options,
            chosen,
            ..Field::text(key, label, "", "")
        }
    }
    fn row(key: &'static str, label: &str, value: &str) -> Field {
        Field {
            kind: 7,
            ..Field::text(key, label, value, "")
        }
    }
    fn on(&self) -> bool {
        self.value == "on"
    }
}

/// An open form.
#[derive(Debug, Clone, PartialEq)]
pub struct Form {
    /// Which form.
    pub kind: Kind,
    /// Its fields.
    pub fields: Vec<Field>,
    /// The fields as they were opened (to know whether anything changed).
    start: Vec<Field>,
    /// The folder chosen (Add a link, a rule's Put it in a folder).
    pub folder: String,
    /// The tags chosen.
    pub tags: Vec<String>,
    /// The card at the top ("You saved this on …").
    pub card: String,
    /// The link that card is about.
    pub card_link: String,
}

impl Form {
    fn new(kind: Kind, fields: Vec<Field>, folder: &str, tags: Vec<String>) -> Form {
        Form {
            kind,
            start: fields.clone(),
            fields,
            folder: folder.into(),
            tags,
            card: String::new(),
            card_link: String::new(),
        }
    }

    /// Whether anything was changed since it opened.
    pub fn changed(&self) -> bool {
        self.fields != self.start
    }

    /// Whether leaving should ask "Save your changes?": something changed that Save could keep. A new rule with
    /// nothing to match can't be saved, so Back just leaves it (its Save would only say what's missing).
    pub fn worth_asking(&self) -> bool {
        match self.kind {
            Kind::Rule(None) => self.changed() && !self.text("value").is_empty(),
            _ => self.changed(),
        }
    }

    fn get(&self, key: &str) -> Option<&Field> {
        self.fields.iter().find(|f| f.key == key)
    }

    fn text(&self, key: &str) -> String {
        self.get(key)
            .map(|f| f.value.trim().to_string())
            .unwrap_or_default()
    }

    fn on(&self, key: &str) -> bool {
        self.get(key).is_some_and(Field::on)
    }

    fn chosen(&self, key: &str) -> i32 {
        self.get(key).map(|f| f.chosen).unwrap_or(0)
    }
}

/// Shows the open form.
pub fn show(win: &BookmarksWindow, st: &Ui) {
    let Some(f) = &st.form else { return };
    win.set_fm_title(
        w(match f.kind {
            Kind::Add { .. } => "bm_add_link",
            Kind::Change(_) => "bm_change_link",
            Kind::Smart(None) => "bm_new_smart",
            Kind::Smart(Some(_)) => "bm_change_smart",
            Kind::Rule(None) => "bm_new_rule",
            Kind::Rule(Some(_)) => "bm_change_rule",
            Kind::Server(true) => "bm_in_karakeep",
            Kind::Server(false) => "bm_in_linkwarden",
            Kind::Remind(_) => "bm_remind_me",
        })
        .into(),
    );
    win.set_fm_card(f.card.clone().into());
    win.set_fm_card_button(if f.card_link.is_empty() {
        SharedString::new()
    } else {
        w("bm_open_it").into()
    });
    win.set_fm_problem(SharedString::new());
    win.set_fm_fields(model(
        f.fields
            .iter()
            .map(|x| {
                let (h, m) = x.time;
                FormField {
                    kind: x.kind,
                    key: x.key.into(),
                    label: x.label.clone().into(),
                    value: x.value.clone().into(),
                    hint: x.hint.clone().into(),
                    options: strings(x.options.clone()),
                    chosen: x.chosen,
                    hour: (if h % 12 == 0 { 12 } else { h % 12 }).to_string().into(),
                    minute: format!("{m:02}").into(),
                    pm: h >= 12,
                    words: x.words.clone().into(),
                }
            })
            .collect(),
    ));
}

fn rows_for(st: &Ui, f: &mut Form) {
    let all = st.k.all();
    // a rule with no folder yet says so each time the rows are drawn again (after Add tags it went blank, so the
    // form looked changed and Back asked "Save your changes?")
    let folder_name = if matches!(f.kind, Kind::Rule(_)) && f.folder.is_empty() {
        w("bm_none_yet")
    } else {
        all.folder_name(&f.folder)
    };
    let tags = if f.tags.is_empty() {
        w("bm_none_yet")
    } else {
        f.tags.join(", ")
    };
    for x in &mut f.fields {
        match x.key {
            "folder" => x.value = folder_name.clone(),
            "tags" => x.value = tags.clone(),
            _ => {}
        }
    }
}

/// Add a link (`shared`: an address and title from the share sheet with Ask before saving on).
pub fn open_add(
    win: &BookmarksWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    shared: Option<(String, Option<String>)>,
    folder: Option<String>,
    reading: bool,
) {
    let all = st.k.all();
    let folder = folder.unwrap_or_else(|| bookmarks::save::quick_target(&all, &st.k.settings));
    let (url, title) = shared.unwrap_or_default();
    let copies = bookmarks::save::copies_for(
        all.folder(&folder),
        &st.k.settings,
        reading || st.k.settings.on("save.toReadingList"),
    );
    let mut f = Form::new(
        Kind::Add { reading },
        vec![
            Field::text("url", &w("bm_address"), &url, "https://"),
            Field::text(
                "title",
                &w("bm_title"),
                &title.unwrap_or_default(),
                &w("bm_title_hint"),
            ),
            Field::row("folder", &w("bm_folder"), ""),
            Field::row("tags", &w("bm_tags"), ""),
            Field {
                kind: 8,
                ..Field::text("note", &w("bm_note"), "", "")
            },
            Field::switch(
                "reading",
                &w("bm_add_to_reading_switch"),
                reading || st.k.settings.on("save.toReadingList"),
                "",
            ),
            Field::switch("copy", &w("bm_keep_copy"), copies, ""),
        ],
        &folder,
        Vec::new(),
    );
    rows_for(st, &mut f);
    st.form = Some(f);
    check_address(st);
    crate::push_place(win, st, Place::Form(Kind::Add { reading }));
    crate::show_place(win, st, phone);
}

/// Change link.
pub fn open_change(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let all = st.k.all();
    let Some(l) = all.link(id).cloned() else {
        return;
    };
    let me = st.k.me();
    let m = all.mine_for(&me, id);
    let mut f = Form::new(
        Kind::Change(id.into()),
        vec![
            Field::text("url", &w("bm_address"), &l.url, "https://"),
            Field::text("title", &w("bm_title"), &l.title, ""),
            Field::row("folder", &w("bm_folder"), ""),
            Field::row("tags", &w("bm_tags"), ""),
            Field {
                kind: 8,
                ..Field::text("note", &w("bm_note"), l.note.as_deref().unwrap_or(""), "")
            },
            Field::switch(
                "reading",
                &w("bm_add_to_reading_switch"),
                m.reading_list && !m.read,
                "",
            ),
        ],
        &l.folder,
        l.tags.clone(),
    );
    rows_for(st, &mut f);
    f.start = f.fields.clone();
    st.form = Some(f);
    crate::push_place(win, st, Place::Form(Kind::Change(id.into())));
    crate::show_place(win, st, phone);
}

/// A smart folder (new, or `id` changed).
pub fn open_smart(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, id: Option<&str>) {
    let s = id
        .and_then(|i| st.k.all().smart.iter().find(|x| x.id == i).cloned())
        .unwrap_or_default();
    let f = Form::new(
        Kind::Smart(id.map(str::to_string)),
        vec![
            Field::text("name", &w("bm_name"), &s.name, ""),
            Field::text(
                "search",
                &w("bm_its_search"),
                &s.search,
                "tag:cooking is:reading",
            ),
            Field {
                kind: 4,
                ..Field::text("help", &w("bm_search_words_help"), "", "")
            },
        ],
        UNSORTED,
        Vec::new(),
    );
    st.form = Some(f);
    // through push_place, so closing it opened from Settings comes back to Settings (Back went to Links)
    crate::push_place(win, st, Place::Form(Kind::Smart(id.map(str::to_string))));
    crate::show_place(win, st, phone);
}

/// A rule (new, or `id` changed).
pub fn open_rule(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, id: Option<&str>) {
    let r = id
        .and_then(|i| st.k.all().rules.iter().find(|x| x.id == i).cloned())
        .unwrap_or_default();
    let when = r.when.first().cloned().unwrap_or_default();
    let fields_of = ["site", "url", "title", "source"];
    let chosen = fields_of.iter().position(|x| *x == when.field).unwrap_or(0) as i32;
    let mut fields = vec![
        Field::text("name", &w("bm_name"), &r.name, ""),
        Field::chips(
            "when",
            &w("bm_rule_when"),
            vec![
                w("bm_when_site"),
                w("bm_when_url"),
                w("bm_when_title"),
                w("bm_when_source"),
            ],
            chosen,
        ),
        Field::text("value", &w("bm_rule_value"), &when.value, "taste.com.au"),
        Field {
            kind: 4,
            ..Field::text("then_label", &w("bm_rule_then"), "", "")
        },
        Field::row("folder", &w("bm_rule_put_in"), ""),
        Field::row("tags", &w("bm_rule_add_tags"), ""),
        Field::switch(
            "reading",
            &w("bm_rule_then_reading_s"),
            r.then.reading_list == Some(true),
            "",
        ),
        Field::switch(
            "favourite",
            &w("bm_rule_then_favourite_s"),
            r.then.favourite == Some(true),
            "",
        ),
        Field::switch(
            "copy",
            &w("bm_rule_then_copy_s"),
            r.then.copy == Some(true),
            "",
        ),
        Field::switch("on", &w("bm_rule_on"), r.on || id.is_none(), ""),
    ];
    if id.is_some() {
        fields.push(Field {
            kind: 4,
            ..Field::text("run_note", &w("bm_run_rule_note"), "", "")
        });
    }
    let mut f = Form::new(
        Kind::Rule(id.map(str::to_string)),
        fields,
        r.then.folder.as_deref().unwrap_or(""),
        r.then.tags.clone().unwrap_or_default(),
    );
    if f.folder.is_empty() {
        f.folder = String::new();
    }
    rows_for(st, &mut f);
    f.start = f.fields.clone();
    st.form = Some(f);
    // through push_place, so closing it opened from Settings comes back to Settings (Back went to Links)
    crate::push_place(win, st, Place::Form(Kind::Rule(id.map(str::to_string))));
    crate::show_place(win, st, phone);
}

/// Bring links in from a Karakeep or Linkwarden server.
pub fn open_server(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, karakeep: bool) {
    let f = Form::new(
        Kind::Server(karakeep),
        vec![
            Field::text("server", &w("bm_server_address"), "", "https://"),
            Field {
                kind: 1,
                ..Field::text("key", &w("bm_access_key"), "", "")
            },
            Field::switch("keep", &w("bm_keep_key"), false, &w("bm_keep_key_line")),
            Field {
                kind: 4,
                ..Field::text("note", &w("bm_server_note"), "", "")
            },
        ],
        UNSORTED,
        Vec::new(),
    );
    st.form = Some(f);
    crate::push_place(win, st, Place::Form(Kind::Server(karakeep)));
    crate::show_place(win, st, phone);
}

/// Remind me to read this: a day and a time.
pub fn open_remind(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let f = Form::new(
        Kind::Remind(id.into()),
        vec![
            Field::chips(
                "day",
                &w("bm_remind_day"),
                vec![w("bm_today"), w("bm_tomorrow"), w("bm_this_weekend")],
                1,
            ),
            Field {
                kind: 5,
                time: (8, 0),
                ..Field::text("time", &w("bm_remind_time"), "", "")
            },
        ],
        UNSORTED,
        Vec::new(),
    );
    st.form = Some(f);
    crate::push_place(win, st, Place::Form(Kind::Remind(id.into())));
    crate::show_place(win, st, phone);
}

/// The address field: "Tracking bits taken out", and the card when it's saved already.
fn check_address(st: &mut Ui) {
    let all = st.k.all();
    let settings = st.k.settings.clone();
    let Some(f) = st.form.as_mut() else { return };
    let editing = match &f.kind {
        Kind::Change(id) => Some(id.clone()),
        Kind::Add { .. } => None,
        _ => return,
    };
    let url = f.text("url");
    let (clean, changed) = bookmarks::save::clean_if_on(&url, &settings);
    if let Some(x) = f.fields.iter_mut().find(|x| x.key == "url") {
        x.words = if changed {
            w("bm_tracking_out")
        } else {
            String::new()
        };
    }
    f.card.clear();
    f.card_link.clear();
    if url.is_empty() {
        return;
    }
    let key = plenty_links::matchkey::match_key(&clean);
    if let Some(d) = bookmarks::save::duplicate_of(&all, &key, editing.as_deref()) {
        let zone = jiff::tz::TimeZone::system();
        f.card = fill(
            "bm_saved_this_on",
            &[
                &bookmarks::time::day_words(d.added, &zone),
                &all.folder_name(&d.folder),
            ],
        );
        f.card_link = d.id.clone();
    }
}

/// The card's Open it.
pub fn card_tapped(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(id) = st
        .form
        .as_ref()
        .map(|f| f.card_link.clone())
        .filter(|s| !s.is_empty())
    else {
        return;
    };
    st.form = None;
    st.places.pop();
    open(win, st, phone, Place::Link(id));
}

/// Words typed in a field.
pub fn set_text(win: &BookmarksWindow, st: &mut Ui, i: usize, t: &str) {
    let mut url = false;
    if let Some(x) = st.form.as_mut().and_then(|f| f.fields.get_mut(i)) {
        x.value = t.to_string();
        url = x.key == "url";
    }
    if url {
        check_address(st);
        if let Some(f) = &st.form {
            win.set_fm_card(f.card.clone().into());
            win.set_fm_card_button(if f.card_link.is_empty() {
                SharedString::new()
            } else {
                w("bm_open_it").into()
            });
        }
    }
}

/// A chip picked.
pub fn set_chip(win: &BookmarksWindow, st: &mut Ui, i: usize, j: usize) {
    if let Some(x) = st.form.as_mut().and_then(|f| f.fields.get_mut(i)) {
        x.chosen = j as i32;
    }
    show(win, st);
}

/// A switch.
pub fn set_switch(win: &BookmarksWindow, st: &mut Ui, i: usize, on: bool) {
    if let Some(x) = st.form.as_mut().and_then(|f| f.fields.get_mut(i)) {
        x.value = if on { "on".into() } else { String::new() };
    }
    let _ = win;
}

/// A time's hour or minute stepped (`which` 0 hour, 1 minute).
pub fn step_time(win: &BookmarksWindow, st: &mut Ui, i: usize, which: i32, by: i32) {
    if let Some(x) = st.form.as_mut().and_then(|f| f.fields.get_mut(i)) {
        let (h, m) = x.time;
        x.time = if which == 0 {
            ((h + i64::from(by)).rem_euclid(24), m)
        } else {
            (h, (m + i64::from(by) * 5).rem_euclid(60))
        };
    }
    show(win, st);
}

/// am or pm.
pub fn set_half(win: &BookmarksWindow, st: &mut Ui, i: usize, pm: bool) {
    if let Some(x) = st.form.as_mut().and_then(|f| f.fields.get_mut(i)) {
        let (h, m) = x.time;
        x.time = (if pm { h % 12 + 12 } else { h % 12 }, m);
    }
    show(win, st);
}

/// A row that opens a choice (Folder, Tags).
pub fn open_field(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, i: usize) {
    let Some(key) = st
        .form
        .as_ref()
        .and_then(|f| f.fields.get(i))
        .map(|x| x.key)
    else {
        return;
    };
    match key {
        "folder" => {
            let (names, ids) = screens::folder_choices(&st.k.all());
            let now = st
                .form
                .as_ref()
                .map(|f| f.folder.clone())
                .unwrap_or_default();
            let i = ids.iter().position(|x| *x == now).unwrap_or(0);
            st.typing = ids.join("\u{1f}");
            crate::choose(win, st, "form_folder", &w("bm_folder"), names, i);
        }
        "tags" => {
            let tags = st.form.as_ref().map(|f| f.tags.clone()).unwrap_or_default();
            open_tags(win, st, phone, "form", tags);
        }
        _ => {}
    }
}

/// The form's folder chosen (from `screens::chose_own`).
pub fn folder_chosen(win: &BookmarksWindow, st: &mut Ui, i: usize) {
    let ids: Vec<String> = st.typing.split('\u{1f}').map(str::to_string).collect();
    let Some(to) = ids.get(i).cloned() else {
        return;
    };
    let mut f = match st.form.take() {
        Some(f) => f,
        None => return,
    };
    f.folder = to;
    if matches!(f.kind, Kind::Add { .. }) {
        let all = st.k.all();
        let reading = f.on("reading");
        let copies = bookmarks::save::copies_for(all.folder(&f.folder), &st.k.settings, reading);
        if let Some(x) = f.fields.iter_mut().find(|x| x.key == "copy") {
            x.value = if copies { "on".into() } else { String::new() };
        }
    }
    rows_for(st, &mut f);
    st.form = Some(f);
    show(win, st);
}

/// The tag picker, for `what` (`form`, `link:<id>`, `many:<ids>`).
pub fn open_tags(
    win: &BookmarksWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    tags: Vec<String>,
) {
    st.tags = tags;
    st.tags_for = what.to_string();
    win.set_tp_text(SharedString::new());
    crate::push_place(win, st, Place::Tags);
    crate::show_place(win, st, phone);
}

/// A suggestion picked.
pub fn tag_pick(win: &BookmarksWindow, st: &mut Ui, i: usize) {
    let s: Vec<String> = win
        .get_tp_suggestions()
        .iter()
        .map(|x| x.to_string())
        .collect();
    if let Some(t) = s.get(i) {
        st.tags.push(t.clone());
        st.tags = bookmarks::tags::tidy(&st.tags);
    }
    win.set_tp_text(SharedString::new());
    screens::show_tag_picker(win, st);
}

/// "Add 'cooking'".
pub fn tag_add(win: &BookmarksWindow, st: &mut Ui) {
    let t = win.get_tp_text().to_string();
    if !t.trim().is_empty() {
        st.tags.push(t);
        st.tags = bookmarks::tags::tidy(&st.tags);
    }
    win.set_tp_text(SharedString::new());
    screens::show_tag_picker(win, st);
}

/// Done with the tag picker: the tags go where they were for.
pub fn tags_done(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let typed = win.get_tp_text().to_string();
    if !typed.trim().is_empty() {
        st.tags.push(typed);
    }
    let tags = bookmarks::tags::tidy(&st.tags);
    let what = st.tags_for.clone();
    if let Some(Place::Tags) = st.places.last() {
        st.places.pop();
    }
    if what == "form" {
        if let Some(mut f) = st.form.take() {
            f.tags = tags;
            rows_for(st, &mut f);
            st.form = Some(f);
        }
    } else if let Some(id) = what.strip_prefix("link:") {
        act::set_tags(&st.k, phone, id, &tags);
    } else if let Some(ids) = what.strip_prefix("many:") {
        let ids: Vec<String> = ids
            .split(',')
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();
        act::add_tags(&st.k, phone, &ids, &tags);
        st.selected.clear();
        win.set_selecting(false);
        say(win, &w("bm_tags_added"), false);
    }
    crate::show_place(win, st, phone);
}

/// Save.
pub fn save(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(f) = st.form.clone() else { return };
    match &f.kind {
        Kind::Add { .. } => {
            let url = f.text("url");
            if bookmarks::save::shared_links(&url).is_empty() {
                win.set_fm_problem(w("bm_address_needed").into());
                return;
            }
            let input = Input {
                url: bookmarks::save::shared_links(&url)
                    .into_iter()
                    .next()
                    .unwrap_or(url),
                title: Some(f.text("title")).filter(|t| !t.is_empty()),
                folder: Some(f.folder.clone()),
                tags: f.tags.clone(),
                note: Some(f.text("note")).filter(|t| !t.is_empty()),
                reading_list: Some(f.on("reading")),
                copy: Some(f.on("copy")),
            };
            let again = !f.card_link.is_empty() && f.changed() && st.asking == "again";
            if screens::save_link(win, st, phone, &input, again) {
                st.form = None;
                st.places.pop();
                crate::show_place(win, st, phone);
            }
        }
        Kind::Change(id) => {
            let Some(mut l) = st.k.all().link(id).cloned() else {
                return;
            };
            let url = f.text("url");
            let (clean, changed) = bookmarks::save::clean_if_on(&url, &st.k.settings);
            if changed {
                l.original_url = Some(url);
            }
            l.url = clean;
            l.title = Some(f.text("title"))
                .filter(|t| !t.is_empty())
                .unwrap_or_else(|| l.url.clone());
            l.folder = f.folder.clone();
            l.tags = f.tags.clone();
            l.note = Some(f.text("note")).filter(|t| !t.is_empty());
            let _ = act::change(&st.k, phone, &l);
            let me = st.k.me();
            let m = st.k.all().mine_for(&me, id);
            if (m.reading_list && !m.read) != f.on("reading") {
                act::set_reading(&st.k, phone, id, f.on("reading"));
            }
            st.form = None;
            st.places.pop();
            say(win, &w("bm_saved"), false);
            crate::show_place(win, st, phone);
        }
        Kind::Smart(id) => {
            let name = f.text("name");
            if name.is_empty() {
                win.set_fm_problem(w("bm_name_needed").into());
                return;
            }
            act::put_smart(
                &mut st.k,
                phone,
                &crate::prefix(phone),
                id.as_deref(),
                &name,
                &f.text("search"),
            );
            st.form = None;
            st.places.pop();
            crate::show_place(win, st, phone);
        }
        Kind::Rule(id) => {
            let value = f.text("value");
            if value.is_empty() {
                win.set_fm_problem(w("bm_rule_value_needed").into());
                return;
            }
            let field = ["site", "url", "title", "source"]
                .get(f.chosen("when").max(0) as usize)
                .copied()
                .unwrap_or("site");
            let mut rule = id
                .as_deref()
                .and_then(|i| st.k.all().rules.iter().find(|x| x.id == i).cloned())
                .unwrap_or_default();
            rule.name = f.text("name");
            rule.on = f.on("on");
            rule.when = vec![When {
                field: field.into(),
                op: if field == "site" || field == "source" {
                    "is".into()
                } else {
                    "contains".into()
                },
                value,
            }];
            rule.then = Then {
                folder: Some(f.folder.clone()).filter(|x| !x.is_empty()),
                tags: Some(f.tags.clone()).filter(|t| !t.is_empty()),
                reading_list: f.on("reading").then_some(true),
                favourite: f.on("favourite").then_some(true),
                copy: f.on("copy").then_some(true),
            };
            let rid = act::put_rule(&mut st.k, phone, &crate::prefix(phone), &rule);
            st.form = None;
            st.places.pop();
            if id.is_some() {
                rule.id = rid;
                let n = act::run_rule(&st.k, phone, &rule);
                if n > 0 {
                    say(win, &fill("bm_changed_n", &[&n.to_string()]), false);
                }
            }
            crate::show_place(win, st, phone);
            if win.get_screen() == 1 {
                crate::settings::show_settings(win, st, phone);
            }
        }
        Kind::Server(karakeep) => {
            let server = f.text("server");
            let key = f.text("key");
            if !server.starts_with("https://") && !server.starts_with("http://") {
                win.set_fm_problem(w("bm_server_needed").into());
                return;
            }
            st.form = None;
            st.places.pop();
            crate::show_place(win, st, phone);
            crate::settings::import_server(win, st, phone, *karakeep, &server, &key);
        }
        Kind::Remind(id) => {
            let (h, m) = f.get("time").map(|x| x.time).unwrap_or((8, 0));
            let zone = bookmarks_logic::phone::tz(phone);
            let today = bookmarks::time::date_of(phone.now(), &zone);
            let days = match f.chosen("day") {
                0 => 0,
                1 => 1,
                _ => {
                    let wd = i64::from(today.weekday().to_monday_one_offset());
                    (6 - wd).rem_euclid(7)
                }
            };
            let at = today
                .checked_add(jiff::Span::new().days(days))
                .ok()
                .and_then(|d| d.at(h as i8, m as i8, 0, 0).to_zoned(zone).ok())
                .map(|z| z.timestamp().as_millisecond())
                .unwrap_or(phone.now() + bookmarks::time::DAY);
            let title =
                st.k.all()
                    .link(id)
                    .map(|l| l.title.clone())
                    .unwrap_or_default();
            act::remind(&st.k, phone, id, at, &title);
            phone.ask("notifications");
            st.form = None;
            st.places.pop();
            say(win, &w("bm_reminder_set"), false);
            crate::show_place(win, st, phone);
        }
    }
}
