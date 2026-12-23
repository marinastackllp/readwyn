//! Two Greek titles that differ only in capitals get two files on the e-reader, also if they
//! end in a sigma: `ς` and `σ` have one capital, `Σ`, and Windows compares the names on the
//! FAT volume of an e-reader by their capitals. If a send took the path of the other title as
//! free, it wrote over its file there.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId};
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::write_kindle;
use ryn_fixtures::kobo::write_device;
use support::Env;

/// The device path that the library records for `book`.
fn recorded_path(env: &Env, lib: &LibraryId, book: BookId) -> String {
    let mut paths = env.core.book_device_paths(lib, book).unwrap().into_iter();
    paths.next().expect("the send records a device path").1
}

/// A book of one author with the title `title` and the text `text`.
fn light(title: &str, text: &str) -> BookSpec {
    let mut spec = BookSpec::new(title, "Eleni");
    spec.chapters = vec![vec![text.into()]];
    spec
}

/// A library with the books `ΦΩΣ` and `Φως`.
fn two_titles(env: &Env) -> (LibraryId, [BookId; 2]) {
    let lib = env.core.create_library("Main").unwrap().id;
    let first = env.add_new_book(&lib, "capitals.epub", &light("ΦΩΣ", "The first light."));
    let second = env.add_new_book(&lib, "small.epub", &light("Φως", "Another light."));
    assert_ne!(first, second, "two books in the library");
    (lib, [first, second])
}

#[test]
fn two_titles_that_end_in_a_sigma_in_one_send_get_two_files_on_the_kobo() {
    let env = Env::new();
    let (lib, books) = two_titles(&env);
    write_device(&env.kobo(), &[]);

    let report = env.core.send_to_device(&lib, &books).unwrap();
    assert_eq!(report.copied, books, "{report:?}");
    let paths = books.map(|book| recorded_path(&env, &lib, book));
    assert_eq!(
        paths,
        [
            "Books/Eleni - ΦΩΣ.kepub.epub",
            "Books/Eleni - Φως (2).kepub.epub"
        ]
    );
    let [first, second] = paths.map(|path| std::fs::read(env.kobo().join(path)).unwrap());
    assert!(first != second, "each file has the bytes of its own book");
}

#[test]
fn a_second_send_of_a_title_that_ends_in_a_sigma_keeps_the_first_file_on_the_kindle() {
    let env = Env::new();
    let (lib, [first, second]) = two_titles(&env);
    let kindle = env.paths.mount_roots[0].join("Kindle");
    write_kindle(&kindle, &[]);

    let report = env.core.send_to_device(&lib, &[first]).unwrap();
    assert_eq!(report.copied, [first], "{report:?}");
    let first_file = kindle.join(recorded_path(&env, &lib, first));
    let first_bytes = std::fs::read(&first_file).unwrap();
    let report = env.core.send_to_device(&lib, &[second]).unwrap();
    assert_eq!(report.copied, [second], "{report:?}");
    let path = recorded_path(&env, &lib, second);
    assert_eq!(path, "documents/Φως - Eleni (2).mobi");
    assert!(std::fs::read(&first_file).unwrap() == first_bytes);
}

#[test]
fn a_file_of_the_user_that_ends_in_a_capital_sigma_stays_on_the_kobo() {
    let env = Env::new();
    let (lib, [_, book]) = two_titles(&env);
    write_device(&env.kobo(), &[]);
    // A file that the user copied to the Kobo.
    let own = env.kobo().join("Books/Eleni - ΦΩΣ.kepub.epub");
    std::fs::create_dir_all(own.parent().unwrap()).unwrap();
    std::fs::write(&own, b"the user's own file").unwrap();

    let report = env.core.send_to_device(&lib, &[book]).unwrap();
    assert_eq!(report.copied, [book], "{report:?}");
    let path = recorded_path(&env, &lib, book);
    assert_eq!(path, "Books/Eleni - Φως (2).kepub.epub");
    assert_eq!(std::fs::read(&own).unwrap(), b"the user's own file");
}
