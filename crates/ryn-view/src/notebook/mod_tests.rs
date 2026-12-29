use super::*;
use crate::book::tests::middlemarch;
use ryn_api::{AnnotationKind, PageNumber};

pub(crate) fn highlight(id: &str, color: HighlightColor) -> Annotation {
    Annotation {
        id: id.into(),
        source: "kobo".into(),
        kind: AnnotationKind::Highlight,
        color,
        text: id.into(),
        note: None,
        chapter_title: None,
        chapter_index: None,
        chapter_progress: 0.0,
        created: None,
        modified: None,
        context: None,
        anchor: None,
        location: None,
        page: Some(PageNumber::Print("3".into())),
    }
}

#[test]
fn the_header_line_starts_with_the_authors() {
    let authors = vec!["George Eliot".to_owned()];
    assert_eq!(
        header_line(&authors, 14, 3),
        "George Eliot · 14 highlights · 3 notes"
    );
    assert_eq!(header_line(&[], 2, 0), "2 highlights");
}

#[test]
fn the_chips_show_all_then_each_colour_that_has_highlights() {
    let all = [
        highlight("a", HighlightColor::Yellow),
        highlight("b", HighlightColor::Blue),
        highlight("c", HighlightColor::Yellow),
    ];
    assert_eq!(
        colour_chips(&all),
        vec![
            (None, "All 3".to_owned()),
            (Some(HighlightColor::Yellow), "Yellow 2".to_owned()),
            (Some(HighlightColor::Blue), "Blue 1".to_owned()),
        ]
    );
}

#[test]
fn the_source_of_a_highlight_names_the_device() {
    assert_eq!(source_name("kobo"), "Kobo");
    assert_eq!(source_name("tolino"), "Tolino");
    assert_eq!(
        unplaced_text("tolino"),
        "These highlights came from a Tolino. The file notes.txt gives no place in the book, and their marked text is not in the book once, so they have no page and no context. They stay in the Notebook."
    );
    assert_eq!(source_name("mac"), ryn_api::system::words("this Mac"));
    assert_eq!(source_name("boox"), "boox");
    assert_eq!(
        unplaced_text("kobo"),
        ryn_api::system::words(
            "These highlights came from a Kobo. The copy on this Mac is another edition and does not have their text, so they have no page and no context. They stay in the Notebook and on the device."
        )
    );
    assert_eq!(source_name("kobo-tolino"), "Tolino");
    assert_eq!(
        unplaced_text("kobo-tolino"),
        unplaced_text("kobo").replace("a Kobo", "a Tolino")
    );
}

#[test]
fn the_words_list_counts_the_words_of_each_book() {
    assert_eq!(words_book_line(11), "11 words");
    assert_eq!(words_book_line(1), "1 word");
    assert_eq!(all_words_line(32), "32 words · every library");
}

#[test]
fn the_toast_of_an_export_names_the_saved_file() {
    let path = std::path::Path::new("/home/reader/Documents/Middlemarch.md");
    assert_eq!(exported_text(path), "Exported “Middlemarch.md”.");
}

#[test]
fn the_section_counts_the_loaded_annotations_else_the_row() {
    let row = BookRow {
        highlights: 7,
        notes: 2,
        ..middlemarch().row
    };
    assert_eq!(section_counts::<Vec<&Annotation>>(&row, None), (7, 2));
    let mut noted = highlight("b", HighlightColor::Blue);
    noted.note = Some("Yes".into());
    let plain = |id| highlight(id, HighlightColor::Yellow);
    let loaded = [plain("a"), noted, plain("c")];
    assert_eq!(section_counts(&row, Some(loaded.iter())), (3, 1));
    assert_eq!(section_counts(&row, Some(&[] as &[Annotation])), (0, 0));
}

#[test]
fn my_words_without_a_hit_names_the_search() {
    assert_eq!(no_words_text("  fog "), "No words hold “fog”.");
}

#[test]
fn a_looked_up_term_names_its_book() {
    assert_eq!(term_book_line("Middlemarch"), "in Middlemarch");
}

#[test]
fn a_highlight_says_its_colour_its_page_and_its_note() {
    let mut yellow = highlight("a", HighlightColor::Yellow);
    assert_eq!(highlight_description(&yellow), "Yellow highlight, page 3");
    yellow.note = Some("Ask about the tea".into());
    assert_eq!(
        highlight_description(&yellow),
        "Yellow highlight, page 3. Note: Ask about the tea"
    );
    let mut green = highlight("b", HighlightColor::Green);
    green.page = None;
    assert_eq!(highlight_description(&green), "Green highlight");
}

#[test]
fn a_highlight_says_its_page_in_words() {
    assert_eq!(spoken_page(&PageNumber::Print("xiv".into())), "page xiv");
    assert_eq!(
        spoken_page(&PageNumber::Estimated { page: 1, of: 914 }),
        "about page 1"
    );
    assert_eq!(spoken_page(&PageNumber::Percent(37)), "at about 37%");
    let mut green = highlight("b", HighlightColor::Green);
    green.page = Some(PageNumber::Estimated { page: 2, of: 914 });
    assert_eq!(
        highlight_description(&green),
        "Green highlight, about page 2"
    );
}

#[test]
fn the_first_highlight_of_a_list_says_the_keys_of_the_list() {
    let yellow = highlight("a", HighlightColor::Yellow);
    assert_eq!(
        highlight_row_description(&yellow, 1, 2),
        "Yellow highlight, page 3. Up and Down arrows go from highlight to highlight, and \
         Return goes to its actions."
    );
    assert_eq!(
        highlight_row_description(&yellow, 2, 2),
        "Yellow highlight, page 3"
    );
    assert_eq!(
        highlight_row_description(&yellow, 1, 1),
        "Yellow highlight, page 3"
    );
}

#[test]
fn the_name_of_an_action_of_a_highlight_says_the_start_of_the_highlight() {
    for (text, name) in [
        (
            "The log book lay open on the table beside a cold cup of tea.",
            "Copy: “The log book lay open on…”",
        ),
        (
            "The log book lay open on",
            "Copy: “The log book lay open on”",
        ),
        ("  Gulls  settled. ", "Copy: “Gulls settled.”"),
    ] {
        assert_eq!(highlight_action_name("Copy", text), name);
    }
}

#[test]
fn after_an_export_a_screen_reader_hears_the_file_and_its_folder() {
    assert_eq!(
        exported_said("Pride and Prejudice - Highlights.md", "/home/ann/Downloads"),
        "Saved “Pride and Prejudice - Highlights.md” in /home/ann/Downloads."
    );
}
