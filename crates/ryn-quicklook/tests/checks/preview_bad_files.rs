use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ryn_fixtures::{protection, structure};
use ryn_quicklook::{MAX_BOOK_FILE, MAX_COMIC_FILE, PreviewError, read};

fn corpus(name: &str) -> Option<PathBuf> {
    ryn_test_rules::private::file(&format!("corpus/{name}"))
}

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
            let _ = read(&path);
        }
    }
}

#[test]
#[cfg(unix)]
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

fn length_row_of_a_book_with_chapters(
    chapter: impl Fn(&mut Rng) -> Vec<u8>,
    protect: impl Fn(Vec<u8>) -> Vec<u8>,
) -> Option<String> {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("book.epub");
    let mut rng = Rng(0xd4a);
    let mut files = structure::files();
    for (name, bytes) in &mut files {
        if name.starts_with("OEBPS/text/") {
            *bytes = chapter(&mut rng);
        }
    }
    fs::write(&path, protect(structure::archive(files))).unwrap();
    let preview = read(&path).unwrap();
    assert_eq!(preview.first_lines, None);
    let length = ryn_text::text!("quicklook-length");
    preview
        .rows()
        .into_iter()
        .find_map(|(name, value)| (name == length).then_some(value))
}

#[test]
fn an_epub_with_drm_shows_no_length() {
    let with_nul = |rng: &mut Rng| {
        let mut bytes: Vec<u8> = (0..4096).map(|_| rng.next() as u8).collect();
        bytes[100] = 0;
        bytes
    };
    let without_nul =
        |rng: &mut Rng| -> Vec<u8> { (0..4096).map(|_| (rng.next() as u8).max(1)).collect() };
    assert_eq!(
        length_row_of_a_book_with_chapters(with_nul, protection::epub),
        None
    );
    assert_eq!(
        length_row_of_a_book_with_chapters(without_nul, protection::epub),
        None
    );
}

#[test]
fn an_epub_without_a_word_shows_no_length() {
    let empty = |_: &mut Rng| b"<html><body><p> </p></body></html>".to_vec();
    assert_eq!(length_row_of_a_book_with_chapters(empty, |epub| epub), None);
}
