//! A made-up phone and network for the logic's tests: a fixed clock, fixed random numbers, a Keystore that "seals"
//! by putting a mark in front, and web pages served from a table.

use std::cell::RefCell;
use std::collections::HashMap;
use std::net::IpAddr;
use std::path::PathBuf;

use crate::keep::Kept;
use crate::phone::{Hop, Net, Notice, Phone};

/// The made-up phone.
pub struct Fake {
    /// Where things are kept.
    pub dir: PathBuf,
    /// Now.
    pub now: std::cell::Cell<i64>,
    jobs: RefCell<Vec<String>>,
    /// Notifications shown.
    pub shown: RefCell<Vec<Notice>>,
}

impl Fake {
    /// A fake phone with an empty store in a temporary folder (keep the folder alive while the test runs).
    pub fn kept() -> (tempfile::TempDir, Kept, Fake) {
        let d = tempfile::tempdir().unwrap_or_else(|_| std::process::abort());
        let k = Kept::open(d.path()).unwrap_or_else(|_| std::process::abort());
        let f = Fake {
            dir: d.path().to_path_buf(),
            now: std::cell::Cell::new(1_797_375_600_000),
            jobs: RefCell::new(Vec::new()),
            shown: RefCell::new(Vec::new()),
        };
        (d, k, f)
    }

    /// The jobs asked for.
    pub fn jobs(&self) -> Vec<String> {
        self.jobs.borrow().clone()
    }
}

impl Phone for Fake {
    fn now(&self) -> i64 {
        self.now.get()
    }
    fn zone(&self) -> String {
        "Australia/Brisbane".into()
    }
    fn seed(&self) -> u64 {
        self.now.get() as u64 ^ 0x5EED
    }
    fn data_dir(&self) -> Option<PathBuf> {
        Some(self.dir.clone())
    }
    fn show(&self, n: &Notice) {
        self.shown.borrow_mut().push(n.clone());
    }
    fn run_job(&self, job: &str, _network: bool) {
        self.jobs.borrow_mut().push(job.to_string());
    }
    fn seal(&self, plain: &[u8]) -> Option<Vec<u8>> {
        Some([b"KS:".as_slice(), plain].concat())
    }
    fn open_sealed(&self, sealed: &[u8]) -> Option<Vec<u8>> {
        sealed.strip_prefix(b"KS:").map(<[u8]>::to_vec)
    }
}

/// A made-up network: (address → answer); names in `missing` don't exist.
#[derive(Default)]
pub struct FakeNet {
    /// The answers.
    pub pages: HashMap<String, Hop>,
    /// Names that don't exist.
    pub missing: Vec<String>,
}

impl Net for FakeNet {
    fn hop(&self, url: &str, _max: u64, _plain: Option<&str>, _h: &[(&str, &str)]) -> Hop {
        self.pages.get(url).cloned().unwrap_or(Hop::NoAnswer)
    }
    fn resolve(&self, host: &str) -> Option<Vec<IpAddr>> {
        if self.missing.iter().any(|m| m == host) {
            None
        } else {
            Some(vec![IpAddr::from([93, 184, 216, 34])])
        }
    }
}
