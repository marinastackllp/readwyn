//! A damaged or hostile file gives an error or a plain preview, in time, without a panic
//! (`docs/security.md`, "Files from outside").

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ryn_quicklook::{MAX_BOOK_FILE, MAX_COMIC_FILE, PreviewError, read};

/// The file or the folder `name` of the corpus, in the private files
/// (`ryn_test_rules::private`). `None` after a skip if the private files are absent: the
/// caller returns.
fn corpus(name: &str) -> Option<PathBuf> {
    ryn_test_rules::private::file(&format!("corpus/{name}"))
}

/// A deterministic xorshift generator, so that a failure repeats.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

#[test]
fn sec_random_bytes_under_a_book_name_have_no_preview() {
    let folder = tempfile::tempdir().unwrap();
    let mut rng = Rng(0x5eed);
    let bytes: Vec<u8> = (0..4096).map(|_| rng.next() as u8).collect();
    for name in ["a.epub", "a.mobi", "a.azw3", "a.cbz", "a.cb7", "a.cbt"] {
        let path = folder.path().join(name);
        fs::write(&path, &bytes).unwrap();
        assert!(
            matches!(read(&path), Err(PreviewError::Unreadable(_))),
            "{name}"
        );
    }
}

#[test]
fn sec_an_empty_file_has_no_preview() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("empty.epub");
    fs::write(&path, b"").unwrap();
    assert!(read(&path).is_err());
}

#[test]
fn sec_a_cut_or_changed_book_never_panics() {
    let folder = tempfile::tempdir().unwrap();
    let mut rng = Rng(0xb00c);
    for name in [
        "source-epubs/meditations-pg2680.epub",
        "mobi6/crime-and-punishment-pg2554.mobi",
        "azw3/dracula-pg345.azw3",
        "comics/the-lantern-keeper-1.cbz",
        "comics/night-train-to-kyoto-1.cb7",
    ] {
        let Some(source) = corpus(name) else {
            return;
        };
        let bytes = fs::read(&source).unwrap();
        let path = folder.path().join(source.file_name().unwrap());
        for round in 0..6 {
            let mut damaged = bytes.clone();
            if round % 2 == 0 {
                damaged.truncate((rng.next() as usize) % bytes.len());
            } else {
                for _ in 0..200 {
                    let at = (rng.next() as usize) % damaged.len();
                    damaged[at] = rng.next() as u8;
                }
            }
            fs::write(&path, &damaged).unwrap();
            // An `Ok` is fine: a change can leave the book readable. A panic of the reader
            // is an `Err`, and a panic here fails the test.
            let _ = read(&path);
        }
    }
}

#[test]
fn sec_a_folder_is_no_book() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.epub");
    fs::create_dir(&path).unwrap();
    assert!(matches!(read(&path), Err(PreviewError::NotAFile)));
}

#[test]
#[cfg(unix)]
fn sec_a_named_pipe_does_not_stop_the_read() {
    use std::os::unix::ffi::OsStrExt;

    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.epub");
    let name = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
    // SAFETY: `name` is a C string for the length of the call.
    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
    let start = Instant::now();
    assert!(matches!(read(&path), Err(PreviewError::NotAFile)));
    assert!(start.elapsed() < Duration::from_secs(1));
}

#[test]
fn sec_a_missing_file_has_no_preview() {
    assert!(read(Path::new("/nonexistent/book.epub")).is_err());
}

#[test]
fn sec_a_book_over_its_limit_is_not_read() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("large.mobi");
    // The type and the creator of a book at offset 60: a Palm header of zeros is no book
    // (`ryn_formats::detect_format`), and the read stops before the size counts.
    let mut head = vec![0u8; 78];
    head[60..68].copy_from_slice(b"BOOKMOBI");
    fs::write(&path, &head).unwrap();
    let file = fs::OpenOptions::new().write(true).open(&path).unwrap();
    file.set_len(MAX_BOOK_FILE + 1).unwrap();
    let start = Instant::now();
    assert!(matches!(read(&path), Err(PreviewError::TooLarge)));
    assert!(start.elapsed() < Duration::from_secs(1));
}

#[test]
fn sec_a_comic_over_its_limit_is_not_read() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("large.cbz");
    let file = fs::File::create(&path).unwrap();
    file.set_len(MAX_COMIC_FILE + 1).unwrap();
    assert!(matches!(read(&path), Err(PreviewError::TooLarge)));
}
