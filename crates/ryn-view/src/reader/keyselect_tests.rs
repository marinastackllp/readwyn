use std::sync::Arc;

use ryn_api::{BookId, LibraryId, ReaderBook, ReaderSettings};

use super::*;
use crate::reader::geometry::geometry;
use crate::reader::layout::{ChapterLayout, Fragment, FragmentFont, Line, Page};
use crate::reader::source::Source;

fn fragment(text: &str, start: u32) -> Fragment {
    Fragment {
        text: text.into(),
        start,
        x: 0.0,
        width: 0.0,
        size: 16.0,
        font: FragmentFont::default(),
        shift: 0.0,
        underline: false,
        strikethrough: false,
        overline: false,
        link: None,
        math: None,
        generated: false,
        ruby: None,
    }
}

fn line(words: &[(&str, u32)]) -> Line {
    Line {
        top: 0.0,
        height: 20.0,
        baseline: 16.0,
        fragments: words.iter().map(|&(w, s)| fragment(w, s)).collect(),
        marker: None,
        hyphen: None,
        generated: Vec::new(),
    }
}

/// One page of two lines: "one two" (0..7) and "three four" (8..18).
fn model() -> ReaderModel {
    let book = ReaderBook {
        opened_from_device: None,
        book: BookId(1),
        title: "A book".into(),
        chapters: vec!["a".into()],
        chapter_lengths: vec![18],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![],
    };
    let mut model = ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        book,
        ReaderSettings::default(),
    );
    model.pages.layouts.insert(
        0,
        Arc::new(ChapterLayout {
            pages: vec![Arc::new(Page {
                lines: vec![
                    line(&[("one", 0), ("two", 4)]),
                    line(&[("three", 8), ("four", 14)]),
                ],
                start: 0,
                end: 18,
                height: 100.0,
                ..Page::default()
            })],
            complete: true,
        }),
    );
    let mut shown = geometry(1280.0, 694.0, &ReaderSettings::default(), false);
    shown.scroll = false;
    shown.pages = 1;
    model.pages.geometry = Some(shown);
    model
}

#[test]
fn shift_right_selects_the_first_word_and_then_one_word_more() {
    let mut model = model();
    assert!(model.select_by_key(KeyStep::NextWord));
    assert_eq!(model.marks.selection, Some(0..3));
    model.select_by_key(KeyStep::NextWord);
    assert_eq!(model.marks.selection, Some(0..7));
    model.select_by_key(KeyStep::NextWord);
    assert_eq!(model.marks.selection, Some(0..13));
    model.select_by_key(KeyStep::PreviousWord);
    assert_eq!(model.marks.selection, Some(0..7));
    model.select_by_key(KeyStep::PreviousWord);
    assert_eq!(model.marks.selection, Some(0..3));
    // Back past the anchor, the selection is empty: nothing is selected.
    model.select_by_key(KeyStep::PreviousWord);
    assert_eq!(model.marks.selection, None);
}

#[test]
fn shift_down_selects_to_the_end_of_the_line_and_then_the_next_line() {
    let mut model = model();
    model.select_by_key(KeyStep::NextLine);
    assert_eq!(model.marks.selection, Some(0..7));
    model.select_by_key(KeyStep::NextLine);
    assert_eq!(model.marks.selection, Some(0..18));
    // At the end of the page the selection stays.
    assert!(!model.select_by_key(KeyStep::NextLine));
    assert_eq!(model.marks.selection, Some(0..18));
    model.select_by_key(KeyStep::PreviousLine);
    assert_eq!(model.marks.selection, Some(0..7));
}

#[test]
fn shift_left_first_selects_the_last_word_and_grows_backward() {
    let mut model = model();
    model.select_by_key(KeyStep::PreviousWord);
    assert_eq!(model.marks.selection, Some(14..18));
    model.select_by_key(KeyStep::PreviousWord);
    assert_eq!(model.marks.selection, Some(8..18));
    model.select_by_key(KeyStep::PreviousLine);
    assert_eq!(model.marks.selection, Some(0..18));
}

#[test]
fn a_selection_of_the_mouse_starts_the_keys_again() {
    let mut model = model();
    model.select_by_key(KeyStep::NextWord);
    model.marks.selection = Some(4..7);
    model.select_by_key(KeyStep::NextWord);
    assert_eq!(model.marks.selection, Some(4..13));
}

#[test]
fn without_shown_text_nothing_is_selected() {
    let mut model = model();
    model.pages.geometry = None;
    assert!(!model.select_by_key(KeyStep::NextWord));
    assert_eq!(model.marks.selection, None);
}

#[test]
fn a_screen_reader_hears_the_words_of_the_selection_of_the_keyboard() {
    let mut model = model();
    assert_eq!(model.spoken_key_selection(), None);
    model.select_by_key(KeyStep::NextWord);
    model.select_by_key(KeyStep::NextWord);
    assert_eq!(
        model.spoken_key_selection().as_deref(),
        Some("one two, selected")
    );
}

#[test]
fn a_selection_that_ends_in_a_comma_says_selected_once() {
    let mut model = model();
    // The words of the test chapter have no comma; put one on the first word.
    if let Some(layout) = model.pages.layouts.get_mut(&0) {
        let layout = Arc::make_mut(layout);
        if let Some(page) = layout.pages.get_mut(0) {
            Arc::make_mut(page).lines[0].fragments[0].text = "on,".into();
        }
    }
    model.select_by_key(KeyStep::NextWord);
    assert_eq!(
        model.spoken_key_selection().as_deref(),
        Some("on, selected")
    );
}

/// The caret keys move the caret of the screen reader on the page, so that Orca reads the
/// line and a selection starts at the caret, not at the top of the page.
#[test]
fn the_caret_keys_move_the_caret_of_the_screen_reader_by_line_and_by_word() {
    let mut model = model();
    // Without a caret, the caret is at the start of the first line.
    assert_eq!(model.move_caret(KeyStep::NextLine), CaretMove::Moved);
    assert_eq!(model.place.a11y_caret, Some((0, 8)));
    // Past the last line the next spread shows.
    assert_eq!(model.move_caret(KeyStep::NextLine), CaretMove::NextSpread);
    assert_eq!(model.place.a11y_caret, Some((0, 8)));
    assert_eq!(model.move_caret(KeyStep::PreviousWord), CaretMove::Moved);
    assert_eq!(model.place.a11y_caret, Some((0, 4)));
    assert_eq!(model.move_caret(KeyStep::NextWord), CaretMove::Moved);
    assert_eq!(model.place.a11y_caret, Some((0, 8)));
    assert_eq!(model.move_caret(KeyStep::PreviousLine), CaretMove::Moved);
    assert_eq!(model.place.a11y_caret, Some((0, 0)));
    // Back from the start of the first line the spread before shows.
    assert_eq!(
        model.move_caret(KeyStep::PreviousLine),
        CaretMove::PreviousSpread
    );
    assert_eq!(
        model.move_caret(KeyStep::PreviousWord),
        CaretMove::PreviousSpread
    );
}

#[test]
fn a_selection_of_the_keyboard_starts_at_the_moved_caret_and_a_caret_key_ends_it() {
    let mut model = model();
    model.move_caret(KeyStep::NextWord);
    model.move_caret(KeyStep::NextWord);
    assert!(model.select_by_key(KeyStep::NextWord));
    assert_eq!(model.marks.selection, Some(8..13));
    // A caret key ends the selection: the next one starts at the caret.
    model.move_caret(KeyStep::PreviousWord);
    assert_eq!(model.marks.selection, None);
    assert_eq!(model.place.a11y_caret, Some((0, 4)));
    assert!(model.select_by_key(KeyStep::NextWord));
    assert_eq!(model.marks.selection, Some(4..7));
}

/// The menu key without a selection acts on the word at the caret of the screen reader.
#[test]
fn the_menu_key_without_a_selection_takes_the_word_at_the_caret() {
    let mut model = model();
    assert_eq!(
        model.caret_word(),
        Some(0..3),
        "the first word of the pages"
    );
    model.place.a11y_caret = Some((0, 9));
    assert_eq!(
        model.caret_word(),
        Some(8..13),
        "the word that holds the caret"
    );
    model.place.a11y_caret = Some((0, 13));
    assert_eq!(model.caret_word(), Some(14..18), "the word after the caret");
}

/// ↑ from the top of a spread puts the caret on the last line of the spread before, or on
/// its last word for the word key. If it went to the start of the spread before, each next
/// ↑ would turn back one more spread.
#[test]
fn a_turn_back_by_the_caret_keys_puts_the_caret_at_the_end_of_the_spread() {
    let model = model();
    let spread = SpreadRef {
        chapter: 0,
        page: 0,
    };
    assert_eq!(model.last_caret_of(spread, false), Some(8));
    assert_eq!(model.last_caret_of(spread, true), Some(14));
    let unresolved = SpreadRef {
        chapter: 0,
        page: usize::MAX,
    };
    assert_eq!(model.last_caret_of(unresolved, false), None);
}

/// "Show in book" opens the book with the caret of the screen reader on the highlight, not
/// at the top of the page.
#[test]
fn a_book_that_opens_at_a_place_has_the_caret_there() {
    let book = ReaderBook {
        book: BookId(1),
        title: "A book".into(),
        chapters: vec!["a".into(), "b".into()],
        chapter_lengths: vec![18, 40],
        toc: vec![],
        position: Some(ryn_api::ReadingPosition {
            chapter: "b".into(),
            offset: 12,
        }),
        language: None,
        bookmarks: vec![],
        opened_from_device: None,
    };
    let model = ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        book,
        ReaderSettings::default(),
    );
    assert_eq!(model.place.a11y_caret, Some((1, 12)));
}

/// Home and End move the caret of the screen reader to the start and to the last character
/// of its line, and with Shift they select to these ends.
#[test]
fn home_and_end_move_the_caret_on_its_line_and_select_to_its_ends() {
    let mut model = model();
    // Without a caret, the caret is on the first line.
    assert_eq!(model.move_caret(KeyStep::LineEnd), CaretMove::Moved);
    assert_eq!(model.place.a11y_caret, Some((0, 6)));
    assert_eq!(model.move_caret(KeyStep::LineStart), CaretMove::Moved);
    assert_eq!(model.place.a11y_caret, Some((0, 0)));
    model.place.a11y_caret = Some((0, 15));
    assert_eq!(model.move_caret(KeyStep::LineStart), CaretMove::Moved);
    assert_eq!(model.place.a11y_caret, Some((0, 8)));
    assert_eq!(model.move_caret(KeyStep::LineEnd), CaretMove::Moved);
    assert_eq!(model.place.a11y_caret, Some((0, 17)));
    // Shift+Home from the caret selects to the start of its line, and Shift+End then
    // moves the moving end to the end of the line.
    model.place.a11y_caret = Some((0, 14));
    assert!(model.select_by_key(KeyStep::LineStart));
    assert_eq!(model.marks.selection, Some(8..14));
    assert!(model.select_by_key(KeyStep::LineEnd));
    assert_eq!(model.marks.selection, Some(14..18));
    // A word key after Home goes on from the start of the line.
    let mut model = self::model();
    model.place.a11y_caret = Some((0, 14));
    model.move_caret(KeyStep::LineStart);
    assert!(model.select_by_key(KeyStep::NextWord));
    assert_eq!(model.marks.selection, Some(8..13));
}

/// After Say All, a move of the caret by a key of the reader ends the quiet place, so that
/// Where Am I does not say the place where Say All began.
#[test]
fn a_caret_key_ends_the_quiet_place_of_say_all() {
    let mut model = model();
    model.place.quiet_place = Some("Pages 267 to 268, 28%".into());
    assert_eq!(model.move_caret(KeyStep::NextLine), CaretMove::Moved);
    assert_eq!(model.place.quiet_place, None);
    model.place.quiet_place = Some("Pages 267 to 268, 28%".into());
    assert_eq!(model.move_caret(KeyStep::LineStart), CaretMove::Moved);
    assert_eq!(model.place.quiet_place, None);
}

/// A table of two rows and two columns, one line for each cell: "Day" (0..3) and "High"
/// (4..8) are header cells, then "Monday" (9..15) and "06:12" (16..21). A yellow highlight
/// holds "06:12".
fn table_model() -> ReaderModel {
    use crate::reader::layout::tests::paragraph;
    use ryn_api::{HighlightColor, PlacedHighlight, RenderBlock, RenderChapter};
    let mut model = model();
    let cell = |text: &str, start: u32| vec![paragraph(text, start)];
    model.pages.chapters.insert(
        0,
        Arc::new(RenderChapter {
            blocks: vec![RenderBlock::Table {
                rows: vec![
                    vec![cell("Day", 0), cell("High", 4)],
                    vec![cell("Monday", 9), cell("06:12", 16)],
                ],
                headers: vec![vec![true, true], vec![false, false]],
                style: ryn_api::TableStyle::default(),
            }],
            highlights: vec![PlacedHighlight {
                id: "h".into(),
                start: 16,
                end: 21,
                color: HighlightColor::Yellow,
                note: None,
            }],
            length: 21,
            ..RenderChapter::default()
        }),
    );
    model.pages.layouts.insert(
        0,
        Arc::new(ChapterLayout {
            pages: vec![Arc::new(Page {
                lines: vec![
                    line(&[("Day", 0)]),
                    line(&[("High", 4)]),
                    line(&[("Monday", 9)]),
                    line(&[("06:12", 16)]),
                ],
                start: 0,
                end: 21,
                height: 100.0,
                ..Page::default()
            })],
            complete: true,
        }),
    );
    model
}

/// Orca 46 follows the caret of the document of the page and never asks the cells, so ↓
/// into a table says only the text of the cell. The reader says the row, the column, and
/// the header of the column of the cell that the caret enters.
#[test]
fn a_caret_key_into_another_cell_says_its_row_its_column_and_its_header() {
    let mut model = table_model();
    assert_eq!(model.move_caret(KeyStep::NextLine), CaretMove::Moved);
    assert_eq!(model.said.words.as_deref(), Some("Row 1, column 2"));
    model.move_caret(KeyStep::NextLine);
    assert_eq!(model.said.words.as_deref(), Some("Row 2, column 1, Day"));
    model.move_caret(KeyStep::NextLine);
    assert_eq!(
        model.said.words.as_deref(),
        Some("Row 2, column 2, High. Yellow highlight")
    );
    model.move_caret(KeyStep::PreviousLine);
    assert_eq!(model.said.words.as_deref(), Some("Row 2, column 1, Day"));
    // Home in the same cell says nothing.
    let serial = model.said.serial;
    model.move_caret(KeyStep::LineEnd);
    assert_eq!(model.said.serial, serial);
}

/// Say All of Orca reads the cells of a table as loose lines, and Ctrl can leave its caret
/// in a cell. A caret that the screen reader puts in another cell says its place, as a
/// caret key does; a caret that stays in its cell says nothing.
#[test]
fn a_caret_that_the_screen_reader_puts_in_another_cell_says_the_cell() {
    let mut model = table_model();
    model.place.a11y_caret = Some((0, 1));
    model.say_caret_reach(0, 10);
    assert_eq!(model.said.words.as_deref(), Some("Row 2, column 1, Day"));
    // The reader takes the caret after it said the cell.
    model.place.a11y_caret = Some((0, 10));
    let serial = model.said.serial;
    model.say_caret_reach(0, 12);
    assert_eq!(model.said.serial, serial, "the same cell says nothing");
    model.place.a11y_caret = Some((0, 12));
    model.say_caret_reach(0, 17);
    assert_eq!(
        model.said.words.as_deref(),
        Some("Row 2, column 2, High. Yellow highlight")
    );
}

/// Orca 46 reads no text attribute on a caret move, so ↓ onto a highlight says only the
/// words. The reader says the colour once, as the caret enters the highlight, and not on
/// each move inside it.
#[test]
fn a_caret_key_into_a_highlight_says_its_colour_once() {
    use ryn_api::{HighlightColor, PlacedHighlight, RenderBlock, RenderChapter};
    let mut model = model();
    // "two three" (4..13) is a pink highlight over the two lines.
    model.pages.chapters.insert(
        0,
        Arc::new(RenderChapter {
            blocks: vec![RenderBlock::Text(crate::reader::layout::tests::paragraph(
                "one two three four",
                0,
            ))],
            highlights: vec![PlacedHighlight {
                id: "h".into(),
                start: 4,
                end: 13,
                color: HighlightColor::Pink,
                note: None,
            }],
            length: 18,
            ..RenderChapter::default()
        }),
    );
    assert_eq!(model.move_caret(KeyStep::NextWord), CaretMove::Moved);
    assert_eq!(model.said.words.as_deref(), Some("Pink highlight"));
    let serial = model.said.serial;
    // Inside the highlight, and out of it, nothing more.
    model.move_caret(KeyStep::NextWord);
    assert_eq!(model.place.a11y_caret, Some((0, 8)));
    model.move_caret(KeyStep::NextWord);
    assert_eq!(model.said.serial, serial);
    // Back into it, the colour again.
    model.move_caret(KeyStep::PreviousWord);
    assert_eq!(model.said.words.as_deref(), Some("Pink highlight"));
    assert_ne!(model.said.serial, serial);
    // By line: the first line and the second line both hold the highlight.
    let serial = model.said.serial;
    model.place.a11y_caret = Some((0, 0));
    model.move_caret(KeyStep::NextLine);
    assert_eq!(model.place.a11y_caret, Some((0, 8)));
    assert_eq!(model.said.serial, serial);
}

/// Shift with ← and → selects one character, as in a text; Ctrl+Shift+→ selects a word, as
/// the keys of the page say.
#[test]
fn shift_right_and_left_select_one_character() {
    let mut model = model();
    assert!(model.select_by_key(KeyStep::NextCharacter));
    assert_eq!(model.marks.selection, Some(0..1));
    model.select_by_key(KeyStep::NextCharacter);
    assert_eq!(model.marks.selection, Some(0..2));
    model.select_by_key(KeyStep::PreviousCharacter);
    assert_eq!(model.marks.selection, Some(0..1));
    // The word keys still select a word.
    model.select_by_key(KeyStep::NextWord);
    assert_eq!(model.marks.selection, Some(0..3));
}

/// One page of two lines: "shows to a dis-" (0..14), which the layout breaks with a hyphen,
/// and "tance of about" (14..28).
fn broken_model() -> ReaderModel {
    let mut model = model();
    let mut first = line(&[("shows", 0), ("to", 6), ("a", 9), ("dis", 11)]);
    first.hyphen = Some(fragment("-", 14));
    let second = line(&[("tance", 14), ("of", 20), ("about", 23)]);
    model.pages.layouts.insert(
        0,
        Arc::new(ChapterLayout {
            pages: vec![Arc::new(Page {
                lines: vec![first, second],
                start: 0,
                end: 28,
                height: 100.0,
                ..Page::default()
            })],
            complete: true,
        }),
    );
    model
}

/// A line selection ends after the rest of a word that the layout broke with a hyphen
/// ("…shows to a dis"), as ↑ and ↓ read the line with the whole word.
#[test]
fn a_line_selection_ends_after_the_rest_of_a_broken_word() {
    let mut model = broken_model();
    model.select_by_key(KeyStep::NextLine);
    assert_eq!(
        model.marks.selection,
        Some(0..19),
        "\"shows to a distance\""
    );
    model.select_by_key(KeyStep::NextLine);
    assert_eq!(model.marks.selection, Some(0..28));
    // ↓ puts the caret at the start of the next line: after the rest of the word.
    let mut caret = broken_model();
    assert_eq!(caret.move_caret(KeyStep::NextLine), CaretMove::Moved);
    assert_eq!(caret.place.a11y_caret, Some((0, 20)));
}

/// Two pages of one line each: "shows to a dis-" (0..14) ends page 1 with a hyphen of the
/// layout, and "tance of about" (14..28) starts page 2. `pages` pages show.
fn broken_pages_model(pages: usize) -> ReaderModel {
    let mut model = model();
    let mut first = line(&[("shows", 0), ("to", 6), ("a", 9), ("dis", 11)]);
    first.hyphen = Some(fragment("-", 14));
    let second = line(&[("tance", 14), ("of", 20), ("about", 23)]);
    model.pages.layouts.insert(
        0,
        Arc::new(ChapterLayout {
            pages: vec![
                Arc::new(Page {
                    lines: vec![first],
                    start: 0,
                    end: 14,
                    height: 100.0,
                    ..Page::default()
                }),
                Arc::new(Page {
                    lines: vec![second],
                    start: 14,
                    end: 28,
                    height: 100.0,
                    ..Page::default()
                }),
            ],
            complete: true,
        }),
    );
    if let Some(geometry) = model.pages.geometry.as_mut() {
        geometry.pages = pages;
    }
    model
}

/// The screen reader reads "the assiduous atten-" at the end of a page of Pride and
/// Prejudice, and "tions which…" on the next page. The lines of the keys follow the lines
/// of the screen reader: a word that the last line of a page breaks belongs to that line,
/// and the next page starts after it.
#[test]
fn a_word_broken_at_the_end_of_a_page_belongs_to_its_first_line() {
    let mut both = broken_pages_model(2);
    both.select_by_key(KeyStep::NextLine);
    assert_eq!(
        both.marks.selection,
        Some(0..19),
        "\"shows to a distance\" across the two pages"
    );
    both.select_by_key(KeyStep::NextLine);
    assert_eq!(both.marks.selection, Some(0..28));
    // The page after does not show: the line still ends after the rest of the word.
    let mut first_only = broken_pages_model(1);
    first_only.select_by_key(KeyStep::NextLine);
    assert_eq!(first_only.marks.selection, Some(0..19));
    // The page after shows alone: its first line starts after the rest of the word.
    let mut second_only = broken_pages_model(1);
    second_only.place.spread.page = 1;
    second_only.select_by_key(KeyStep::NextLine);
    assert_eq!(second_only.marks.selection, Some(20..28));
}

/// Home, Shift+↓, and Shift+End select two lines, not only the first. Shift+↓ puts the
/// moving end at the end of its line, which stands for the start of the next line, as in a
/// text: Shift+End then selects to the end of that next line. Shift+End at the end of a
/// line that Shift+End reached stays there.
#[test]
fn shift_end_after_shift_down_selects_to_the_end_of_the_next_line() {
    let mut model = model();
    model.select_by_key(KeyStep::NextLine);
    assert_eq!(model.marks.selection, Some(0..7));
    assert!(model.select_by_key(KeyStep::LineEnd));
    assert_eq!(model.marks.selection, Some(0..18));
    // The line after a word that the layout broke with a hyphen starts after that word.
    let mut broken = broken_model();
    broken.select_by_key(KeyStep::NextLine);
    assert_eq!(broken.marks.selection, Some(0..19));
    assert!(broken.select_by_key(KeyStep::LineEnd));
    assert_eq!(broken.marks.selection, Some(0..28));
    // Shift+End twice stays at the end of the line.
    let mut twice = self::model();
    twice.place.a11y_caret = Some((0, 2));
    assert!(twice.select_by_key(KeyStep::LineEnd));
    assert_eq!(twice.marks.selection, Some(2..7));
    assert!(!twice.select_by_key(KeyStep::LineEnd));
    assert_eq!(twice.marks.selection, Some(2..7));
}

/// A selection of the keyboard says a formula in it as the words that the page speaks for
/// it ("d equals 3.57 times the square root of h"), not as its raw text ("d=3.57h").
#[test]
fn the_selection_of_the_keyboard_says_a_formula_as_its_words() {
    use ryn_api::{Formula, Inline, RenderBlock, StyledRun, TextBlock};
    let run = |start: u32, text: &str, formula: Option<u32>| {
        Inline::Text(StyledRun {
            text: text.into(),
            start,
            formula,
            ..StyledRun::default()
        })
    };
    let mut model = model();
    // "of about d=3.57h kilometres.": the formula is offsets 9 to 16.
    model.pages.chapters.insert(
        0,
        Arc::new(ryn_api::RenderChapter {
            blocks: vec![RenderBlock::Text(TextBlock {
                inlines: vec![
                    run(0, "of about ", None),
                    run(9, "d=3.57h", Some(0)),
                    run(16, " kilometres.", None),
                ],
                ..TextBlock::default()
            })],
            length: 28,
            formulas: vec![Formula {
                start: 9,
                end: 16,
                mathml: "<math><mi>d</mi><mo>=</mo><mn>3.57</mn><msqrt><mi>h</mi></msqrt></math>"
                    .into(),
                description: None,
                block: false,
            }],
            ..ryn_api::RenderChapter::default()
        }),
    );
    model.marks.selection = Some(0..28);
    model.marks.key_selection = Some(KeySelection {
        anchor: 0,
        head: 28,
        after_line: false,
    });
    let said = model.spoken_key_selection().unwrap_or_default();
    assert!(said.contains("square root"), "{said}");
    assert!(!said.contains("3.57h"), "{said}");
}

/// After Escape from Find, the caret of the screen reader is at the match, inside its line.
/// ↑ goes to the line before, so that Orca does not say the same line again; the word key
/// back still goes to the start of the word.
#[test]
fn up_with_the_caret_inside_a_line_goes_to_the_line_before() {
    let mut model = model();
    model.place.a11y_caret = Some((0, 15));
    assert_eq!(model.move_caret(KeyStep::PreviousLine), CaretMove::Moved);
    assert_eq!(model.place.a11y_caret, Some((0, 0)));
    model.place.a11y_caret = Some((0, 15));
    assert_eq!(model.move_caret(KeyStep::PreviousWord), CaretMove::Moved);
    assert_eq!(model.place.a11y_caret, Some((0, 14)));
}

/// Say All of Orca ends with its caret after the last character of the chapter. ↑ from
/// there goes to the line before the last line, not to the spread before.
#[test]
fn up_from_the_end_of_the_chapter_goes_to_the_line_before_the_last() {
    let mut model = model();
    model.place.a11y_caret = Some((0, 19));
    assert_eq!(model.move_caret(KeyStep::PreviousLine), CaretMove::Moved);
    assert_eq!(model.place.a11y_caret, Some((0, 0)));
}

/// Shift+← takes one character off the selection: each character of a line is one unit of a
/// character step, the space between two words too.
#[test]
fn a_character_step_takes_the_space_between_two_words() {
    let mut model = model();
    for _ in 0..4 {
        model.select_by_key(KeyStep::NextCharacter);
    }
    assert_eq!(model.marks.selection, Some(0..4), "\"one \" with its space");
    model.select_by_key(KeyStep::NextCharacter);
    assert_eq!(model.marks.selection, Some(0..5));
    model.select_by_key(KeyStep::PreviousCharacter);
    model.select_by_key(KeyStep::PreviousCharacter);
    assert_eq!(
        model.marks.selection,
        Some(0..3),
        "\"t\" goes first, then the space"
    );
}
