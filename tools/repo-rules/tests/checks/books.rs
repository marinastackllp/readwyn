use std::io::Read;
use std::path::Path;

use ryn_repo_rules::{root, tracked_files};

const EXTENSIONS: [&str; 20] = [
    "epub", "kepub", "mobi", "azw", "azw3", "azw4", "kfx", "prc", "pdb", "pdf", "cbz", "cbr",
    "cb7", "cbt", "fb2", "fbz", "djvu", "djv", "lit", "lrf",
];

const KEPT: [(&str, &str); 0] = [];

fn kind_by_name(path: &str) -> Option<&'static str> {
    let extension = Path::new(path).extension()?.to_str()?.to_ascii_lowercase();
    EXTENSIONS
        .iter()
        .find(|known| **known == extension)
        .copied()
}

fn kind_by_content(start: &[u8]) -> Option<&'static str> {
    if start.starts_with(b"%PDF-") {
        return Some("pdf");
    }
    if matches!(start.get(60..68), Some(b"BOOKMOBI" | b"TEXtREAd")) {
        return Some("mobi");
    }
    let epub = b"mimetypeapplication/epub+zip";
    if start.starts_with(b"PK\x03\x04") && start.windows(epub.len()).any(|w| w == epub) {
        return Some("epub");
    }
    None
}

fn start_of(root: &Path, path: &str) -> Vec<u8> {
    let mut start = Vec::new();
    if let Ok(file) = std::fs::File::open(root.join(path)) {
        let _ = file.take(128).read_to_end(&mut start);
    }
    start
}

fn kind(root: &Path, path: &str) -> Option<&'static str> {
    kind_by_name(path).or_else(|| kind_by_content(&start_of(root, path)))
}

fn is_kept(path: &str) -> bool {
    KEPT.iter()
        .any(|(kept, _)| path == *kept || (kept.ends_with('/') && path.starts_with(kept)))
}

#[test]
fn no_tracked_file_is_an_e_book_file() {
    let Some(root) = root() else { return };
    let found: Vec<String> = tracked_files(&root)
        .into_iter()
        .filter(|path| !is_kept(path))
        .filter_map(|path| kind(&root, &path).map(|kind| format!("{path} ({kind})")))
        .collect();
    assert!(
        found.is_empty(),
        "this repository is public and holds no e-book file. A test book is a private file \
         (docs/information/process.md, \"Data, processes, and secrets\"), or the test makes it \
         at run time (ryn-fixtures). If the file is the work of Readwyn and must be in git, \
         add it to KEPT of tools/repo-rules/tests/checks/books.rs with the reason. Found: {found:#?}"
    );
}

#[test]
fn each_kept_file_is_a_tracked_e_book_file_with_a_reason() {
    let Some(root) = root() else { return };
    let tracked = tracked_files(&root);
    for (kept, reason) in KEPT {
        assert!(
            !reason.trim().is_empty(),
            "{kept}: the entry gives no reason"
        );
        let files: Vec<&String> = tracked
            .iter()
            .filter(|path| *path == kept || (kept.ends_with('/') && path.starts_with(kept)))
            .collect();
        assert!(
            files.iter().any(|path| kind(&root, path).is_some()),
            "{kept}: no tracked e-book file is at this entry of KEPT: remove the entry"
        );
    }
}

#[test]
fn the_rule_knows_an_e_book_file_by_its_name() {
    for (path, kind) in [
        ("corpus/epub2.0/a.epub", Some("epub")),
        ("a/b.kepub.epub", Some("epub")),
        ("a/B.MOBI", Some("mobi")),
        ("books/c.azw3", Some("azw3")),
        ("crates/x/tests/fixtures/d.pdf", Some("pdf")),
        ("comics/e.cbz", Some("cbz")),
        ("comics/f.cb7", Some("cb7")),
        ("crates/ryn-kindle/tests/real/red-rising-start.azw3f", None),
        ("docs/information/conversion.md", None),
        ("crates/ryn-formats/src/epub.rs", None),
        ("epub", None),
    ] {
        assert_eq!(kind_by_name(path), kind, "{path}");
    }
}

#[test]
fn the_rule_knows_an_e_book_file_by_its_first_bytes() {
    assert_eq!(kind_by_content(b"%PDF-1.7\n%\xe2\xe3"), Some("pdf"));
    for creator in [b"BOOKMOBI", b"TEXtREAd"] {
        let mut palm = vec![0u8; 78];
        palm[..5].copy_from_slice(b"Title");
        palm[60..68].copy_from_slice(creator);
        assert_eq!(kind_by_content(&palm), Some("mobi"));
    }
    let mut epub = b"PK\x03\x04\x0a\x00\x00\x00\x00\x00".to_vec();
    epub.extend_from_slice(&[0; 20]);
    epub.extend_from_slice(b"mimetypeapplication/epub+zip");
    assert_eq!(kind_by_content(&epub), Some("epub"));
    assert_eq!(
        kind_by_content(b"PK\x03\x04\x14\x00word/document.xml"),
        None
    );
    assert_eq!(kind_by_content(b"The header %PDF- starts a PDF"), None);
    assert_eq!(kind_by_content(b"BOOKMOBI"), None);
    assert_eq!(kind_by_content(b""), None);
}
