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

fn epubs(folder: &Path) -> Vec<PathBuf> {
    let files = fs::read_dir(folder).into_iter().flatten().flatten();
    let is_epub = |path: &PathBuf| path.extension().is_some_and(|kind| kind == "epub");
    files.map(|file| file.path()).filter(is_epub).collect()
}

fn assert_opens(app: &Offline, versions: &[&Version]) {
    let reader = app.open_copy(&library(), BOOK).unwrap();
    let of = versions.iter().find(|v| v.detail.row.title == reader.title);
    assert_eq!(reader.chapters.len(), of.unwrap().chapters);
}

fn assert_whole_or_absent(app: &Offline, versions: &[&Version], case: &str) {
    let is_kept = app.books(&library()) == [BOOK];
    assert_eq!(app.kept_storage().books, u32::from(is_kept), "{case}");
    if is_kept || app.book_file(&library(), BOOK).is_some() {
        assert_opens(app, versions);
    } else {
        app.open_copy(&library(), BOOK).unwrap_err();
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
                app.sweep_all();
                let folder = app.book_dir(&library(), BOOK).unwrap();
                let named = app.book_file(&library(), BOOK);
                assert_eq!(epubs(&folder), Vec::from_iter(named), "{case}");
                let is_kept = app.books(&library()) == [BOOK];
                let was_kept = before == Before::OlderKept;
                assert!(is_kept || !was_kept, "{case}");
                assert!(!is_kept || was_kept || !for_reader, "{case}");
                assert_whole_or_absent(&app, &[&old, &new], &case);
                keep(&app, &new, false).unwrap();
                assert_eq!(app.books(&library()), [BOOK], "{case}");
                assert_whole_or_absent(&app, &[&new], &case);
                assert_eq!(epubs(&folder).len(), 1, "{case}");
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
        // The next keep fails before its EPUB is in the folder.
        let epub = hold(&epub_file(&folder, &new.detail.files), u32::MAX);
        keep(&app, &new, false).unwrap_err();
        drop((details, epub));
        app.write_unwritten();
        assert_whole_or_absent(&app, &[&old, &new], "the details went to the disk");
        keep(&app, &new, false).unwrap();
        assert_whole_or_absent(&app, &[&new], "kept again");
    }
}

#[test]
fn an_epub_without_details_is_no_kept_book_and_goes_at_the_next_start() {
    let books = tempfile::tempdir().unwrap();
    let book = version(books.path(), "New", 3);
    let dir = tempfile::tempdir().unwrap();
    let app = offline(dir.path());
    let folder = app.book_dir(&library(), BOOK).unwrap();
    fs::create_dir_all(&folder).unwrap();
    fs::copy(&book.epub, epub_file(&folder, &book.detail.files)).unwrap();
    assert_eq!(app.books(&library()), []);
    assert_whole_or_absent(&app, &[&book], "without details");
    offline(dir.path()).sweep_all();
    assert_eq!(epubs(&folder), [PathBuf::new(); 0]);
}

#[test]
fn a_start_removes_no_epub_beside_details_that_it_cannot_read() {
    let books = tempfile::tempdir().unwrap();
    let book = version(books.path(), "New", 3);
    let dir = tempfile::tempdir().unwrap();
    let app = offline(dir.path());
    keep(&app, &book, false).unwrap();
    let folder = app.book_dir(&library(), BOOK).unwrap();
    fs::write(folder.join("detail.json"), b"no details").unwrap();
    app.sweep_all();
    assert_eq!(epubs(&folder).len(), 1);
}

/// The app and `readwyn-cli` each have an `Offline`, so only the lock file is common to them.
#[test]
fn two_processes_that_keep_one_book_leave_a_whole_copy() {
    let books = tempfile::tempdir().unwrap();
    let old = version(books.path(), "Old", 1);
    let new = version(books.path(), "New", 3);
    for second in [&new, &old] {
        for _ in 0..40 {
            let dir = tempfile::tempdir().unwrap();
            let start = std::sync::Barrier::new(3);
            std::thread::scope(|scope| {
                for version in [&new, second] {
                    let app = offline(dir.path());
                    let start = &start;
                    scope.spawn(move || {
                        start.wait();
                        keep(&app, version, false).unwrap();
                    });
                }
                let app = offline(dir.path());
                start.wait();
                app.sweep_all();
            });
            let app = offline(dir.path());
            assert_eq!(app.books(&library()), [BOOK]);
            assert_whole_or_absent(&app, &[&old, &new], "two keeps");
            assert_eq!(epubs(&app.book_dir(&library(), BOOK).unwrap()).len(), 1);
        }
    }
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

#[test]
fn a_book_opens_while_another_process_replaces_its_copy() {
    let books = tempfile::tempdir().unwrap();
    let old = version(books.path(), "Old", 1);
    let new = version(books.path(), "New", 3);
    let dir = tempfile::tempdir().unwrap();
    let [app, other] = [(); 2].map(|()| offline(dir.path()));
    keep(&app, &old, false).unwrap();
    std::thread::scope(|scope| {
        let keeps = scope.spawn(|| {
            for version in [&new, &old].into_iter().cycle().take(40) {
                keep(&other, version, false).unwrap();
            }
        });
        while !keeps.is_finished() {
            assert_eq!(app.books(&library()), [BOOK]);
            assert_opens(&app, &[&old, &new]);
        }
    });
}
