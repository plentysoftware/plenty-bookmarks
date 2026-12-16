"""The Screens check's made-up person for Plenty Bookmarks (made-up data only): a few public links in Unsorted and
in two made-up folders, with tags and a note. Printed as the seed that crates/logic/examples/screens_seed.rs writes
the way the app keeps it (tools/screens_seed.sh puts it on the emulator)."""
import json, time
now = int(time.time() * 1000)
d = 86_400_000
def folder(fid, name, order):
    return {"collection": "bookmarks", "id": fid, "data": dict(kind="folder", name=name, order=order)}
def link(n, url, title, site, folder="unsorted", tags=(), note=None, days=1):
    data = dict(kind="link", url=url, matchKey=url.split("://", 1)[1].rstrip("/").lower(), title=title, site=site,
                folder=folder, tags=list(tags), source="form", addedBy="seed-me", added=now - days * d)
    if note:
        data["note"] = note
    return {"collection": "bookmarks", "id": f"seed-link-{n}", "data": data}
records = [
    folder("seed-folder-1", "Recipes", 1.0),
    folder("seed-folder-2", "Holiday ideas", 2.0),
    link(1, "https://en.wikipedia.org/wiki/Pavlova", "Pavlova", "Wikipedia", "seed-folder-1", ["dessert"], days=3),
    link(2, "https://en.wikipedia.org/wiki/Lamington", "Lamington", "Wikipedia", "seed-folder-1", ["dessert", "baking"],
         note="For the school fete", days=5),
    link(3, "https://www.openstreetmap.org/", "OpenStreetMap", "OpenStreetMap", "seed-folder-2", ["maps"], days=8),
    link(4, "https://en.wikipedia.org/wiki/Great_Barrier_Reef", "Great Barrier Reef", "Wikipedia", "seed-folder-2",
         ["travel"], days=12),
    link(5, "https://www.gnu.org/licenses/gpl-3.0.html", "GNU General Public License v3.0", "GNU", tags=["reading"]),
    link(6, "https://f-droid.org/", "F-Droid", "F-Droid", days=2),
]
state = {"welcomed": False, "shared": {
    "plenty_theme_mode": 3, "plenty_screenshots_asked": True, "plenty_secure_screen": False}}
print(json.dumps({"files": {"bookmarks-app.json": state}, "records": records}))
