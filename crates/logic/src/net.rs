//! Going online (design handover §7.9 Going online, §8.3–§8.5): a saved page's details, its page copy (the readable
//! text with its pictures, or the PDF itself), and link checks. Every hop is checked before it's followed (Plenty
//! Core's `plenty_web::next_hop`): never on to the phone itself or the person's own network unless that's the address
//! they typed; at most 5 redirects; 10 seconds and 5 MB a page. Nothing here runs on the screen's thread.

use bookmarks::model::{Check, Link, PageCopy};
use plenty_links::check::{Asked, Hop as CheckHop, Outcome};
use plenty_links::details::{Details, MAX_BYTES, MAX_REDIRECTS};

use crate::keep::Kept;
use crate::phone::{Hop, Net};

/// How a phone's browser names itself (as Recipes does), so websites answer as they would a browser.
pub const USER_AGENT: &str = "Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Mobile Safari/537.36";

/// What a fetch got: the body, its content type, and the address it finally came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Got {
    /// What came back.
    pub body: Vec<u8>,
    /// Its content type.
    pub content_type: String,
    /// Where it finally came from.
    pub at: String,
}

/// Fetches an address, checking every hop. `typed`: the person typed this address (so their own network may be
/// reached, that host only).
pub fn fetch(net: &dyn Net, url: &str, max: u64, typed: bool) -> Option<Got> {
    let resolve = |h: &str| net.resolve(h);
    let host = plenty_web::host_of(url);
    let local = !plenty_web::is_public(url, &resolve);
    if local && !typed {
        return None;
    }
    let confirmed = local.then_some(host.as_str());
    let mut address = url.to_string();
    for _ in 0..=MAX_REDIRECTS {
        let next = plenty_web::next_hop(&address, confirmed, &resolve).ok()?;
        match net.hop(&next, max, confirmed, &[("User-Agent", USER_AGENT)]) {
            Hop::Redirect(_, to) => address = plenty_web::resolve(&next, &to),
            Hop::Page(body, content_type) => {
                return Some(Got {
                    body,
                    content_type,
                    at: next,
                })
            }
            Hop::Status(_) | Hop::NoAnswer => return None,
        }
    }
    None
}

/// A page's details (and the page's text, kept for a copy if one is wanted).
pub fn details(net: &dyn Net, url: &str, typed: bool) -> Option<(Details, Got)> {
    let got = fetch(net, url, MAX_BYTES as u64, typed)?;
    if plenty_links::details::is_pdf(Some(&got.content_type), &got.at) {
        return Some((Details::default(), got));
    }
    let html = plenty_web::page_text(&got.body, &got.content_type);
    Some((plenty_links::details::read(&got.at, &html), got))
}

/// A site icon or preview picture, made small and kept by hash (`side`: its longest side).
pub fn picture(net: &dyn Net, k: &Kept, url: &str, side: u32) -> Option<String> {
    let got = fetch(net, url, 4 * 1024 * 1024, false)?;
    let small = shrink(&got.body, side).unwrap_or(got.body);
    k.keep_bytes(&small)
}

/// A picture made smaller (never larger), as a JPEG (a PNG for a site icon, which may be see-through); where it was
/// taken is never kept (decoding drops everything but the pixels).
fn shrink(bytes: &[u8], side: u32) -> Option<Vec<u8>> {
    let how = plenty_ui::picture::Read {
        max_side: side,
        upright: true,
    };
    let p = plenty_ui::picture::decode(bytes, &how).ok()?;
    if side <= plenty_links::details::ICON_SIZE {
        p.to_png().ok()
    } else {
        p.to_jpeg(85).ok()
    }
}

/// Makes a page copy of a link: the readable text (with its pictures kept by hash, at most 40 and 20 MB) or the PDF
/// itself (Settings › Page copies › Keep PDF links as files). The copy, or None.
pub fn make_copy(net: &dyn Net, k: &Kept, link: &Link, pdfs: bool, now: i64) -> Option<PageCopy> {
    let got = fetch(
        net,
        &link.url,
        plenty_links::readable::MAX_PDF_BYTES as u64,
        false,
    )?;
    if plenty_links::details::is_pdf(Some(&got.content_type), &got.at) {
        if !pdfs {
            return None;
        }
        let hash = k.keep_bytes(&got.body)?;
        return Some(PageCopy {
            hash,
            kind: "pdf".into(),
            size: got.body.len() as i64,
            at: now,
            ..Default::default()
        });
    }
    if got.body.len() > MAX_BYTES {
        return None;
    }
    let html = plenty_web::page_text(&got.body, &got.content_type);
    let copy = plenty_links::readable::copy(&got.at, &html)?;
    let mut text = copy.html.clone();
    let mut used = 0usize;
    for p in &copy.pictures {
        if used > plenty_links::readable::MAX_PICTURE_BYTES {
            break;
        }
        if let Some(g) = fetch(net, p, 4 * 1024 * 1024, false) {
            used += g.body.len();
            if let Some(h) = k.keep_bytes(&g.body) {
                text = text.replace(p.as_str(), &format!("plenty-file:{h}"));
            }
        }
    }
    let doc = format!(
        "<h1>{}</h1>\n{}",
        plenty_links::bookmark_files::escape(&copy.title),
        text
    );
    let hash = k.keep_bytes(doc.as_bytes())?;
    Some(PageCopy {
        hash,
        kind: "text".into(),
        size: (doc.len() + used) as i64,
        at: now,
        words: Some(copy.words as i64),
        ..Default::default()
    })
}

/// Checks one link (§8.5): the answers, hop by hop, handed to Plenty Core's outcome.
pub fn check(net: &dyn Net, url: &str) -> Outcome {
    let resolve = |h: &str| net.resolve(h);
    let host = plenty_web::host_of(url);
    if !host.is_empty() && net.resolve(&host).is_none() && host.parse::<std::net::IpAddr>().is_err()
    {
        return plenty_links::check::outcome(url, &Asked::NoSuchName);
    }
    let local = !plenty_web::is_public(url, &resolve);
    let confirmed = local.then_some(host.as_str());
    let mut hops: Vec<CheckHop> = Vec::new();
    let mut address = url.to_string();
    for _ in 0..=MAX_REDIRECTS {
        let Ok(next) = plenty_web::next_hop(&address, confirmed, &resolve) else {
            break;
        };
        match net.hop(&next, 64 * 1024, confirmed, &[("User-Agent", USER_AGENT)]) {
            Hop::Redirect(status, to) => {
                let whole = plenty_web::resolve(&next, &to);
                hops.push(CheckHop {
                    url: next.clone(),
                    status,
                    location: Some(whole.clone()),
                });
                address = whole;
            }
            Hop::Page(..) => {
                hops.push(CheckHop {
                    url: next,
                    status: 200,
                    location: None,
                });
                break;
            }
            Hop::Status(s) => {
                hops.push(CheckHop {
                    url: next,
                    status: s,
                    location: None,
                });
                break;
            }
            Hop::NoAnswer => {
                if hops.is_empty() {
                    return Outcome::NoAnswer;
                }
                break;
            }
        }
    }
    plenty_links::check::outcome(url, &Asked::Answers(hops))
}

/// The Wayback Machine's newest copy of a dead link (only with Going online › archive.org on).
pub fn wayback(net: &dyn Net, url: &str) -> Option<String> {
    let got = fetch(
        net,
        &plenty_links::check::wayback_lookup(url),
        256 * 1024,
        false,
    )?;
    plenty_links::check::wayback_copy(&String::from_utf8_lossy(&got.body))
}

/// A link check's result as the link keeps it (for a check made somewhere else, such as a test).
pub fn checked(
    link: &Link,
    outcome: &Outcome,
    settings: &bookmarks::settings::Settings,
    now: i64,
) -> (Link, bool) {
    bookmarks::checks::apply(link, outcome, settings, now)
}

/// Whether a check result is broken.
pub fn is_broken(c: &Option<Check>) -> bool {
    c.as_ref().is_some_and(|c| c.state == "broken")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::FakeNet;

    fn page(html: &str) -> Hop {
        Hop::Page(html.as_bytes().to_vec(), "text/html; charset=utf-8".into())
    }

    #[test]
    fn details_follow_redirects() {
        let mut n = FakeNet::default();
        n.pages
            .insert("https://e.com/a".into(), Hop::Redirect(301, "/b".into()));
        n.pages
            .insert("https://e.com/b".into(), page("<title>Bee</title>"));
        let (d, got) = details(&n, "https://e.com/a", false).unwrap();
        assert_eq!(d.title.as_deref(), Some("Bee"));
        assert_eq!(got.at, "https://e.com/b");
    }

    #[test]
    fn checks() {
        let mut n = FakeNet::default();
        n.pages.insert("https://e.com/ok".into(), page("x"));
        n.pages
            .insert("https://e.com/gone".into(), Hop::Status(404));
        n.pages.insert(
            "https://e.com/old".into(),
            Hop::Redirect(308, "https://e.com/new".into()),
        );
        n.pages.insert("https://e.com/new".into(), page("x"));
        n.missing.push("nowhere.example".into());
        assert_eq!(check(&n, "https://e.com/ok"), Outcome::Working);
        assert_eq!(check(&n, "https://e.com/gone"), Outcome::Broken);
        assert_eq!(
            check(&n, "https://e.com/old"),
            Outcome::Moved("https://e.com/new".into())
        );
        assert_eq!(check(&n, "https://nowhere.example/"), Outcome::Broken);
        assert_eq!(check(&n, "https://e.com/silent"), Outcome::NoAnswer);
    }

    #[test]
    fn the_own_network_only_when_typed() {
        let n = FakeNet::default();
        assert!(fetch(&n, "http://192.168.1.2/", 100, false).is_none());
    }
}
