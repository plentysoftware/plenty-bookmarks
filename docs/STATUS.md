# Plenty Bookmarks: status

## Version

Not released. Building **0.1.0 (beta)** in Rust on Plenty Core, branch `rust`. App ID `org.plentysoftware.bookmarks`, VERSION_CODE 10 (APKs 101, 102, 103). A new app in the Plenty Apps family (its F-Droid repo: plenty-fdroid).

## Part A (laptop, 16 Dec 2026)

- **Pass 1 (done):** the outline (`docs/outlines/`, also in the inbox), the design handover 1.0.0 and the pictures.
- **Pass 2 (done):** Plenty Core's `plenty-links` on `bookmarks-core` (tests: every tracking key and that nothing else changes, 60 match-key pairs, page details, readable copies, every link-check outcome, Netscape HTML from Firefox, Chrome, Edge, Brave, Vivaldi, Safari, Pocket and linkding, XBEL from floccus, both ways, never crashing); the engine `crates/bookmarks` (73 tests).
- **The readability trial (handover §11):** 30 saved pages (`tools/readability-trial/`, pages not kept). `libreadability` 0.3 won: where the two differed it kept only the article where `readabilityrs` kept author boxes, change logs and comments (Martin Fowler, LWN, NASA, NYT Cooking), and it was 5 to 15 times faster. Pages with no article are refused (fewer than 80 words, or more than half in links). One client-drawn news page (ABC) still gives its menu.
- **Pass 3 (done):** on `bookmarks-core`, Check green: `TagChips`, `TagPicker` (`plenty_ui::tags`), `ProgressRow`, `ReaderView` and `ReaderPanel` (`plenty_ui::reader`, `plenty_links::readable::markdown`), locked containers (`plenty_crypto::container`, `plenty_ui::locked`), folder icons and colours (`plenty_ui::folders`), the icons, `widget::opened_component`, `bookmarks` in Core's collections and the shell's package list. Core 0.28.0 merged in; no version bump.
- **Pass 4 (done):** `crates/logic` (store, changes with Undo and the bin, details, page copies and link checks with every hop checked, locked folders sealed end to end, Plenty Connect's round and public links, Sync with another device, Your data, the Settings pages; tests run on GitHub) and `crates/app` (Links, Folders with Tags, Reading list, a link, Add a link and Change link, a folder and smart folder, the reader with Text and theme, search, Clean up with merge and review lists, the tag picker, rule and smart folder forms, import from a server, Remind me, every Settings page but Browsers, first open, the bin), `android/` (the share-sheet entries Bookmarks and Add to reading list, favourites and reading list widgets, the Save copied link tile, shortcuts New link and Reading list, reminders, `proguard-rules.pro` keeping `org.plentysoftware.shell.**` and the manifest classes), build.yml, release.yml (Plenty Apps: publishes, then tells plenty-fdroid).
- **Pass 5 (done):** Plenty Connect on `bookmarks-connect` (Rust server, main's 0.32.0 merged), draft PR #7 not for merging, every check green: the `bookmarks` collection and app, folders as containers (a folder inside a shared folder follows it), `mine`/`lock`/rules/smart folders always private, sealed records kept as they came, `public-folders` (read-only page and `/api/v1/feed/:token.rss`, never notes; a new link stops the old), the public page's plain list; `test/bookmarks.test.mjs` (4 tests) pass with the suite on Rust (319 pass, 6 Node-only skipped).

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
