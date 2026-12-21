//! The layout of `notes.txt` (the module doc of `android_tolino_notes.rs`): the entries,
//! the separator, the title and the author, the lines of the note text and the marked text,
//! the bookmarks, and the saved changes. The words of each language are in
//! `android_tolino_notes_languages_tests.rs`.

use super::*;

const SEPARATOR: &str = "-----------------------------------";

/// The local time of the device in the time zone of this computer.
fn local(year: i16, month: i8, day: i8, hour: i8, minute: i8) -> Timestamp {
    let zoned = jiff::civil::date(year, month, day)
        .at(hour, minute, 0, 0)
        .to_zoned(jiff::tz::TimeZone::system())
        .unwrap();
    Timestamp(zoned.timestamp().as_millisecond())
}

/// One write of the device: the lines of the entry, an empty line, the separator, and the
/// extra line end.
fn write(lines: &[&str]) -> String {
    format!("{}\n\n{SEPARATOR}\n\n", lines.join("\n"))
}

fn only(file: &str) -> NoteEntry {
    let notes = parse(file);
    assert_eq!(notes.unknown, 0, "{notes:?}");
    let [entry] = notes.entries.as_slice() else {
        panic!("one entry: {notes:?}");
    };
    entry.clone()
}

#[test]
fn reads_the_example_entries_of_the_specification() {
    let file = [
        write(&[
            "Title (Author)",
            "Highlight\u{a0}on page\u{a0}12-13: ",
            "\"Marked text\"",
            "Added on\u{a0}03/05/2014 | 22:43",
        ]),
        write(&[
            "Title (Author)",
            "Note\u{a0}on page\u{a0}12: Text of the note",
            "\"Other text\"",
            "Added on\u{a0}03/05/2014 | 22:43",
        ]),
        write(&[
            "Title (Author)",
            "Bookmark\u{a0}on page\u{a0}7: \"Text of the page\"",
            "Added on\u{a0}03/05/2014 | 22:43",
        ]),
    ]
    .concat();
    let notes = parse(&file);
    assert_eq!(notes.unknown, 0);
    let [highlight, note, bookmark] = notes.entries.as_slice() else {
        panic!("three entries: {notes:?}");
    };
    assert_eq!(highlight.title, "Title");
    assert_eq!(highlight.author.as_deref(), Some("Author"));
    assert_eq!(highlight.kind, EntryKind::Highlight);
    assert_eq!(highlight.pages, Some((12, 13)));
    assert_eq!(highlight.note, None);
    assert_eq!(highlight.marked, "Marked text");
    assert_eq!(highlight.added, local(2014, 3, 5, 22, 43));
    assert_eq!(highlight.modified, highlight.added);
    assert_eq!(note.kind, EntryKind::Note);
    assert_eq!(note.pages, Some((12, 12)));
    assert_eq!(note.note.as_deref(), Some("Text of the note"));
    assert_eq!(note.marked, "Other text");
    assert_eq!(bookmark.kind, EntryKind::Bookmark);
    assert_eq!(bookmark.pages, Some((7, 7)));
    assert_eq!(bookmark.marked, "Text of the page");
    assert_eq!(bookmark.note, None);
}

#[test]
fn a_line_of_facts_without_a_page_part_has_the_text_right_after_the_kind_word() {
    let highlight = only(&write(&[
        "Title (Author)",
        "Highlight",
        "\"Marked\"",
        "Added on\u{a0}03/05/2014 | 22:43",
    ]));
    assert_eq!(
        (highlight.kind, highlight.pages),
        (EntryKind::Highlight, None)
    );
    assert_eq!(highlight.note, None);
    let note = only(&write(&[
        "Title (Author)",
        "NoteText of the note",
        "\"Marked\"",
        "Added on\u{a0}03/05/2014 | 22:43",
    ]));
    assert_eq!((note.kind, note.pages), (EntryKind::Note, None));
    assert_eq!(note.note.as_deref(), Some("Text of the note"));
    let named = only(&write(&[
        "Title (Author)",
        "Bookmark\"Text of the page\"",
        "Added on\u{a0}03/05/2014 | 22:43",
    ]));
    assert_eq!((named.kind, named.pages), (EntryKind::Bookmark, None));
    assert_eq!(named.marked, "Text of the page");
    let bare = only(&write(&[
        "Title (Author)",
        "Bookmark",
        "Added on\u{a0}03/05/2014 | 22:43",
    ]));
    assert_eq!(bare.marked, "");
    let unnamed = only(&write(&[
        "Title (Author)",
        "Bookmark\u{a0}on page\u{a0}7: ",
        "Added on\u{a0}03/05/2014 | 22:43",
    ]));
    assert_eq!((unnamed.pages, unnamed.marked.as_str()), (Some((7, 7)), ""));
}

#[test]
fn a_note_and_a_marked_text_of_several_lines_with_quotation_marks_and_parentheses() {
    let entry = only(&write(&[
        "Emma (Austen, Jane)",
        "Note\u{a0}on page\u{a0}7: First line",
        "second \"line\" (two)",
        "\"One \"quoted\" word.",
        "",
        "Two (lines).\"",
        "Added on\u{a0}12/01/2014 | 9:05",
    ]));
    assert_eq!(
        entry.note.as_deref(),
        Some("First line\nsecond \"line\" (two)")
    );
    assert_eq!(entry.marked, "One \"quoted\" word.\n\nTwo (lines).");
    assert_eq!(entry.added, local(2014, 12, 1, 9, 5));
    let bookmark = only(&write(&[
        "Emma (Austen, Jane)",
        "Bookmark\u{a0}on page\u{a0}7: \"The first line",
        "and the second\"",
        "Added on\u{a0}12/01/2014 | 9:05",
    ]));
    assert_eq!(bookmark.marked, "The first line\nand the second");
}

#[test]
fn an_empty_marked_text_keeps_its_quotation_marks() {
    let entry = only(&write(&[
        "Title (Author)",
        "Highlight\u{a0}on page\u{a0}3: ",
        "\"\"",
        "Added on\u{a0}03/05/2014 | 22:43",
    ]));
    assert_eq!(entry.marked, "");
    let annotations = annotations("Books/Title.epub", &[&entry]);
    assert!(annotations.is_empty(), "no highlight without text");
}

#[test]
fn the_author_is_the_text_in_the_last_parentheses_of_each_firmware() {
    let author = |title: &str| {
        only(&write(&[
            title,
            "Highlight",
            "\"x\"",
            "Added on\u{a0}03/05/2014 | 22:43",
        ]))
    };
    // 1.6.0 to 1.6.2: a comma between the parts of a name and between two authors.
    let old = author("Title (Austen, Jane, Brontë, Charlotte)");
    assert_eq!(old.title, "Title");
    assert_eq!(
        old.author.as_deref(),
        Some("Austen, Jane, Brontë, Charlotte")
    );
    // From 1.7.2: a semicolon between two authors.
    let new = author("Title (Austen, Jane; Brontë, Charlotte)");
    assert_eq!(
        new.author.as_deref(),
        Some("Austen, Jane; Brontë, Charlotte")
    );
    // A title with parentheses of its own, and a title without an author.
    let own = author("The (Annotated) Odyssey (Homer)");
    assert_eq!(own.title, "The (Annotated) Odyssey");
    assert_eq!(own.author.as_deref(), Some("Homer"));
    let alone = author("Odyssey");
    assert_eq!((alone.title.as_str(), alone.author), ("Odyssey", None));
}

#[test]
fn a_bookmark_of_a_book_without_a_title_has_no_title() {
    // From 10.0.1: with an author, the title line starts with the space before `(`.
    // Without an author, the title line is empty.
    let file = [
        write(&[
            " (Author)",
            "Bookmark\u{a0}on page\u{a0}7: ",
            "Added on\u{a0}03/05/2014 | 22:43",
        ]),
        write(&[
            "",
            "Bookmark\u{a0}on page\u{a0}8: ",
            "Added on\u{a0}03/05/2014 | 22:44",
        ]),
    ]
    .concat();
    let notes = parse(&file);
    assert_eq!(notes.unknown, 0, "{notes:?}");
    let [author, bare] = notes.entries.as_slice() else {
        panic!("two entries: {notes:?}");
    };
    assert_eq!(
        (author.title.as_str(), author.author.as_deref()),
        ("", Some("Author"))
    );
    assert_eq!((bare.title.as_str(), bare.author.as_deref()), ("", None));
    assert_eq!(bare.pages, Some((8, 8)));
    // The empty title line also as the first entry of the file.
    let first = only(&write(&[
        "",
        "Bookmark",
        "Added on\u{a0}03/05/2014 | 22:44",
    ]));
    assert_eq!(first.title, "");
}

#[test]
fn a_title_of_several_lines_ends_at_the_line_of_facts() {
    let entry = only(&write(&[
        "A Title",
        "on two lines (Author)",
        "Highlight\u{a0}on page\u{a0}2: ",
        "\"Marked\"",
        "Added on\u{a0}03/05/2014 | 22:43",
    ]));
    assert_eq!(entry.title, "A Title\non two lines");
    assert_eq!(entry.author.as_deref(), Some("Author"));
}

#[test]
fn a_saved_change_merges_with_its_highlight_and_keeps_the_id() {
    let first = write(&[
        "Title (Author)",
        "Highlight\u{a0}on page\u{a0}12-13: ",
        "\"Marked text\"",
        "Added on\u{a0}03/05/2014 | 22:43",
    ]);
    let change = write(&[
        "Title (Author)",
        "Note\u{a0}on page\u{a0}12-13: A new note",
        "\"Marked text\"",
        "Changed on\u{a0}12/01/2014 | 9:05",
    ]);
    let before = only(&first);
    let after = only(&[first, change].concat());
    assert_eq!(after.id, before.id);
    assert_eq!(after.kind, EntryKind::Note);
    assert_eq!(after.note.as_deref(), Some("A new note"));
    assert_eq!(after.added, local(2014, 3, 5, 22, 43));
    assert_eq!(after.modified, local(2014, 12, 1, 9, 5));
    let annotation = &annotations("Books/Title.epub", &[&after])[0];
    assert_eq!(annotation.created, Some(after.added));
    assert_eq!(annotation.modified, Some(after.modified));
    assert_eq!(annotation.kind, ryn_api::AnnotationKind::Note);
}

#[test]
fn an_entry_keeps_its_id_across_reads_and_comes_once() {
    let one = write(&[
        "Dune (Herbert, Frank)",
        "Highlight\u{a0}on page\u{a0}4: ",
        "\"Spice.\"",
        "Added on\u{a0}03/05/2014 | 22:43",
    ]);
    let two = write(&[
        "Dune (Herbert, Frank)",
        "Highlight\u{a0}on page\u{a0}5: ",
        "\"Sand.\"",
        "Added on\u{a0}03/05/2014 | 22:44",
    ]);
    // A firmware update changes the author text: the ID stays.
    let updated = one.replace("Herbert, Frank", "Frank Herbert");
    let first = parse(&one);
    let later = parse(&[one.clone(), two, updated, one.replace('\n', "\r\n")].concat());
    assert_eq!(later.unknown, 0, "{later:?}");
    assert_eq!(later.entries.len(), 2, "{later:?}");
    assert_eq!(later.entries[0].id, first.entries[0].id);
    assert!(first.entries[0].id.starts_with("tolino-"));
    assert_ne!(later.entries[0].id, later.entries[1].id);
}

#[test]
fn a_byte_order_mark_and_cr_lf_of_a_computer_read_as_the_device_writes() {
    let lf = write(&[
        "Title (Author)",
        "Highlight\u{a0}on page\u{a0}1: ",
        "\"Marked\"",
        "Added on\u{a0}03/05/2014 | 22:43",
    ]);
    let crlf = format!("\u{feff}{}", lf.replace('\n', "\r\n"));
    assert_eq!(only(&crlf), only(&lf));
    // A program that cuts the space at the end of a line.
    assert_eq!(only(&lf.replace(": \n", ":\n")), only(&lf));
}

#[test]
fn an_entry_that_no_row_reads_stays_out_and_is_counted() {
    let file = [
        // A kind word of no language.
        write(&[
            "Dune (Author)",
            "Subrayado\u{a0}en la página\u{a0}3: ",
            "\"Sand.\"",
            "Added on\u{a0}03/05/2014 | 22:43",
        ]),
        // No date line with a phrase.
        write(&[
            "Dune (Author)",
            "Highlight",
            "\"Sand.\"",
            "2014-03-05 22:43",
        ]),
        // A date in another form.
        write(&[
            "Dune (Author)",
            "Highlight",
            "\"Sand.\"",
            "Added on\u{a0}2014-03-05 | 22:43",
        ]),
        // A highlight without its line of marked text.
        write(&[
            "Dune (Author)",
            "Highlight",
            "Added on\u{a0}03/05/2014 | 22:43",
        ]),
        // Only a title.
        write(&["Only a title"]),
        write(&[
            "Dune (Author)",
            "Highlight\u{a0}on page\u{a0}4: ",
            "\"Spice.\"",
            "Added on\u{a0}03/05/2014 | 22:43",
        ]),
    ]
    .concat();
    let notes = parse(&file);
    assert_eq!(notes.unknown, 5, "{notes:?}");
    assert_eq!(notes.entries.len(), 1);
    assert_eq!(notes.entries[0].marked, "Spice.");
}

#[test]
fn only_a_line_of_35_hyphens_separates_two_entries() {
    let marked = "-".repeat(34);
    let entry = only(&write(&[
        "Title (Author)",
        "Highlight",
        &format!("\"First\n{marked}\nlast\""),
        "Added on\u{a0}03/05/2014 | 22:43",
    ]));
    assert_eq!(entry.marked, format!("First\n{marked}\nlast"));
}

#[test]
fn midnight_is_hour_0() {
    let entry = only(&write(&[
        "Title (Author)",
        "Highlight",
        "\"x\"",
        "Added on\u{a0}12/01/2014 | 0:05",
    ]));
    assert_eq!(entry.added, local(2014, 12, 1, 0, 5));
}
