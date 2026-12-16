20261216 · Plenty Bookmarks Rust outline · 1.0.0

# Plenty Bookmarks 0.1.0 in Rust: the outline

**For:** Declan, and the next helper. **From:** the Bookmarks helper, 16 December 2026, after reading the design handover 1.0.0 (15 Dec), the family review answers (14 Dec), the new apps and privacy answers 1.2.0 (16 Dec) and the rebuild playbook 1.0.0. **Builds:** Plenty Bookmarks 0.1.0 (beta), a new app in the Plenty Apps family, on Plenty Core, with its Plenty Core pieces and its Plenty Connect update. Every answer already given is reused; nothing here is a new question unless it's in §11.

## 1. What changes from the handover (Declan's answers of 16 December)

| Handover said | Now | Why |
|---|---|---|
| Public folder links and RSS (5.4, 8.9, 12.2) | **Built**, on Plenty Connect's web page, showing only a folder shared publicly | Answers B1 and 2 (revised): the web page shows what's shared with the family or publicly |
| Locked folders sealed end to end (15 Q2) | **Yes**: a locked folder's links travel sealed; the server keeps them but can't read them | Answer B3 |
| The extension, the Browsers tab, Settings › Browsers, `browser-devices` | **Later, not in 0.1.0.** The bottom bar has three tabs: Links · Folders · Reading list | Answer B5 |
| Privacy pieces | Only those that fit: **link cleaning** (on by default), App lock, Hide from screenshots (on), Going online with a switch per place reached (websites you save, archive.org, Karakeep and Linkwarden servers while importing) | Answers 11 and 27 |
| Delete | Straight to the bin with Undo everywhere, never a question (a folder goes with everything in it) | Family answer 36 |
| Settings header | Short name **Bookmarks**, the icon on an app-colour tile, no full stop | Family answers 9, 11 |
| Notifications | Every kind can be turned off | Family answer 26 |
| Backups | One a day, newest 7 kept | Family answer 20 |

## 2. Takeover

None: a new app. App ID `org.plentysoftware.bookmarks` (debug `.debug`), app key `bookmarks`, version 0.1.0, version code 10 (× 10 + 1/2/3 per processor), the family's release key, the Plenty Apps F-Droid repo.

## 3. The repo

`plentysoftware/plenty-bookmarks` (GPL-3.0), branch `rust`, the shape of Recipes and Little Joey:

- `crates/bookmarks`: **the engine**, plain Rust, no screens (§5).
- `crates/logic`: the app logic through the `Phone` trait, testable on a computer: what each screen shows, saving with Undo and the bin, Plenty Connect's round, other-device sync, Your data, Backups, the Settings pages, widgets and notifications as data.
- `crates/app`: the screens (Slint through `plenty-ui`) and the shell's hooks; its own workspace (Slint's screen-reader branch), as every family app.
- `android/`: the Gradle project with the manifest (`org.plentysoftware.shell.PlentyActivity`, two share-sheet entries, the widgets, the tile, two shortcuts) and `proguard-rules.pro`.
- `plenty-core` as a submodule (branch `bookmarks-core` until the main session releases Core).
- `.github/workflows/build.yml` (engine and logic tests, licences, three debug APKs) and `release.yml` (signed APKs per processor, a GitHub release, then plenty-fdroid as the other Plenty Apps do).

## 4. The screens (handover §5), in build order

1. First open (Core `FirstOpen`, whole-colour logo), Use Plenty Connect? (Core's).
2. **Links**: search bar, chips All · Favourites · Broken (n) · Unsorted, pinned favourites, rows grouped Today · This week · This month · month names, sort (five orders) and Show as (List, Cards, Compact), ⋮ Select · Clean up · Import links · Export, the + to Add a link.
3. **A link**: picture or site tile, title, Saved … · folder, Open and Read the copy, Tags and Note card, the reading list switch, Folder, Page copy, Link check, Address; ⋮ Change · Copy the link · Show as QR code · Send to a device nearby · Remind me to read this · Move · Delete.
4. **Add a link / Change link**: one pinned Save, "Save your changes?", the already-saved card, "Tracking bits taken out".
5. **Folders**: All · Mine · Shared with me · Tags; Unsorted, Your folders, Smart folders, Shared with me; New folder · New smart folder; hold to arrange (Move earlier, Move later).
6. **A folder**: sharing card with the public link (Copy the link, Show the QR code, Copy the RSS feed, Make a new link), tag chips, links; ⋮ Rename · Icon and colour · Page copies for this folder · Open all · Export as a web page · Lock this folder · Move · Delete.
7. **Reading list**: Unread (n) · Read · Downloaded, the reminder card, rows with progress (Core `ProgressRow`) and the downloaded tick or "Waiting for Wi-Fi", the "still want these?" card.
8. **Reader view** (Core `ReaderView`), its Text and theme panel (Core `QuickPanel`), progress kept every 10 s and on leaving; a PDF copy in Core's PDF page viewer.
9. **Search** (any search bar): All · Links · Folders · Tags · Page copies, the search words of §8.6.
10. **Clean up**: Saved twice (Merge), Broken links (Fix), Moved links (Update), Not opened in a year, Unread for 60 days; Check now.
11. Tags list, smart folder form, rule list and rule form, import from a server.
12. **Settings** in the family order (handover §7.1) with Saving links, Rules, Link checks, Locked folders, Reading list, Page copies; no Browsers row; ending Help, Send feedback, About, Plenty Software.
13. The share-sheet entries (Bookmarks; Add to reading list), the "Saved to … · Change" message, the folder and reading list widgets, the Quick Settings tile "Save copied link", the shortcuts New link and Reading list.

The bottom bar follows Back and folder taps to the right tab.

## 5. The engine (`crates/bookmarks`), with tests

- **Records** (handover §9.2): `link`, `folder`, `smart`, `rule`, `mine`, `separator` in one collection `bookmarks`; unknown fields and unknown kinds kept; Unsorted's fixed id `unsorted`.
- **Saving**: clean (Core `links`), match key, duplicates (Tell me · Save it again · Open the saved one), several links from one shared text, the last folder used, Rules (§8.7: in order, every match applies, the later folder wins, tags add up; never on edits).
- **Search** (§8.6): whole words in any order, accents ignored, over titles, addresses, notes, tags and copy text; `tag:`, `folder:`, `site:`, `is:` (reading, read, favourite, broken, copy, shared), `added:` (a month, `>` and `<` a day), `-` to leave out; locked folders left out unless open and the setting allows; smart folders save a search.
- **Lists**: grouping by when saved, the five sorts, chips, Broken (n), the Folders tab's cards and lines, tag counts and renaming a tag on every link, folder trees (20 deep), moving without loops.
- **Reading list** (§8.8): progress 0–100, read at 95 % when on, after reading, the 60-day card, reminders' next time, keep downloads.
- **Link checks** (§8.5): outcomes from Core `links::check`, three no-answers in a row to broken, moved handling, the due list (weekly or monthly), at most 4 at once and 1 a second per site.
- **Clean up**: saved twice (match keys), merge (every tag and note from both), not opened in a year, unread for 60 days.
- **Imports and exports** (§9.4): the Plenty Bookmarks file (zip: `bookmarks.json`, `settings.json`, `files/<hash>`; locked with a password), Netscape HTML and XBEL both ways (Core `bookmark_files`), Karakeep and Linkwarden JSON (and their APIs' pages), Pocket CSV, CSV out with Core's formula guard, a folder as a web page; never twice (tags and notes merged), "Added … · … were already here", every limit in §8.11, the zip bomb.
- **Settings** (§7) with the phone-only keys kept off the wire.
- **Words**: every word on the pictures, in plain Australian English.

## 6. Plenty Core pieces (branch `bookmarks-core`, from main; never a version bump)

Names checked against main, `talk-core` and `joey-core` on 16 Dec: none clash, and no shell module is added (everything the app needs is already in the shell: share-sheet entries, widgets, the tile, shortcuts, WorkManager jobs, exact reminders, the fingerprint or PIN prompt, the Keystore, PdfRenderer, nearby).

1. **`plenty-links`** (a new crate, pure Rust, so it also builds for WebAssembly for the extension later):
   - `clean`: the tracking list of §8.1 (it lives in Core so Talk, News and others can use it), case-insensitive keys, everything else exactly as it was, `si` only on YouTube and Spotify;
   - `match_key` (§8.2);
   - `details`: title, description, site name, picture, site icon from a page (§8.3), through `plenty-web`'s `Page`, and the fetch rule (one GET, 5 redirects, 10 s, 5 MB, never the person's own network unless typed);
   - `readable`: the readable copy (§8.4) with the winning readability crate (§7), cleaned by `ammonia`, pictures listed (at most 40 and 20 MB), reading time;
   - `check`: a link check's outcome for every answer in §8.5;
   - `bookmark_files`: Netscape HTML and XBEL both ways, with test files written the way Firefox, Chrome, Edge, Safari, Brave, Vivaldi, Pocket, linkding and floccus write them.
2. **`ReaderView`** in `plenty-ui`: the readable text with headings, paragraphs, lists, quotes, code and pictures, text size, line spacing, theme and font, progress reported as the person scrolls; its Text and theme panel built on `QuickPanel`.
3. **`TagPicker`** and **`TagChips`** in `plenty-ui`: suggestions as you type and "Add 'cooking'"; chips that wrap.
4. **`ProgressRow`**: a `Row` with a thin accent bar under it that says its value.
5. **Locked containers** (`plenty-crypto::container` and `plenty-ui::locked`): a container opened after fingerprint, face or PIN for a set time, hidden from search while locked, its records' data sealed end to end (AES-256-GCM with a key made from a password the person sets once; the key kept on each phone under the Keystore, so the fingerprint opens it after that).
6. **Folder icons and colours**: folder, home, food, baby, car, money, work, travel, game, music, film, book, shopping, tools, heart, star, and the chart palette as folder colours.
7. **Icons** from the handover's set not already in Core: `tidy`, `type`, `rules`, `tabs`, `layers`, `inbox`, `rss`, `folder` (Core's `book`, `globe`, `link` and `offline` are used as they are).

## 7. The readability crate trial (handover §11)

Both crates (`libreadability`, MIT; `readabilityrs`, Apache-2.0) run over 30 saved pages (news, recipes, docs, blogs) in a small trial tool kept in `tools/readability-trial/`; the pages themselves are never committed (they're other people's work). Scored on: the article's title, how much of the real text is kept, how much menu and footer is left in, pictures kept, and never crashing. The winner goes into `plenty-links`; the scores go in STATUS.

## 8. Plenty Connect (branch `bookmarks-connect`, draft PR not for merging)

The released server is the Rust one (0.30.0 onwards; Node stays 0.22.0 as `:node`), so the pieces go in `server/` (Rust):

- **Collection `bookmarks`** (shareable, not private-only) with the kinds of §5, in the app list as "Bookmarks: links, folders, the reading list and page copies". A folder is a container: its links follow it (the `parent` cascade every shared container uses); `mine` records stay their person's own; a locked folder's sealed links pass through untouched.
- **Feature `public-folders`**: a public view-only page for a shared folder at a long random link, showing names, addresses, sites, tags and dates (never notes or page copies), plus `…/rss` with the newest 50. **Make a new link** replaces the token, and the old one stops working.
- **Black-box tests** (`test/bookmarks.test.mjs`), run on Rust: the collection, sharing a folder with its links following, `mine` staying private, the public page and RSS without notes, a new token killing the old one, a locked folder's sealed data kept as sent.

## 9. Order and effort

| Pass | What | Effort |
|---|---|---|
| 1 | This outline, the handover and pictures in the repo | done |
| 2 | The engine and `plenty-links`, with every unit check in §14 and the readability trial | the biggest |
| 3 | The `plenty-ui` pieces, locked containers, icons, on `bookmarks-core`, Check green | medium |
| 4 | `crates/logic`, `crates/app`, `android/`, build.yml, release.yml, Build green | the biggest |
| 5 | Plenty Connect's collection and `public-folders`, black-box tests green | medium |
| Part B | The Pixel: every screen, share from three apps, the weekly check by hand, offline reading, widgets, tile, shortcuts | a day |

## 10. Decisions made for Declan (16 December 2026)

- The Rust server gets the Plenty Connect pieces (it's what ships); the Node server stays 0.22.0 and is not changed.
- One new Core crate, `plenty-links`, holds `links` and `bookmark_files` together, pure Rust, so the extension can use the same code as WebAssembly.
- **Locked folders' key comes from a password the person sets the first time they lock a folder** (asked once on each of their phones; the fingerprint, face or PIN opens it after that). The server can't read locked links, and nor can anyone with the server's data. Forgetting the password on every phone loses the locked links; the form says so.
- Page copies, pictures and site icons are kept in the app's store by hash, and are in backups and the Plenty Bookmarks file. In 0.1.0 the link's `copy` field syncs (so every phone knows a copy exists, its size and date) and each phone fetches its own copy of a link on its reading list when it next downloads; sending the copies' files through Plenty Connect follows when Core's record files are shared by more apps (suggested 0.2.0).
- The readability winner is picked on the trial's scores, not on its licence (both fit GPL-3.0).

## 11. Questions for Declan

None new: every one is covered by the answers of 14 and 16 December.
