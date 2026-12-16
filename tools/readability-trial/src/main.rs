use std::time::Instant;
fn junk(t: &str) -> usize {
    let l = t.to_lowercase();
    ["subscribe", "sign in", "log in", "cookie", "newsletter", "share this", "related articles", "advertisement", "skip to", "menu", "privacy policy", "all rights reserved"]
        .iter().map(|w| l.matches(w).count()).sum()
}
fn words(t: &str) -> usize { t.split_whitespace().count() }
fn imgs(h: &str) -> usize { h.matches("<img").count() }
fn main() {
    let dir = std::env::args().nth(1).unwrap_or_default();
    let mut names: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().map(|x| x == "html").unwrap_or(false)).collect();
    names.sort();
    println!("page | lib: title / words / junk / imgs / ms | rs: title / words / junk / imgs / ms");
    for p in names {
        let html = String::from_utf8_lossy(&std::fs::read(&p).unwrap()).to_string();
        let n = p.file_stem().unwrap().to_string_lossy().to_string();
        let t = Instant::now();
        let a = std::panic::catch_unwind(|| libreadability::extract(&html, None).ok());
        let la = t.elapsed().as_millis();
        let t = Instant::now();
        let b = std::panic::catch_unwind(|| readabilityrs::Readability::new(&html, None, None).ok().and_then(|r| r.parse()));
        let lb = t.elapsed().as_millis();
        let sa = match a { Ok(Some(a)) => format!("{:.30} / {} / {} / {} / {}", a.title, words(&a.text_content), junk(&a.text_content), imgs(&a.content), la), Ok(None) => format!("none / {la}"), Err(_) => "PANIC".into() };
        let sb = match b { Ok(Some(b)) => format!("{:.30} / {} / {} / {} / {}", b.title.clone().unwrap_or_default(), words(&b.text_content.clone().unwrap_or_default()), junk(&b.text_content.clone().unwrap_or_default()), imgs(&b.content.clone().unwrap_or_default()), lb), Ok(None) => format!("none / {lb}"), Err(_) => "PANIC".into() };
        println!("{n} | {sa} | {sb}");
        if std::env::var("DUMP").is_ok() {
            if let Ok(Some(a)) = std::panic::catch_unwind(|| libreadability::extract(&html, None).ok()) { std::fs::write(format!("{dir}/{n}.lib.txt"), a.text_content).ok(); }
            if let Ok(Some(b)) = std::panic::catch_unwind(|| readabilityrs::Readability::new(&html, None, None).ok().and_then(|r| r.parse())) { std::fs::write(format!("{dir}/{n}.rs.txt"), b.text_content.unwrap_or_default()).ok(); }
        }
    }
}
