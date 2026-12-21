//! The words of the Sync screen and of the review (`docs/ui/accessibility.md`, "The robots").

use super::*;
use ryn_api::{BookId, HighlightColor, HighlightVersion, SyncField};

fn row(id: u32, book: u64, item: SyncItem) -> SyncRow {
    SyncRow {
        id,
        book: BookId(book),
        book_title: format!("Book {book}"),
        item,
        target_newer: false,
        target_modified: None,
        moves_back: false,
        device_ahead: false,
    }
}

fn progress() -> SyncItem {
    SyncItem::Field {
        field: SyncField::Progress,
        from: None,
        to: "1%".into(),
    }
}

fn highlight() -> SyncItem {
    SyncItem::AddHighlight {
        text: "The text".into(),
        version: HighlightVersion {
            note: None,
            color: HighlightColor::Yellow,
        },
    }
}

fn word(word: &str) -> SyncItem {
    SyncItem::AddWord { word: word.into() }
}

/// The tab of a review says the kinds of all its changes as one list, not only "Device →
/// Readwyn, 245 changes": the most frequent kind first, and kinds of the same count in the
/// order of their first change. A word that merging keeps is no change.
#[test]
fn a_review_says_the_kinds_of_all_its_changes_the_most_frequent_first() {
    let rows = [
        row(1, 1, progress()),
        row(2, 1, highlight()),
        row(3, 2, word("ineffable")),
        row(4, 2, word("petrichor")),
        row(5, 3, word("sonder")),
        row(6, 3, highlight()),
        row(7, 3, progress()),
        row(
            8,
            3,
            SyncItem::TargetOnlyWord {
                word: "only here".into(),
            },
        ),
    ];
    assert_eq!(
        review_kinds_spoken(&rows, true),
        "3 words, 2 changes of the progress, 2 highlights"
    );
    // Without merging, the word that only the target has is deleted: a change.
    assert_eq!(
        review_kinds_spoken(&rows, false),
        "4 words, 2 changes of the progress, 2 highlights"
    );
    assert_eq!(review_kinds_spoken(&[], true), "");
}

/// A change says its field, then its kind in words, not the verb of the sheet before its
/// field ("Add Progress: 1%").
#[test]
fn a_change_says_its_field_then_its_kind_in_words() {
    let content = row_content(
        &row(1, 1, progress()),
        true,
        SyncDirection::FromDevice,
        "Kindle",
    );
    let said = review_change_spoken(ChangeKind::Add, "Progress", &content, None);
    assert_eq!(said, "Progress, new: 1%");
    assert!(!said.contains("Add"), "{said}");
    let word = RowContent::Word {
        word: "sonder".into(),
        struck: true,
    };
    assert_eq!(
        review_change_spoken(ChangeKind::Delete, "Word", &word, None),
        "Word, to delete: sonder"
    );
    let kept = RowContent::Kept("“sonder” stays in Readwyn; merging deletes nothing.".into());
    assert_eq!(
        review_change_spoken(ChangeKind::Keep, "Word", &kept, None),
        "Word, kept: “sonder” stays in Readwyn; merging deletes nothing."
    );
}

/// "Keep finished books" says what On and Off do, in the words of the library and of the
/// device, not only what it leaves out.
#[test]
fn keep_finished_books_says_what_on_and_off_do() {
    let said = keep_finished_spoken("Kobo");
    assert!(said.starts_with("On "), "{said}");
    assert!(said.contains("Off "), "{said}");
    assert!(said.contains("Kobo"), "{said}");
    assert!(said.contains("library"), "{said}");
    assert!(!said.contains('→'), "{said}");
}

/// Each book that only the device has says its title, its author, and its facts with
/// commas, not with the middle dot of the screen.
#[test]
fn a_book_only_on_the_device_says_its_title_author_and_facts() {
    let mut book = DeviceBookInfo {
        title: "Silas Marner".into(),
        author: Some("George Eliot".into()),
        path: "Silas Marner.epub".into(),
        on_card: false,
        percent_read: None,
        in_device_database: true,
        size: Some(2_000_000),
    };
    assert_eq!(
        device_book_spoken(&book),
        "Silas Marner, by George Eliot. EPUB, 2.0 MB, not opened"
    );
    assert_eq!(device_book_facts(&book), "EPUB · 2.0 MB · not opened");
    book.author = None;
    assert_eq!(
        device_book_spoken(&book),
        "Silas Marner. EPUB, 2.0 MB, not opened"
    );
}
