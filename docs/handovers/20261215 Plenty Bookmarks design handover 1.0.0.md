20261215 · Plenty Bookmarks design handover · 1.0.0

# Plenty Bookmarks: design handover

**For:** Claude Code, building Plenty Bookmarks in Rust on Plenty Core, its Plenty Core pieces, its Plenty Connect update and (in its second step) the Plenty Bookmarks browser extension. **From:** the Plenty Bookmarks design chat, 15 December 2026, after reading the Plenty Software Standard 3.2.0, the app layout sheet 2.2.0 and the new-app starter 3.2.0, and after researching Karakeep, Linkwarden, linkding, Linkora, Wallabag, floccus, the browser bookmark file formats and the Rust crates named in §11. **Replaces:** nothing (a new app).

## Contents

1. Read this first
2. Decisions Declan made
3. The app: what stays the same
4. Today's app against the Standard (new app: skipped)
5. The screens
6. New in this release
7. Settings
8. Rules the engine must keep
9. Data
10. Inventory
11. Crates (and the shell)
12. For Plenty Core and Plenty Connect
13. Order of work
14. Checks
15. Still open
16. Pictures and where the files go

---

## 1. Read this first

- **The job:** a new Plenty app that keeps a household's links. It saves links from any app through the share sheet, sorts them into folders and tags, keeps a reading list with offline copies and a reader view, checks for broken links each week, and shares folders through Plenty Connect, with an optional public view-only page and RSS feed. A browser extension, a fork of floccus, follows as the second step and keeps desktop browsers' bookmarks and Chrome's reading list in step with the app through Plenty Connect.
- **Two releases:** the first release (0.1.0) has three tabs, **Links / Folders / Reading list**. The **Browsers** tab and the Browsers Settings row appear in the release that ships the extension. Both are designed here.
- **Not to change:** the name, app ID, colours, icon (option A, §3), the tab names and their order, the Settings order, and every word on the pictures, unless §7 or §8 corrects it.
- **No AI anywhere.** Tags come from people and from Rules, never from a model (Declan, 15 December 2026).
- **Where to ask:** anything not covered here or in the Standard goes in `docs/STATUS.md` under Open questions. A new screen, a changed design or a new setting goes back to a design chat.
- **Pictures:** `docs/designs/` (copied from the inbox's `Designs/`). The live canvas these came from is the design chat's; the PNGs are the source of truth for Claude Code.

## 2. Decisions Declan made

All 15 December 2026.

| Decision | Why |
|---|---|
| Name **Plenty Bookmarks**, home name **Bookmarks** | The plain word people look for, even though it saves links too |
| Inspired by Karakeep and Linkwarden: take the best features of each, plus linkding, Linkora and Wallabag (ideas only, never their code) | Declan: "combine all the best features" |
| Folders (one place a link lives, folders inside folders) plus tags (many labels a link can have). "Categories" are tags | One system, not two that overlap |
| Tags are added wherever a link is edited (a link's screen, Add a link, selecting several, Rules), and search finds links by tag ("cooking" finds recipes and pans together). No Tags tab; a Tags chip on Folders lists every tag | Declan: tags are worth integrating; search by tag matters most |
| Keep a copy of the page (readable text and its pictures, or the PDF itself) | Links that die still open |
| Weekly broken-link check | Declan: "an awesome feature" |
| Public view-only link for a shared folder, with an RSS feed | Declan's yes |
| No AI tagging; Rules instead | No AI features in the Plenty family yet |
| No family door to Plenty News | News already saves stories; may be added later if asked for |
| Bottom bar **Links / Folders / Reading list / Browsers**; Browsers comes with the extension | Declan picked the four tabs |
| **"To read" is called "Reading list"** everywhere | Declan |
| The extension uses the browser's own reading list where there is one (Chrome 120 and newer, and browsers built on it that keep it) | Declan |
| Reading list extras: download for offline, reader view, reading time, where you're up to, mark as read at the end, reminders, the 60-day "still want these?" card | Declan: all of them |
| Extension extras: save all open tabs to a folder and Open all, right-click save, search from the address bar, a keyboard shortcut | Declan: all recommendations accepted |
| Clean up screen, folder icons and colours, drag to arrange, import straight from a Karakeep or Linkwarden server, keep PDF links as files, export a folder as a web page, share by QR code and Send to a device nearby, Reading list widget and Quick Settings tile | Declan: all recommendations accepted |
| Quick saves go straight to the last folder used ("Saved to Recipes · Change"); an **Unsorted** folder that can't be deleted catches the rest | Recommended, accepted |
| Reading list and Favourites are each person's own, even inside a shared folder | Like Karakeep; accepted |
| Smart folders (saved searches) | Accepted |
| Remove tracking from links when saving, on by default | Fits the family's privacy promise |
| Page copies: off to start with for ordinary links, switchable per folder; "Also send to the Wayback Machine" offered, off by default, with an ⓘ saying the copy is public | Accepted |
| Link checks run on the phone, weekly, on Wi-Fi only; they also spot moved links and offer the page copy or Wayback copy of a dead one | Accepted |
| Locked folders (fingerprint or PIN), hidden from search | Accepted |
| Highlights in page copies: not in the first releases | A lot of design; fine later |
| Links only: no notes, pictures or PDFs of their own (Notes, Gallery and Files do those) | Accepted |
| **The extension is a fork of floccus** (MPL-2.0): Claude Code takes its code apart, keeps what is reliable, removes every sync service but Plenty Connect, rebrands it as Plenty Bookmarks and gives it the Plenty look; or rewrites it, whichever is better | Declan's call. This changes the Standard §4.4 ("no other app's code") and §4.3 (JavaScript in an extension); Declan's word wins and both go in §12 as Standard changes |
| Colours: **teal #0F766E** with a **yellow accent #F7C948** | Declan picked teal and yellow; this yellow is warmer than Phone's #FFD166 so the two apps read apart |
| Icon: **option 3, the book in the middle, colouring A** (teal symbols on white ribbons) | Declan, after the redrawn globe, link and book |

## 3. The app: what stays the same

| | |
|---|---|
| Name | Plenty Bookmarks |
| Home-screen name | Bookmarks |
| Short name (Settings header, own section labels) | Bookmarks |
| Repo | `plentysoftware/plenty-bookmarks` (Declan creates it) |
| App ID | `org.plentysoftware.bookmarks` (debug: `org.plentysoftware.bookmarks.debug`) |
| Signing | The family's one release key (`PLENTY_KEYSTORE_B64`, `PLENTY_KEYSTORE_PASSWORD`, `PLENTY_KEY_ALIAS`) |
| App colour | **#0F766E** (white text 5.5:1) |
| Accent | **#F7C948** (on dark cards 10:1; dark text on it 10:1). Text on the accent is dark (#1B1400) |
| Nearest neighbours | Phone #0E4A4A / #FFD166 (darker teal, cooler yellow); Plants #2D6A45 (greener). Add the row to the Standard's §3 table |
| Icon | Three ribbons on the app colour: a globe on the left ribbon, an open book on the taller middle ribbon, a link on the right, the symbols in the app colour, each centred on its ribbon. Files: `Plenty Bookmarks.svg`, `Plenty Bookmarks.png` (512), `Plenty Bookmarks foreground.svg` (adaptive icon's front layer), `Plenty Bookmarks one colour.svg` (Android's themed icon) |
| Bottom bar | Links · Folders · Reading list · Browsers (Browsers only once the extension ships). Icons: link, folder, book, monitor |
| Theme | True black by default; Light and Dark in Make it yours |
| Version | 0.1.0 (beta); Plenty Core pinned at the version holding §12's pieces |
| Collection | `bookmarks` (new, §9) |
| Backups row | Yes |
| Notifications row | Yes |
| Permissions row | Yes (notifications only) |

## 5. The screens

Every screen follows the layout sheet. "Main" screens have the cog last; sub-screens have no cog. Pictures are in `Designs/` as `20261215 Plenty Bookmarks <name>.png`. Screens without their own picture are built from Plenty Core's shared screens, as described.

### 5.1 First open · `First open.png`
The icon, **Plenty Bookmarks**, then: "Your links, folders and tags stay on this phone. Bookmarks only visits the websites you save, to get their titles and pictures. No ads, no tracking, no account." Buttons: **Start fresh** (main), **Bring in a backup**, **Join Plenty Connect** (one-colour Plenty Connect logo), link **Read the privacy policy**. "Use Plenty Connect?" replaces it when the phone has joined, listing what Bookmarks syncs: Links and folders · Reading list · Page copies · Rules and smart folders · Settings. No choices that can't wait.

### 5.2 Links tab · `Links tab.png`
- Top bar: title **Links**; icons sort, filter, ⋮, cog. Search bar **Search links and tags**. Chips: **All** · **Favourites** · **Broken (n)** (only while there are broken links) · **Unsorted**.
- Pinned under the bar: favourites as small pills with a star (tap opens the link; hold to unpin).
- Content: links grouped by when they were saved (**Today**, **This week**, **This month**, then month names), each a row: the site's icon (or its first letter in a circle in a colour from the site), the title, then "site · folder · tags" in grey. A people icon after the folder name when the folder is shared. A book icon on the right when the link is on your reading list. A broken link says **⚠ Can't be reached** in place of the site.
- Main action **+** opens Add a link.
- ⋮: **Select** · **Clean up** · **Import links** · **Export**.
- Tap opens the link's own screen; long-press selects. Sort (shared picker): Newest first (default) · Oldest first · Name · Website · Last opened; Show as: List (default) · Cards with pictures · Compact.

### 5.3 Folders tab · `Folders tab.png`
- Title **Folders**; icons sort, ⋮, cog. Search bar **Search folders and tags**. Chips: **All** · **Mine** · **Shared with me** · **Tags**.
- Cards: **Unsorted** ("Quick saves land here", count); **Your folders** (icon in the folder's own colour, name, a line: "3 folders inside", "Shared with the household", "Shared with 2 people", "Page copies kept", or "Locked · hidden from search", the count, ›); **Smart folders** (layers icon, name, its search in words, count); **Shared with me** (people icon, "From Sam · view only").
- **Tags** chip: every tag with its count, sorted by name or by count; tap shows that tag's links; hold selects to rename or delete a tag (renaming changes it on every link).
- Main action **+** opens a short menu: **New folder** · **New smart folder**.
- Arranging: hold to select, drag to move, "Move earlier" / "Move later" for screen readers.

### 5.4 A folder · `A shared folder.png`
- Sub-screen: back, the folder's name, icons search, share, ⋮. A line under the title: "Shared with the household · 58 links" (or "Only you · 12 links").
- If shared: a card with who it's shared with and their rights (**Plenty Family · 4 people · Can edit**) and **Public link** with its switch ("View only · with an RSS feed"). Tapping the public row (when on) gives **Copy the link**, **Show the QR code**, **Copy the RSS feed**, **Make a new link** (the old one stops working).
- Tag chips for the tags used in this folder.
- Links as on the Links tab, plus "Added by …" in shared folders.
- ⋮: **Rename** · **Icon and colour** · **Page copies for this folder** (Same as Settings · Keep copies · Don't keep copies) · **Open all** · **Export as a web page** · **Lock this folder** · **Move** · **Delete** (red; goes to the bin with everything in it).
- Main action **+** adds a link straight into this folder.

### 5.5 Reading list tab · `Reading list tab.png`
- Title **Reading list**; icons sort, filter, ⋮, cog. Search bar **Search the reading list**. Chips: **Unread (n)** · **Read** · **Downloaded**.
- A reminder card when a reminder is set: "Reminder Saturday at 8:00 am · 3 links to read" ›.
- Rows: icon, title, "site · 8 min read", and on the right a green tick in a circle when downloaded for offline, or "Waiting for Wi-Fi". A progress bar under the row in the accent shows how far you've read.
- The "still want these?" card (only when Settings › Reading list › Ask about unread links after is set; off by default): "3 links unread for 60 days · Still want them on your reading list?" with **Keep them** and **Review**.
- Main action **+** adds a link straight to the reading list.
- Tapping a link opens the reader view if there's a copy, otherwise the browser.

### 5.6 Browsers tab · `Browsers tab.png` (the extension's release)
- Title **Browsers**; icons ⋮, cog.
- Card: "Your browsers, in step · The Plenty Bookmarks extension keeps each browser's bookmarks the same as the Browser bookmarks folder, through Plenty Connect."
- **Connected:** one row per browser: "Firefox · Fedora laptop · In step 2 min ago · 1,204 bookmarks" with a green tick; a browser not heard from for 7 days gets ⚠ and "Not in step for 9 days · Open Firefox to catch up". **Firefox on Android shows "Saves pages and the reading list only"**: Firefox for Android gives extensions no bookmarks API, so its own bookmarks can't be kept in step.
- **Where they go:** **Browser bookmarks** (the folder that mirrors the browsers: "Bookmarks bar · Other bookmarks · Mobile", count); **Reading list** ("Chrome, Edge and Brave keep theirs in step", count; confirm Edge and Brave during the extension work, §15).
- Main button **Add a browser**: a full screen with the steps (install from Firefox Add-ons or the Chrome Web Store, then join with the QR code shown on this screen or a join link). Tap a browser row to rename it or **Remove this browser** (red, a dialog; nothing in the folder is deleted).

### 5.7 A link · `A link.png`
- Sub-screen with no title in the bar (the title is on the page); icons favourite (star), share, open in the browser, ⋮.
- The preview picture (or a tile with the site's icon and name), the title, "Saved 12 December 2026 · Home".
- Buttons **Open** (main) and **Read the copy** (outlined; only when there's a copy).
- Card: Tags (chips; tap to change), Note.
- Card: **On the reading list** (switch), **Folder** (value ›), **Page copy** ("Kept 12 December 2026 · 48 KB" ›: Read it · Get a new copy · Remove the copy), **Link check** ("Working · checked 14 December 2026", or "Can't be reached since 7 December 2026" with **Open the page copy** and **Open the Wayback copy**, or "Moved to …" with **Update the link**), **Address** (the cleaned address).
- ⋮: **Change** · **Copy the link** · **Show as QR code** · **Send to a device nearby** · **Remind me to read this** · **Move** · **Delete** (straight to the bin, with Undo).

### 5.8 Add a link · `Add a link.png` (also Change a link)
- Full-screen form, title **Add a link** (or **Change link**), one **Save** pinned at the bottom.
- When the link is already saved, a card at the top: "You saved this on 3 March 2026 · In Recipes to try · **Open it**".
- **Address** (with "Tracking bits taken out" under it when anything was removed), **Title** (filled in from the page), **Folder** ›, **Tags** ›, **Note**, **Add to the reading list** (switch), **Keep a copy of the page** (switch; starts from the folder's setting).
- Leaving with changes asks "Save your changes?".

### 5.9 Saving from the share sheet (no picture)
Sharing a link to Bookmarks saves it straight away to the last folder used and shows the shared message **"Saved to Recipes · Change"** (Change opens Add a link). With Settings › Saving links › Ask before saving on, the Add a link form opens instead. Sharing text with several links in it saves each one. A second entry in the share sheet, **Add to reading list**, saves straight to the reading list.

### 5.10 Reader view · `Reader view.png`
- Sub-screen: back; icons **Text and theme** ("Aa"), share, open in the browser, ⋮. A thin progress bar in the accent under the bar.
- "home-assistant.io · 8 min read · kept 12 December 2026", the title, then the readable text with its pictures.
- **Text and theme** opens Plenty Core's quick panel: **Text size** and **Line spacing** sliders, **Theme** (Light · Dark · True black, starting from the app's theme), and **Mark as read** as the panel's main button.
- Reaching the end marks it read (Settings › Reading list). Where you stopped is kept and synced.
- A PDF copy opens in Plenty Core's PDF page viewer (PdfRenderer in the shell).

### 5.11 Search · `Search by tag.png`
- Typing in any search bar opens this screen: back, the search box, chips **All (n)** · **Links** · **Folders** · **Tags** · **Page copies**.
- Groups: **Tags** (matching tags with counts), **Links tagged …**, other matching links (title, address, note), **Found in page copies** (with a short piece of the text, the word in the accent).
- The search words in §8.6 work here.

### 5.12 Clean up · `Clean up.png`
- Sub-screen from Links › ⋮ › Clean up; title **Clean up**, "Last checked 14 December 2026"; ⋮ has **Check now**.
- Rows, each with one tonal button: **Saved twice** (Merge), **Broken links** (Fix), **Moved links** (Update), **Not opened in a year** (Review), **Unread for 60 days** (Review). A row only shows when it has something.
- A worked example for Saved twice: each copy as an outlined card (folder, saved date, tags or source), "Merging keeps one link in House, with every tag and note from both.", **Merge** (main) and **Keep both**.
- Review lists use selecting (long-press) with Move to the bin.

### 5.13 Settings · `Settings.png`, `Settings - Saving links.png`
See §7.

### 5.14 Shared screens from Plenty Core (no pictures)
Recycle bin, Your data, Backups, Plenty Connect (with What this app sends and Stays on this phone), Other ways to sync, Notifications, Permissions, Make it yours (with Widgets), Accessibility, Language and region, Format, Privacy and security (with Going online), Help, Send feedback, About, the share screen (`ShareSheet`: private, household, chosen people, can edit or view only), the selecting bar (✕ · "2 selected" · Move, Tag, Add to reading list, Share · ⋮ with Select all and **Delete** in red), dialogs, menus and pickers.

### 5.15 The browser extension · `Extension on a computer.png`, `Extension on Firefox for Android.png`
- **Computer:** the toolbar button opens a popup: an app-colour header with the icon, **Plenty Bookmarks** and a cog (the extension's settings page); the current page (icon, title, site); **Folder** ›, **Tags** ›; **Save** (main) and **Add to reading list** (outlined); **Save all 6 tabs to a folder** ("Opens again with Open all"); a hint line "Search from the address bar: type bm and a space · Ctrl+Shift+S saves this page"; a status card "In step with Plenty Family · 2 min ago · 1,204 bookmarks" with a sync button.
- Right-click on a link or page: **Save link to Bookmarks** · **Add to reading list**.
- The browser's own bookmarks bar and folders stay where they are and in step with the app's **Browser bookmarks** folder.
- **Firefox for Android:** the same popup as a sheet from the bottom ("Save to Bookmarks", the page, Folder, Tags, **Save**, **Reading list**, **Save all 4 tabs to a folder**, "In step with Plenty Family · 2 min ago"). No bookmark syncing there (no API).
- **The extension's settings page** (opened from the cog; build it in the same look, a full page with the Plenty Settings order where it applies): Plenty Connect (join with a join link or QR code, status, Sync now, leave), Which folder (Browser bookmarks by default), Reading list (keep in step, on), Address bar word (bm), Keyboard shortcut (shows the browser's own setting), What leaves this browser, About.

### 5.16 Widgets, tile and shortcuts (no pictures; they follow the app's colours)
- **Folder widget:** a list of one chosen folder's links, or your favourites; tap opens; header + adds.
- **Reading list widget:** unread links with reading time and progress.
- **Quick Settings tile:** "Save copied link": saves the link on the clipboard to the reading list (or says "Nothing to save" when there's no link).
- **Shortcuts (hold the icon):** New link · Reading list.

## 6. New in this release

All new; the whole app is new. Things that come in the **extension's release**, not 0.1.0: the Browsers tab and Settings › Browsers, the extension itself, Browser bookmarks mapping, and the browser reading list sync.

## 7. Settings

### 7.1 The main page (Standard §8.1)
Header card: the icon on an app-colour tile, **Bookmarks**, "Links, folders, sharing and how Bookmarks keeps them".

1. Plenty Connect · Other ways to sync
2. Your data · Backups · Recycle bin
3. The app's own, under two labels: **Links**: Saving links · Rules · Link checks · Locked folders · Browsers (from the extension's release). **Reading**: Reading list · Page copies
4. Notifications
5. Permissions
6. Look and feel: Make it yours · Accessibility · Language and region · Format
7. Privacy and security
8. (no Advanced)
9. Help and About: Help · Send feedback · About · Plenty Software

Own-row icons: Saving links (download arrow), Rules (sliders), Link checks (tick in a circle), Locked folders (lock), Browsers (monitor), Reading list (book), Page copies (page).

### 7.2 Saving links · `Settings - Saving links.png`
Header: "How new links are saved and tidied".

| Row | Values · default | Key |
|---|---|---|
| *From the share button* | | |
| Save to | Last folder used · Unsorted · a folder you choose · **Last folder used** | `save.target` |
| Ask before saving ("Show the form instead of saving straight away") | on/off · **off** | `save.ask` |
| *Tidying* | | |
| Remove tracking from links ("Takes out bits like utm_source and fbclid") | **on** | `save.cleanTracking` |
| Get titles, pictures and site icons | **on** | `save.fetchDetails` |
| Add new links to the reading list | **off** | `save.toReadingList` |
| *Already saved* | | |
| When a link is already saved | Tell me · Save it again · Open the saved one · **Tell me** | `save.duplicates` |
| *Opening links* | | |
| Open links in | The phone's browser · Ask each time · The page copy first · **The phone's browser** | `open.with` · phone-only |

### 7.3 Rules
Header: "Tag and sort new links by themselves". A list of rules (name, "When … then …" in words, its switch), drag to set the order, **+** for **New rule**. The rule form (full screen, pinned Save):
- **Name**
- **When** (one or more, all must match): The address contains · The website is · The title contains · It came from (Share button · Extension · Import)
- **Then** (one or more): Put it in a folder · Add tags · Add to the reading list · Add to favourites · Keep a copy of the page
- **Run on links I already have** (a button on a saved rule: "Changed 12 links")

Rules are records (`kind: rule`) and sync.

### 7.4 Link checks
Header: "Find links that stopped working".

| Row | Values · default | Key |
|---|---|---|
| Check links | Off · Every week · Every month · **Every week** | `checks.every` |
| Only on Wi-Fi | **on** | `checks.wifiOnly` · phone-only |
| Only while charging | **off** | `checks.charging` · phone-only |
| When a link has moved | Ask me · Update it · **Ask me** | `checks.moved` |
| Look for a Wayback copy of broken links (ⓘ: this asks archive.org) | **off** | `checks.wayback` |
| Check now | button | — |

### 7.5 Locked folders
Header: "Folders that need your fingerprint or PIN".

| Row | Values · default | Key |
|---|---|---|
| Lock again after | Straight away · 1 minute · 5 minutes · **1 minute** | `lock.after` · phone-only |
| Hide locked folders from search | **on** | `lock.hideFromSearch` |
| Hide locked folders until unlocked | **off** | `lock.hideFolders` |

Locking uses the phone's fingerprint, face or PIN (Plenty Core). A locked folder can't be shared or have a public link.

### 7.6 Browsers (the extension's release)
Header: "Keep your browsers' bookmarks in step". Connected browsers (as on the tab), **Browser bookmarks folder** (value: the folder that mirrors the browsers; **Browser bookmarks**; key `browsers.folder`), **Keep the browser reading list in step** (**on**; `browsers.readingList`), **Add a browser**.

### 7.7 Reading list
Header: "How the reading list downloads and reads".

| Row | Values · default | Key |
|---|---|---|
| *Offline* | | |
| Download for offline | Off · On Wi-Fi · Always · **On Wi-Fi** | `reading.download` · phone-only |
| Keep downloads | Until read · 30 days after reading · Always · **Until read** | `reading.keep` |
| *Reading* | | |
| Mark as read at the end | **on** | `reading.markAtEnd` |
| After reading | Keep under Read · Move to the bin · **Keep under Read** | `reading.afterRead` |
| Text size, Line spacing | Plenty Core's slider · the middle | `reader.size`, `reader.spacing` |
| Theme for reading | Same as the app · Light · Dark · True black · **Same as the app** | `reader.theme` |
| Font | Sans · Serif · **Sans** | `reader.font` |
| *Reminders* | | |
| Reading reminders | Off · Every day · Every week · **Off** | `reading.reminders` |
| Day and time (when on) | Plenty Core's DayCircles and TimePicker · **Saturday, 8:00 am** | `reading.reminderAt` |
| Ask about unread links after | Off · 30 days · 60 days · 90 days · **Off** | `reading.nudgeAfter` |

### 7.8 Page copies
Header: "Copies of pages, so links that stop working still open".

| Row | Values · default | Key |
|---|---|---|
| Keep page copies | Off · Reading list only · Every link · **Reading list only** | `copies.keep` |
| Keep PDF links as files | **on** | `copies.pdfs` |
| Also send to the Wayback Machine (ⓘ: this makes a public copy on archive.org) | **off** | `copies.wayback` |
| Space used | "Page copies use 412 MB" › (list by folder, **Remove copies of read links**) | — |

Each folder's own choice (5.4 ⋮) beats this setting.

### 7.9 Shared pages: what's particular to Bookmarks
- **Plenty Connect › What this app sends:** Links and folders · Reading list and where you're up to · Page copies · Rules and smart folders · Settings (all on). **Stays on this phone, never sent:** "Which browser opens links, when downloads and link checks run, the Karakeep and Linkwarden access keys, and how long locked folders stay open."
- **Your data:** Choose what to export: Links and folders · Tags · Reading list and where you're up to · Rules and smart folders · Page copies · Settings · Plenty Connect details; Kind of file: **Plenty Bookmarks file** · **Browser bookmarks (HTML)** · **CSV**. Choose what to import (the same ticks). **Other apps and files:** Bring in browser bookmarks (HTML) · Bring in from Karakeep (a file, or straight from a server) · Bring in from Linkwarden (a file, or straight from a server) · Bring in from Pocket (CSV) · Bring in bookmarks from floccus (XBEL) · Export a folder as a web page. **On this phone:** What's stored · Reset all settings.
- **Import from a server:** a full screen: Address, Access key (PasswordFields), **Bring them in**. A progress dialog, then "Added 812 links, 34 lists as folders and 120 tags". The key is used once and not kept unless "Keep the key for next time" is ticked (phone-only, Keystore).
- **Backups:** the standard page; backups hold everything Choose what to export holds, page copies included.
- **Recycle bin:** standard; a folder comes back with its links, a link with its tags, note, copy and place.
- **Notifications:** **Reading reminders** (on), **Broken links** (on: "2 links stopped working"), Plenty Core's sync problems. Each has its switch. Android's notification settings last.
- **Permissions:** **Notifications** ("For reading reminders and broken links"). It never asks for location, contacts, the camera (except Plenty Core's QR join) or files.
- **Make it yours › Widgets:** Add the folder widget · Add the reading list widget · Add the Quick Settings tile · Widget style · the shortcuts line "Hold the Bookmarks icon for New link and Reading list."
- **Privacy and security › Going online:** **Websites you save** ("Gets titles, pictures, page copies and link checks from the websites you save"; on; turning it off keeps saving but fetches nothing), **archive.org** (off; for Wayback copies and checks), **Karakeep and Linkwarden servers you bring links in from** (only while importing). Hide from screenshots is on. App lock as standard.
- **About › Credits:** every crate (§11); "ideas from Karakeep, Linkwarden, linkding, Linkora and Wallabag"; the extension's About credits floccus (MPL-2.0).

## 8. Rules the engine must keep

### 8.1 Cleaning a link (on save, when `save.cleanTracking` is on)
Remove these query keys, case-insensitively, and leave everything else exactly as it was: any starting `utm_`, and `fbclid`, `gclid`, `dclid`, `gbraid`, `wbraid`, `msclkid`, `yclid`, `twclid`, `ttclid`, `igshid`, `mc_cid`, `mc_eid`, `_hsenc`, `_hsmi`, `mkt_tok`, `oly_anon_id`, `oly_enc_id`, `vero_id`, `wickedid`, `si` (only on `youtube.com`, `youtu.be` and `open.spotify.com`). Keep the original in the record's `originalUrl` only if it differed. The list lives in Plenty Core (§12) so Messages, News and others can use it.

### 8.2 Duplicates
Two links are the same when their **match keys** are equal: scheme dropped, host lower-cased with a leading `www.` dropped, default port dropped, the cleaned query with keys sorted, the trailing `/` dropped, the fragment kept only when it looks like a route (`#/` or `#!`). Duplicates are found on save (Settings › Saving links), on import (never added twice; tags and notes merged into the one already there), and on the Clean up screen.

### 8.3 Fetching details
On save (when Going online › Websites you save is on): one GET, following up to 5 redirects, 10 seconds, 5 MB at most, through Plenty Core's network piece. Read the title (`og:title`, then `<title>`), description, site name, preview picture (`og:image`, resized to at most 1200 px wide, kept by hash) and site icon (`apple-touch-icon`, then `icon`, then `/favicon.ico`; resized to 96 px). Nothing is fetched for addresses on the person's own network unless they typed them. A page that can't be reached keeps the address as the title and is tried again later.

### 8.4 Page copies
- Readable copy: the readability crate's article (§11), cleaned by `ammonia` to a small set of tags (headings, paragraphs, lists, links, `img`, `figure`, `blockquote`, `pre`, `code`, `table`), pictures fetched and kept by hash (at most 40 pictures and 20 MB a page). Reading time = words ÷ 230, rounded up, at least 1 minute.
- A PDF link (by `Content-Type` or `.pdf`) keeps the file itself, up to 50 MB.
- A copy is never changed in place: Get a new copy makes a new one and the old goes to the bin.

### 8.5 Link checks
Weekly (or monthly) through WorkManager, on Wi-Fi and charging as set, at most 4 requests at a time, at most 1 a second to the same website, a HEAD request, then a GET if HEAD isn't allowed. **Working:** a 2xx after redirects that stay on the same address (ignoring http→https and `www.`). **Moved:** a permanent redirect (301 or 308) to somewhere else, or a final address on another website. **Broken:** 404 or 410, a name that doesn't exist, or no answer three checks in a row. 401, 403, 429 and 5xx answers count as **Working, couldn't check** (never broken). A check's result syncs, so one device checks for the household.

### 8.6 Search
Words match titles, addresses, notes, tags and page copies (whole words, any order, accents ignored). Also: `tag:cooking`, `folder:Recipes`, `site:taste.com.au`, `is:reading`, `is:read`, `is:favourite`, `is:broken`, `is:copy`, `is:shared`, `added:2026-12` (a month) or `added:>2026-12-01`, and `-` before any of them to leave it out. A smart folder saves one of these searches. Locked folders are left out unless unlocked and `lock.hideFromSearch` is off.

### 8.7 Rules
Run on every new link, in the order they're listed, after cleaning and fetching, before saving. Every rule that matches applies; a later folder choice wins over an earlier one; tags add up. Rules never run on edits, only on new links and on "Run on links I already have".

### 8.8 Reading list
"Where you're up to" is the share of the article's height scrolled (0–100), saved on leaving and every 10 seconds while reading. Reaching 95% marks it read when `reading.markAtEnd` is on. Reminders use Plenty Core's notifications and exact-time scheduling only when on. The 60-day card counts from when the link was added to the reading list.

### 8.9 Sharing
Sharing is set on folders only. A link follows its folder; a folder inside a shared folder follows it. Locked folders and Unsorted can't be shared. Reading list, favourites, where you're up to and last opened are each person's own (§9). Public links show the folder's links (title, address, site, tags, the date added; never notes, never page copies) and an RSS feed with the newest 50.

### 8.10 Browsers (the extension)
The **Browser bookmarks** folder holds one folder per browser root, named as the browser names it (Bookmarks bar / Bookmarks toolbar, Other bookmarks, Bookmarks menu, Mobile bookmarks). All browsers share them, so a bookmark added in Firefox's toolbar appears in Chrome's bookmarks bar. Changes in the app inside that folder go to every browser. Links elsewhere in the app never go to the browsers. Browser separators are kept as records (`kind: separator`) so the order survives. Chrome's reading list maps to the app's reading list both ways (title, address, read or not); Firefox and Safari have none.

### 8.11 Limits
Up to 200,000 links per person; folders nest up to 20 deep; a tag up to 60 characters; a note up to 20,000 characters; titles up to 500. Imports check every entry, never crash, and say what they did ("Added 1,204 links and 86 folders. 14 were already here.").

## 9. Data

### 9.1 On the phone
`plenty-store` (one SQLite file): records, the bin, page copies, pictures and icons by hash, phone-only flags, unknown fields kept. Full-text search uses SQLite's FTS5 (bundled) over titles, addresses, notes, tags and copy text.

### 9.2 The collection `bookmarks`, by kind

| Kind | Id | Fields |
|---|---|---|
| `link` | device prefix | `url`, `originalUrl?`, `matchKey`, `title`, `description?`, `site?`, `icon?` (hash), `image?` (hash), `folder` (id; Unsorted's id is `unsorted`), `tags` [strings], `note?`, `order?`, `source` (share, form, extension, import, rule), `addedBy` (personId), `added`, `copy?` {`hash`, `kind` text\|pdf, `size`, `at`, `words?`}, `check?` {`state` working\|unsure\|moved\|broken, `at`, `movedTo?`, `since?`}, `browser?` {`root`, `order`} |
| `folder` | device prefix (`unsorted` fixed) | `name`, `parent?`, `order`, `icon?`, `colour?`, `copies` (inherit\|keep\|none), `locked` (bool), `sharing` (Plenty Core's ShareSheet fields), `public?` {`on`, `rss`} |
| `smart` | device prefix | `name`, `search`, `icon?`, `order` |
| `rule` | device prefix | `name`, `on`, `order`, `when` [{`field`, `op`, `value`}], `then` {`folder?`, `tags?`, `readingList?`, `favourite?`, `copy?`} |
| `mine` | `<personId>.<linkId>` | `readingList` (bool), `readingListAdded?`, `read` (bool), `readAt?`, `progress` (0–100), `favourite` (bool), `pinned?`, `lastOpened?`, `remindAt?` |
| `separator` | device prefix | `folder`, `order` (browser separators) |
| `browser` | device prefix | `name`, `kind` (firefox, chrome, edge, brave, vivaldi, other), `platform`, `lastSync`, `count` |

- `mine` records are always private to their person, even inside a shared folder.
- Locked folders' links are **sealed end to end** (Plenty Core's sealing, as Music's sign-ins): the server stores them but can't read them (§15 item 2).
- Page copies, pictures and icons travel as files by hash and count towards the person's Plenty Connect storage.
- A new kind is never added to this collection later in a way an older Bookmarks would misread: older apps skip kinds they don't know and keep them.

### 9.3 What syncs and what never does
Syncs: everything in 9.2, and settings without the phone-only keys (§7). Never sent: the phone-only settings, access keys, offline-download state, which pictures are cached. "What this app sends" switches are honoured by Plenty Connect, Sync with another device and folder sync alike.

### 9.4 Import and export
- **Plenty Bookmarks file:** a zip with `bookmarks.json` (records), `settings.json`, and `files/<hash>` for copies, pictures and icons; locked when a password is given. Old files import into new apps and new into old (unknown fields kept).
- **Browser bookmarks (HTML):** the Netscape format every browser reads: `<DT><H3>` folders, `<DT><A HREF ADD_DATE LAST_MODIFIED TAGS>` links, `<DD>` notes; tags in `TAGS` (comma-separated, as linkding and Pocket write them). Reading: accept every browser's variants, `ICON` data, `SHORTCUTURL`, nesting without `<p>`. Every address and tag is HTML-escaped on export, and only `http`, `https` and `ftp` addresses are exported.
- **XBEL** (floccus's file): folders, bookmarks, separators, `desc` as the note.
- **Karakeep:** its export JSON (bookmarks, lists as folders, tags, notes, favourite and archive states), or its API with an access key.
- **Linkwarden:** its export JSON (collections and sub-collections as folders, tags, descriptions), or its API with an access key.
- **Pocket CSV:** `title, url, time_added, tags, status` (`status` unread → reading list).
- **CSV export:** title, address, folder path, tags, note, added, reading list, read; with Plenty Core's formula guard.
- **A folder as a web page:** one self-contained HTML file: the folder's name, its links grouped by sub-folder, each with its site icon (inline), title, address, tags and note; no scripts.

## 10. Inventory (the definition of done)

**Screens:** first open; Use Plenty Connect?; Links tab; Folders tab (with the Tags chip); a folder; Reading list tab; Browsers tab*; a link; Add a link / Change link; Saved message from the share sheet; reader view and its Text and theme panel; search; Clean up and its review lists; Tags list; new folder, rename, icon and colour, move; new smart folder; rule list and rule form; Add a browser*; import from a server; the extension's popup (computer and Firefox for Android)*, right-click menu*, address-bar search* and settings page*; every Settings page in §7; the shared screens in 5.14. (*: the extension's release.)

**Features:** save from the share sheet (link and reading list entries); several links from one share; cleaning; duplicate check; details fetching; folders in folders; tags; favourites and pinning; Unsorted; smart folders; Rules; reading list with offline downloads, reader view, progress, mark as read, reminders, the 60-day card; page copies and PDF files; link checks with moved and broken handling, Wayback lookups; Clean up with merge; locked folders; sharing, public links and RSS; QR code and Send to a device nearby; Open all; export a folder as a web page; import and export in every format in 9.4; search with its words; drag to arrange; selecting; the bin.

**Permissions:** notifications (POST_NOTIFICATIONS); internet (no row); the shell's camera only for Plenty Core's QR join.

**Notifications:** Reading reminders; Broken links; Plenty Core's sync problems.

**Widgets and the rest:** folder widget; reading list widget; Quick Settings tile "Save copied link"; shortcuts New link and Reading list; the share sheet entries "Bookmarks" and "Add to reading list".

**Formats:** Plenty Bookmarks file; Netscape HTML both ways; XBEL both ways; Karakeep and Linkwarden JSON and APIs (in); Pocket CSV (in); CSV (out); folder web page (out).

## 11. Crates (and the shell)

| Job | Crate or piece | Licence | Notes |
|---|---|---|---|
| Address parsing, cleaning, match keys | `url` | MIT/Apache-2.0 | Pure Rust; in Plenty Core's new `links` piece |
| Reading pages (titles, pictures, icons, Netscape HTML) | `scraper` | ISC | The family's choice |
| Readable copies | `libreadability` (MIT, a port of readeck's Go port of Mozilla's Readability) or `readabilityrs` (Apache-2.0) | MIT / Apache-2.0 | Test both on 30 saved pages (news, recipes, docs, blogs); pick the better; pure Rust |
| Cleaning copies | `ammonia` | MIT/Apache-2.0 | Pure Rust |
| XBEL | `quick-xml` | MIT | Pure Rust |
| JSON, CSV, zip, dates | `serde`, `serde_json`, `csv`, `zip`, `jiff` | MIT/Apache-2.0 | Family choices |
| HTTP | Plenty Core's network piece (`ureq` 3 + `rustls`) | | Redirect and size limits |
| Pictures and icons | Plenty Core's `photo` piece (`image`) | | Resize, strip the place |
| Full-text search | SQLite FTS5 through `rusqlite` (bundled) | MIT / public domain | Behind `plenty-store` |
| QR codes | Plenty Core's `rxing` piece | | |
| PDF pages | the shell's `PdfRenderer` | | Already on §4.3 |
| The extension's core | `wasm-bindgen`, `serde-wasm-bindgen` | MIT/Apache-2.0 | Records, sync, XBEL and HTML read in Rust compiled to WebAssembly; a thin JavaScript layer calls the browser's `bookmarks`, `readingList`, `tabs`, `contextMenus`, `omnibox` and `commands` APIs (§12) |

The shell: nothing new beyond what Plenty Core 0.12.0 lists (notifications, exact alarms for reminders, WorkManager for downloads and checks, the share sheet entries, widgets, the Quick Settings tile, shortcuts, fingerprint or PIN, the Keystore, PdfRenderer).

## 12. For Plenty Core and Plenty Connect

### 12.1 Plenty Core pieces (others will share them)
1. **`links`:** clean a link (8.1, the tracking list), make a match key (8.2), fetch details (8.3), readable copy (8.4), check a link (8.5). Messages, News and Talk can use cleaning and details; News uses the readable copy.
2. **`ReaderView`** in `plenty-ui`: the reader (text, pictures, links), progress reporting, the Text and theme quick panel (size, spacing, theme, font). News uses it too.
3. **`bookmark_files`:** Netscape HTML and XBEL, both ways, with test files from Firefox, Chrome, Edge, Safari, Brave, Vivaldi, Pocket, linkding and floccus. Compiled for Android and for WebAssembly (the extension).
4. **`TagPicker`** and **`TagChips`** in `plenty-ui`: choose tags with suggestions as you type and "Add 'cooking'"; chips that wrap. Notes, Recipes and Warranty can use them.
5. **`ProgressRow`**: a `Row` with a thin progress bar under it (the reading list).
6. **Locked containers:** open a container after fingerprint, face or PIN for a set time, hidden from search while locked, with sealed records (Plenty Core's sealing). Wallet's ID cards and Gallery's locked album may share it.
7. **Folder icons and colours:** a small set of folder icons in the icon set (folder, home, food, baby, car, money, work, travel, game, music, film, book, shopping, tools, heart, star) and the chart palette as folder colours.
8. **Icons** in `Icons/` not already in the set: `book`, `offline`, `tidy`, `type`, `rules`, `tabs`, `layers`, `inbox`, `rss`, plus the redrawn `globe` and `link` if the set's own are heavier.

### 12.2 Plenty Connect (one update, before the app's release)
- **Collection** `bookmarks` (not private-only; sharing as §8.9) with the kinds in 9.2.
- **Feature `public-folders`:** a public view-only page for a shared `bookmarks` folder at a long random link, showing names, addresses, sites, tags and dates (never notes or copies), plus `…/rss` with the newest 50 links. **Make a new link** replaces the token. The page's look is the Plenty Connect web page's; its design goes to the Plenty Connect design chat (§15). Add bookmark folders to the Standard's §9.6 list of things with public links.
- **Feature `browser-devices`** (the extension's release): a browser can join as a device of a person from a join link or QR code, gets its own device prefix, syncs only the `bookmarks` collection, and shows on the web page's devices list as "Firefox · Fedora laptop".
- **Black-box tests:** the collection, sharing a folder and its links following it, `mine` records staying private, the public page and RSS (and that notes never appear), a new public token killing the old one, browser joining (later).

### 12.3 The extension (its own repo; the second step)
- Repo `plentysoftware/plenty-bookmarks-extension` (§15 item 1), GPL-3.0, with floccus's files keeping their MPL-2.0 notices.
- **First:** read floccus's code and report to Declan, in the outline, what's reliable, what goes, and whether to keep its JavaScript or rewrite the core in Rust as WebAssembly. The design chat's recommendation is a thin JavaScript layer plus a Rust core shared with Plenty Core.
- **Keep:** the sync engine's handling of the browser's bookmark tree (moves, renames, deletes, conflicts, roots), its tests, its import and export. **Remove:** every adapter except Plenty Connect (Nextcloud, Linkwarden, Karakeep, WebDAV, Google Drive, Dropbox, Git, S3), its own Android and iOS apps, its translations service, anything that sends data elsewhere.
- **Add:** joining Plenty Connect, the popup and settings page in the Plenty look (§5.15), Save, Add to reading list (Chrome's `readingList` API, Chrome 120 and newer; the app's reading list elsewhere), Save all tabs to a folder and Open all, the right-click menu, the address-bar keyword `bm`, the keyboard shortcut, the Plenty Bookmarks icon.
- **Publish:** Firefox Add-ons (desktop and Android) and the Chrome Web Store (Chrome, Edge, Brave and Vivaldi install from it). Declan makes the publisher accounts; give him exact steps.

### 12.4 Changes to the Standard and listings
- §3: the Bookmarks row (repo, app ID, colours, bars, collection `bookmarks`, Backups yes).
- §4.3: "**The Plenty Bookmarks extension:** a browser extension's JavaScript layer (browsers only run JavaScript and WebAssembly); its logic in Rust as WebAssembly where possible (Declan's yes, 15 December 2026)."
- §4.4: "**Except the Plenty Bookmarks extension, which is a fork of floccus (MPL-2.0), with credit** (Declan's yes, 15 December 2026)."
- §9.3: `bookmarks` added; §9.6: bookmark folders added to public links.
- The websites, F-Droid listing and README as for every new app; the privacy policy gains Bookmarks (it fetches the websites people save; archive.org only when switched on).

## 13. Order of work

1. Plenty Core pieces in §12.1 (1–6 first; 7–8 as needed), with tests, released as a new Plenty Core version.
2. The Plenty Connect update in §12.2 (collection and `public-folders`; `browser-devices` can wait for step 5 if it's not ready, but no later).
3. The app 0.1.0: Links, Folders, Reading list, every Settings page but Browsers, all imports and exports, widgets, tile, shortcuts. Then the checks and release.
4. The extension: outline after reading floccus (§12.3), Declan's go, then build.
5. The app's next minor version with the Browsers tab and Settings › Browsers, released with the extension and `browser-devices`.

## 14. Checks

- **Unit:** cleaning (every key in 8.1, and that nothing else changes), match keys (a table of 60 pairs), details parsing (saved pages), readable copies (the 30 test pages), link-check outcomes for every status in 8.5, search words (8.6), Rules order and adding up (8.7), progress and mark-as-read, every import and export both ways with files from every browser and service named in 9.4, the zip bomb and size limits, CSV formula guard.
- **Screens:** all six runs; read every screenshot (a first release).
- **Accessibility:** labels on every icon button (the reading-list book says "On the reading list", the tick says "Downloaded for offline"), the progress bars speak their value, 48dp everywhere, the largest text; TalkBack on the Pixel 9a.
- **Household:** two people sharing a folder (both edit; one person's reading list and favourites never show for the other); a view-only person can't change anything; a public link shows no notes; a locked folder stays sealed on the server.
- **Phone:** sharing from Firefox, Chrome and Messages; a weekly check started by hand; offline reading in flight mode; reminders; the widget, tile and shortcuts; `.debug` builds only; the phone's settings put back; Stay awake left on.
- **Update test:** from 0.1.0 onwards.
- **The extension:** sync tests against floccus's own test suite where kept; two browsers and the app changing the same folder; a separator surviving the round trip; Chrome's reading list both ways.

## 15. Still open

1. **The extension's repo name:** recommend `plentysoftware/plenty-bookmarks-extension`. Declan creates it when step 4 starts.
2. **Locked folders sealed end to end on the server:** recommended (so the server can't read them). The cost is that an admin's download of a person's data can't open them either. Recommend yes.
3. **Which browsers keep Chrome's reading-list API:** confirm Edge, Brave and Vivaldi during step 4, and word the Browsers tab's line to match.
4. **The public folder page's look:** for the Plenty Connect design chat (it owns the web page). Recommend the same plain list as the folder screen, with the household's name and an RSS button.
5. **Plenty Software logo:** the Settings picture uses a stand-in; use the real one from Plenty Core.
6. **The icon set:** check which of §12.1 item 8's icons Plenty Core already has, and use the set's where they match.

## 16. Pictures and where the files go

| Picture | Shows |
|---|---|
| `20261215 Plenty Bookmarks Icon options.png` | The chosen icon (option 3) in three colourings; **A (teal symbols) is the one** |
| `Plenty Bookmarks.svg`, `Plenty Bookmarks.png` | The launcher icon (512 × 512 PNG) |
| `Plenty Bookmarks foreground.svg`, `Plenty Bookmarks one colour.svg` | The adaptive icon's front layer and Android's themed (one-colour) icon |
| `20261215 Plenty Bookmarks Links tab.png` | 5.2 |
| `20261215 Plenty Bookmarks Folders tab.png` | 5.3 |
| `20261215 Plenty Bookmarks A shared folder.png` | 5.4 |
| `20261215 Plenty Bookmarks Reading list tab.png` | 5.5 |
| `20261215 Plenty Bookmarks Browsers tab.png` | 5.6 (the extension's release) |
| `20261215 Plenty Bookmarks A link.png` | 5.7 |
| `20261215 Plenty Bookmarks Add a link.png` | 5.8 |
| `20261215 Plenty Bookmarks Reader view.png` | 5.10, with Text and theme open |
| `20261215 Plenty Bookmarks Search by tag.png` | 5.11 |
| `20261215 Plenty Bookmarks Clean up.png` | 5.12 |
| `20261215 Plenty Bookmarks First open.png` | 5.1 |
| `20261215 Plenty Bookmarks Settings.png` | 7.1, the whole page |
| `20261215 Plenty Bookmarks Settings - Saving links.png` | 7.2 |
| `20261215 Plenty Bookmarks Extension on a computer.png` | 5.15 |
| `20261215 Plenty Bookmarks Extension on Firefox for Android.png` | 5.15 |
| `Icons/*.svg` | 24 × 24 icons in the family's line style (§12.1 item 8) |

**Where they go (a new app):** this handover in `2-New-Apps/Bookmarks/Handovers/`; every picture and the icon files in `2-New-Apps/Bookmarks/Designs/`; the icons in `2-New-Apps/Bookmarks/Designs/Icons/`; the card as `2-New-Apps/Bookmarks/README.md`. Claude Code copies the handover to the repo's `docs/handovers/` and the pictures to `docs/designs/` before building.
