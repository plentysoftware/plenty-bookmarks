# Plenty Bookmarks: status

## Version

Not released. Building **0.1.0 (beta)** in Rust on Plenty Core, branch `rust`. App ID `org.plentysoftware.bookmarks`, VERSION_CODE 10 (APKs 101, 102, 103). A new app in the Plenty Apps family.

## Part A (laptop, 16 Dec 2026)

- **Pass 1 (done):** the outline (`docs/outlines/`, also in the inbox), the design handover 1.0.0 and the pictures.
- **Pass 2 (done):** Plenty Core's `plenty-links` on `bookmarks-core` (45 tests: every tracking key and that nothing else changes, 60 match-key pairs, page details, readable copies, every link-check outcome, Netscape HTML from Firefox, Chrome, Edge, Brave, Vivaldi, Safari, Pocket and linkding, XBEL from floccus, both ways, never crashing); the engine `crates/bookmarks` (73 tests: records with unknown fields and kinds kept, settings and the phone-only keys, saving with cleaning, duplicates, the last folder used and Rules in order, tags, search and every search word, locked folders left out, folders without loops, each tab's rows, the reading list, link checks, Clean up with merge, Karakeep, Linkwarden and Pocket imports, CSV with the formula guard, a folder as a web page, the Plenty Bookmarks file locked and unlocked, the zip bomb).
- **The readability trial (handover §11), 16 Dec:** 30 saved pages (8 blogs, 8 docs, 7 news and Wikipedia, 5 recipes, 2 error pages; `tools/readability-trial/`, pages not kept). `libreadability` 0.3 won: on the pages where the two differed it kept only the article where `readabilityrs` kept author boxes, change logs and a page of comments (Martin Fowler, LWN, NASA, NYT Cooking), and it was 5 to 15 times faster (2–10 ms a page against 11–135 ms). `readabilityrs` did better only on pages with no article, which the copy now refuses anyway (fewer than 80 words, or more than half the words in links). Cost: it brings a second copy of the HTML parser and `chrono`; accepted for the better copies. One client-drawn news page (ABC) still gives a copy of its menu.
- Pass 3: Plenty Core's screen pieces on `bookmarks-core`.
- Pass 4: the app (`crates/logic`, `crates/app`, `android/`), build.yml, release.yml.
- Pass 5: Plenty Connect's `bookmarks` collection and `public-folders` on `bookmarks-connect`.

## Decisions made for Declan

See the outline §10 (16 Dec).

## Held (each with the suggestion being built)

- The browser extension, the Browsers tab and Settings › Browsers: later (Declan, 16 Dec).

## Open questions

None new.
