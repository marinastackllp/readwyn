//! Shared code of the corpus tests: the manifest, the external tools, a cache keyed by
//! content, and the checks of a conversion. The PDF corpus test of
//! `ryn-pdf-eval` (`crates/ryn-pdf-eval/tests/pdf_corpus.rs`) uses it too.

#![allow(dead_code)]

pub mod writers;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Condvar, Mutex, OnceLock};

use ryn_convert::inspect::{self, Inspection};

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The folder `corpus` of the private files (`ryn_test_rules::private`), or `None` after a
/// skip if the private files are absent. The caller returns.
pub fn corpus() -> Option<PathBuf> {
    ryn_test_rules::private::file("corpus")
}

/// The folder of the external tools (`.tools`, not in git; `tools/fetch-tools` fills it).
pub fn tools() -> PathBuf {
    root().join(".tools")
}

pub fn cache() -> PathBuf {
    let dir = root().join("target/ryn-convert-cache");
    std::fs::create_dir_all(&dir).expect("the cache folder");
    dir
}

/// Writes a file of the cache so that a reader never sees it half written: other tests
/// can write the same file at the same time.
pub fn write_atomic(path: &Path, bytes: &[u8]) {
    static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let temp = path.with_extension(format!("partial-{}-{n}", std::process::id()));
    std::fs::write(&temp, bytes).expect("the cache file");
    std::fs::rename(&temp, path).expect("the cache file");
}

/// The SHA-256 of bytes in hexadecimal: the name of a file of the cache of the tests.
pub use ryn_hash::sha256_hex as sha256;

/// One entry of `corpus/manifest.json`.
#[derive(Debug, Clone)]
pub struct Entry {
    pub file: String,
    /// The row of the kind of the file (`COUNTS` of `corpus.rs`), or `None` for a source
    /// EPUB of the round trips.
    pub row: Option<u32>,
    pub title: String,
    pub url: String,
    pub sha256: String,
    pub evidence: String,
    pub notes: String,
    /// The path of the file in the private files.
    path: PathBuf,
}

impl Entry {
    pub fn path(&self) -> PathBuf {
        self.path.clone()
    }

    pub fn bytes(&self) -> Vec<u8> {
        std::fs::read(self.path()).unwrap_or_else(|e| panic!("{}: {e}", self.file))
    }
}

/// The entries of `corpus/manifest.json`, or `None` after a skip if the private files are
/// absent. The caller returns. Each call without the private files gives the skip, so each
/// test that needs the corpus reports it.
pub fn manifest() -> Option<&'static [Entry]> {
    static MANIFEST: OnceLock<Vec<Entry>> = OnceLock::new();
    let corpus = corpus()?;
    let entries = MANIFEST.get_or_init(|| {
        let path = corpus.join("manifest.json");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
            panic!(
                "{}: {e} (the corpus is in the private files)",
                path.display()
            )
        });
        let value: serde_json::Value = serde_json::from_str(&text).expect("manifest JSON");
        value
            .as_array()
            .expect("a JSON array")
            .iter()
            .map(|v| {
                let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_owned();
                Entry {
                    file: s("file"),
                    row: v.get("row").and_then(|r| r.as_u64()).map(|r| r as u32),
                    title: s("title"),
                    url: s("url"),
                    sha256: s("sha256"),
                    evidence: s("evidence"),
                    notes: s("notes"),
                    path: corpus.join(s("file")),
                }
            })
            .collect()
    });
    Some(entries)
}

/// The entries of row `row` ([`Entry::row`]), or `None` after a skip ([`manifest`]).
pub fn row(row: u32) -> Option<Vec<Entry>> {
    let entries = manifest()?.iter().filter(|e| e.row == Some(row));
    Some(entries.cloned().collect())
}

/// The source EPUBs of the round trips, or `None` after a skip ([`manifest`]).
pub fn source_epubs() -> Option<Vec<Entry>> {
    let entries = manifest()?.iter().filter(|e| e.row.is_none());
    Some(entries.cloned().collect())
}

/// Limits the external processes that run at the same time.
struct Gate {
    count: Mutex<usize>,
    free: Condvar,
}

fn gate() -> &'static Gate {
    static GATE: OnceLock<Gate> = OnceLock::new();
    GATE.get_or_init(|| Gate {
        count: Mutex::new(0),
        free: Condvar::new(),
    })
}

pub fn workers() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .clamp(2, 8)
}

pub fn with_slot<T>(f: impl FnOnce() -> T) -> T {
    let g = gate();
    let max = workers();
    let mut count = g.count.lock().unwrap();
    while *count >= max {
        count = g.free.wait(count).unwrap();
    }
    *count += 1;
    drop(count);
    let out = f();
    *g.count.lock().unwrap() -= 1;
    g.free.notify_one();
    out
}

pub fn parallel<T: Sync, U: Send>(items: &[T], f: impl Fn(&T) -> U + Sync) -> Vec<U> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let results: Mutex<Vec<Option<U>>> = Mutex::new((0..items.len()).map(|_| None).collect());
    std::thread::scope(|scope| {
        for _ in 0..workers().min(items.len().max(1)) {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    if i >= items.len() {
                        break;
                    }
                    let r = f(&items[i]);
                    results.lock().unwrap()[i] = Some(r);
                }
            });
        }
    });
    results
        .into_inner()
        .unwrap()
        .into_iter()
        .map(|r| r.expect("a result"))
        .collect()
}

pub fn epubcheck_jar() -> PathBuf {
    tools().join("epubcheck-5.4.0/epubcheck.jar")
}

/// The errors (and fatal errors) that `epubcheck` reports, cached by the bytes. In a Linux
/// work container, these tests need Java (`default-jre-headless` of
/// `tools/linux-driver/guest/setup-build.sh`; the owner approved it) and the copies of
/// `.tools/epubcheck-5.4.0` and `target/ryn-convert-cache` from the Mac
/// (`docs/information/vm-rules.md`, "Work containers and `incus`").
pub fn epubcheck(epub: &Path) -> Vec<String> {
    let bytes = std::fs::read(epub).expect("the EPUB");
    let key = cache().join(format!("epubcheck-5.4.0-{}.txt", sha256(&bytes)));
    // A system without epubcheck (a Windows VM) takes the results of this Mac. To find why an
    // EPUB misses the cache there, `RYN_EPUBCHECK_COPIES=FOLDER` keeps a copy of each EPUB
    // that this function checks, named by its SHA-256: compare the copies of two systems.
    if let Some(folder) = std::env::var_os("RYN_EPUBCHECK_COPIES") {
        let folder = PathBuf::from(folder);
        let _ = std::fs::create_dir_all(&folder);
        let _ = std::fs::write(folder.join(format!("{}.epub", sha256(&bytes))), &bytes);
    }
    if let Ok(cached) = std::fs::read_to_string(&key) {
        return cached
            .lines()
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .collect();
    }
    let jar = epubcheck_jar();
    assert!(
        jar.exists(),
        "{} is missing: run tools/fetch-tools",
        jar.display()
    );
    let output = with_slot(|| {
        Command::new("java")
            .arg("-jar")
            .arg(&jar)
            .arg(epub)
            .output()
            .expect("java runs")
    });
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let summary = text
        .lines()
        .find(|l| l.starts_with("Messages:"))
        .unwrap_or_else(|| panic!("no epubcheck summary for {}:\n{text}", epub.display()));
    let errors: Vec<String> = text
        .lines()
        .filter(|l| l.starts_with("ERROR") || l.starts_with("FATAL"))
        .map(|l| l.chars().take(400).collect())
        .collect();
    // The summary and the lines must agree.
    let counts: Vec<usize> = summary
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|n| n.parse().ok())
        .collect();
    let reported = counts.first().copied().unwrap_or(0) + counts.get(1).copied().unwrap_or(0);
    let mut errors = errors;
    if reported > 0 && errors.is_empty() {
        errors.push(summary.to_owned());
    }
    write_atomic(&key, errors.join("\n").as_bytes());
    errors
}

/// Converts a file and writes the EPUB 3 to the cache, named by the original's hash.
pub fn convert(bytes: &[u8]) -> Result<(PathBuf, ryn_convert::Conversion), String> {
    let conversion = ryn_convert::convert(bytes).map_err(|e| e.to_string())?;
    let path = cache().join(format!("out-{}.epub", sha256(bytes)));
    write_atomic(&path, &conversion.epub);
    Ok((path, conversion))
}

/// The labels of two tables of contents are the same if their words are.
fn same_label(a: &str, b: &str) -> bool {
    let words = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let (a, b) = (words(a), words(b));
    a == b || (a.is_empty() && b == "\u{2014}")
}

pub fn difference(a: &str, b: &str) -> Option<String> {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let i = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    if i == a.len() && i == b.len() {
        return None;
    }
    let show = |v: &[char]| -> String {
        v[i.saturating_sub(50)..(i + 50).min(v.len())]
            .iter()
            .collect()
    };
    Some(format!(
        "at character {i} of {}/{}: {:?} / {:?}",
        a.len(),
        b.len(),
        show(&a),
        show(&b)
    ))
}

pub fn compare_inspections(
    original: &Inspection,
    converted: &Inspection,
    one_to_one: bool,
) -> Vec<String> {
    let mut failures = Vec::new();
    if let Some(d) = difference(&original.text, &converted.text) {
        failures.push(format!("the canonical text differs {d}"));
    }
    if one_to_one {
        let a: Vec<&String> = original.chapters.iter().map(|(_, t)| t).collect();
        let b: Vec<&String> = converted.chapters.iter().map(|(_, t)| t).collect();
        if a != b {
            failures.push(format!(
                "the chapters differ: {} original, {} converted",
                a.len(),
                b.len()
            ));
        }
    }
    let links: std::collections::HashSet<&(usize, usize)> = converted.links.iter().collect();
    let missing: Vec<&(usize, usize)> = original
        .links
        .iter()
        .filter(|l| !links.contains(l))
        .collect();
    if !missing.is_empty() {
        failures.push(format!(
            "{} of {} links do not reach the same position, for example {:?}",
            missing.len(),
            original.links.len(),
            &missing[..missing.len().min(3)]
        ));
    }
    let missing: Vec<&(String, usize)> = original
        .toc
        .iter()
        .filter(|(label, p)| {
            !converted
                .toc
                .iter()
                .any(|(l, q)| q == p && same_label(label, l))
        })
        .collect();
    if !missing.is_empty() {
        failures.push(format!(
            "{} of {} table-of-contents entries are missing, for example {:?}",
            missing.len(),
            original.toc.len(),
            &missing[..missing.len().min(3)]
        ));
    }
    let mut pool: Vec<&Vec<u8>> = converted.images.iter().collect();
    let mut lost = 0;
    for image in &original.images {
        match pool.iter().position(|i| *i == image) {
            Some(k) => {
                pool.remove(k);
            }
            None => lost += 1,
        }
    }
    if lost > 0 {
        failures.push(format!(
            "{lost} of {} images are not byte-identical",
            original.images.len()
        ));
    }
    let mut pool: Vec<&Vec<u8>> = converted.fonts.iter().collect();
    let mut lost = 0;
    for font in &original.fonts {
        match pool.iter().position(|f| *f == font) {
            Some(k) => {
                pool.remove(k);
            }
            None => lost += 1,
        }
    }
    if lost > 0 {
        failures.push(format!(
            "{lost} of {} fonts are not byte-identical",
            original.fonts.len()
        ));
    }
    if original.cover.is_some() && original.cover != converted.cover {
        failures.push("the cover is not marked as the cover".into());
    }
    failures
}

/// The metadata that Readwyn reads from the original is in the converted EPUB. A book
/// without a language gets `und`; a book without an identifier gets a `urn:uuid:` one.
pub fn compare_metadata(original: &Path, converted: &Path) -> Vec<String> {
    let format = ryn_formats::detect_format(original).unwrap_or(ryn_api::Format::Epub);
    let Ok(a) = ryn_formats::read_metadata(original, format) else {
        return Vec::new();
    };
    let b = match ryn_formats::read_metadata(converted, ryn_api::Format::Epub) {
        Ok(b) => b,
        Err(e) => return vec![format!("the converted metadata does not read: {e}")],
    };
    let mut failures = Vec::new();
    let mut check = |name: &str, same: bool, a: String, b: String| {
        if !same {
            failures.push(format!("metadata {name}: {a} / {b}"));
        }
    };
    check(
        "title",
        a.title == b.title || (a.title.is_none() && b.title.as_deref() == Some("Untitled")),
        format!("{:?}", a.title),
        format!("{:?}", b.title),
    );
    check(
        "authors",
        a.authors == b.authors,
        format!("{:?}", a.authors),
        format!("{:?}", b.authors),
    );
    let languages_same =
        a.languages == b.languages || (a.languages.is_empty() && b.languages == ["und"]);
    check(
        "languages",
        languages_same,
        format!("{:?}", a.languages),
        format!("{:?}", b.languages),
    );
    let mut ids_b = b.identifiers.clone();
    if !a.identifiers.contains_key("uuid") {
        ids_b.remove("uuid");
    }
    check(
        "identifiers",
        a.identifiers == ids_b,
        format!("{:?}", a.identifiers),
        format!("{:?}", ids_b),
    );
    check(
        "description",
        a.description == b.description,
        format!("{:?}", a.description.as_ref().map(|d| d.len())),
        format!("{:?}", b.description.as_ref().map(|d| d.len())),
    );
    check(
        "publisher",
        a.publisher == b.publisher,
        format!("{:?}", a.publisher),
        format!("{:?}", b.publisher),
    );
    check(
        "pubdate",
        a.pubdate == b.pubdate,
        format!("{:?}", a.pubdate),
        format!("{:?}", b.pubdate),
    );
    check(
        "subjects",
        a.subjects == b.subjects,
        format!("{:?}", a.subjects),
        format!("{:?}", b.subjects),
    );
    check(
        "series",
        a.series == b.series,
        format!("{:?}", a.series),
        format!("{:?}", b.series),
    );
    check(
        "cover",
        a.cover.as_ref().map(|c| &c.bytes) == b.cover.as_ref().map(|c| &c.bytes),
        format!("{:?}", a.cover.as_ref().map(|c| c.bytes.len())),
        format!("{:?}", b.cover.as_ref().map(|c| c.bytes.len())),
    );
    failures
}

/// The converted EPUB opens in the Readwyn reader: every chapter builds its render tree.
pub fn opens_in_the_reader(epub: &Path) -> Vec<String> {
    let images = tempfile::tempdir().expect("a temporary folder");
    let doc = match ryn_reader::ReaderDoc::open(epub, images.path()) {
        Ok(doc) => doc,
        Err(e) => return vec![format!("the reader does not open it: {e}")],
    };
    let mut failures = Vec::new();
    for i in 0..doc.chapters().len() {
        if let Err(e) = doc.chapter(i) {
            failures.push(format!("the reader cannot lay out chapter {i}: {e}"));
        }
    }
    if doc.chapters().is_empty() {
        failures.push("the reader finds no chapters".into());
    }
    failures
}

/// The KEPUB conversion succeeds and keeps the canonical text.
pub fn kepub_succeeds(epub: &Path, text: &str) -> Vec<String> {
    let kepub = match ryn_kobo::kepubify::convert(epub) {
        Ok(k) => k,
        Err(e) => return vec![format!("the KEPUB conversion fails: {e}")],
    };
    let path = cache().join(format!("kepub-{}.kepub.epub", sha256(&kepub)));
    write_atomic(&path, &kepub);
    match inspect::epub(&path) {
        Ok(k) if k.text == text => Vec::new(),
        Ok(k) => vec![format!(
            "the KEPUB has another canonical text {}",
            difference(text, &k.text).unwrap_or_default()
        )],
        Err(e) => vec![format!("the KEPUB does not read: {e}")],
    }
}

#[derive(Debug, Clone)]
pub struct Run {
    pub name: String,
    pub epub: Option<PathBuf>,
    pub failures: Vec<String>,
    pub converted: Option<Inspection>,
}

/// Checks one run, all but its readability (`docs/information/conversion.md`, "Check a
/// converted book"): converts `bytes` and compares. `one_to_one` is true if the documents
/// carry over one to one (KF8 parts, EPUB 2 and OEB documents).
pub fn check_run(name: &str, original_path: &Path, bytes: &[u8]) -> Run {
    record_run(name, original_path);
    let mut failures = Vec::new();
    let (epub, conversion) = match convert(bytes) {
        Ok(c) => c,
        Err(e) => {
            return Run {
                name: name.to_owned(),
                epub: None,
                failures: vec![format!("the conversion fails: {e}")],
                converted: None,
            };
        }
    };
    let one_to_one = matches!(
        conversion.kind,
        ryn_convert::SourceKind::Azw3
            | ryn_convert::SourceKind::Combo
            | ryn_convert::SourceKind::Epub2(_)
            | ryn_convert::SourceKind::Oeb(_)
    ) && conversion.notes.is_empty();
    if !conversion.notes.is_empty() {
        failures.push(format!(
            "the conversion used a fallback: {:?}",
            conversion.notes
        ));
    }
    let original = match inspect::original(bytes) {
        Ok(o) => o,
        Err(e) => {
            failures.push(format!("the original does not read: {e}"));
            return Run {
                name: name.to_owned(),
                epub: Some(epub),
                failures,
                converted: None,
            };
        }
    };
    let converted = match inspect::epub(&epub) {
        Ok(c) => c,
        Err(e) => {
            failures.push(format!("the converted EPUB does not read: {e}"));
            return Run {
                name: name.to_owned(),
                epub: Some(epub),
                failures,
                converted: None,
            };
        }
    };
    failures.extend(compare_inspections(&original, &converted, one_to_one));
    if matches!(
        conversion.kind,
        ryn_convert::SourceKind::Epub2(_) | ryn_convert::SourceKind::Oeb(_)
    ) {
        let a: Vec<&String> = original.chapters.iter().map(|(p, _)| p).collect();
        let b: Vec<&String> = converted.chapters.iter().map(|(p, _)| p).collect();
        if a != b {
            failures.push("the chapter paths differ".into());
        }
    }
    failures.extend(compare_metadata(original_path, &epub));
    failures.extend(
        epubcheck(&epub)
            .into_iter()
            .map(|e| format!("epubcheck: {e}")),
    );
    failures.extend(opens_in_the_reader(&epub));
    failures.extend(kepub_succeeds(&epub, &converted.text));
    Run {
        name: name.to_owned(),
        epub: Some(epub),
        failures,
        converted: Some(converted),
    }
}

/// Records the run and its file in `target/ryn-convert-cache/runs/`, for the
/// readability check in the VM (`tools/readwyn-vm read-capture`).
fn record_run(name: &str, path: &Path) {
    let dir = cache().join("runs");
    std::fs::create_dir_all(&dir).expect("the runs folder");
    let file: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let path = path.canonicalize().unwrap_or_else(|_| path.to_owned());
    write_atomic(
        &dir.join(format!("{file}.tsv")),
        format!("{file}\t{}\n", path.display()).as_bytes(),
    );
}

pub fn assert_runs(runs: &[Run]) {
    let failed: Vec<String> = runs
        .iter()
        .filter(|r| !r.failures.is_empty())
        .map(|r| format!("{}:\n  {}", r.name, r.failures.join("\n  ")))
        .collect();
    assert!(
        failed.is_empty(),
        "{} of {} runs fail:\n{}",
        failed.len(),
        runs.len(),
        failed.join("\n")
    );
}

/// The word count of the converted book, as the app counts it.
pub fn word_count(epub: &Path) -> u64 {
    ryn_formats::word_count(epub, ryn_api::Format::Epub).unwrap_or(0)
}

pub fn group<T: Clone, K: std::hash::Hash + Eq>(
    items: &[T],
    key: impl Fn(&T) -> K,
) -> HashMap<K, Vec<T>> {
    let mut out: HashMap<K, Vec<T>> = HashMap::new();
    for i in items {
        out.entry(key(i)).or_default().push(i.clone());
    }
    out
}
