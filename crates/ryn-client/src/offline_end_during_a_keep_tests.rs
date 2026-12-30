use std::cell::RefCell;
use std::rc::Rc;

use ryn_api::fs_retry::test_holds::{before_each_call, hold};
use ryn_fixtures::books::{BookSpec, epub};

use super::tests::{library, offline, opened, row, word};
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
                assert!(epubs_in(&folder).eq(named), "{case}");
                let is_kept = app.books(&library()) == [BOOK];
                let was_kept = before == Before::OlderKept;
                assert!(is_kept || !was_kept, "{case}");
                assert!(!is_kept || was_kept || !for_reader, "{case}");
                assert_whole_or_absent(&app, &[&old, &new], &case);
                keep(&app, &new, false).unwrap();
                assert_eq!(app.books(&library()), [BOOK], "{case}");
                assert_whole_or_absent(&app, &[&new], &case);
                assert_eq!(epubs_in(&folder).count(), 1, "{case}");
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
    assert_eq!(epubs_in(&folder).count(), 0);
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
    assert_eq!(epubs_in(&folder).count(), 1);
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
            assert_eq!(
                epubs_in(&app.book_dir(&library(), BOOK).unwrap()).count(),
                1
            );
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

#[test]
fn a_kept_book_whose_details_do_not_read_stays_after_its_reader_closes() {
    let books = tempfile::tempdir().unwrap();
    let old = version(books.path(), "Old", 1);
    let new = version(books.path(), "New", 3);
    let here = |offset| ReadingPosition {
        chapter: "one".into(),
        offset,
    };
    for shown in [&old, &new] {
        for refuses in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let app = offline(dir.path());
            keep(&app, &old, false).unwrap();
            app.push(&word("melange")).unwrap();
            let folder = app.book_dir(&library(), BOOK).unwrap();
            let details = folder.join("detail.json");
            let whole = fs::read(&details).unwrap();
            if refuses {
                fs::remove_file(&details).unwrap();
                fs::create_dir(&details).unwrap();
            } else {
                fs::write(&details, b"no details").unwrap();
                app.remember_position(&library(), BOOK, &here(5));
            }

            app.sweep_all();
            opened(&app, None);
            let kept = keep(&app, shown, true);
            app.reader_closed(&library(), BOOK);

            assert_eq!(kept.is_err(), refuses);
            assert_eq!(app.books(&library()), [BOOK]);
            assert_eq!(app.queued().len(), 1);
            if refuses {
                fs::remove_dir(&details).unwrap();
                fs::write(&details, whole).unwrap();
                assert_opens(&app, &[&old]);
            } else {
                assert_eq!(app.place(&library(), BOOK), Some(here(5)));
                assert_opens(&app, &[shown]);
            }
        }
    }
}

#[test]
fn a_start_and_an_open_without_a_copy_do_not_wait_for_another_process() {
    let books = tempfile::tempdir().unwrap();
    let book = version(books.path(), "New", 3);
    let dir = tempfile::tempdir().unwrap();
    let app = offline(dir.path());
    let folder = app.book_dir(&library(), BOOK).unwrap();
    fs::create_dir_all(&folder).unwrap();
    fs::copy(&book.epub, epub_file(&folder, &book.detail.files)).unwrap();
    let held = ryn_api::fs_temp::hold_lock(&app.copies_lock()).unwrap();
    app.sweep_all();
    assert_eq!(epubs_in(&folder).count(), 1);
    app.open_copy(&library(), BOOK).unwrap_err();
    drop(held);
    app.sweep_all();
    assert_eq!(epubs_in(&folder).count(), 0);
}

#[cfg(unix)]
#[test]
fn a_copy_that_is_replaced_during_the_read_of_its_details_stays_in_the_list() {
    use std::io::Write as _;
    use std::os::unix::ffi::OsStrExt as _;
    let books = tempfile::tempdir().unwrap();
    let old = version(books.path(), "Old", 1);
    let new = version(books.path(), "New", 3);
    let dir = tempfile::tempdir().unwrap();
    let app = offline(dir.path());
    keep(&app, &new, false).unwrap();
    let folder = app.book_dir(&library(), BOOK).unwrap();
    let (details, newer) = (folder.join("detail.json"), folder.join("newer.json"));
    fs::rename(&details, &newer).unwrap();
    let path = std::ffi::CString::new(details.as_os_str().as_bytes()).unwrap();
    // SAFETY: the path ends with a zero byte.
    assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o600) }, 0);
    std::thread::scope(|scope| {
        let list = scope.spawn(|| app.books(&library()));
        // The read of a pipe ends only when its writer goes.
        let mut read = fs::OpenOptions::new().write(true).open(&details).unwrap();
        read.write_all(&to_json(&old.detail).unwrap()).unwrap();
        fs::rename(&newer, &details).unwrap();
        drop(read);
        assert_eq!(list.join().unwrap(), [BOOK]);
    });
}
