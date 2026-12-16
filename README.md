<p align="center">
  <img src="docs/icon.svg" width="112" alt="Plenty Bookmarks icon">
</p>

<h1 align="center">Plenty Bookmarks</h1>

<p align="center">
  <strong>Your household's links, folders and reading list.</strong><br>
  Free and open source, for Android. Private by design: no account, no ads, no tracking.
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/plenty-bookmarks/releases"><img alt="Beta version" src="https://img.shields.io/github/v/release/plentysoftware/plenty-bookmarks?include_prereleases&label=beta&color=0F766E"></a>
  <img alt="Android 8.0 or newer" src="https://img.shields.io/badge/Android-8.0%2B-0F766E">
  <img alt="Licence: GPL-3.0" src="https://img.shields.io/badge/licence-GPL--3.0-0F1F3A">
  <img alt="No account, no ads, no tracking" src="https://img.shields.io/badge/no%20account%20·%20no%20ads%20·%20no%20tracking-grey">
</p>

Plenty Bookmarks keeps a household's links. Save a link from any app with the share button, sort it into folders and tags, keep a reading list with offline copies and a reader view, find broken links each week, and share folders through your own Plenty Connect server, with an optional public view-only page and RSS feed.

> **Beta, not released yet.** Plenty Bookmarks 0.1.0 is being built. The browser extension (a fork of floccus) comes later.

## What it does

- **Save from anywhere:** share a link to **Bookmarks** (it goes straight to the last folder used: "Saved to Recipes · Change") or to **Add to reading list**. A message with several links saves each one. Tracking bits like `utm_source` and `fbclid` are taken out.
- **Folders and tags:** folders inside folders, tags on any link, Unsorted for quick saves, smart folders (saved searches), favourites pinned under the bar.
- **Search:** titles, addresses, notes, tags and page copies, plus `tag:`, `folder:`, `site:`, `is:reading`, `added:2026-12` and more.
- **Reading list:** offline copies on Wi-Fi, a reader view with text size, spacing, theme and font, where you're up to (each person's own), reminders, and a "still want these?" nudge.
- **Link checks:** each week on Wi-Fi, broken and moved links found, with the page copy or the Wayback copy offered for a dead one.
- **Rules:** tag and sort new links by themselves. No AI anywhere.
- **Locked folders:** behind your fingerprint, face or PIN, hidden from search, and sealed end to end on your server.
- **Sharing:** share a folder with the household or chosen people (reading lists and favourites stay each person's own), with a public view-only page and RSS feed.
- **Clean up:** saved twice (merge), broken, moved, not opened in a year, unread for 60 days.
- **Your data:** browser bookmarks (HTML) and XBEL both ways, Karakeep and Linkwarden (files or straight from their servers), Pocket CSV, CSV out, a folder as a web page, and the Plenty Bookmarks file. A backup a day.
- **Quick to reach:** favourites and reading list widgets, a Quick Settings tile (Save copied link), and shortcuts (New link, Reading list).

## Build

Plenty Bookmarks is Rust on [Plenty Core](https://github.com/plentysoftware/plenty-core): the engine (`crates/bookmarks`), the app logic (`crates/logic`), the screens (`crates/app`, Slint) and a thin Android wrapper (`android/`). Builds run in GitHub Actions (`build.yml`); releases are signed there (`release.yml`).

## Credits

Ideas from Karakeep, Linkwarden, linkding, Linkora and Wallabag (ideas only, no code). Readable copies with `libreadability` (MIT), a port of readeck's readability and Mozilla's Readability. Full list in Settings › About.

## Licence

GPL-3.0.
