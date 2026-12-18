//! Plenty Bookmarks in Rust (design handover 1.0.0): the screens wired to the app logic (`bookmarks-logic`), the
//! engine (`bookmarks`) and Plenty Core's pieces. The phone is reached only through [`AppPhone`] (the shell on
//! Android).

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use bookmarks_logic::keep::Kept;
use bookmarks_logic::phone::{jobs, Net, Phone};
use bookmarks_logic::{fill, w, ACCENT, BAR};
use plenty_ui::settings::Page;
use plenty_ui::shared::{Ctx, Nav, Shared};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

// Slint's generated code isn't held to the app's lints
#[allow(
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    missing_docs
)]
mod ui {
    slint::include_modules!();
}
pub use ui::*;

plenty_ui::slint_glue!(BookmarksWindow, app_icon);
plenty_ui::colour_glue!(BookmarksWindow, 11);
plenty_ui::lock_glue!(BookmarksWindow);
plenty_ui::join_glue!(BookmarksWindow);

#[cfg(target_os = "android")]
mod android;
mod forms;
mod screens;
mod settings;

/// Bookmarks' own icons: none beyond Plenty Core's set (its Bookmarks icons are in Core, handover §12.1 #8).
fn app_icon(_name: &str) -> Option<&'static [u8]> {
    None
}

/// The app's own icon, for the Settings header card.
const APP_ICON: &[u8] = include_bytes!("../ui/logo.svg");

/// What the screens need from the phone besides what the logic needs (the shell on Android).
pub trait AppPhone: Phone {
    /// Opens a link in the phone's browser.
    fn open_link(&self, _url: &str) {}
    /// One of Android's own settings pages (`notifications`, `app`).
    fn open_system(&self, _page: &str) {}
    /// Hide from screenshots.
    fn secure_screen(&self, _on: bool) {}
    /// Asks for a permission (`notifications`).
    fn ask(&self, _permission: &str) {}
    /// Notifications are allowed.
    fn notifications_allowed(&self) -> bool {
        true
    }
    /// The phone's own dark mode is on.
    fn phone_dark(&self) -> bool {
        true
    }
    /// The phone's region.
    fn country(&self) -> String {
        "AU".into()
    }
    /// Plenty Connect's client, when the shell has one.
    fn client(&self) -> Option<Arc<plenty_sync::Client>> {
        None
    }
    /// This phone's name (for joining).
    fn device_name(&self) -> String {
        "Phone".into()
    }
    /// The network (details, copies, checks, imports from a server).
    fn net(&self) -> Option<Arc<dyn Net>> {
        None
    }
    /// On Wi-Fi now.
    fn on_wifi(&self) -> bool {
        true
    }
    /// Saves a file where the person chooses (Android's "create a document" picker): whether it was written.
    fn save_file(
        &self,
        _name: &str,
        _mime: &str,
        _bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        then(false);
    }
    /// This phone's address on the Wi-Fi and the app's package, for Send to a device nearby; None off the Wi-Fi.
    fn nearby(&self) -> Option<(String, String)> {
        None
    }
    /// Android's share sheet with files: (name, type, bytes) each.
    fn share_files(&self, _files: &[(String, String, Vec<u8>)]) -> Result<(), String> {
        Err(w("plenty_move_failed"))
    }
    /// Android's share sheet with words (a link).
    fn share_text(&self, _title: &str, _text: &str) {}
    /// Copies words to the clipboard.
    fn copy_text(&self, _text: &str) {}
    /// What's on the clipboard.
    fn paste_text(&self) -> Option<String> {
        None
    }
    /// Opens one file the person picks: its bytes.
    fn pick_file(&self, _mime: &str, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        then(None);
    }
    /// Opens a kept file in another app (a PDF copy in the phone's PDF viewer).
    fn open_file(&self, _name: &str, _mime: &str, _bytes: &[u8]) {}
    /// Android's fingerprint prompt for App lock.
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(bool) + Send>) {
        then(false);
    }
    /// The fingerprint, face or PIN for one locked folder (Android's own prompt).
    fn unlock(&self, _title: &str, then: Box<dyn FnOnce(bool) + Send>) {
        then(true);
    }
    /// Asks the home screen to place a widget (`folder` or `reading`).
    fn add_widget(&self, _which: &str) -> bool {
        false
    }
    /// Where the app was opened (a tile, a shortcut, a widget), once.
    fn opened_at(&self) -> Option<String> {
        None
    }
    /// Words shared to the app (the share sheet), once: (text, subject, to the reading list).
    fn opened_shared(&self) -> Option<(String, Option<String>, bool)> {
        None
    }
    /// Sets the icon's shortcuts.
    fn set_shortcuts(&self) {}
    /// A link to a device nearby (Plenty Core 0.33.0's `nearby::send_text`): the QR code's words and the line under
    /// it, or None when it can't be offered.
    fn send_nearby(&self, _title: &str, _url: &str) -> Option<(String, String)> {
        None
    }
    /// The join link the app was opened with (`plentyconnect://join?…`), if any.
    fn join_link_opened(&self) -> Option<String> {
        None
    }
    /// Plenty Core's join flow's phone side (the shell's `ShellJoin`, with Bookmarks' own join).
    fn join_host(&self) -> Option<Rc<dyn plenty_ui::join_start::Host>> {
        None
    }
    /// Send feedback's details: (Android's version, its API level, the phone's maker and model).
    fn about_phone(&self) -> (String, i32, String) {
        ("?".into(), 0, String::new())
    }
    /// The privacy round's settings applied; a proxy's problem.
    fn privacy_apply(&self, _shared: &Shared) -> Option<String> {
        None
    }
    /// What Privacy and security and About show of the privacy round.
    fn privacy(&self, _now: i64) -> plenty_ui::privacy::Privacy {
        plenty_ui::privacy::Privacy::default()
    }
    /// What this app sent's Clear this list.
    fn clear_sent(&self) {}
    /// Other ways to sync's state, for its pages.
    fn other_sync_status(&self) -> Option<plenty_ui::settings::OtherSync> {
        None
    }
    /// Pairs with another phone (as Little Joey's).
    fn pair(
        &self,
        _scanned: Option<String>,
        _show: Box<dyn Fn(String) + Send + Sync>,
        _check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        _stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
        then: Box<dyn FnOnce(Result<String, String>) + Send>,
    ) {
        then(Err(w("plenty_sync_no_wifi")));
    }
    /// A sync with the paired phones now.
    fn other_sync(&self, _manual: bool, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Scans a QR code with the camera: its text.
    fn scan_code(&self, _prompt: &str, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Unpairs the paired phone at `row`.
    fn unpair(&self, _row: usize) {}
    /// Picks a folder (kept across restarts): its address.
    fn pick_folder(&self, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Writes a backup into the folder the person picked.
    fn backup_to_folder(&self, _k: &Kept, _tree: &str) -> Result<(), String> {
        Ok(())
    }
}

thread_local! {
    /// The window, for answers that come back later on the screen's thread.
    static WINDOW: RefCell<Option<slint::Weak<BookmarksWindow>>> = const { RefCell::new(None) };
    /// The state and the phone, for answers that come back later (a picked file, a fetch).
    static STATE: RefCell<Option<(St, Rc<dyn AppPhone>)>> = const { RefCell::new(None) };
}

/// The window, while the app is open.
pub(crate) fn window() -> Option<BookmarksWindow> {
    WINDOW.with(|w| w.borrow().as_ref().and_then(|w| w.upgrade()))
}

/// Runs `f` with the state and the phone (on the screen's thread), unless something else has the state.
pub(crate) fn with_state(f: impl FnOnce(&mut Ui, &dyn AppPhone)) {
    let got = STATE.with(|s| s.borrow().as_ref().map(|(st, p)| (st.clone(), p.clone())));
    if let Some((st, phone)) = got {
        if let Ok(mut s) = st.try_borrow_mut() {
            f(&mut s, phone.as_ref());
        }
    }
}

/// Later on the screen's thread, with the window and the state.
pub(crate) fn later(f: impl FnOnce(&BookmarksWindow, &mut Ui, &dyn AppPhone) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        let Some(win) = window() else { return };
        with_state(|st, phone| f(&win, st, phone));
    });
}

/// The person on this phone as Plenty Connect knows them, if joined.
pub(crate) fn joined(phone: &dyn AppPhone) -> Option<(String, String)> {
    let c = phone.client().filter(|c| c.is_joined())?;
    Some((c.person_id()?, c.person_name().unwrap_or_default()))
}

/// The start of every id this phone makes (the server's device prefix once joined).
pub(crate) fn prefix(phone: &dyn AppPhone) -> String {
    phone.client().and_then(|c| c.prefix()).unwrap_or_default()
}

/// What Undo puts right.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Undo {
    /// Links just saved go again.
    Saved(Vec<String>),
    /// Things just deleted come back.
    Deleted(Vec<String>),
}

/// What a menu's rows do.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Menu {
    /// The action of each row, in order.
    pub actions: Vec<String>,
}

/// Where Back goes from each screen: the screens opened, newest last.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// A link's screen.
    Link(String),
    /// The reader.
    Reader(String),
    /// A folder.
    Folder(String),
    /// A smart folder (its search).
    Smart(String),
    /// A page of the app's own (`cleanup`, `tags`, a review list…).
    Page(String),
    /// A form.
    Form(forms::Kind),
    /// Search.
    Search,
    /// The tag picker.
    Tags,
}

/// Everything the screens keep while the app is open.
pub struct Ui {
    k: Kept,
    nav: Nav,
    shared: Shared,
    /// What Undo puts right.
    undo: Option<Undo>,
    /// The screens opened over the tabs, newest last.
    places: Vec<Place>,
    /// Links (or folders) selected.
    selected: Vec<String>,
    /// The open menu.
    menu: Menu,
    /// What a question is about.
    asking: String,
    /// What typed words are for.
    typing: String,
    /// The join link last opened with, so it opens Join Plenty Connect once.
    join_link_seen: String,
    /// A link shows beside the Links list (a wide screen).
    beside: bool,
    /// The ⋮ tapped is the link's beside the list.
    side_more: bool,
    /// The open form.
    form: Option<forms::Form>,
    /// The tag picker's tags, and what they're for.
    tags: Vec<String>,
    tags_for: String,
    /// Search: the words, and the chip.
    search: String,
    /// The Links tab's sort and show-as, the folder's tag chip.
    sort: String,
    /// Locked folders open now.
    opened: plenty_ui::locked::Opened,
    /// The share sheet's places and people.
    share: Option<plenty_ui::share::Sheet>,
    share_folder: String,
    /// The places over the tabs were opened from Settings: closing the last one goes back there.
    over_settings: bool,
    /// The reader's last kept progress (ms).
    read_kept: i64,
}

impl Ui {
    fn ctx(&self, phone: &dyn AppPhone) -> Ctx {
        Ctx {
            app: bookmarks_logic::pages::app(),
            bar: BAR,
            accent: ACCENT,
            phone_country: phone.country(),
            phone_first_day: None,
            today: {
                let d = bookmarks::time::date_of(phone.now(), &bookmarks_logic::phone::tz(phone));
                (i32::from(d.year()), d.month() as u32, d.day() as u32)
            },
            licence: "GPL-3.0".into(),
            credits: bookmarks_logic::pages::credits(),
            internet: true,
            your_data: bookmarks_logic::pages::your_data(),
            lock: {
                let l = self.lock();
                (l.on, l.after_ms)
            },
            online: bookmarks_logic::pages::online(&self.k.settings),
            privacy: phone.privacy(phone.now()),
        }
    }

    fn page(&self, phone: &dyn AppPhone) -> Page {
        let s = &self.k.settings;
        let all = self.k.all();
        let rules: Vec<(bookmarks::model::Rule, String)> = all
            .rules
            .iter()
            .map(|r| {
                (
                    r.clone(),
                    bookmarks::rules::words(r, &|f| all.folder_name(f)),
                )
            })
            .collect();
        let folders: Vec<(String, String)> = all
            .folders
            .iter()
            .map(|f| (f.id.clone(), all.folder_name(&f.id)))
            .collect();
        let (_, _, _, bytes) = bookmarks_logic::data::stored(&self.k);
        let last = s.num("checks.last");
        let x = bookmarks_logic::pages::Extra {
            rules: &rules,
            folders: &folders,
            space: fill(
                "bm_space_mb",
                &[&format!("{:.1}", bytes as f64 / 1_048_576.0)],
            ),
            last_check: if last > 0 {
                bookmarks::time::day_words(last, &bookmarks_logic::phone::tz(phone))
            } else {
                String::new()
            },
            has_password: bookmarks_logic::lock::has_password(&self.k),
        };
        self.nav
            .page(&self.shared, &self.ctx(phone), &|id| match id {
                plenty_ui::settings::ids::CONNECT => Some(settings::connect_page(phone)),
                plenty_ui::settings::ids::BACKUPS => Some(settings::backups_page(self, phone)),
                plenty_ui::settings::ids::PERMISSIONS => Some(settings::permissions_page(phone)),
                other => settings::other_sync_page(phone, other)
                    .or_else(|| bookmarks_logic::pages::own_page(other, s, &x)),
            })
    }

    /// App lock, kept beside the shared settings.
    fn lock(&self) -> plenty_ui::lock::Lock {
        plenty_ui::lock::Lock::from_prefs(&self.k.state.shared)
    }

    /// Keeps the shared settings and App lock.
    fn keep_prefs(&mut self, lock: Option<&plenty_ui::lock::Lock>) {
        let l = lock.cloned().unwrap_or_else(|| self.lock());
        let mut m = self.shared.to_prefs();
        m.extend(l.to_prefs());
        self.k.state.shared = m;
        let _ = self.k.save();
    }

    /// The person on this phone.
    fn me(&mut self, phone: &dyn AppPhone) -> String {
        bookmarks_logic::act::me(&mut self.k, phone, joined(phone).map(|(id, _)| id))
    }

    /// Folders hidden now: locked ones that aren't open (and, by the setting, even open ones from search).
    fn hidden(&self, phone: &dyn AppPhone, for_search: bool) -> HashSet<String> {
        let all = self.k.all();
        let open = if self.k.key.is_some() {
            self.opened.open_now(phone.now())
        } else {
            HashSet::new()
        };
        bookmarks::search::hidden_folders(
            &all,
            &open,
            for_search && self.k.settings.on("lock.hideFromSearch"),
        )
    }

    /// Shared folders' ids (as the store says).
    fn shared_folders(&self) -> HashSet<String> {
        self.k
            .all()
            .folders
            .iter()
            .filter(|f| {
                let (_, share) = self.k.share_of(&f.id);
                !share.is_empty() && share != "private"
            })
            .map(|f| f.id.clone())
            .collect()
    }
}

type St = Rc<RefCell<Ui>>;

pub(crate) fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

pub(crate) fn strings(v: Vec<String>) -> ModelRc<SharedString> {
    model(v.into_iter().map(SharedString::from).collect())
}

pub(crate) fn icon(name: &str) -> slint::Image {
    app_icon(name)
        .or_else(|| plenty_ui::icons::svg(name))
        .and_then(|b| slint::Image::load_from_svg_data(b).ok())
        .unwrap_or_default()
}

fn tabs() -> ModelRc<Tab> {
    model(vec![
        Tab {
            label: w("bm_tab_links").into(),
            icon: icon("link"),
            action: false,
        },
        Tab {
            label: w("bm_tab_folders").into(),
            icon: icon("folder"),
            action: false,
        },
        Tab {
            label: w("bm_tab_reading").into(),
            icon: icon("book"),
            action: false,
        },
    ])
}

/// Where the background threads open what's kept, and the phone's zone (set at start).
static BG: std::sync::OnceLock<(std::path::PathBuf, String)> = std::sync::OnceLock::new();
/// One background change at a time.
static BG_ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The phone as a background thread sees it: the clock, the zone and the folder (jobs are asked for on the screen's
/// thread afterwards).
struct BgPhone {
    dir: std::path::PathBuf,
    zone: String,
}

impl Phone for BgPhone {
    fn now(&self) -> i64 {
        now_ms()
    }
    fn zone(&self) -> String {
        self.zone.clone()
    }
    fn seed(&self) -> u64 {
        (now_ms() as u64).rotate_left(29) ^ 0x9E37_79B9
    }
    fn data_dir(&self) -> Option<std::path::PathBuf> {
        Some(self.dir.clone())
    }
}

/// Runs `f` away from the screen with its own opening of what's kept.
pub(crate) fn with_kept<R>(f: impl FnOnce(&Kept, &dyn Phone) -> R) -> Option<R> {
    with_kept_mut(|k, p| f(k, p))
}

/// [`with_kept`], with what's kept open for changes.
pub(crate) fn with_kept_mut<R>(f: impl FnOnce(&mut Kept, &dyn Phone) -> R) -> Option<R> {
    let (dir, zone) = BG.get()?.clone();
    let _one = BG_ONE.lock().ok()?;
    let mut k = Kept::open(&dir).ok()?;
    let p = BgPhone { dir, zone };
    Some(f(&mut k, &p))
}

/// The look: the person's theme.
pub(crate) fn apply_look(win: &BookmarksWindow, st: &Ui, phone: &dyn AppPhone) {
    apply_theme(win, &st.shared.choices, phone.phone_dark(), BAR, ACCENT);
}

/// A message at the bottom; `undo` offers Undo.
pub(crate) fn say(win: &BookmarksWindow, text: &str, undo: bool) {
    win.set_message_undo(undo);
    win.set_message_action(w("undo").into());
    win.set_message(text.into());
}

/// A message with its own button ("Saved to Recipes · Change").
pub(crate) fn say_with(win: &BookmarksWindow, text: &str, button: &str) {
    win.set_message_undo(true);
    win.set_message_action(button.into());
    win.set_message(text.into());
}

/// Everything on the tabs, again.
pub(crate) fn refresh(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    apply_look(win, st, phone);
    screens::show_tabs(win, st, phone);
    match st.places.last().cloned() {
        Some(Place::Link(id)) => screens::show_link(win, st, phone, &id),
        Some(Place::Folder(id)) => screens::show_folder(win, st, phone, &id),
        Some(Place::Smart(id)) => screens::show_smart(win, st, phone, &id),
        Some(Place::Page(id)) => screens::show_page(win, st, phone, &id),
        Some(Place::Search) => screens::show_search(win, st, phone),
        _ => {}
    }
}

/// Opens a place over the tabs.
pub(crate) fn open(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone, place: Place) {
    if st.places.last() != Some(&place) {
        push_place(win, st, place);
    }
    show_place(win, st, phone);
}

/// Puts a place on top. The first one opened over Settings brings Settings back when it closes (the page it was
/// opened from, not the tabs).
pub(crate) fn push_place(win: &BookmarksWindow, st: &mut Ui, place: Place) {
    if st.places.is_empty() {
        st.over_settings = win.get_screen() == 1;
    }
    st.places.push(place);
}

/// Shows the newest place (or the tabs).
pub(crate) fn show_place(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    win.set_selecting(false);
    st.selected.clear();
    match st.places.last().cloned() {
        None if st.over_settings => {
            st.over_settings = false;
            win.set_screen(1);
            settings::show_settings(win, st, phone);
        }
        None => {
            st.beside = false;
            win.set_side_open(false);
            win.set_screen(0);
            refresh(win, st, phone);
        }
        // a link chosen on a wide Links tab stays beside the list (Plenty Core 0.33.0's two columns)
        Some(Place::Link(id)) if st.beside && st.places.len() == 1 => {
            win.set_screen(0);
            win.set_side_empty(w("bm_side_empty").into());
            win.set_side_open(true);
            screens::show_link(win, st, phone, &id);
        }
        Some(Place::Link(id)) => {
            win.set_screen(3);
            screens::show_link(win, st, phone, &id);
        }
        Some(Place::Reader(id)) => {
            win.set_screen(4);
            screens::show_reader(win, st, phone, &id);
        }
        Some(Place::Folder(id)) => {
            win.set_screen(5);
            screens::show_folder(win, st, phone, &id);
        }
        Some(Place::Smart(id)) => {
            win.set_screen(5);
            screens::show_smart(win, st, phone, &id);
        }
        Some(Place::Page(id)) => {
            win.set_screen(7);
            screens::show_page(win, st, phone, &id);
        }
        Some(Place::Form(_)) => {
            win.set_screen(8);
            forms::show(win, st);
        }
        Some(Place::Search) => {
            win.set_screen(9);
            screens::show_search(win, st, phone);
        }
        Some(Place::Tags) => {
            win.set_screen(10);
            screens::show_tag_picker(win, st);
        }
    }
}

/// Back from the newest place: a form with changes asks first.
pub(crate) fn back(win: &BookmarksWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if let Some(Place::Form(_)) = st.places.last() {
        if st.form.as_ref().is_some_and(forms::Form::worth_asking) {
            ask(
                win,
                st,
                "leave_form",
                &w("plenty_core_save_changes"),
                "",
                &w("bm_save"),
                &w("bm_dont_save"),
                false,
            );
            return;
        }
        st.form = None;
    }
    if let Some(Place::Reader(id)) = st.places.last().cloned() {
        screens::keep_progress(win, st, phone, &id, true);
    }
    if let Some(Place::Tags) = st.places.last() {
        forms::tags_done(win, st, phone);
        return;
    }
    st.places.pop();
    show_place(win, st, phone);
}

/// A question; the answer goes to `screens::asked` with `about`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ask(
    win: &BookmarksWindow,
    st: &mut Ui,
    about: &str,
    title: &str,
    text: &str,
    yes: &str,
    no: &str,
    danger: bool,
) {
    st.asking = about.to_string();
    win.set_ask_title(title.into());
    win.set_ask_text(text.into());
    win.set_ask_yes(yes.into());
    win.set_ask_no(no.into());
    win.set_ask_danger(danger);
    win.set_dialog(9);
}

/// A menu (⋮, sort, +): (action, words, ticked, danger) rows.
pub(crate) fn menu(
    win: &BookmarksWindow,
    st: &mut Ui,
    rows: Vec<(&str, String, bool, bool)>,
    at_action: bool,
) {
    st.menu = Menu {
        actions: rows.iter().map(|(a, ..)| (*a).to_string()).collect(),
    };
    win.set_menu_items(model(
        rows.into_iter()
            .map(|(_, t, ticked, danger)| MenuItem {
                title: t.into(),
                line: SharedString::new(),
                ticked,
                danger,
            })
            .collect(),
    ));
    win.set_menu_at_action(at_action);
    win.set_dialog(2);
}

/// Words to type (rename, a new folder's name).
pub(crate) fn type_words(
    win: &BookmarksWindow,
    st: &mut Ui,
    about: &str,
    title: &str,
    label: &str,
    text: &str,
) {
    st.typing = about.to_string();
    win.set_type_title(title.into());
    win.set_type_label(label.into());
    win.set_type_text(text.into());
    win.set_type_problem(SharedString::new());
    win.set_dialog(13);
}

/// A choice from a list (Move to a folder, Sort): the answer goes to `screens::chose_own`.
pub(crate) fn choose(
    win: &BookmarksWindow,
    st: &mut Ui,
    about: &str,
    title: &str,
    options: Vec<String>,
    chosen: usize,
) {
    st.asking = about.to_string();
    st.nav.choosing = None;
    win.set_choice_title(title.into());
    win.set_choice_options(strings(options));
    win.set_choice_index(chosen as i32);
    win.set_dialog(1);
}

/// Starts the app on `win`.
pub fn run(win: &BookmarksWindow, phone: Rc<dyn AppPhone>) {
    let dir = phone
        .data_dir()
        .unwrap_or_else(|| std::env::temp_dir().join("bookmarks"));
    let Ok(k) = Kept::open(&dir) else {
        phone.log("start: the store couldn't open");
        return;
    };
    let _ = BG.set((dir.clone(), phone.zone()));
    let shared = Shared::from_prefs(&k.state.shared);
    // the privacy round at the start (Plenty Core 0.33.0)
    let _ = phone.privacy_apply(&shared);
    let st: St = Rc::new(RefCell::new(Ui {
        k,
        nav: Nav::default(),
        shared,
        undo: None,
        places: Vec::new(),
        selected: Vec::new(),
        menu: Menu::default(),
        asking: String::new(),
        typing: String::new(),
        join_link_seen: String::new(),
        beside: false,
        side_more: false,
        form: None,
        tags: Vec::new(),
        tags_for: String::new(),
        search: String::new(),
        sort: "newest".into(),
        opened: plenty_ui::locked::Opened::default(),
        share: None,
        share_folder: String::new(),
        over_settings: false,
        read_kept: 0,
    }));
    screens::words(win);
    win.set_tabs(tabs());
    {
        let mut s = st.borrow_mut();
        phone.secure_screen(s.shared.hide_screens);
        s.sort = s.k.settings.text("links.sort");
        win.set_screen(if s.k.state.welcomed { 0 } else { 2 });
        refresh(win, &mut s, phone.as_ref());
    }
    if joined(phone.as_ref()).is_some() {
        phone.every(jobs::SYNC, 15);
        phone.run_job(jobs::SYNC, true);
    }
    wire(win, &st, &phone);
    STATE.with(|s| *s.borrow_mut() = Some((st.clone(), phone.clone())));
    WINDOW.with(|w| *w.borrow_mut() = Some(win.as_weak()));
    {
        let weak = win.as_weak();
        wire_colour(win, move |key, colour| {
            let Some(win) = weak.upgrade() else { return };
            with_state(|s, phone| {
                if key == "bm_folder_colour" {
                    screens::folder_colour(&win, s, phone, colour);
                    return;
                }
                s.shared
                    .set(key, &plenty_ui::settings::Value::Int(i64::from(colour)));
                s.keep_prefs(None);
                apply_look(&win, s, phone);
                settings::show_settings(&win, s, phone);
            });
        });
    }
    {
        let (st_get, st_put, w2, p2) = (st.clone(), st.clone(), win.as_weak(), phone.clone());
        wire_lock(
            win,
            move || st_get.try_borrow().map(|s| s.lock()).unwrap_or_default(),
            move |lock, outcome| {
                let Ok(mut s) = st_put.try_borrow_mut() else {
                    return;
                };
                s.keep_prefs(Some(&lock));
                if let Some(win) = w2.upgrade() {
                    if let Some(plenty_ui::lock::Outcome::On(said)) = outcome {
                        win.set_message(said.as_str().into());
                    }
                    if win.get_screen() == 1 {
                        settings::show_settings(&win, &mut s, p2.as_ref());
                    }
                }
            },
            {
                let p3 = phone.clone();
                move |then| p3.ask_fingerprint(then)
            },
        );
    }
    phone.set_shortcuts();
    {
        let mut s = st.borrow_mut();
        let lock = s.lock();
        if lock.locks(phone.now()) {
            open_lock(win, plenty_ui::lock::Purpose::Open, &lock);
        }
        screens::opened(win, &mut s, phone.as_ref());
        bookmarks_logic::jobs::reminders(&s.k, phone.as_ref());
    }
    // what's shared to the app while it's open, the tile and shortcuts; locked folders lock again
    let timer = slint::Timer::default();
    {
        let (weak, st, phone) = (win.as_weak(), st.clone(), phone.clone());
        timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_secs(1),
            move || {
                let (Some(win), Ok(mut s)) = (weak.upgrade(), st.try_borrow_mut()) else {
                    return;
                };
                screens::opened(&win, &mut s, phone.as_ref());
                screens::tick(&win, &mut s, phone.as_ref());
            },
        );
    }
    std::mem::forget(timer);
}

fn wire(win: &BookmarksWindow, st: &St, phone: &Rc<dyn AppPhone>) {
    macro_rules! on {
        ($name:ident, |$w:ident, $s:ident, $p:ident $(, $a:ident : $t:ty)*| $body:block) => {{
            let (weak, st, phone) = (win.as_weak(), st.clone(), phone.clone());
            win.$name(move |$($a: $t),*| {
                let Some($w) = weak.upgrade() else { return Default::default() };
                let Ok(mut guard) = st.try_borrow_mut() else { return Default::default() };
                let $s: &mut Ui = &mut guard;
                let $p: &dyn AppPhone = phone.as_ref();
                $body
            });
        }};
    }
    on!(on_refresh, |win, st, phone| {
        refresh(&win, st, phone);
    });
    on!(on_side_more, |win, st, phone| {
        st.side_more = true;
        screens::more_tapped(&win, st, phone);
        st.side_more = false;
    });
    on!(on_back, |win, st, phone| {
        back(&win, st, phone);
    });
    on!(on_tab_chosen, |win, st, phone, i: i32| {
        st.beside = false;
        win.set_side_open(false);
        win.set_tab(i);
        st.places.clear();
        st.over_settings = false;
        win.set_screen(0);
        refresh(&win, st, phone);
    });
    on!(on_settings_opened, |win, st, phone| {
        st.nav = Nav::default();
        win.set_screen(1);
        settings::show_settings(&win, st, phone);
    });
    on!(on_undo, |win, st, phone| {
        screens::undo(&win, st, phone);
    });
    on!(on_add_tapped, |win, st, phone| {
        screens::add_tapped(&win, st, phone);
    });
    on!(on_more_tapped, |win, st, phone| {
        screens::more_tapped(&win, st, phone);
    });
    on!(on_sort_tapped, |win, st, phone| {
        screens::sort_tapped(&win, st, phone);
    });
    on!(on_search_opened, |win, st, phone, t: SharedString| {
        st.search = t.to_string();
        win.set_sr_text(t);
        win.set_sr_focus(win.get_sr_focus() + 1);
        open(&win, st, phone, Place::Search);
    });
    on!(on_row_tapped, |win, st, phone, id: SharedString| {
        screens::row_tapped(&win, st, phone, &id);
    });
    on!(on_row_held, |win, st, phone, id: SharedString| {
        screens::row_held(&win, st, phone, &id);
    });
    on!(on_links_chip_chosen, |win, st, phone, i: i32| {
        win.set_links_chip(i);
        screens::show_tabs(&win, st, phone);
    });
    on!(on_folders_chip_chosen, |win, st, phone, i: i32| {
        win.set_folders_chip(i);
        screens::show_tabs(&win, st, phone);
    });
    on!(on_reading_chip_chosen, |win, st, phone, i: i32| {
        win.set_reading_chip(i);
        screens::show_tabs(&win, st, phone);
    });
    on!(on_pinned_tapped, |win, st, phone, id: SharedString| {
        let _ = win;
        screens::open_link(st, phone, &id);
    });
    on!(on_pinned_held, |win, st, phone, id: SharedString| {
        bookmarks_logic::act::unpin(&st.k, phone, &id);
        screens::show_tabs(&win, st, phone);
    });
    on!(on_card_tapped, |win,
                         st,
                         phone,
                         id: SharedString,
                         kind: i32| {
        screens::card_tapped(&win, st, phone, &id, kind);
    });
    on!(on_card_held, |win,
                       st,
                       phone,
                       id: SharedString,
                       kind: i32| {
        screens::card_held(&win, st, phone, &id, kind);
    });
    on!(on_reminder_tapped, |win, st, phone| {
        st.nav = Nav::default();
        st.nav.open(bookmarks_logic::pages::READING);
        win.set_screen(1);
        settings::show_settings(&win, st, phone);
    });
    on!(on_nudge_answered, |win, st, phone, keep: bool| {
        screens::nudge_answered(&win, st, phone, keep);
    });
    on!(on_select_done, |win, st, phone| {
        st.selected.clear();
        win.set_selecting(false);
        refresh(&win, st, phone);
    });
    on!(on_select_action, |win, st, phone, what: SharedString| {
        screens::select_action(&win, st, phone, &what);
    });
    // a link
    on!(on_ln_open_tapped, |win, st, phone| {
        let _ = win;
        if let Some(Place::Link(id)) = st.places.last().cloned() {
            screens::open_link(st, phone, &id);
        }
    });
    on!(on_ln_copy_tapped, |win, st, phone| {
        if let Some(Place::Link(id)) = st.places.last().cloned() {
            screens::read_copy(&win, st, phone, &id);
        }
    });
    on!(on_ln_star, |win, st, phone| {
        if let Some(Place::Link(id)) = st.places.last().cloned() {
            let on = !win.get_ln_favourite();
            bookmarks_logic::act::set_favourite(&st.k, phone, &id, on);
            screens::show_link(&win, st, phone, &id);
        }
    });
    on!(on_ln_share, |win, st, phone| {
        let _ = win;
        if let Some(Place::Link(id)) = st.places.last().cloned() {
            screens::share_link(st, phone, &id);
        }
    });
    on!(on_ln_browser, |win, st, phone| {
        let _ = win;
        if let Some(Place::Link(id)) = st.places.last().cloned() {
            screens::open_in_browser(st, phone, &id);
        }
    });
    on!(on_ln_tags_tapped, |win, st, phone| {
        if let Some(Place::Link(id)) = st.places.last().cloned() {
            let tags =
                st.k.all()
                    .link(&id)
                    .map(|l| l.tags.clone())
                    .unwrap_or_default();
            forms::open_tags(&win, st, phone, &format!("link:{id}"), tags);
        }
    });
    on!(on_ln_tag_tapped, |win, st, phone, i: i32| {
        if let Some(Place::Link(id)) = st.places.last().cloned() {
            if let Some(t) =
                st.k.all()
                    .link(&id)
                    .and_then(|l| l.tags.get(i.max(0) as usize).cloned())
            {
                st.search = format!("tag:{t}");
                win.set_sr_text(st.search.clone().into());
                open(&win, st, phone, Place::Search);
            }
        }
    });
    on!(on_ln_reading_toggled, |win, st, phone, on: bool| {
        if let Some(Place::Link(id)) = st.places.last().cloned() {
            bookmarks_logic::act::set_reading(&st.k, phone, &id, on);
            screens::show_link(&win, st, phone, &id);
        }
    });
    on!(on_ln_folder_tapped, |win, st, phone| {
        let _ = phone;
        if let Some(Place::Link(id)) = st.places.last().cloned() {
            st.selected = vec![id];
            screens::choose_folder(&win, st, "move");
        }
    });
    on!(on_ln_copy_row, |win, st, phone| {
        screens::copy_row(&win, st, phone);
    });
    on!(on_ln_check_button, |win, st, phone, i: i32| {
        screens::check_button(&win, st, phone, i);
    });
    on!(on_ln_address_tapped, |win, st, phone| {
        if let Some(Place::Link(id)) = st.places.last().cloned() {
            if let Some(l) = st.k.all().link(&id) {
                phone.copy_text(&l.url);
                say(&win, &w("bm_copied"), false);
            }
        }
    });
    // the reader
    on!(on_rd_moved, |win, st, phone, p: i32| {
        if let Some(Place::Reader(id)) = st.places.last().cloned() {
            st.read_kept = st.read_kept.max(0);
            screens::reading_at(&win, st, phone, &id, i64::from(p));
        }
    });
    on!(on_rd_link, |win, st, phone, u: SharedString| {
        let _ = (win, st);
        phone.open_link(&u);
    });
    on!(on_rd_look, |win,
                     st,
                     phone,
                     size: f32,
                     spacing: f32,
                     theme: i32,
                     font: i32| {
        screens::reader_look(&win, st, phone, size, spacing, theme, font);
    });
    on!(on_rd_main_tapped, |win, st, phone| {
        if let Some(Place::Reader(id)) = st.places.last().cloned() {
            bookmarks_logic::act::mark_read(&st.k, phone, &id, true);
            say(&win, &w("bm_marked_read"), false);
        }
    });
    on!(on_rd_share, |win, st, phone| {
        let _ = win;
        if let Some(Place::Reader(id)) = st.places.last().cloned() {
            screens::share_link(st, phone, &id);
        }
    });
    on!(on_rd_browser, |win, st, phone| {
        let _ = win;
        if let Some(Place::Reader(id)) = st.places.last().cloned() {
            screens::open_in_browser(st, phone, &id);
        }
    });
    // a folder
    on!(on_fd_share_tapped, |win, st, phone| {
        screens::open_share(&win, st, phone);
    });
    on!(on_fd_public_toggled, |win, st, phone, on: bool| {
        screens::public_toggled(&win, st, phone, on);
    });
    on!(on_fd_public_tapped, |win, st, phone| {
        screens::public_menu(&win, st, phone);
    });
    on!(on_fd_tag_chosen, |win, st, phone, i: i32| {
        win.set_fd_tag(if win.get_fd_tag() == i { -1 } else { i });
        refresh(&win, st, phone);
    });
    on!(on_fd_search, |win, st, phone| {
        if let Some(Place::Folder(id)) = st.places.last().cloned() {
            let name = st.k.all().folder_name(&id);
            st.search = format!("folder:\"{name}\" ");
            win.set_sr_text(st.search.clone().into());
            win.set_sr_focus(win.get_sr_focus() + 1);
            open(&win, st, phone, Place::Search);
        }
    });
    // pages and forms
    on!(on_pg_chip_chosen, |win, st, phone, i: i32| {
        win.set_pg_chip(i);
        refresh(&win, st, phone);
    });
    on!(on_pg_tapped, |win, st, phone, id: SharedString| {
        screens::page_tapped(&win, st, phone, &id);
    });
    on!(on_pg_button, |win, st, phone, id: SharedString| {
        screens::page_button(&win, st, phone, &id);
    });
    on!(on_pg_main_tapped, |win, st, phone| {
        screens::page_main(&win, st, phone);
    });
    on!(on_fm_card_tapped, |win, st, phone| {
        forms::card_tapped(&win, st, phone);
    });
    on!(on_fm_text, |win, st, phone, i: i32, t: SharedString| {
        let _ = phone;
        forms::set_text(&win, st, i.max(0) as usize, &t);
    });
    on!(on_fm_chip, |win, st, phone, i: i32, j: i32| {
        let _ = phone;
        forms::set_chip(&win, st, i.max(0) as usize, j.max(0) as usize);
    });
    on!(on_fm_switch, |win, st, phone, i: i32, on: bool| {
        let _ = phone;
        forms::set_switch(&win, st, i.max(0) as usize, on);
    });
    on!(on_fm_open, |win, st, phone, i: i32| {
        forms::open_field(&win, st, phone, i.max(0) as usize);
    });
    on!(on_fm_time, |win, st, phone, i: i32, which: i32, by: i32| {
        let _ = phone;
        forms::step_time(&win, st, i.max(0) as usize, which, by);
    });
    on!(on_fm_half, |win, st, phone, i: i32, pm: bool| {
        let _ = phone;
        forms::set_half(&win, st, i.max(0) as usize, pm);
    });
    on!(on_fm_save, |win, st, phone| {
        forms::save(&win, st, phone);
    });
    // search
    on!(on_sr_typed, |win, st, phone, t: SharedString| {
        st.search = t.to_string();
        screens::show_search(&win, st, phone);
    });
    on!(on_sr_chip_chosen, |win, st, phone, i: i32| {
        win.set_sr_chip(i);
        screens::show_search(&win, st, phone);
    });
    on!(on_sr_tapped, |win, st, phone, id: SharedString| {
        screens::search_tapped(&win, st, phone, &id);
    });
    // the tag picker
    on!(on_tp_typed, |win, st, phone, t: SharedString| {
        let _ = phone;
        win.set_tp_text(t);
        screens::show_tag_picker(&win, st);
    });
    on!(on_tp_pick, |win, st, phone, i: i32| {
        let _ = phone;
        forms::tag_pick(&win, st, i.max(0) as usize);
    });
    on!(on_tp_add_tapped, |win, st, phone| {
        let _ = phone;
        forms::tag_add(&win, st);
    });
    on!(on_tp_remove, |win, st, phone, i: i32| {
        let _ = phone;
        if (i as usize) < st.tags.len() {
            st.tags.remove(i.max(0) as usize);
        }
        screens::show_tag_picker(&win, st);
    });
    on!(on_tp_done, |win, st, phone| {
        forms::tags_done(&win, st, phone);
    });
    // first open
    on!(on_fo_start, |win, st, phone| {
        bookmarks_logic::act::welcomed(&mut st.k);
        win.set_screen(0);
        win.set_tab(0);
        refresh(&win, st, phone);
    });
    on!(on_fo_backup, |win, st, phone| {
        st.nav = Nav::default();
        st.nav.open(plenty_ui::settings::ids::YOUR_DATA);
        win.set_screen(1);
        settings::show_settings(&win, st, phone);
    });
    on!(on_fo_join, |win, st, phone| {
        let _ = st;
        settings::open_join(&win, phone);
    });
    on!(on_help_web, |win, st, phone| {
        let _ = (st, &win);
        phone.open_link(&plenty_ui::help::web_page(&bookmarks_logic::pages::app()));
    });
    on!(on_fb_sent, |win,
                     st,
                     phone,
                     email: bool,
                     message: SharedString,
                     add: bool| {
        let _ = st;
        let form = plenty_ui::feedback::Form::new(
            &bookmarks_logic::pages::app(),
            &settings::feedback_details(phone),
        );
        let link = if email {
            form.email(&message, add)
        } else {
            form.github(&message, add)
        };
        match link {
            Some(l) => phone.open_link(&l),
            None => say(&win, &w("plenty_core_feedback_empty"), false),
        }
    });
    on!(on_fo_privacy, |win, st, phone| {
        let _ = (win, st);
        phone.open_link("https://apps.plentysoftware.org/privacy/");
    });
    // Settings
    on!(on_settings_back, |win, st, phone| {
        if st.nav.back() {
            settings::show_settings(&win, st, phone);
        } else {
            win.set_screen(if st.k.state.welcomed {
                if st.places.is_empty() {
                    0
                } else {
                    win.get_screen()
                }
            } else {
                2
            });
            show_place(&win, st, phone);
        }
    });
    on!(
        on_settings_searched,
        |win, st, phone, text: SharedString| {
            st.nav.query = text.to_string();
            settings::show_settings(&win, st, phone);
        }
    );
    on!(on_settings_tapped, |win, st, phone, s: i32, r: i32| {
        settings::settings_tapped(&win, st, phone, s.max(0) as usize, r.max(0) as usize);
    });
    on!(
        on_settings_toggled,
        |win, st, phone, s: i32, r: i32, _on: bool| {
            settings::settings_tapped(&win, st, phone, s.max(0) as usize, r.max(0) as usize);
        }
    );
    on!(on_chose, |win, st, phone, i: i32| {
        let pick = (i >= 0).then_some(i as usize);
        if st.nav.choosing.is_some() {
            if let Some((key, v)) = st.nav.chose(pick) {
                settings::set_value(&win, st, phone, &key, &v);
            }
        } else if let Some(p) = pick {
            screens::chose_own(&win, st, phone, p);
        }
    });
    on!(on_bin_restored, |win, st, phone, i: i32| {
        if let Some((id, _, _)) = st.k.bin().get(i.max(0) as usize).cloned() {
            bookmarks_logic::act::put_back(&st.k, phone, &id);
        }
        settings::show_bin(&win, st);
    });
    on!(on_bin_empty, |win, st, phone| {
        let _ = st.k.store.empty_bin(phone.now(), true);
        settings::show_bin(&win, st);
    });
    // menus, questions, typing
    on!(on_menu_picked, |win, st, phone, i: i32| {
        if let Some(a) = st.menu.actions.get(i.max(0) as usize).cloned() {
            screens::menu_action(&win, st, phone, &a);
        }
    });
    on!(on_asked, |win, st, phone, yes: bool| {
        screens::asked(&win, st, phone, yes);
    });
    on!(on_typed_done, |win, st, phone, text: SharedString| {
        screens::typed(&win, st, phone, &text);
    });
    on!(on_pw_done, |win,
                     st,
                     phone,
                     a: SharedString,
                     b: SharedString| {
        screens::password(&win, st, phone, &a, &b);
    });
    on!(on_sh_right, |win, st, phone, i: i32, r: i32| {
        let _ = phone;
        screens::share_right(&win, st, i.max(0) as usize, r);
    });
    on!(on_sh_done, |win, st, phone| {
        screens::share_done(&win, st, phone);
    });
    on!(on_qr_closed, |win, st, phone| {
        let _ = (win, st, phone);
        settings::code_closed();
    });
}

/// Now, in ms since 1970.
pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}
