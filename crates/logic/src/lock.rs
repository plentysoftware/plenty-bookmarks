//! Locked folders (design handover §7.5, §9.2; Declan's yes of 16 December 2026, answer B3): a folder that needs
//! the fingerprint, face or PIN, hidden from search, whose links are sealed end to end (Plenty Core's
//! `plenty_crypto::container`): the server keeps them but can't read them.
//!
//! The key comes from a password the person sets the first time they lock a folder. What's kept beside the records
//! (a `lock` record, `<person>.lock`, private to them, synced) holds the salt and a check, never the key. Each phone
//! keeps the key under its Keystore once the password has been typed there, so the fingerprint opens it after that.

use bookmarks::model::{All, Folder, Record};
use plenty_crypto::container::{seal_record, Lock};
use plenty_crypto::encoding::{b64u, unb64u};
use plenty_crypto::keys::Key;
use serde_json::Value;

use crate::keep::Kept;
use crate::phone::Phone;

/// The fields a sealed record keeps in the open: what it is and where it sits (so sharing and the bin still work).
pub const OPEN_FIELDS: [&str; 4] = ["kind", "folder", "parent", "locked"];

/// The lock record's id for a person.
pub fn lock_id(me: &str) -> String {
    format!("{me}.lock")
}

/// The person's lock, if they've set a password.
pub fn lock_of(k: &Kept) -> Option<Lock> {
    let s = k
        .store
        .get(bookmarks::COLLECTION, &lock_id(&k.me()))
        .ok()
        .flatten()?;
    Lock::from_value(&s.data)
}

/// Whether the person has set a locked folders password.
pub fn has_password(k: &Kept) -> bool {
    lock_of(k).is_some()
}

fn keep_key(k: &mut Kept, phone: &dyn Phone, key: Key) {
    if let Some(sealed) = phone.seal(key.bytes()) {
        k.state.lock_key = b64u(&sealed);
        let _ = k.save();
    }
    k.key = Some(key);
}

/// Sets the password the first time: the lock is kept (and synced) and the key kept on this phone.
pub fn set_password(k: &mut Kept, phone: &dyn Phone, password: &str) -> bool {
    if password.chars().count() < 6 {
        return false;
    }
    let Ok((lock, key)) = Lock::new(password, plenty_crypto::container::ROUNDS) else {
        return false;
    };
    let mut data = lock.to_value();
    if let Value::Object(m) = &mut data {
        m.insert("kind".into(), Value::String("lock".into()));
    }
    let id = lock_id(&k.me());
    if k.store
        .put(bookmarks::COLLECTION, &id, data, phone.now())
        .is_err()
    {
        return false;
    }
    keep_key(k, phone, key);
    true
}

/// The password typed on a phone that doesn't have the key yet: right, and kept.
pub fn with_password(k: &mut Kept, phone: &dyn Phone, password: &str) -> bool {
    let Some(key) = lock_of(k).and_then(|l| l.key(password).ok()) else {
        return false;
    };
    keep_key(k, phone, key);
    true
}

/// Opens the key this phone keeps (after the fingerprint said yes): whether there is one that fits.
pub fn open_key(k: &mut Kept, phone: &dyn Phone) -> bool {
    if k.key.is_some() {
        return true;
    }
    let Some(lock) = lock_of(k) else {
        return false;
    };
    let key = unb64u(&k.state.lock_key)
        .ok()
        .and_then(|s| phone.open_sealed(&s))
        .and_then(|b| Key::from_slice(&b).ok())
        .filter(|key| lock.fits(key));
    match key {
        Some(key) => {
            k.key = Some(key);
            true
        }
        None => false,
    }
}

/// Locks again (the time ran out, or the app was left): the key leaves memory.
pub fn close(k: &mut Kept) {
    k.key = None;
}

/// Locks a folder (and the folders inside it): not shared any more, no public link. Its links go out sealed from
/// now on.
pub fn lock_folder(k: &Kept, phone: &dyn Phone, id: &str, on: bool) -> bool {
    if id == bookmarks::model::UNSORTED || (on && k.key.is_none()) {
        return false;
    }
    let all = k.all();
    for fid in bookmarks::search::folder_and_inside(&all, id) {
        if let Some(f) = all.folder(&fid) {
            let mut f: Folder = f.clone();
            if fid == id {
                f.locked = on;
            }
            if on {
                f.public = None;
                let _ = k.store.set_share(bookmarks::COLLECTION, &fid, "private");
            }
            let _ = k.put(&Record::Folder(f), phone.now());
        }
    }
    // every link inside is sent again (now sealed, or now open)
    let inside = bookmarks::search::folder_and_inside(&all, id);
    for l in all.links.iter().filter(|l| inside.contains(&l.folder)) {
        let _ = k.put(&Record::Link(l.clone()), phone.now());
    }
    phone.run_job(crate::phone::jobs::SYNC, true);
    true
}

/// Whether a record must go out sealed: a link in a locked folder, or a locked folder (or one inside it).
pub fn must_seal(all: &All, data: &Value) -> bool {
    match data.get("kind").and_then(Value::as_str) {
        Some("link") => data
            .get("folder")
            .and_then(Value::as_str)
            .is_some_and(|f| bookmarks::folders::is_locked(all, f)),
        Some("folder") => {
            data.get("locked").and_then(Value::as_bool) == Some(true)
                || data
                    .get("parent")
                    .and_then(Value::as_str)
                    .is_some_and(|p| bookmarks::folders::is_locked(all, p))
        }
        _ => false,
    }
}

/// A record's data as it goes to the server: sealed when it must be (None: it must be sealed but this phone hasn't
/// the key open, so it waits).
pub fn outgoing(k: &Kept, all: &All, id: &str, data: &Value) -> Option<Value> {
    if !must_seal(all, data) || plenty_crypto::container::is_sealed_record(data) {
        return Some(data.clone());
    }
    let key = k.key.as_ref()?;
    seal_record(key, id, data, &OPEN_FIELDS).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use bookmarks::model::Link;

    #[test]
    fn a_locked_folders_links_go_out_sealed() {
        let (_d, mut k, p) = Fake::kept();
        assert!(!set_password(&mut k, &p, "short"));
        assert!(set_password(&mut k, &p, "kettle reef night"));
        let f = crate::act::new_folder(&mut k, &p, "", "Bank", None).unwrap();
        assert!(lock_folder(&k, &p, &f, true));
        let link = Link {
            id: "l".into(),
            url: "https://bank.example/".into(),
            folder: f.clone(),
            ..Default::default()
        };
        let all = k.all();
        let out = outgoing(&k, &all, "l", &Record::Link(link).to_value()).unwrap();
        assert!(plenty_crypto::container::is_sealed_record(&out));
        assert!(!out.to_string().contains("bank.example"));
        // a phone without the key holds it back
        close(&mut k);
        assert!(outgoing(
            &k,
            &all,
            "l",
            &serde_json::json!({"kind":"link","folder": f})
        )
        .is_none());
        // the Keystore opens it again
        assert!(open_key(&mut k, &p));
        // another phone types the password
        k.key = None;
        k.state.lock_key.clear();
        assert!(!with_password(&mut k, &p, "wrong one"));
        assert!(with_password(&mut k, &p, "kettle reef night"));
    }
}
