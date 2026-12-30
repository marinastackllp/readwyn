use std::cell::RefCell;
use std::rc::Rc;

use ryn_api::fs_retry::test_holds::{before_each_call, hold};
use ryn_fixtures::books::{BookSpec, epub};

use super::tests::{library, offline, opened, row};
use super::*;

const BOOK: BookId = BookId(1);

struct Version {
    detail: BookDetail,
    epub: PathBuf,
    chapters: usize,
}

fn version(dir: &Path, title: &str, chapters: usize) -> Version {
    let mut spec = BookSpec::new(title, "Jane Austen");
    spec.chapters = vec![vec!["A paragraph.".into()]; chapters];
    let file = dir.join(format!("{title}.epub"));
    fs::write(&file, epub(&spec)).unwrap();
    let detail = serde_json::from_value(serde_json::json!({
        "row": row(BOOK.0, title, &["Jane Austen"], None),
        "identifiers": {}, "genres": [], "tags": [], "reads": [], "annotations": [],
        "files": [{
            "format": "epub", "path": file, "content_hash": title, "size": 4, "original_name": null,
        }],
        "extra": {},
    }));
    Version {
        detail: detail.unwrap(),
        epub: file,
        chapters,
    }
}

fn keep(app: &Offline, version: &Version, for_reader: bool) -> ApiResult<()> {
    let seen = app.changes_of(&library(), BOOK);
    app.remember_detail(&library(), (&version.detail, seen));
    let seen = app.changes_of(&library(), BOOK);
    app.keep_book(
        &library(),
        (&version.detail, seen),
        &version.epub,
        for_reader,
    )
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap().flatten() {
        let (from, to) = (entry.path(), to.join(entry.file_name()));
        if from.is_dir() {
            copy_tree(&from, &to);
        } else {
            fs::copy(from, to).unwrap();
        }
    }
}

fn disk_at_each_end(root: &Path, work: impl FnOnce()) -> Vec<tempfile::TempDir> {
    let ends = Rc::new(RefCell::new(Vec::new()));
    let look = {
        let (root, ends) = (root.to_owned(), ends.clone());
        move || {
            let end = tempfile::tempdir().unwrap();
            copy_tree(&root, end.path());
            ends.borrow_mut().push(end);
        }
    };
    before_each_call(look.clone(), work);
    look();
    ends.take()
}

fn assert_whole_or_absent(app: &Offline, versions: &[&Version], case: &str) {
    let is_kept = app.books(&library()) == [BOOK];
    assert_eq!(app.kept_storage().books, u32::from(is_kept), "{case}");
    match app.open_copy(&library(), BOOK) {
        Ok(reader) => {
            let of = versions.iter().find(|v| v.detail.row.title == reader.title);
            assert_eq!(reader.chapters.len(), of.unwrap().chapters, "{case}");
            let file = app.book_file(&library(), BOOK).unwrap();
            assert_eq!(
                fs::read(file).unwrap(),
                fs::read(&of.unwrap().epub).unwrap()
            );
        }
        Err(error) => assert!(!is_kept, "{case}: {error:?}"),
    }
}

#[test]
fn a_copy_is_whole_or_absent_after_an_end_at_each_step_of_a_keep() {
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Before {
        NoCopy,
        OlderKept,
        OlderOfTheReader,
    }
    let books = tempfile::tempdir().unwrap();
    let old = version(books.path(), "Old", 1);
    let new = version(books.path(), "New", 3);
    for before in [Before::NoCopy, Before::OlderKept, Before::OlderOfTheReader] {
        for for_reader in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let app = offline(dir.path());
            opened(&app, None);
            if before != Before::NoCopy {
                keep(&app, &old, before == Before::OlderOfTheReader).unwrap();
            }
            let ends = disk_at_each_end(dir.path(), || keep(&app, &new, for_reader).unwrap());
            assert!(ends.len() > 3);
            for (at, end) in ends.iter().enumerate() {
                let case = format!("{before:?}, for the reader: {for_reader}, end {at}");
                let app = offline(end.path());
                let is_kept = app.books(&library()) == [BOOK];
                let was_kept = before == Before::OlderKept;
                assert!(is_kept || !was_kept, "{case}");
                assert!(!is_kept || was_kept || !for_reader, "{case}");
                assert_whole_or_absent(&app, &[&old, &new], &case);
                keep(&app, &new, false).unwrap();
                assert_eq!(app.books(&library()), [BOOK], "{case}");
                assert_whole_or_absent(&app, &[&new], &case);
            }
        }
    }
}

#[test]
fn a_keep_whose_details_do_not_reach_the_disk_leaves_no_part_of_a_copy() {
    let books = tempfile::tempdir().unwrap();
    let old = version(books.path(), "Old", 1);
    let new = version(books.path(), "New", 3);
    for was_kept in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let app = offline(dir.path());
        if was_kept {
            keep(&app, &old, false).unwrap();
        }
        let folder = app.book_dir(&library(), BOOK).unwrap();
        let details = hold(&folder.join("detail.json"), u32::MAX);
        keep(&app, &new, false).unwrap_err();
        for app in [&app, &offline(dir.path())] {
            assert_eq!(!app.books(&library()).is_empty(), was_kept);
            assert_whole_or_absent(app, &[&old, &new], "the details are held");
        }
        assert!(was_kept || tree_size(&folder) == 0);
        drop(details);
        app.write_unwritten();
        assert_whole_or_absent(&app, &[&old, &new], "the details went to the disk");
        keep(&app, &new, false).unwrap();
        assert_whole_or_absent(&app, &[&new], "kept again");
    }
}

#[test]
fn an_epub_that_an_older_app_left_without_details_is_no_kept_book_until_the_next_keep() {
    let books = tempfile::tempdir().unwrap();
    let book = version(books.path(), "New", 3);
    let dir = tempfile::tempdir().unwrap();
    let app = offline(dir.path());
    let folder = app.book_dir(&library(), BOOK).unwrap();
    fs::create_dir_all(&folder).unwrap();
    fs::copy(&book.epub, folder.join("book.epub")).unwrap();
    assert_eq!(app.books(&library()), []);
    assert_whole_or_absent(&app, &[&book], "without details");
    keep(&app, &book, false).unwrap();
    assert_eq!(app.books(&library()), [BOOK]);
    assert_whole_or_absent(&app, &[&book], "with details");
}

#[test]
fn a_removal_takes_the_copy_out_of_the_kept_books_before_it_removes_the_folder() {
    let books = tempfile::tempdir().unwrap();
    let book = version(books.path(), "New", 3);
    for for_reader in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let app = offline(dir.path());
        opened(&app, None);
        keep(&app, &book, for_reader).unwrap();
        let ends = disk_at_each_end(dir.path(), || {
            if for_reader {
                app.reader_closed(&library(), BOOK);
            } else {
                app.forget_book(&library(), BOOK).unwrap();
            }
        });
        let [.., folder_goes, gone] = &ends[..] else {
            panic!("no removal");
        };
        for end in [folder_goes, gone] {
            assert_eq!(offline(end.path()).copies_of(&library()), []);
        }
        assert!(!app.book_dir(&library(), BOOK).unwrap().exists());
    }
}
