//! The background work (design handover §8.3–§8.5, §8.8): details for links saved straight from the share sheet,
//! reading-list downloads (page copies), the weekly link checks, reading reminders and the broken links note. Each
//! runs away from the screen (WorkManager on the phone), touches the store only between fetches, and says what it
//! did in ids and counts only.

use bookmarks::model::{Link, Record};
use plenty_links::check::{Outcome, AT_ONCE};

use crate::keep::Kept;
use crate::phone::{tz, Net, Notice, Phone};

/// Fills in a new link's title, site, icon and picture from its page (Settings › Saving links › Get titles,
/// pictures and site icons, and Going online › Websites you save), runs the rules again for what the title adds, and
/// keeps a page copy when one is wanted. `title_given`: the person typed a title.
pub fn fill_in(
    k: &Kept,
    phone: &dyn Phone,
    net: &dyn Net,
    id: &str,
    title_given: bool,
    folder_chosen: bool,
    copy: bool,
) {
    if !k.settings.on("online.websites") {
        return;
    }
    let Some(Record::Link(link)) = k.record(id) else {
        return;
    };
    let mut l: Link = link;
    if k.settings.on("save.fetchDetails") {
        if let Some((d, _)) = crate::net::details(net, &l.url, l.source == "form") {
            let all = k.all();
            bookmarks::save::with_details(&mut l, &d, title_given, folder_chosen, &all);
            if let Some(img) = d.image.as_deref() {
                l.image = crate::net::picture(net, k, img, plenty_links::details::PICTURE_WIDTH);
            }
            for icon in &d.icons {
                if let Some(h) = crate::net::picture(net, k, icon, plenty_links::details::ICON_SIZE)
                {
                    l.icon = Some(h);
                    break;
                }
            }
        }
    }
    if copy && l.copy.is_none() {
        l.copy = crate::net::make_copy(net, k, &l, k.settings.on("copies.pdfs"), phone.now());
    }
    // the person may have changed it meanwhile: only what this fills in is written over
    if let Some(Record::Link(mut now)) = k.record(id) {
        if !title_given && (now.title == now.url || now.title.is_empty()) {
            now.title = l.title.clone();
        }
        now.site = now.site.or(l.site);
        now.description = now.description.or(l.description);
        now.icon = now.icon.or(l.icon);
        now.image = now.image.or(l.image);
        now.copy = now.copy.or(l.copy);
        for t in l.tags {
            if !now.tags.iter().any(|x| x.eq_ignore_ascii_case(&t)) {
                now.tags.push(t);
            }
        }
        if !folder_chosen && now.folder == bookmarks::model::UNSORTED {
            now.folder = l.folder;
        }
        let _ = k.put(&Record::Link(now), phone.now());
        phone.run_job(crate::phone::jobs::SYNC, true);
        phone.widgets_changed();
    }
}

/// Gets a new copy of a page (Get a new copy): the old one goes, the new one is kept.
pub fn new_copy(k: &Kept, phone: &dyn Phone, net: &dyn Net, id: &str) -> bool {
    let Some(Record::Link(mut l)) = k.record(id) else {
        return false;
    };
    let Some(c) = crate::net::make_copy(net, k, &l, k.settings.on("copies.pdfs"), phone.now())
    else {
        return false;
    };
    l.copy = Some(c);
    let _ = k.put(&Record::Link(l), phone.now());
    phone.run_job(crate::phone::jobs::SYNC, true);
    true
}

/// Reading-list downloads: a copy of each link on the reading list that hasn't one on this phone (Download for
/// offline). How many were made.
pub fn downloads(k: &Kept, phone: &dyn Phone, net: &dyn Net, on_wifi: bool) -> usize {
    if !bookmarks::reading::may_download(&k.settings, on_wifi) || !k.settings.on("online.websites")
    {
        return 0;
    }
    let all = k.all();
    let me = k.me();
    let mut made = 0;
    for l in &all.links {
        let m = all.mine_for(&me, &l.id);
        if !m.reading_list || m.read {
            continue;
        }
        let here = l.copy.as_ref().is_some_and(|c| k.has_file(&c.hash));
        if here {
            continue;
        }
        if let Some(c) = crate::net::make_copy(net, k, l, k.settings.on("copies.pdfs"), phone.now())
        {
            if let Some(Record::Link(mut now)) = k.record(&l.id) {
                now.copy = Some(c);
                let _ = k.put(&Record::Link(now), phone.now());
                made += 1;
            }
        }
    }
    if made > 0 {
        phone.run_job(crate::phone::jobs::SYNC, true);
    }
    phone.log(&format!("downloads: {made}"));
    made
}

/// One round of link checks (Settings › Link checks): the due links, at most 4 at a time and one a second to each
/// website; results kept on the links; the Broken links note for those that just stopped working. How many were
/// checked.
pub fn checks(
    k: &mut Kept,
    phone: &dyn Phone,
    net: &dyn Net,
    on_wifi: bool,
    charging: bool,
    by_hand: bool,
) -> usize {
    if !by_hand && !bookmarks::checks::may_run(&k.settings, on_wifi, charging) {
        return 0;
    }
    if !k.settings.on("online.websites") {
        return 0;
    }
    let due = if by_hand {
        k.all().links.iter().map(|l| l.id.clone()).collect()
    } else {
        bookmarks::checks::due(&k.all(), &k.settings, phone.now())
    };
    let mut pacer = bookmarks::checks::Pacer::default();
    let mut newly = 0;
    let mut done = 0;
    for chunk in due.chunks(AT_ONCE) {
        let links: Vec<Link> = chunk
            .iter()
            .filter_map(|id| match k.record(id) {
                Some(Record::Link(l)) => Some(l),
                _ => None,
            })
            .collect();
        let outcomes: Vec<(Link, Outcome)> = std::thread::scope(|s| {
            let handles: Vec<_> = links
                .iter()
                .map(|l| {
                    let wait = pacer.wait(&l.url, phone.now());
                    pacer.started(&l.url, phone.now() + wait);
                    s.spawn(move || {
                        if wait > 0 {
                            std::thread::sleep(std::time::Duration::from_millis(
                                wait.clamp(0, 2000) as u64,
                            ));
                        }
                        (l.clone(), crate::net::check(net, &l.url))
                    })
                })
                .collect();
            handles.into_iter().filter_map(|h| h.join().ok()).collect()
        });
        for _ in &outcomes {
            pacer.finished();
        }
        for (l, o) in outcomes {
            let (mut after, broke) = bookmarks::checks::apply(&l, &o, &k.settings, phone.now());
            if broke && k.settings.on("checks.wayback") && k.settings.on("online.archive") {
                if let Some(c) = after.check.as_mut() {
                    c.wayback = crate::net::wayback(net, &l.url);
                }
            }
            if broke {
                newly += 1;
            }
            let _ = k.put(&Record::Link(after), phone.now());
            done += 1;
        }
    }
    k.settings
        .set("checks.last", serde_json::json!(phone.now()));
    let _ = k.save();
    if let (Some(words), true) = (
        bookmarks::checks::broken_notice(newly),
        k.settings.on("notify.broken"),
    ) {
        phone.show(&Notice {
            id: crate::notes::BROKEN,
            channel: "broken".into(),
            title: words,
            text: crate::w("bm_broken_note_text"),
            open: "cleanup".into(),
        });
    }
    if done > 0 {
        phone.run_job(crate::phone::jobs::SYNC, true);
    }
    phone.log(&format!("checks: {done}, newly broken {newly}"));
    done
}

/// Sets the next reading reminder (Settings › Reading list › Reading reminders), or takes it away.
pub fn reminders(k: &Kept, phone: &dyn Phone) {
    let every = k.settings.text("reading.reminders");
    let at = bookmarks::reading::next_reminder(
        &every,
        &k.settings.text("reading.reminderAt"),
        phone.now(),
        &tz(phone),
    );
    match at.filter(|_| k.settings.on("notify.reminders")) {
        Some(t) => {
            let unread = {
                let all = k.all();
                let me = k.me();
                all.links
                    .iter()
                    .filter(|l| {
                        let m = all.mine_for(&me, &l.id);
                        m.reading_list && !m.read
                    })
                    .count()
            };
            let text = if unread == 1 {
                crate::w("bm_one_to_read")
            } else {
                crate::fill("bm_n_to_read", &[&unread.to_string()])
            };
            phone.remind_at(
                crate::notes::REMINDER,
                t,
                &crate::w("bm_remind_title"),
                &text,
            );
        }
        None => phone.remind_at(crate::notes::REMINDER, 0, "", ""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{Fake, FakeNet};
    use crate::phone::Hop;
    use bookmarks::save::{Input, Source};

    fn page(html: &str) -> Hop {
        Hop::Page(html.as_bytes().to_vec(), "text/html".into())
    }

    #[test]
    fn details_after_a_quick_save() {
        let (_d, mut k, p) = Fake::kept();
        let mut n = FakeNet::default();
        n.pages.insert("https://e.com/x".into(), page("<title>Bin collection days</title><meta property='og:site_name' content='Council'>"));
        let crate::act::Saved::Kept { id, .. } = crate::act::save(
            &mut k,
            &p,
            "",
            &Input {
                url: "https://e.com/x".into(),
                ..Default::default()
            },
            Source::Share,
            false,
        )
        .unwrap() else {
            panic!()
        };
        fill_in(&k, &p, &n, &id, false, false, false);
        let l = k.all().links.into_iter().next().unwrap();
        assert_eq!(l.title, "Bin collection days");
        assert_eq!(l.site.as_deref(), Some("Council"));
    }

    #[test]
    fn a_round_of_checks() {
        let (_d, mut k, p) = Fake::kept();
        let mut n = FakeNet::default();
        n.pages.insert("https://e.com/ok".into(), page("x"));
        n.pages
            .insert("https://e.com/gone".into(), Hop::Status(410));
        for u in ["https://e.com/ok", "https://e.com/gone"] {
            crate::act::save(
                &mut k,
                &p,
                "",
                &Input {
                    url: u.into(),
                    ..Default::default()
                },
                Source::Form,
                false,
            )
            .unwrap();
        }
        assert_eq!(checks(&mut k, &p, &n, true, false, false), 2);
        let all = k.all();
        assert_eq!(all.links.iter().filter(|l| l.is_broken()).count(), 1);
        assert_eq!(p.shown.borrow().len(), 1);
        assert_eq!(p.shown.borrow()[0].title, "1 link stopped working");
        assert_eq!(
            checks(&mut k, &p, &n, true, false, false),
            0,
            "nothing due a moment later"
        );
        assert_eq!(checks(&mut k, &p, &n, false, false, false), 0, "Wi-Fi only");
    }
}
