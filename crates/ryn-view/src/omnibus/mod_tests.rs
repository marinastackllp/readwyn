use super::*;
use crate::book::tests::middlemarch;
use ryn_api::SplitEntry;

fn row(id: u64, title: &str, author: &str) -> BookRow {
    BookRow {
        id: BookId(id),
        title: title.into(),
        authors: vec![author.into()],
        ..middlemarch().row
    }
}

fn merge_form() -> MergeForm {
    MergeForm::new(
        LibraryId("home".into()),
        vec![
            row(12, "The Remains of the Day", "Kazuo Ishiguro"),
            row(6, "Klara and the Sun", "Kazuo Ishiguro"),
        ],
        vec![Some(245), Some(303)],
    )
}

#[test]
fn the_merge_sheet_starts_with_the_defaults_of_the_books() {
    let form = merge_form();
    assert_eq!(form.heading(), "2 books · Kazuo Ishiguro");
    assert_eq!(form.title, "The Remains of the Day & Klara and the Sun");
    assert_eq!(form.authors, ["Kazuo Ishiguro"]);
    assert_eq!(form.books[0].line, "Kazuo Ishiguro · EPUB · 245 pages");
    assert_eq!(form.cover_line(), "The cover of The Remains of the Day");
    assert!(form.cover_pages);
    assert!(!form.remove_books);
    assert_eq!(
        form.summary(),
        "The new book gets one EPUB with a contents entry for each book. About 548 pages."
    );
    assert_eq!(form.merge_label(), "Merge 2 books");
    let request = form.request().unwrap();
    assert_eq!(request.books, [BookId(12), BookId(6)]);
    assert_eq!(request.cover, Some(BookId(12)));
    assert_eq!(request.series, None);
}

#[test]
fn a_book_without_an_author_gives_the_merge_no_author_unknown() {
    let library = LibraryId("home".into());
    let nameless = || row(1, "Beowulf", "Unknown");
    let form = MergeForm::new(
        library.clone(),
        vec![nameless(), row(2, "Bel Canto", "Ann Patchett")],
        vec![Some(100), None],
    );
    assert_eq!(form.authors, ["Ann Patchett"]);
    assert_eq!(form.request().unwrap().authors, ["Ann Patchett"]);
    assert_eq!(form.heading(), "2 books · Ann Patchett");
    assert_eq!(form.books[0].line, "EPUB · 100 pages");
    assert_eq!(form.books[1].line, "Ann Patchett · EPUB");
    assert_eq!(
        form.summary(),
        "The new book gets one EPUB with a contents entry for each book.",
        "the pages of one book are not known"
    );

    let form = MergeForm::new(library, vec![nameless(), nameless()], vec![None, None]);
    assert!(form.authors.is_empty());
    assert_eq!(form.heading(), "2 books");
}

#[test]
fn the_split_sheet_of_a_book_without_an_author_names_only_its_title() {
    let form = SplitForm::new(
        LibraryId("home".into()),
        BookId(1),
        "Beowulf",
        &["Unknown".into()],
        outline(),
    );
    assert_eq!(form.heading, "Beowulf");
}

#[test]
fn a_new_order_changes_the_default_title_and_the_cover_of_the_first_book() {
    let mut form = merge_form();
    form.move_book(1, true);
    assert_eq!(form.title, "Klara and the Sun & The Remains of the Day");
    assert_eq!(form.cover_line(), "The cover of Klara and the Sun");
    form.move_book(0, false);
    form.move_book(0, true);
    assert_eq!(form.books[0].id, BookId(12));
}

#[test]
fn a_chosen_cover_stays_after_a_new_order() {
    let mut form = merge_form();
    form.cover = MergeCover::Book(BookId(12));
    form.move_book(1, true);
    assert_eq!(form.cover_line(), "The cover of The Remains of the Day");
    assert_eq!(form.request().unwrap().cover, Some(BookId(12)));
    form.cover = MergeCover::None;
    assert_eq!(form.request().unwrap().cover, None);
}

#[test]
fn a_series_needs_a_number_or_takes_1() {
    let mut form = merge_form();
    form.series = "Ishiguro novels".into();
    let help = "The number in the series is not a number. Enter a number, for example 2 or 2.5.";
    for (number, index) in [
        ("", Ok(1.0)),
        ("2.5", Ok(2.5)),
        ("two", Err(help.to_owned())),
        ("-1", Err(help.to_owned())),
    ] {
        form.number = number.into();
        let given = form.request().map(|request| request.series.unwrap().index);
        assert_eq!(given, index, "{number:?}");
    }
}

#[test]
fn the_new_book_needs_a_title() {
    let mut form = merge_form();
    form.title = " ".into();
    assert_eq!(form.request().unwrap_err(), "Give the new book a title.");
}

#[test]
fn the_sheet_says_what_happens_to_the_books_that_it_reads() {
    let mut merge = merge_form();
    assert_eq!(
        merge.remove_line(),
        "Off: the 2 books stay, with their highlights, progress, and reads."
    );
    merge.remove_books = true;
    assert_eq!(
        merge.remove_line(),
        "On: the 2 books go, with their highlights, progress, and reads."
    );
    let mut split = split_form(outline());
    assert_eq!(
        (split.remove_line().as_str(), split.note()),
        (
            "Off: Middlemarch stays, with its highlights, progress, and reads.",
            "The source book does not change."
        )
    );
    split.remove_book = true;
    assert_eq!(
        (split.remove_line().as_str(), split.note()),
        (
            "On: Middlemarch goes, with its highlights, progress, and reads.",
            "The source book goes."
        )
    );
}

fn outline() -> SplitOutline {
    let e = |label: &str, depth, words_before| SplitEntry {
        label: label.into(),
        depth,
        words_before,
        splittable: true,
        front_page: false,
    };
    SplitOutline {
        entries: vec![
            e("Prelude", 0, 0),
            e("Book I: Miss Brooke", 0, 500),
            e("Chapter I", 1, 500),
            e("Chapter II", 1, 3000),
            e("Book II: Old and Young", 0, 30500),
            e("Chapter XIII", 1, 30500),
        ],
        words: 58000,
        words_per_page: 250,
    }
}

#[test]
fn the_split_sheet_checks_the_entries_with_entries_under_them_and_counts_the_pages() {
    let mut form = split_form(outline());
    assert_eq!(form.heading, "Middlemarch · George Eliot");
    assert_eq!(form.checked_entries(), [1, 4]);
    let rows = form.rows();
    assert_eq!(
        rows.iter().map(|r| r.label.as_str()).collect::<Vec<_>>(),
        ["Prelude", "Book I: Miss Brooke", "Book II: Old and Young"]
    );
    assert_eq!(rows[1].count.as_deref(), Some("Book 1 · ~120 pages"));
    assert_eq!(rows[2].count.as_deref(), Some("Book 2 · ~110 pages"));
    form.toggle_expanded(1);
    assert_eq!(form.rows().len(), 5);
    assert_eq!(
        form.before_line().as_deref(),
        Some("Prelude comes before the first checked entry: it is in no new book.")
    );
    assert_eq!(form.count_line(), "2 new books.");
    assert_eq!(form.split_label(), "Split into 2 books");
    form.titles[4] = "Old and Young".into();
    let request = form.request().unwrap();
    assert_eq!(
        request.parts,
        [
            SplitPart {
                entry: 1,
                title: "Book I: Miss Brooke".into()
            },
            SplitPart {
                entry: 4,
                title: "Old and Young".into()
            }
        ]
    );
    form.toggle(1);
    form.toggle(4);
    assert_eq!(
        form.request().unwrap_err(),
        "Check an entry to start a new book."
    );
}

fn split_form(outline: SplitOutline) -> SplitForm {
    SplitForm::new(
        LibraryId("home".into()),
        BookId(1),
        "Middlemarch",
        &["George Eliot".into()],
        outline,
    )
}

fn flat(entries: &[(&str, u32, bool)]) -> SplitOutline {
    SplitOutline {
        entries: entries
            .iter()
            .enumerate()
            .map(|(i, &(label, depth, front_page))| SplitEntry {
                label: label.into(),
                depth,
                words_before: i as u64 * 1000,
                splittable: true,
                front_page,
            })
            .collect(),
        words: entries.len() as u64 * 1000,
        words_per_page: 250,
    }
}

#[test]
fn a_book_whose_entries_have_no_entries_under_them_opens_with_no_entry_checked() {
    let mut form = split_form(flat(&[
        ("Title page", 0, true),
        ("Prelude", 0, false),
        ("Chapter I", 0, false),
        ("Chapter II", 0, false),
    ]));
    assert!(form.checked_entries().is_empty());
    assert_eq!(form.count_line(), "0 new books.");
    assert_eq!(form.split_label(), "Split into 0 books");
    assert_eq!(form.before_line(), None);
    assert_eq!(
        form.request().unwrap_err(),
        "Check an entry to start a new book."
    );
    form.toggle(2);
    assert_eq!(form.checked_entries(), [2]);
}

#[test]
fn the_cover_the_title_page_and_the_dedication_are_never_checked() {
    let form = split_form(flat(&[
        ("Cover", 0, true),
        ("Cover image", 1, false),
        ("Title page", 0, true),
        ("Half title", 1, false),
        ("Dedication", 0, true),
        ("To my mother", 1, false),
        ("Book One", 0, false),
        ("Chapter 1", 1, false),
        ("Book Two", 0, false),
        ("Chapter 2", 1, false),
    ]));
    assert_eq!(form.checked_entries(), [6, 8]);
    let mut form = form;
    form.toggle(0);
    assert_eq!(form.checked_entries(), [0, 6, 8]);
}

#[test]
fn a_heading_without_a_place_in_the_text_is_never_checked() {
    let mut outline = outline();
    outline.entries[1].splittable = false;
    assert!(split_form(outline.clone()).checked_entries().is_empty());
    let mut form = split_form(outline);
    form.toggle(1);
    assert!(form.checked_entries().is_empty());
}

#[test]
fn one_entry_with_entries_under_it_is_not_checked() {
    let form = split_form(flat(&[
        ("Middlemarch", 0, false),
        ("Chapter I", 1, false),
        ("Chapter II", 1, false),
        ("Finale", 0, false),
    ]));
    assert!(form.checked_entries().is_empty());
}

fn before_line_of(entries: &[(&str, u32, Option<u64>)], checked: &[usize]) -> Option<String> {
    let mut form = split_form(SplitOutline {
        entries: entries
            .iter()
            .map(|&(label, depth, words_before)| SplitEntry {
                label: label.into(),
                depth,
                words_before: words_before.unwrap_or(0),
                splittable: words_before.is_some(),
                front_page: false,
            })
            .collect(),
        words: 20000,
        words_per_page: 250,
    });
    form.checked.fill(false);
    for &entry in checked {
        form.toggle(entry);
    }
    form.before_line()
}

#[test]
fn the_split_sheet_names_only_the_entries_that_are_in_no_new_book() {
    let novels = [
        ("The Complete Novels", 0, Some(0)),
        ("Emma", 1, Some(50)),
        ("Persuasion", 1, Some(5000)),
    ];
    let with_a_preface = [
        ("Preface", 0, Some(0)),
        ("The Complete Novels", 0, Some(50)),
        ("Emma", 1, Some(100)),
    ];
    let parts_without_a_place = [
        ("Part One", 0, None),
        ("Chapter 1", 1, Some(50)),
        ("Part Two", 0, None),
        ("Chapter 2", 1, Some(5000)),
        ("Appendix", 0, None),
    ];
    let only_text = "The text before the first checked entry is in no new book.";
    type Entries<'a> = &'a [(&'a str, u32, Option<u64>)];
    let cases: [(Entries, &[usize], &str); 4] = [
        (&novels, &[1, 2], only_text),
        (
            &with_a_preface,
            &[2],
            "Preface comes before the first checked entry: it is in no new book.",
        ),
        (&parts_without_a_place, &[1, 3], only_text),
        (
            &parts_without_a_place,
            &[3],
            "Part One comes before the first checked entry: it is in no new book.",
        ),
    ];
    for (entries, checked, line) in cases {
        let first = entries[0].0;
        assert_eq!(
            before_line_of(entries, checked).as_deref(),
            Some(line),
            "{checked:?} of {first}"
        );
    }
}

#[test]
fn a_typed_title_stays_after_a_new_order() {
    let mut form = merge_form();
    form.set_text(MergeText::Series, "Novels".into());
    form.set_text(MergeText::Number, "2".into());
    assert_eq!(
        (form.series.as_str(), form.number.as_str()),
        ("Novels", "2")
    );
    assert!(!form.title_edited);
    form.set_text(MergeText::Title, "Two Novels".into());
    assert!(form.title_edited);
    form.move_book(1, true);
    assert_eq!(form.title, "Two Novels");
}

#[test]
fn an_author_is_added_once_in_any_case_and_without_spaces() {
    let mut form = merge_form();
    form.add_author("  Ann Patchett ");
    form.add_author("kazuo ishiguro");
    form.add_author("ANN PATCHETT");
    form.add_author("   ");
    assert_eq!(form.authors, ["Kazuo Ishiguro", "Ann Patchett"]);
}

#[test]
fn the_merge_line_counts_the_books_or_says_what_a_merge_needs() {
    for (merges, count, line) in [
        (true, 3, "A new book from the 3 books"),
        (false, 3, "Each book needs an EPUB"),
        (false, 2, "Each book needs an EPUB"),
        (false, 1, "Select two or more books"),
        (false, 0, "Select two or more books"),
    ] {
        assert_eq!(merge_line(merges, count), line, "{merges}, {count} books");
    }
}

#[test]
fn an_author_is_removed_only_if_the_list_has_it() {
    let mut form = merge_form();
    form.add_author("Ann Patchett");
    form.remove_author(2);
    assert_eq!(form.authors, ["Kazuo Ishiguro", "Ann Patchett"]);
    form.remove_author(0);
    assert_eq!(form.authors, ["Ann Patchett"]);
}
