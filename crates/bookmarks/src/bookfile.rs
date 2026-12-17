//! The Plenty Bookmarks file (design handover §9.4): a zip with `bookmarks.json` (the records, and the bin's in their
//! own list with when each was deleted, so an older app reading it leaves them out), `settings.json`, and
//! `files/<hash>` for page copies, pictures and icons; locked with a password when one is given (Plenty Core's
//! locked files). Old files open in new apps and new in old: unknown fields and kinds are kept.
//!
//! Reading checks every size as it goes (a zip that says one size and holds another, or one that unpacks to far more
//! than it is, is refused), so no file can fill the phone or crash the app.

use std::io::{Cursor, Read, Write};

use serde_json::{json, Map, Value};

use crate::model::Record;

/// The file's format version.
pub const VERSION: i64 = 1;
/// The records' name inside the zip.
pub const RECORDS: &str = "bookmarks.json";
/// The settings' name inside the zip.
pub const SETTINGS: &str = "settings.json";
/// Where kept files go inside the zip.
pub const FILES: &str = "files/";
/// The biggest `bookmarks.json` read.
pub const MAX_RECORDS_BYTES: u64 = 256 * 1024 * 1024;
/// The biggest single kept file read.
pub const MAX_FILE_BYTES: u64 = 60 * 1024 * 1024;
/// The most read from one file in all.
pub const MAX_TOTAL_BYTES: u64 = 2 * 1024 * 1024 * 1024;
/// The most entries one file may hold.
pub const MAX_ENTRIES: usize = 250_000;
/// No entry may unpack to more than this many times its packed size.
pub const MAX_RATIO: u64 = 200;

/// What's in a file.
#[derive(Debug, Clone, Default)]
pub struct Book {
    /// The records: (id, data).
    pub records: Vec<(String, Value)>,
    /// The settings.
    pub settings: Map<String, Value>,
    /// Kept files: (hash, bytes).
    pub files: Vec<(String, Vec<u8>)>,
    /// What was in the bin: (id, data, when it was deleted).
    pub bin: Vec<(String, Value, i64)>,
}

/// Why a file couldn't be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// It's locked and needs its password (or the one given is wrong).
    Password,
    /// It isn't a Plenty Bookmarks file, or it's damaged.
    NotOurs,
    /// It's bigger than the app reads, or unpacks to far more than it is.
    TooBig,
    /// A newer Plenty Bookmarks made it.
    Newer,
}

impl Problem {
    /// The problem in plain words.
    pub fn words(&self) -> String {
        crate::words::w(match self {
            Problem::Password => "bm_file_password",
            Problem::NotOurs => "bm_file_not_ours",
            Problem::TooBig => "bm_file_too_big",
            Problem::Newer => "bm_file_newer",
        })
    }
}

/// Writes a file. `password`: lock it.
pub fn write(book: &Book, password: Option<&str>, rounds: u32) -> Result<Vec<u8>, String> {
    let mut buf = Cursor::new(Vec::new());
    {
        let mut z = zip::ZipWriter::new(&mut buf);
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        let records: Vec<Value> = book
            .records
            .iter()
            .map(|(id, data)| json!({ "id": id, "data": data }))
            .collect();
        let bin: Vec<Value> = book
            .bin
            .iter()
            .map(|(id, data, at)| json!({ "id": id, "data": data, "deletedAt": at }))
            .collect();
        let body =
            json!({ "app": crate::APP_KEY, "version": VERSION, "records": records, "bin": bin });
        z.start_file(RECORDS, opts).map_err(|e| e.to_string())?;
        z.write_all(body.to_string().as_bytes())
            .map_err(|e| e.to_string())?;
        z.start_file(SETTINGS, opts).map_err(|e| e.to_string())?;
        z.write_all(Value::Object(book.settings.clone()).to_string().as_bytes())
            .map_err(|e| e.to_string())?;
        let stored = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for (hash, bytes) in &book.files {
            if !is_hash(hash) {
                continue;
            }
            z.start_file(format!("{FILES}{hash}"), stored)
                .map_err(|e| e.to_string())?;
            z.write_all(bytes).map_err(|e| e.to_string())?;
        }
        z.finish().map_err(|e| e.to_string())?;
    }
    let plain = buf.into_inner();
    match password.filter(|p| !p.is_empty()) {
        Some(p) => plenty_crypto::locked::lock(p, &plain, rounds).map_err(|e| e.to_string()),
        None => Ok(plain),
    }
}

/// Whether a name is a kept file's hash: a SHA-256 in base64url without padding, as Plenty Core's store names them.
pub fn is_hash(s: &str) -> bool {
    s.len() == 43
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// The SHA-256 of some bytes, as Plenty Core's store names kept files.
pub fn hash_of(bytes: &[u8]) -> String {
    use base64::Engine;
    use sha2::Digest;
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sha2::Sha256::digest(bytes))
}

/// Whether bytes are a locked file (ask for the password).
pub fn is_locked(bytes: &[u8]) -> bool {
    plenty_crypto::locked::is_locked(bytes)
}

fn read_limited(r: &mut impl Read, max: u64) -> Result<Vec<u8>, Problem> {
    let mut out = Vec::new();
    r.take(max + 1)
        .read_to_end(&mut out)
        .map_err(|_| Problem::NotOurs)?;
    if out.len() as u64 > max {
        return Err(Problem::TooBig);
    }
    Ok(out)
}

/// Reads a file (`password` for a locked one).
pub fn read(bytes: &[u8], password: Option<&str>) -> Result<Book, Problem> {
    let plain;
    let data: &[u8] = if is_locked(bytes) {
        let p = password.ok_or(Problem::Password)?;
        plain = plenty_crypto::locked::unlock(bytes, p).map_err(|_| Problem::Password)?;
        &plain
    } else {
        bytes
    };
    let mut z = zip::ZipArchive::new(Cursor::new(data)).map_err(|_| Problem::NotOurs)?;
    if z.len() > MAX_ENTRIES {
        return Err(Problem::TooBig);
    }
    let mut book = Book::default();
    let mut total: u64 = 0;
    let mut saw_records = false;
    for i in 0..z.len() {
        let mut f = z.by_index(i).map_err(|_| Problem::NotOurs)?;
        let name = f.name().map(|n| n.to_string()).unwrap_or_default();
        let packed = f.compressed_size().max(1);
        let limit = if name == RECORDS || name == SETTINGS {
            MAX_RECORDS_BYTES
        } else {
            MAX_FILE_BYTES
        };
        if f.size() > limit || f.size() / packed > MAX_RATIO && f.size() > 1024 * 1024 {
            return Err(Problem::TooBig);
        }
        let room = MAX_TOTAL_BYTES.saturating_sub(total).min(limit);
        let body = read_limited(&mut f, room)?;
        if (body.len() as u64) / packed > MAX_RATIO && body.len() > 1024 * 1024 {
            return Err(Problem::TooBig);
        }
        total += body.len() as u64;
        if name == RECORDS {
            saw_records = true;
            let v: Value = serde_json::from_slice(&body).map_err(|_| Problem::NotOurs)?;
            if v.get("version").and_then(Value::as_i64).unwrap_or(1) > VERSION {
                return Err(Problem::Newer);
            }
            for r in v
                .get("records")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let (Some(id), Some(data)) = (r.get("id").and_then(Value::as_str), r.get("data"))
                else {
                    continue;
                };
                if (1..=128).contains(&id.len()) && data.is_object() {
                    book.records.push((id.to_string(), data.clone()));
                }
            }
            for r in v.get("bin").and_then(Value::as_array).into_iter().flatten() {
                let (Some(id), Some(data), Some(at)) = (
                    r.get("id").and_then(Value::as_str),
                    r.get("data"),
                    r.get("deletedAt").and_then(Value::as_i64),
                ) else {
                    continue;
                };
                if (1..=128).contains(&id.len()) && data.is_object() {
                    book.bin.push((id.to_string(), data.clone(), at));
                }
            }
        } else if name == SETTINGS {
            if let Ok(Value::Object(m)) = serde_json::from_slice::<Value>(&body) {
                book.settings = m;
            }
        } else if let Some(hash) = name.strip_prefix(FILES) {
            if is_hash(hash) && hash_of(&body) == hash {
                book.files.push((hash.to_string(), body));
            }
        }
    }
    if !saw_records {
        return Err(Problem::NotOurs);
    }
    Ok(book)
}

/// Which parts go into a file (Your data › Choose what to export).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Parts {
    /// Links and folders.
    pub links: bool,
    /// Tags.
    pub tags: bool,
    /// Reading list and where you're up to.
    pub reading: bool,
    /// Rules and smart folders.
    pub rules: bool,
    /// Page copies.
    pub copies: bool,
    /// Settings.
    pub settings: bool,
}

impl Default for Parts {
    fn default() -> Self {
        Parts {
            links: true,
            tags: true,
            reading: true,
            rules: true,
            copies: true,
            settings: true,
        }
    }
}

/// Keeps only the chosen parts of some records (others' `mine` records are never written).
pub fn pick(records: &[Record], parts: Parts, me: &str) -> Vec<(String, Value)> {
    records
        .iter()
        .filter_map(|r| {
            let keep = match r {
                Record::Link(_) | Record::Folder(_) | Record::Separator(_) => parts.links,
                Record::Mine(m) => parts.reading && m.person() == me,
                Record::Rule(_) | Record::Smart(_) => parts.rules,
                Record::Other(..) => parts.links,
            };
            if !keep {
                return None;
            }
            let mut v = r.to_value();
            if let (Record::Link(_), Value::Object(m)) = (r, &mut v) {
                if !parts.tags {
                    m.insert("tags".into(), json!([]));
                }
                if !parts.copies {
                    m.remove("copy");
                }
            }
            Some((r.id().to_string(), v))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Link, Mine};

    fn book() -> Book {
        let copy = b"<p>The readable copy.</p>".to_vec();
        Book {
            records: vec![
                (
                    "l1".into(),
                    json!({"kind":"link","url":"https://e.com/","title":"E","folder":"unsorted","future":1}),
                ),
                ("x1".into(), json!({"kind":"hologram","beam":2})),
            ],
            settings: [("save.ask".to_string(), json!(true))]
                .into_iter()
                .collect(),
            files: vec![(hash_of(&copy), copy)],
            bin: vec![(
                "l2".into(),
                json!({"kind":"link","url":"https://gone.example/","title":"Gone","folder":"unsorted"}),
                5,
            )],
        }
    }

    #[test]
    fn both_ways() {
        let b = book();
        let bytes = write(&b, None, 10_000).unwrap();
        let back = read(&bytes, None).unwrap();
        assert_eq!(back.records, b.records);
        assert_eq!(back.settings, b.settings);
        assert_eq!(back.files, b.files);
        assert_eq!(back.bin, b.bin);
    }

    #[test]
    fn locked() {
        let bytes = write(&book(), Some("kettle reef"), 10_000).unwrap();
        assert!(is_locked(&bytes));
        assert_eq!(read(&bytes, None).unwrap_err(), Problem::Password);
        assert_eq!(read(&bytes, Some("wrong")).unwrap_err(), Problem::Password);
        assert_eq!(read(&bytes, Some("kettle reef")).unwrap().records.len(), 2);
    }

    #[test]
    fn bad_files() {
        assert_eq!(read(b"", None).unwrap_err(), Problem::NotOurs);
        assert_eq!(read(b"PK\x03\x04junk", None).unwrap_err(), Problem::NotOurs);
        // a zip without bookmarks.json
        let mut buf = Cursor::new(Vec::new());
        {
            let mut z = zip::ZipWriter::new(&mut buf);
            z.start_file("other.txt", zip::write::SimpleFileOptions::default())
                .unwrap();
            z.write_all(b"hi").unwrap();
            z.finish().unwrap();
        }
        assert_eq!(read(&buf.into_inner(), None).unwrap_err(), Problem::NotOurs);
        // a newer file
        let mut b = Cursor::new(Vec::new());
        {
            let mut z = zip::ZipWriter::new(&mut b);
            z.start_file(RECORDS, zip::write::SimpleFileOptions::default())
                .unwrap();
            z.write_all(br#"{"version":99,"records":[]}"#).unwrap();
            z.finish().unwrap();
        }
        assert_eq!(read(&b.into_inner(), None).unwrap_err(), Problem::Newer);
    }

    #[test]
    fn a_zip_bomb_is_refused() {
        let mut buf = Cursor::new(Vec::new());
        {
            let mut z = zip::ZipWriter::new(&mut buf);
            let opts = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            z.start_file(format!("{FILES}{}", "a".repeat(64)), opts)
                .unwrap();
            let zeros = vec![0u8; 1024 * 1024];
            for _ in 0..80 {
                z.write_all(&zeros).unwrap();
            }
            z.finish().unwrap();
        }
        let bytes = buf.into_inner();
        assert!(bytes.len() < 1024 * 1024);
        assert_eq!(read(&bytes, None).unwrap_err(), Problem::TooBig);
    }

    #[test]
    fn a_file_whose_hash_is_wrong_is_left_out() {
        let mut b = book();
        b.files[0].0 = "b".repeat(43);
        let back = read(&write(&b, None, 10_000).unwrap(), None).unwrap();
        assert!(back.files.is_empty());
    }

    #[test]
    fn choosing_parts() {
        let records = vec![
            Record::Link(Link {
                id: "l".into(),
                tags: vec!["t".into()],
                url: "https://e.com".into(),
                ..Default::default()
            }),
            Record::Mine(Mine {
                id: "me.l".into(),
                favourite: true,
                ..Default::default()
            }),
            Record::Mine(Mine {
                id: "them.l".into(),
                favourite: true,
                ..Default::default()
            }),
        ];
        let all = pick(&records, Parts::default(), "me");
        assert_eq!(all.len(), 2, "never someone else's own records");
        let no_tags = pick(
            &records,
            Parts {
                tags: false,
                reading: false,
                ..Parts::default()
            },
            "me",
        );
        assert_eq!(no_tags.len(), 1);
        assert_eq!(no_tags[0].1["tags"], json!([]));
    }
}
