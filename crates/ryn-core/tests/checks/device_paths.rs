//! The device path of a book: two library books with the same title and first author
//! get two files on the e-reader. A send never writes over the file of another book: of
//! another library, of a title in another letter case (the FAT volume of an e-reader finds
//! a name in any letter case), or a file that no library knows.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId};
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::write_kindle;
use ryn_fixtures::kobo::write_device;
use support::Env;

/// The device path that the log records for `book`.
fn recorded_path(env: &Env, lib: &LibraryId, book: BookId) -> Option<String> {
    env.core
        .book_device_paths(lib, book)
        .unwrap()
        .into_iter()
        .map(|(_, path, _)| path)
        .next()
}

#[test]
fn a_second_book_of_the_same_title_and_author_keeps_the_first_on_the_kobo() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    // Two translations of one work: the same title and the same first author, another text.
    let mut fagles = BookSpec::new("The Odyssey", "Homer");
    fagles.chapters = vec![vec![
        "Sing to me of the man, Muse, the man of twists and turns.".into(),
    ]];
    let mut wilson = BookSpec::new("The Odyssey", "Homer");
    wilson.chapters = vec![vec![
        "Tell me about a complicated man. Muse, tell me how he wandered.".into(),
    ]];
    let first = env.add_new_book(&lib, "odyssey-fagles.epub", &fagles);
    let second = env.add_new_book(&lib, "odyssey-wilson.epub", &wilson);
    assert_ne!(first, second, "two books in the library");
    write_device(&env.kobo(), &[]);

    let report = env.core.send_to_device(&lib, &[first]).unwrap();
    assert_eq!(report.copied, [first], "{report:?}");
    let first_path = recorded_path(&env, &lib, first).expect("the send records a device path");
    let first_file = env.kobo().join(&first_path);
    let first_bytes = std::fs::read(&first_file).unwrap();

    env.core.send_to_device(&lib, &[second]).unwrap();

    assert_eq!(
        std::fs::read(&first_file).unwrap(),
        first_bytes,
        "sending a second book with the same title and first author wrote over the \
         file of the first book on the Kobo ({first_path})"
    );
    assert_ne!(
        recorded_path(&env, &lib, second).as_deref(),
        Some(first_path.as_str()),
        "the log records two library books at one device path"
    );
}

/// Two translations of the Odyssey: the same title and first author, another text.
fn odyssey(text: &str) -> BookSpec {
    let mut spec = BookSpec::new("The Odyssey", "Homer");
    spec.chapters = vec![vec![text.into()]];
    spec
}

/// Two editions of one novel whose titles differ only in the letter case.
fn pride(title: &str, text: &str) -> BookSpec {
    let mut spec = BookSpec::new(title, "Jane Austen");
    spec.chapters = vec![vec![text.into()]];
    spec
}

const FAGLES: &str = "Sing to me of the man, Muse, the man of twists and turns.";
const WILSON: &str = "Tell me about a complicated man. Muse, tell me how he wandered.";
const PLAIN: &str = "It is a truth universally acknowledged, that a single man in possession \
                     of a good fortune, must be in want of a wife.";
const ANNOTATED: &str =
    "Introduction. Austen began the novel in 1796, under the title First Impressions.";

/// The mount of the Kindle of the tests.
fn kindle(env: &Env) -> std::path::PathBuf {
    env.paths.mount_roots[0].join("Kindle")
}

/// The form in which the FAT volume of an e-reader compares a path.
fn fat(path: &str) -> String {
    path.to_lowercase()
}

#[test]
fn a_send_from_a_second_library_keeps_the_book_of_the_first_library_on_the_kobo() {
    let env = Env::new();
    // Two libraries that send to one Kobo.
    let first_lib = env.core.create_library("Main").unwrap().id;
    let second_lib = env.core.create_library("Classics").unwrap().id;
    let first = env.add_new_book(&first_lib, "odyssey-fagles.epub", &odyssey(FAGLES));
    let second = env.add_new_book(&second_lib, "odyssey-wilson.epub", &odyssey(WILSON));
    write_device(&env.kobo(), &[]);

    let report = env.core.send_to_device(&first_lib, &[first]).unwrap();
    assert_eq!(report.copied, [first], "{report:?}");
    let first_path =
        recorded_path(&env, &first_lib, first).expect("the send records a device path");
    let first_file = env.kobo().join(&first_path);
    let first_bytes = std::fs::read(&first_file).unwrap();

    let report = env.core.send_to_device(&second_lib, &[second]).unwrap();
    assert_eq!(report.copied, [second], "{report:?}");

    assert!(
        std::fs::read(&first_file).unwrap() == first_bytes,
        "\"Send to device\" from the second library wrote its book over the book of the \
         first library on the Kobo ({first_path})"
    );
    assert_ne!(
        recorded_path(&env, &second_lib, second).as_deref(),
        Some(first_path.as_str()),
        "the two libraries record two different books at one device path"
    );
}

#[test]
fn a_title_that_differs_only_in_letter_case_gets_its_own_file_on_the_kobo() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    let first = env.add_new_book(
        &lib,
        "pride-plain.epub",
        &pride("Pride and Prejudice", PLAIN),
    );
    let second = env.add_new_book(
        &lib,
        "pride-annotated.epub",
        &pride("Pride And Prejudice", ANNOTATED),
    );
    assert_ne!(first, second, "two books in the library");
    write_device(&env.kobo(), &[]);

    let report = env.core.send_to_device(&lib, &[first]).unwrap();
    assert_eq!(report.copied, [first], "{report:?}");
    let first_path = recorded_path(&env, &lib, first).expect("the send records a device path");

    let report = env.core.send_to_device(&lib, &[second]).unwrap();
    assert_eq!(report.copied, [second], "{report:?}");
    let second_path = recorded_path(&env, &lib, second).expect("the send records a device path");

    // The Kobo's volume is FAT32, which keeps the letter case of a name but finds a file
    // in any letter case: two paths that differ only in the case name one file there.
    assert_ne!(
        fat(&second_path),
        fat(&first_path),
        "\"Send to device\" gave the second book the path {second_path:?}, which is the \
         path {first_path:?} of the first book in another letter case"
    );
}

#[test]
fn a_file_that_no_library_knows_stays_on_the_kobo() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    let book = env.add_new_book(&lib, "odyssey.epub", &odyssey(FAGLES));
    write_device(&env.kobo(), &[]);
    // A file that the user copied to the Kobo, at the default path of the book in another
    // letter case.
    let own = env.kobo().join("Books/homer - the odyssey.KEPUB.EPUB");
    std::fs::create_dir_all(own.parent().unwrap()).unwrap();
    std::fs::write(&own, b"the user's own file").unwrap();

    let report = env.core.send_to_device(&lib, &[book]).unwrap();
    assert_eq!(report.copied, [book], "{report:?}");
    assert_eq!(std::fs::read(&own).unwrap(), b"the user's own file");
    let path = recorded_path(&env, &lib, book).unwrap();
    assert_eq!(path, "Books/Homer - The Odyssey (2).kepub.epub");
    // The next send finds the book at its own path.
    let again = env.core.send_to_device(&lib, &[book]).unwrap();
    assert_eq!(again.already_on_device, [book], "{again:?}");
    assert_eq!(recorded_path(&env, &lib, book).unwrap(), path);
}

#[test]
fn a_comic_keeps_a_file_of_another_letter_case_on_the_kobo() {
    let env = Env::new();
    let lib = env.core.create_library("Comics").unwrap().id;
    let Some(comic) = ryn_test_rules::private::file("corpus/comics/the-lantern-keeper-1.cbz")
    else {
        return;
    };
    let report = env.core.add_books(&lib, &[comic]).unwrap();
    let book = report.added[0];
    write_device(&env.kobo(), &[]);
    let own = env
        .kobo()
        .join("Books/mira okafor - the lantern keeper.CBZ");
    std::fs::create_dir_all(own.parent().unwrap()).unwrap();
    std::fs::write(&own, b"another comic").unwrap();

    let report = env.core.send_to_device(&lib, &[book]).unwrap();
    assert_eq!(report.copied, [book], "{report:?}");
    assert_eq!(std::fs::read(&own).unwrap(), b"another comic");
    assert_eq!(
        recorded_path(&env, &lib, book).unwrap(),
        "Books/Mira Okafor - The Lantern Keeper (2).cbz"
    );
}

#[test]
fn a_send_from_a_second_library_keeps_the_book_of_the_first_library_on_the_kindle() {
    let env = Env::new();
    let first_lib = env.core.create_library("Main").unwrap().id;
    let second_lib = env.core.create_library("Classics").unwrap().id;
    let first = env.add_new_book(&first_lib, "odyssey-fagles.epub", &odyssey(FAGLES));
    let second = env.add_new_book(&second_lib, "odyssey-wilson.epub", &odyssey(WILSON));
    write_kindle(&kindle(&env), &[]);

    let report = env.core.send_to_device(&first_lib, &[first]).unwrap();
    assert_eq!(report.copied, [first], "{report:?}");
    let first_path = recorded_path(&env, &first_lib, first).unwrap();
    let first_bytes = std::fs::read(kindle(&env).join(&first_path)).unwrap();
    // The file of the first book is gone from the device, but the first library still
    // records its path: the book of the second library does not take it.
    std::fs::remove_file(kindle(&env).join(&first_path)).unwrap();

    let report = env.core.send_to_device(&second_lib, &[second]).unwrap();
    assert_eq!(report.copied, [second], "{report:?}");
    let second_path = recorded_path(&env, &second_lib, second).unwrap();
    assert_ne!(fat(&second_path), fat(&first_path));
    assert!(!kindle(&env).join(&first_path).exists());
    std::fs::write(kindle(&env).join(&first_path), &first_bytes).unwrap();
    let report = env.core.send_to_device(&first_lib, &[first]).unwrap();
    assert_eq!(report.already_on_device, [first], "{report:?}");
}

#[test]
fn two_titles_that_differ_only_in_letter_case_in_one_send_get_two_files_on_the_kindle() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    let first = env.add_new_book(
        &lib,
        "pride-plain.epub",
        &pride("Pride and Prejudice", PLAIN),
    );
    let second = env.add_new_book(
        &lib,
        "pride-annotated.epub",
        &pride("Pride And Prejudice", ANNOTATED),
    );
    write_kindle(&kindle(&env), &[]);

    let report = env.core.send_to_device(&lib, &[first, second]).unwrap();
    assert_eq!(report.copied, [first, second], "{report:?}");
    let first_path = recorded_path(&env, &lib, first).unwrap();
    let second_path = recorded_path(&env, &lib, second).unwrap();
    assert_ne!(
        fat(&second_path),
        fat(&first_path),
        "one send gave two books the paths {first_path:?} and {second_path:?}, one file \
         on the FAT volume of the Kindle"
    );
}

/// The copy of the device on the server of another computer keeps the names that the
/// device stores, on a file system that compares names byte for byte (ext4 on Linux). The
/// FAT volume of the Kobo finds `Books/` and `books/` as one folder, and the send finds a
/// file as the FAT volume does, so it sees in the same way that the path is taken.
#[test]
#[cfg_attr(windows, ignore = "NTFS finds a name in any letter case by design")]
fn a_file_that_no_library_knows_in_a_folder_of_another_letter_case_stays_on_the_kobo() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    let book = env.add_new_book(&lib, "odyssey.epub", &odyssey(FAGLES));
    write_device(&env.kobo(), &[]);
    // A book that the user copied to the Kobo, in a folder `books` that the user made, at
    // the default path of the library book: the FAT volume of the Kobo finds it at
    // `Books/Homer - The Odyssey.kepub.epub`.
    let own = env.kobo().join("books/Homer - The Odyssey.kepub.epub");
    std::fs::create_dir_all(own.parent().unwrap()).unwrap();
    std::fs::write(&own, b"the user's own file").unwrap();
    if env.kobo().join("Books").exists() {
        // A file system that finds a name in any letter case (APFS on a Mac): the folder
        // is found byte for byte too. The copy of a device on a Linux server is on a file
        // system that keeps the two names apart.
        ryn_test_rules::skip("the file system of the test finds a name in any letter case");
        return;
    }

    let report = env.core.send_to_device(&lib, &[book]).unwrap();
    assert!(report.skipped.is_empty(), "{report:?}");

    assert_eq!(
        std::fs::read(&own).unwrap(),
        b"the user's own file",
        "\"Send to device\" wrote the library book over the user's own file \
         `books/Homer - The Odyssey.kepub.epub`"
    );
    let path = recorded_path(&env, &lib, book).expect("the send records a device path");
    assert_eq!(path, "Books/Homer - The Odyssey (2).kepub.epub");
    // The new file goes into the folder that the FAT volume finds: no second folder.
    assert!(
        env.kobo()
            .join("books/Homer - The Odyssey (2).kepub.epub")
            .is_file()
    );
    assert!(!env.kobo().join("Books").exists());
    // The next send finds the book at its own path.
    let again = env.core.send_to_device(&lib, &[book]).unwrap();
    assert_eq!(again.already_on_device, [book], "{again:?}");
    assert_eq!(recorded_path(&env, &lib, book).unwrap(), path);
}

/// A folder of the Kobo that does not read is a fault of the e-reader, never a folder
/// without files (`docs/storage.md`, "Faults of the computer"): the check whether the
/// default path of the book is free cannot see the file that the user copied there, so the
/// send stops and writes over no file. The fault comes from
/// `ryn_device::files::test_faults`: root reads a folder without permission.
#[test]
#[cfg_attr(windows, ignore = "NTFS finds a name in any letter case by design")]
fn a_send_stops_when_the_folder_of_the_path_does_not_read() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    let book = env.add_new_book(&lib, "odyssey.epub", &odyssey(FAGLES));
    write_device(&env.kobo(), &[]);
    let own = env.kobo().join("books/Homer - The Odyssey.kepub.epub");
    std::fs::create_dir_all(own.parent().unwrap()).unwrap();
    std::fs::write(&own, b"the user's own file").unwrap();
    if env.kobo().join("Books").exists() {
        ryn_test_rules::skip("the file system of the test finds a name in any letter case");
        return;
    }
    let sent = {
        let _fault = ryn_device::files::test_faults::fail_reads_of(&env.kobo().join("books"));
        env.core.send_to_device(&lib, &[book])
    };
    assert_eq!(
        std::fs::read(&own).unwrap(),
        b"the user's own file",
        "the send wrote over a file that it could not see: {sent:?}"
    );
    let error = sent.unwrap_err();
    use ryn_api::fault::Fault;
    assert!(
        [Fault::DiskError, Fault::DeviceGone]
            .iter()
            .any(|fault| fault.message() == error.message),
        "{error:?}"
    );
    assert_eq!(recorded_path(&env, &lib, book), None);
}

/// The records of the device paths of `lib` are lost while the files stay on the e-reader:
/// a send that a fault stopped before its append, or a power loss that took the append. The
/// test forgets the device, which removes the records and keeps the files.
fn lose_the_records(env: &Env, lib: &LibraryId, book: BookId) -> String {
    let (key, path, _) = env.core.book_device_paths(lib, book).unwrap().remove(0);
    env.core.forget_device(&key).unwrap();
    assert_eq!(recorded_path(env, lib, book), None);
    path
}

/// A file at the default path that no library records, with the bytes that the send writes,
/// is the file of the book that an earlier send wrote: the next send writes nothing there
/// and records the path (`docs/devices/kobo.md`, "KEPUB conversion"). A second file of the book
/// would stay on the e-reader for ever.
#[test]
fn a_file_of_the_same_bytes_without_its_record_is_the_file_of_the_book_on_the_kobo() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    let book = env.add_new_book(&lib, "odyssey.epub", &odyssey(FAGLES));
    write_device(&env.kobo(), &[]);
    let first = env.core.send_to_device(&lib, &[book]).unwrap();
    assert_eq!(first.copied, [book], "{first:?}");
    let path = lose_the_records(&env, &lib, book);

    let again = env.core.send_to_device(&lib, &[book]).unwrap();
    assert_eq!(again.already_on_device, [book], "{again:?}");
    assert_eq!(
        recorded_path(&env, &lib, book).as_deref(),
        Some(path.as_str())
    );
    let names: Vec<String> = std::fs::read_dir(env.kobo().join("Books"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names.len(), 1, "a second file of the book: {names:?}");
}

#[test]
fn a_file_of_the_same_bytes_without_its_record_is_the_file_of_the_book_on_the_kindle() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    let book = env.add_new_book(&lib, "odyssey.epub", &odyssey(FAGLES));
    write_kindle(&kindle(&env), &[]);
    let first = env.core.send_to_device(&lib, &[book]).unwrap();
    assert_eq!(first.copied, [book], "{first:?}");
    let path = lose_the_records(&env, &lib, book);

    let again = env.core.send_to_device(&lib, &[book]).unwrap();
    assert_eq!(again.already_on_device, [book], "{again:?}");
    assert_eq!(
        recorded_path(&env, &lib, book).as_deref(),
        Some(path.as_str())
    );
    let books: Vec<String> = std::fs::read_dir(kindle(&env).join("documents"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".mobi"))
        .collect();
    assert_eq!(books.len(), 1, "a second file of the book: {books:?}");
}
