# Plenty Bookmarks: status

## Version

**Released: 0.1.0 (beta), 17 December 2026**, built in Rust on Plenty Core 0.29.0. App ID `org.plentysoftware.bookmarks`, VERSION_CODE 10 (APKs 101 armeabi-v7a, 102 x86_64, 103 arm64-v8a). In the Plenty Apps family and its F-Droid repo (plenty-fdroid). Syncs through Plenty Connect 0.33.0 or newer (`bookmarks`, `public-folders`). No older GitHub releases to delete (the first release).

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

## Held (each with the suggestion being built)

- The browser extension, the Browsers tab and Settings › Browsers: later (Declan, 16 Dec).
- The folder widget choosing one folder: suggested 0.2.0 with Core's widget setup (`widget::setting_up`); 0.1.0 shows favourites.
- Send to a device nearby: Core has no "send words" yet (only files and pairing); the row says no device can take it. Suggested: a Core `nearby::send_text` when Talk or Code Scanner needs it too.
- Highlights in page copies: not in the first releases (handover).

## Open questions

None new.
