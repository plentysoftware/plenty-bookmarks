# Plenty Bookmarks: status

## 0.22.0 released (19 Dec 2026)

- **Released:** https://github.com/plentysoftware/plenty-bookmarks/releases/tag/v0.22.0 (pre-release, beta), from `main` 0d09a8a, Release run 50434449731.
- **Signing:** all three APKs (arm64, armv7, x86_64) checked with `apksigner verify --print-certs`: SHA-256 `1a5e1a45d5a311f2806e65d273ced968aea737f7d70c9c5c8eb4bfe62a45d83b`, the family key.
- **F-Droid:** plenty-fdroid repo.yml 50436263675 green; https://apps.plentysoftware.org/repo/index-v1.json lists 0.22.0.
- **Website:** plentysoftware.org deploy.yml 50438771366 green; plentysoftware.org/apps/bookmarks/ shows 0.22.0.
- **Old releases:** none deleted: 0.1.0 kept as the one fallback. Tags kept.

## 0.22.0 ready (18 Dec 2026, the alignment round): on Plenty Core 0.32.0, not released (the main session releases)
- **On Plenty Core 0.33.0 (19 Dec):** submodule at v0.33.0 (b75dbcd). Join Plenty Connect is Core's one flow (and links opened from outside; sharing a folder before joining opens it); Help and Send feedback are Core's pages; the privacy round; ChoiceDialog; a link's Send to a device nearby is back (Core's nearby::send_text: a QR code any camera reads, or a one-time Wi-Fi link); a link beside the Links list on wide screens (ListDetail, its own ⋮). Household check added (joined, reinstalled, joined again). One debug key. **All green at 0d09a8a:** Build 50386567180, Screens 50386567289, Household 50386567216. Released by the main session.
- **Paused (18 Dec, heat):** fe1f353: Build 50245591187 green; Screens 50245591205 was running (normal, sideways, tablet green so far). Next: watch it to the end.
- **Version** 0.22.0, VERSION_CODE 11 (APKs 111, 112, 113). Submodule at Core `origin/main` 43bf3ad (0.32.0's content;
  from 0.31.1). Release note `.github/release-note.md` for Declan's users. (0.1.0 was released 17 Dec, 02:26; the
  "not published yet" line under Version below is history.)
- **Core 0.32.0 moves:** `Tapped::Move` answered in `settings::moved` (Save to a folder, Share, Send to a device
  nearby with `lan::send` and its QR code, From a file, Scan another device's code with `lan::receive`, What's stored
  with links, folders and page copies); Your data's own What's stored row is gone (it was there twice, with Core's);
  the round uses `Engine::ready_to_push` and `sync_restoring` with `StoreRestore` (locked folders' records are sealed
  only on the way out, so the plain restore fits); `rekey.rs` gone; Slint from `tools/slint.sh`; licence
  GPL-3.0-only (already); Screens job 150 min. Bookmarks keeps its own bin in its file (`binfile` not used).
- **Phone findings fixed** (click-through 1.2.0 §5): sharing a folder before joining asks "Share this folder" with
  **Join Plenty Connect** (was a message wall), Settings has the same join; a link without a title shows its address
  once, shortly ("example.org/one"), not "https://example.org/one, example.org"; What's stored once.
- **Alignment findings** (part 3 §3): the top bar has filter before sort (done 18 Dec); a link's **Send to a device
  nearby** is off its menu until Plenty Core can send words (it always said no device was nearby); Show as QR code
  carries a link meanwhile.
- **Left, and why:**
  - Join Plenty Connect's QR scan and "use the Plenty Connect on this phone", and the debug build's Join dialog not
    seen by screen readers (seen once): Core 0.33.0's one Join flow replaces the dialog, per the brief.
  - A Household check (part 3 §0.2): written with Core 0.33.0's join flow.
  - Tags need the "Add 'x'" row; Enter does nothing (finding 3): Plenty Core's `TagPicker` box has no `accepted`
    (0.32.0's `TextBox` has it): a Core item for every app with tags.
  - The title fills in after saving, not while typing (finding 3): the page is fetched once it's saved, on purpose
    (nothing is fetched for a half-typed address); kept.
  - A new folder is a name only; its icon and colour are on the folder's More › Icon and colour (built). Kept.
  - Link checks' "Last checked" on a fresh phone: the background check did run (with nothing to check); kept.

### Feature parity (0.22.0)
Bookmarks is new (no Kotlin app): parity is the outline (inbox `4-Apps/Bookmarks/`), the README, the F-Droid description
and what was decided since.
- [x] Save from anywhere (share sheet, +, the clipboard), duplicates found, Undo
- [x] Folders (icon and colour, nested, smart folders) and tags
- [x] Search, filter, sort
- [x] Reading list (Unread, Read, Downloaded), the reader, page copies, reminders
- [x] Link checks, Clean up, rules
- [x] Locked folders (fingerprint or PIN, sealed on the server)
- [x] Sharing a folder with the household, a public view-only link and RSS (**join from there, 0.22.0**)
- [x] Bring in (Karakeep, Linkwarden, Pocket CSV, floccus XBEL, HTML, XBEL, CSV) and take out (HTML, XBEL, CSV, a folder as a web page)
- [x] Widgets, the tile, shortcuts
- [x] Plenty Connect, Sync with your other phone
- [x] Your data: backups (with the bin), the Bookmarks file (locked or not); **Transfer between devices and What's stored (0.22.0)**
- [x] Make it yours, Privacy and security, Send feedback, About
- [ ] The browser extension and Browsers: later (Declan, 16 Dec).
- [ ] The folder widget choosing one folder: needs Core's widget set-up screen (Core item; it shows favourites meanwhile).
- [x] **A link's Send to a device nearby (0.33.0's `nearby::send_text`)**
- [ ] Highlights in page copies: not in the first releases (design handover).

## Alignment round (18 Dec, on `rust`, goes out with 0.22.0)

- Links at large text: a link's row grows with its title (a long title ran over the next row); the top bar has filter before sort (Standard §5.1).
- a16fd43 and 0c58e12: Build 50075136855, Screens 50075136876 green.

## Version
- **On Plenty Core 0.31.1 (17 Dec):** the `plenty-core` submodule is at the released `v0.31.1` (488bed2; a text box opens the keyboard only on a tap), not this app's own Core branch; 0.30.0's changes are in (Help's Plenty Software row answered with `Tapped::Open`, privacy and export at their defaults, Slint's private keyboard patch after the download); the Screens check uses the submodule's own `tools/screens.py` (it carries on after a form's Save) instead of the `screens-tool` branch's. Gradle gets 4 GB on GitHub on the command line (with `-p android` it never read the repo's `gradle.properties`, so packaging ran on the 512 MB default and sometimes ran out). (was 0.29.0). The bin stays in the Plenty Bookmarks file (its own format, so `binfile` doesn't fit). `rust` 68487a8: Build 50003476004 and Screens 50003475889 green (63 pictures on the phone).

**0.1.0 (beta) is on `main` (72e3221) but not published yet, 17 December 2026: the Release run (49839886516) stopped at "Signing key" because this repo has no signing secrets (`PLENTY_KEYSTORE_B64`, `PLENTY_KEYSTORE_PASSWORD`, `PLENTY_KEY_ALIAS`; Declan sets them, "Declan adds … from exact commands").** Once they're set, re-run the failed job (`gh run rerun 49839886516 -R plentysoftware/plenty-bookmarks --failed`): it publishes `v0.1.0` with three APKs and tells F-Droid and the website. Built in Rust on Plenty Core 0.29.0. App ID `org.plentysoftware.bookmarks`, VERSION_CODE 10 (APKs 101 armeabi-v7a, 102 x86_64, 103 arm64-v8a). In the Plenty Apps family and its F-Droid repo (plenty-fdroid, listing in 83bf1e5). Syncs through Plenty Connect 0.33.0 or newer (`bookmarks`, `public-folders`). No older GitHub releases to delete (the first release).
- **Screens check (17 Dec):** `.github/workflows/screens.yml` runs Plenty Core's `tools/screens.py` on pushes to `rust` and `main` on six screens (phone, large text, small phone, tablet, sideways, dark), results on `ci-results` as `screens-rust*`. Before the first start, `tools/screens_seed.sh` puts a made-up person in `files/rust` (records from `tools/screens_seed_data.py`, written into the store by `crates/logic/examples/screens_seed.rs`; the state file with screenshots allowed and True black), reads every file back and fails on a mismatch. The tool is Core's `screens-tool` branch (taps under the bottom bar, first-open fixes) until it reaches this app's core. Seed: six public links (Wikipedia, OpenStreetMap, F-Droid, GNU) in Unsorted and two made-up folders, with tags and a note. `rust` aa0d7d4, Screens 49913319048 green on all six (35 to 46 pictures). Fixed from the pictures: a form opened from Settings (Bring in from Karakeep or Linkwarden, a rule) went back to Links, not to its Settings page; a new rule ran off the right edge on a small phone (its chips now slide sideways); Export a folder as a web page asked under "Move to". **For the next pass:** a Wikipedia link's tile shows "E" (the host's first letter, en.wikipedia.org), not W; the check stops at Settings › Rules › New rule (Save with no name, then Save your changes?), so the pages after Rules aren't pictured yet.
- **Screens fixes (17 Dec, second pass):** a link's tile takes the first letter of the site's main name (W for en.wikipedia.org, the ending and en./m./www. dropped); a new rule's Put it in a folder keeps None yet after Add tags; Back from a new rule with nothing to match leaves without Save your changes? (Save couldn't keep it); a rule or smart folder opened from Settings goes back to its Settings page, not Links. `rust` 51438a7 (in bb691e4's run), Build 49950313328 and Screens 49950313331 green: the check now walks every Settings page (66 pictures on the phone).
- **Plenty Software row (17 Dec):** Settings › Help's Plenty Software row opens plentysoftware.org (it only logged "not here yet"); `rust` f909221, Build 49861758418 green. Core's `housekeeping-core` makes it work without the case (`Tapped::Open`); add `Tapped::Open(url) => phone.open_link(&url)` when this app takes that Core. Reaches `main` at the next update.

## Part A (laptop, 16 Dec 2026)

- **Pass 1 (done):** the outline (`docs/outlines/`, also in the inbox), the design handover 1.0.0 and the pictures.
- **Pass 2 (done):** Plenty Core's `plenty-links` on `bookmarks-core` (tests: every tracking key and that nothing else changes, 60 match-key pairs, page details, readable copies, every link-check outcome, Netscape HTML from Firefox, Chrome, Edge, Brave, Vivaldi, Safari, Pocket and linkding, XBEL from floccus, both ways, never crashing); the engine `crates/bookmarks` (73 tests).
- **The readability trial (handover §11):** 30 saved pages (`tools/readability-trial/`, pages not kept). `libreadability` 0.3 won: where the two differed it kept only the article where `readabilityrs` kept author boxes, change logs and comments (Martin Fowler, LWN, NASA, NYT Cooking), and it was 5 to 15 times faster. Pages with no article are refused (fewer than 80 words, or more than half in links). One client-drawn news page (ABC) still gives its menu.
- **Pass 3 (done):** on `bookmarks-core`, Check green: `TagChips`, `TagPicker` (`plenty_ui::tags`), `ProgressRow`, `ReaderView` and `ReaderPanel` (`plenty_ui::reader`, `plenty_links::readable::markdown`), locked containers (`plenty_crypto::container`, `plenty_ui::locked`), folder icons and colours (`plenty_ui::folders`), the icons, `widget::opened_component`, `bookmarks` in Core's collections and the shell's package list. Core 0.28.0 merged in; no version bump.
- **Pass 4 (done):** `crates/logic` (store, changes with Undo and the bin, details, page copies and link checks with every hop checked, locked folders sealed end to end, Plenty Connect's round and public links, Sync with another device, Your data, the Settings pages; tests run on GitHub) and `crates/app` (Links, Folders with Tags, Reading list, a link, Add a link and Change link, a folder and smart folder, the reader with Text and theme, search, Clean up with merge and review lists, the tag picker, rule and smart folder forms, import from a server, Remind me, every Settings page but Browsers, first open, the bin), `android/` (the share-sheet entries Bookmarks and Add to reading list, favourites and reading list widgets, the Save copied link tile, shortcuts New link and Reading list, reminders, `proguard-rules.pro` keeping `org.plentysoftware.shell.**` and the manifest classes), build.yml, release.yml (Plenty Apps: publishes, then tells plenty-fdroid).
- **Pass 5 (done):** Plenty Connect on `bookmarks-connect` (Rust server, main's 0.32.0 merged), draft PR #7 not for merging, every check green: the `bookmarks` collection and app, folders as containers (a folder inside a shared folder follows it), `mine`/`lock`/rules/smart folders always private, sealed records kept as they came, `public-folders` (read-only page and `/api/v1/feed/:token.rss`, never notes; a new link stops the old), the public page's plain list; `test/bookmarks.test.mjs` (4 tests) pass with the suite on Rust (319 pass, 6 Node-only skipped).

## Part B (Pixel 9a, 17 Dec 2026): Build green at `3bd71a2` (run 49830187621), Core `bookmarks-core` at the commit after f38ca4c

- **Checked on the phone (debug APK, made-up links only):** first open and Start fresh (text); share into Bookmarks with one link, several links in one text, and the Add to reading list entry; Links, Folders and Reading list tabs; Sort, Filter, search (by tag and words), Clean up, New folder, a link's screen, Remind me to read this (alarm and reminder kept), Settings in the design's order (every page opened except Browsers, which is held, and Help, Send feedback, Permissions and Plenty Software, which leave the app); the reader with Text and theme and the progress bar (6% on the reading list); the tag picker (chips wrap three to a line) and long-press select; locked folders (password set, folder locked, "Lock again after 1 minute" shown, the fingerprint prompt appears); a link check by hand (Working); a page copy (776 KB) and "Downloaded for offline"; reading offline (a copy opens with no network request in logcat); shortcuts New link and Reading list; the Save copied link tile and both widgets are registered with Android (not added to the home screen); the adaptive and themed icons are in the APK.
- **Fixed (two pushes):** reader text squashed against the right edge (Core `ReaderView` needed `content-width`); lists with a section title stretched the title and put the rows at the bottom (Links, Folders and the pages: `alignment: start`); the tag picker's box filled the whole screen before the first tag (Core `TagPicker`); tag chips' packing estimate was too wide (so chips wrapped one per line); Remind me's time picker was drawn inline as a dead dialog (now a Time row that opens the picker); Text and theme showed "True black" when the reader followed the app; Recycle bin showed "%1$d days"; reader showed a Wikipedia note's address as text (brackets in a link address are now encoded in Core's readable copies, with a test, rustfmt too).
- **Icons:** the adaptive and themed icons from the inbox's Designs (`Plenty Bookmarks foreground.svg`, `one colour.svg`) are in `android/` as vector drawables on the teal background. The themed one draws the ribbons as outlines because Android uses only opacity.
- **Not checked, and why:** locked folders' opening and locking again after the time (opening needs the device PIN or fingerprint, which must not be entered; the sealing and timing are in the logic tests); imports (HTML, XBEL, Pocket CSV, Plenty Bookmarks file) because they open Android's file picker, which shows Declan's recent file names; the parsers have unit tests in Core's `plenty-links` and the engine; the widgets and tile on a home screen (not added to Declan's); the full-colour icon on the launcher (the home screen is left alone); sharing and public links against a server (building the Rust server locally heats the laptop; PR #7's black-box tests on GitHub cover the public page, RSS and no notes); the debug build's first-open screenshots (the screenshot lock was on, so first open was read as text).
- **Found in part B** (the first four fixed before release, below): a very long single tag (40+ letters) ran past the screen's edge in the tag picker; "Page copy" on a link's screen showed the new copy only after reopening the link; the Region setting gave Sunday as first day of the week for Australia; setting the locked folders password had a second box with no label. Not fixed: the debug build's "Hide from screenshots" switch starts on whatever the kept file says (it comes back on at each first open); a link's tap in the Reading list with no copy opens the phone's browser (Firefox) by design.
- **Phone slip:** a link row tapped before a copy existed opened Declan's Firefox (public Wikipedia page only), then Back and a force-stop of Firefox followed; Firefox restores its tabs. Nothing else of his was opened. The notification permission was granted to the debug app only (uninstalled since).

## Release (17 Dec 2026)

- **Fixed before release** (found in part B): a very long single tag now ends in "…" on its line (Core `TagChips`); Australia's week starts on Monday in Core's Region, for every app (the table said Sunday; a day chosen in Format or the phone's own still wins); a page copy (or link check, or sync) made by a background job now shows on the open screen straight away (the jobs refresh the screen when they finish); both locked folders password boxes are labelled (Password, The password again).
- Plenty Core 0.29.0 (Bookmarks' pieces) and Plenty Connect 0.33.0 (`bookmarks`, `public-folders`) released first.

## Decisions made for Declan

- **Records made before joining Plenty Connect take this phone's ids (17 Dec):** on joining, before the first push, what's on the server comes down first, then every record this phone made before joining moves to its new id: `bm_…` links, folders, rules and smart folders become `<device prefix><old id>`, and the person's own record about a link (`<person>.<link id>`) follows its link; references between records follow (anywhere in a record, whole values or keys). It runs once per server (the prefix it ran for is kept in the ledger) and only for records the server has never had (rev 0), so anything already sent keeps its id. A copy a paired phone sent across (Sync with another device) goes onto the record that phone already sent under its own prefix, this phone's fields on top, not beside it. Written in the app's logic (`crates/logic/src/rekey.rs`, the same file in every new app) rather than in Plenty Core for now: each app pins Core on its own branch, so a Core helper would have meant seven Core branches and pins moved before any app could use it; Core's STATUS says it moves into Plenty Core next. Test: `sync::tests::records_made_before_joining_*`.
- **The person's `me….` records on joining (17 Dec, fixed):** the sync round noted the person's Plenty Connect id itself, so when it ran before the screens did, `act::me` never moved the records kept under this phone's own id (`me….`: reading list, favourites, the lock) to the person's; the round now goes through `act::me` first.
- 16 Dec: the Plenty Connect pieces are in the Rust server (it ships since 0.30.0); Node is unchanged.
- 16 Dec: `links` and `bookmark_files` are one new Core crate, `plenty-links`, pure Rust (WebAssembly-ready for the extension).
- 16 Dec: **locked folders' key comes from a password set the first time a folder is locked**, typed once on each phone; the fingerprint, face or PIN opens it after that (the key is kept under the Keystore). Records keep `kind`, `folder`, `parent` and `locked` in the open, everything else sealed (`pcl1:`), so sharing and the bin still work on the server. Forgetting the password on every phone loses the locked links (the page says so).
- 16 Dec: page copies, pictures and icons are files kept by hash (Core's store); they travel with sync and other-device sync as files, and are in backups. A locked folder's copies stay on the phone.
- 16 Dec: Unsorted is never a record on the server (every person has one); its name and icon can't be changed.
- 16 Dec: the public folder page uses Plenty Connect's existing public links (`/api/v1/public-links/bookmarks/:id`, read only) with an RSS feed at `/api/v1/feed/:token.rss`; the page is a plain list with the household's name and an RSS button (handover §15 Q4's suggestion; for the Plenty Connect design chat to restyle).
- 16 Dec: rules and smart folders are each person's own (private), like the reading list.
- 16 Dec: the folder widget shows your favourites (choosing a folder for it is held, below).
- 16 Dec: link checks ask with GET (Core's fetch has no HEAD), reading at most 64 KB; "on Wi-Fi" is "has a Wi-Fi address" (the shell has no metered check); Only while charging can't be read yet, so a check round with it on waits (it's off by default).
- 16 Dec: backups are the Plenty Bookmarks file (everything, page copies included), one a day, newest 7 (family answer 20).
- 16 Dec: text size and line spacing in the reader: line spacing is the space between paragraphs (Slint's text has no line height).
- 16 Dec: before joining, a person's own records use this phone's own id; on joining they move to the Plenty Connect person id.
- 17 Dec, Declan ("all yes"): **every app's backup carries the bin.** The Plenty Bookmarks file now has the bin's records in their own list (`bin` in `bookmarks.json`, each with when it was deleted, so an older Bookmarks reading the file leaves them out), and bringing it back puts them back in the bin with their days; what has waited 30 days stays out (`data::tests::the_bin_goes_in_the_backup_and_comes_back_to_the_bin`). Locked folders' binned links go only when this phone has the key open, as the rest. Also: Screens pictures keep showing the app already set up for first open; the privacy round's design calls are accepted as in Plenty Core's STATUS.

## Held (each with the suggestion being built)

- The browser extension, the Browsers tab and Settings › Browsers: later (Declan, 16 Dec).
- The folder widget choosing one folder: suggested 0.2.0 with Core's widget setup (`widget::setting_up`); 0.1.0 shows favourites.
- Send to a device nearby: Core has no "send words" yet (only files and pairing); the row says no device can take it. Suggested: a Core `nearby::send_text` when Talk or Code Scanner needs it too.
- Highlights in page copies: not in the first releases (handover).

## Open questions

None new.
