use super::*;

fn listed(key: &str, title: &str, author: Option<&str>, store: bool) -> Listed {
    Listed {
        book: DeviceImportBook {
            key: key.to_owned(),
            title: title.to_owned(),
            author: author.map(str::to_owned),
            size: None,
            percent_read: None,
            cannot: None,
        },
        facts: DeviceBookFacts {
            key: key.to_owned(),
            title: title.to_owned(),
            author: None,
            calibre: None,
        },
        store_path: store.then(|| key.to_owned()),
    }
}

#[test]
fn a_format_that_the_app_does_not_read_is_named_by_its_extension() {
    for key in [
        "Books/Dune.epub",
        "a.kepub.epub",
        "a.kepub",
        "card:x/a.PDF",
        "a.azw3",
        "a.cbz",
    ] {
        assert_eq!(unread_format(key), None, "{key}");
    }
    let format = |name: &str| Some(CannotImport::Format(name.to_owned()));
    assert_eq!(unread_format("documents/My notes.txt"), format("TXT"));
    assert_eq!(unread_format("documents/Emma.kfx"), format("KFX"));
}

/// A device names the size of a file, and the import of an MTP device holds the whole book in
/// memory: a book over the limit is never read.
#[test]
fn a_book_over_the_limit_of_the_size_does_not_come_in() {
    assert_eq!(unread_size(None), Some(CannotImport::Gone));
    assert_eq!(unread_size(Some(MAX_BOOK_SIZE)), None);
    let larger = unread_size(Some(MAX_BOOK_SIZE + 1));
    assert_eq!(larger, Some(CannotImport::Damaged));
}

#[test]
fn the_copy_of_a_store_book_has_its_title_as_its_name() {
    let id = ".kobo/kepub/0b1c";
    assert_eq!(
        staged_name(&listed(id, "Emma: A Novel", Some("Jane Austen"), true)),
        "Emma_ A Novel - Jane Austen.epub"
    );
    assert_eq!(staged_name(&listed(id, "Emma", None, true)), "Emma.epub");
    assert_eq!(
        staged_name(&listed("card:Books/Emma.kepub.epub", "Emma", None, false)),
        "Emma.kepub.epub"
    );
}

/// The title of a store book comes from the e-reader: it names no other folder.
#[test]
fn the_name_of_a_copy_stays_in_its_folder() {
    let name = staged_name(&listed(
        ".kobo/kepub/x",
        "../../etc/passwd",
        Some("/"),
        true,
    ));
    assert!(
        !name.contains(['/', '\\']) && !name.starts_with('.'),
        "{name}"
    );
}

#[test]
fn the_share_of_the_work_is_at_most_100() {
    assert_eq!(percent(0, 0), 0);
    assert_eq!(percent(1, 3), 33);
    assert_eq!(percent(5, 3), 100);
}
