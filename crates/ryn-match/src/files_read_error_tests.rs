use super::*;

fn blob(extension: &str) -> BlobRef {
    BlobRef {
        hash: "0".repeat(64),
        extension: extension.to_owned(),
    }
}

fn each_kind() -> [(&'static str, UncheckedFile); 3] {
    let text = UncheckedFile::Text {
        book: ryn_api::BookId(1),
        blob: blob("epub"),
        format: Format::Epub,
    };
    let epub = UncheckedFile::Epub { blob: blob("epub") };
    let cover = UncheckedFile::Cover { blob: blob("jpg") };
    [("text", text), ("EPUB", epub), ("cover", cover)]
}

#[test]
fn a_file_that_is_gone_gives_no_fact() {
    let dir = tempfile::tempdir().unwrap();
    for (what, file) in each_kind() {
        let found = read(file, &dir.path().join("gone"));
        assert!(matches!(found, Read::Unread), "{what}");
    }
}

/// `/proc/<pid>/mem` opens as a regular file, and its read at the start fails.
#[cfg(target_os = "linux")]
#[test]
fn a_file_whose_read_fails_gives_no_fact() {
    let memory = std::path::PathBuf::from(format!("/proc/{}/mem", std::process::id()));
    assert!(std::fs::File::open(&memory).is_ok());
    for (what, file) in each_kind() {
        assert!(matches!(read(file, &memory), Read::Unread), "{what}");
    }
}

#[test]
fn a_file_that_is_no_book_and_no_image_gives_the_fact_that_it_is_damaged() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("file");
    std::fs::write(&path, b"not an image").unwrap();
    for (what, file) in each_kind() {
        let found = match read(file, &path) {
            Read::Print(_, None) => "text",
            Read::Check(_, Some(_), false) => "EPUB",
            Read::Cover(_, None) => "cover",
            _ => "another fact",
        };
        assert_eq!(found, what);
    }
}
