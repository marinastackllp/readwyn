use ryn_book_sources::check_cover;
use ryn_fixtures::books::{BookSpec, cover_jpeg_sized, epub};

use super::*;
use crate::support::{Folder, sample, tree};

fn list_in(folder: &Folder) -> Vec<BookEntry> {
    let layout = Layout::of_the_app().unwrap();
    let bytes = fs::read(layout.list_path(&folder.out())).unwrap();
    let read = list::read_list(&bytes).unwrap();
    assert_eq!(read.left_out, []);
    read.entries
}

#[test]
fn the_app_reads_each_field_of_the_epub_file_from_the_list() {
    let folder = Folder::new();
    let mut spec = sample(1, "The Tin Harbour");
    spec.authors.push("Ida Sample".to_owned());
    spec.cover = Some(cover_jpeg_sized([1, 40, 80], [200, 1, 10], 600, 900));
    let words = spec.word_count();
    let book = folder.book("a.epub", &spec);
    let built = folder.build(std::slice::from_ref(&book)).unwrap();

    let entries = list_in(&folder);
    assert_eq!(entries, built);
    let [entry] = entries.as_slice() else {
        panic!("{entries:?}")
    };
    assert_eq!(entry.id, "00000001-0000-4000-8000-00000000000a");
    assert_eq!(entry.title, "The Tin Harbour");
    assert_eq!(entry.subtitle.as_deref(), Some("Sample 1"));
    assert_eq!(entry.authors, ["Ada Sample", "Ida Sample"]);
    assert_eq!(entry.translators, ["Tom Sample"]);
    assert_eq!(entry.year, Some(1880));
    assert_eq!(entry.language, "en-GB");
    assert_eq!(
        entry.description,
        "A ferry waits at the pier. Nobody comes."
    );
    assert_eq!(entry.genres, ["Adventure", "Sea stories"]);
    assert_eq!(entry.words, words);
    assert_eq!(entry.added, NOT_PUBLISHED);

    let files = tree(&folder.out());
    let names: Vec<&str> = files.keys().map(String::as_str).collect();
    let mut expected = vec![
        "book-lists/readwyn-classics.json".to_owned(),
        format!("books/{}", entry.epub.sha256.as_str()),
        format!("books/{}", entry.cover.sha256.as_str()),
    ];
    expected.sort();
    assert_eq!(names, expected);
    let epub = &files[&format!("books/{}", entry.epub.sha256.as_str())];
    assert_eq!(*epub, fs::read(&book).unwrap());
    assert_eq!(entry.epub, source_file(epub));
    let cover = &files[&format!("books/{}", entry.cover.sha256.as_str())];
    assert_eq!(check_cover(&entry.cover, cover), Ok((480, 720)));
}

#[test]
fn an_empty_list_gives_a_valid_book_list_with_no_entry() {
    let folder = Folder::new();
    assert_eq!(folder.build(&[]).unwrap(), []);
    let files = tree(&folder.out());
    assert_eq!(files.len(), 1);
    assert_eq!(
        files["book-lists/readwyn-classics.json"],
        br#"{"version":1,"entries":[]}"#
    );
}

#[test]
fn the_error_names_each_bad_book_with_each_reason() {
    let folder = Folder::new();
    let good = folder.book("good.epub", &sample(1, "The Tin Harbour"));
    let bare = folder.book("bare.epub", &BookSpec::new("A Lamp for the Ferry", "Ada"));
    let mut spec = sample(2, "The Salt Road");
    spec.language = "und".to_owned();
    spec.cover = Some(cover_jpeg_sized([1, 1, 1], [2, 2, 2], 479, 16));
    let narrow = folder.book("narrow.epub", &spec);
    let text = folder.file("text.epub", b"no book");
    let missing = folder.dir.path().join("missing.epub");

    let error = folder
        .build(&[
            good.clone(),
            bare.clone(),
            narrow.clone(),
            text.clone(),
            missing.clone(),
            "relative.epub".into(),
        ])
        .unwrap_err();
    let part = |path: &Path| {
        let from = error.find(&*path.to_string_lossy()).unwrap();
        let rest = &error[from..];
        rest.split("\n/")
            .next()
            .unwrap()
            .split("\nrelative")
            .next()
            .unwrap()
            .to_owned()
    };
    for reason in ["description", "genre", "cover"] {
        let bare = part(&bare);
        assert!(bare.contains(&format!("it has no {reason}")), "{bare}");
    }
    assert!(!part(&bare).contains("no language"));
    assert!(part(&narrow).contains("it has no language"), "{error}");
    assert!(
        part(&narrow).contains("its cover is narrower than 480 px"),
        "{error}"
    );
    assert!(part(&text).contains("it is not an EPUB file"), "{error}");
    assert!(part(&missing).contains("it does not read"), "{error}");
    assert!(error.contains("relative.epub\n  the path is not absolute"));
    assert!(!error.contains("good.epub"), "{error}");
}

#[test]
fn one_file_or_one_identifier_twice_is_an_error() {
    let folder = Folder::new();
    let first = folder.book("first.epub", &sample(1, "The Tin Harbour"));
    let copy = folder.file("copy.epub", &fs::read(&first).unwrap());
    let error = folder.build(&[first.clone(), copy]).unwrap_err();
    assert!(error.contains("copy.epub\n  it is the same file as"));
    assert!(error.contains("first.epub"));

    let other = folder.book("other.epub", &sample(1, "The Salt Road"));
    let error = folder.build(&[first, other]).unwrap_err();
    assert!(error.contains("other.epub\n  it has the same unique identifier as"));
}

#[test]
fn a_failed_build_leaves_no_older_book_list() {
    let folder = Folder::new();
    let good = folder.book("good.epub", &sample(1, "The Tin Harbour"));
    folder.build(std::slice::from_ref(&good)).unwrap();
    let bare = folder.book("bare.epub", &BookSpec::new("The Salt Road", "Ada"));
    folder.build(&[good, bare]).unwrap_err();
    let layout = Layout::of_the_app().unwrap();
    assert!(!layout.list_path(&folder.out()).exists());
    assert!(crate::upload::read_out(&layout, &folder.out()).is_err());
}

#[test]
fn a_new_build_is_the_same_as_one_in_an_empty_folder() {
    let folder = Folder::new();
    let old = folder.book("old.epub", &sample(1, "The Tin Harbour"));
    let kept = folder.book("kept.epub", &sample(2, "The Salt Road"));
    folder.build(&[old, kept.clone()]).unwrap();
    folder.build(std::slice::from_ref(&kept)).unwrap();
    let again = tree(&folder.out());

    let fresh = Folder::new();
    fresh.build(&[kept]).unwrap();
    assert_eq!(again, tree(&fresh.out()));
}

#[test]
fn no_book_goes_into_a_git_checkout() {
    let folder = Folder::new();
    let book = folder.book("a.epub", &sample(1, "The Tin Harbour"));
    // A worktree has a file `.git`, and a clone has a folder.
    folder.file(".git", b"gitdir: x");
    let error = folder.build(&[book]).unwrap_err();
    assert!(error.contains("git checkout"), "{error}");
    assert!(!folder.out().exists());
}

#[test]
fn a_file_of_another_program_in_the_folder_stays() {
    let folder = Folder::new();
    let books = folder.out().join("books");
    fs::create_dir_all(&books).unwrap();
    fs::write(books.join("notes.txt"), "mine").unwrap();
    folder.build(&[]).unwrap();
    assert_eq!(fs::read(books.join("notes.txt")).unwrap(), b"mine");
}

#[test]
fn an_id_has_only_the_characters_of_an_id() {
    assert_eq!(entry_id("urn:uuid:0A-1"), "0a-1");
    assert_eq!(
        entry_id("https://example.com/Books/7 "),
        "https-example-com-books-7"
    );
    assert_eq!(entry_id("ÄÖ"), "");
}

#[test]
fn a_book_without_a_year_gives_an_entry_without_a_year() {
    let folder = Folder::new();
    let mut spec = sample(1, "The Tin Harbour");
    spec.date = None;
    let book = folder.file("a.epub", &epub(&spec));
    assert_eq!(folder.build(&[book]).unwrap()[0].year, None);
}
