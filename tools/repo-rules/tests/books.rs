//! The rule of the book files: this repository is public, and it holds no e-book file. The
//! test books are private files (`docs/build-and-test.md`, "The private files"), and a test
//! that needs a book of its own makes it at run time (`ryn-fixtures`).

use std::io::Read;
use std::path::Path;

use ryn_repo_rules::{root, tracked_files};

/// The extensions of the file name of an e-book file: a book, a comic, or a document in a
/// format that Readwyn or an e-reader opens.
const EXTENSIONS: [&str; 20] = [
    "epub", "kepub", "mobi", "azw", "azw3", "azw4", "kfx", "prc", "pdb", "pdf", "cbz", "cbr",
    "cb7", "cbt", "fb2", "fbz", "djvu", "djv", "lit", "lrf",
];

/// The tracked files that are e-book files on purpose: a path, or a folder with its `/` at
/// the end, and the reason. The reason says why the file can be public and why a test
/// cannot make it at run time.
const KEPT: [(&str, &str); 0] = [];

/// The kind of e-book file that the name `path` gives, if any.
fn kind_by_name(path: &str) -> Option<&'static str> {
    let extension = Path::new(path).extension()?.to_str()?.to_ascii_lowercase();
    EXTENSIONS
        .iter()
        .find(|known| **known == extension)
        .copied()
}

/// The kind of e-book file that the first bytes `start` of a file give, if any: a PDF, a
/// Palm database of a MOBI or PalmDOC book (its type and creator are at byte 60), or an
/// EPUB (a ZIP file whose first entry is `mimetype` with the EPUB type, not compressed).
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

/// The first 128 bytes of the file `path` of `root`, or fewer if the file is shorter.
fn start_of(root: &Path, path: &str) -> Vec<u8> {
    let mut start = Vec::new();
    if let Ok(file) = std::fs::File::open(root.join(path)) {
        let _ = file.take(128).read_to_end(&mut start);
    }
    start
}

/// The kind of e-book file of the tracked file `path`, by its name or by its first bytes.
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
         (docs/build-and-test.md, \"The private files\"), or the test makes it at run time \
         (ryn-fixtures). If the file is the work of Readwyn and must be in git, add it to \
         KEPT of tools/repo-rules/tests/books.rs with the reason. Found: {found:#?}"
    );
}

/// The list only names files that are there and that the rule would find: an entry whose
/// file is gone, or is no e-book file, leaves the list.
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
        // A sidecar file of a Kindle holds a position and marks, not a book.
        ("crates/ryn-kindle/tests/real/red-rising-start.azw3f", None),
        ("docs/information/conversion.md", None),
        ("crates/ryn-formats/src/epub.rs", None),
        ("epub", None),
    ] {
        assert_eq!(kind_by_name(path), kind, "{path}");
    }
}

/// A book without the extension of its format is still a book: a fuzz input or a fixture
/// with another name.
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
    // Another ZIP file, a text about PDF, and a short file are no books.
    assert_eq!(
        kind_by_content(b"PK\x03\x04\x14\x00word/document.xml"),
        None
    );
    assert_eq!(kind_by_content(b"The header %PDF- starts a PDF"), None);
    assert_eq!(kind_by_content(b"BOOKMOBI"), None);
    assert_eq!(kind_by_content(b""), None);
}
