use std::sync::Arc;

use ryn_api::{BookId, LibraryId, ReaderBook, ReaderSettings};

use super::*;
use crate::reader::geometry::geometry;
use crate::reader::layout::{ChapterLayout, Fragment, FragmentFont, Line, Page};
use crate::reader::source::Source;
use crate::reader::turn::Direction;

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
        picture: None,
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
        goes_on: false,
        generated: Vec::new(),
    }
}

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

#[test]
fn the_caret_keys_move_the_caret_of_the_screen_reader_by_line_and_by_word() {
    let mut model = model();
    assert_eq!(model.move_caret(KeyStep::NextLine), CaretMove::Moved);
    assert_eq!(model.place.a11y_caret, Some((0, 8)));
    assert_eq!(model.move_caret(KeyStep::NextLine), CaretMove::NextSpread);
    assert_eq!(model.place.a11y_caret, Some((0, 8)));
    assert_eq!(model.move_caret(KeyStep::PreviousWord), CaretMove::Moved);
    assert_eq!(model.place.a11y_caret, Some((0, 4)));
    assert_eq!(model.move_caret(KeyStep::NextWord), CaretMove::Moved);
    assert_eq!(model.place.a11y_caret, Some((0, 8)));
    assert_eq!(model.move_caret(KeyStep::PreviousLine), CaretMove::Moved);
    assert_eq!(model.place.a11y_caret, Some((0, 0)));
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
    model.move_caret(KeyStep::PreviousWord);
    assert_eq!(model.marks.selection, None);
    assert_eq!(model.place.a11y_caret, Some((0, 4)));
    assert!(model.select_by_key(KeyStep::NextWord));
    assert_eq!(model.marks.selection, Some(4..7));
}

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

#[test]
fn home_and_end_move_the_caret_on_its_line_and_select_to_its_ends() {
    let mut model = model();
    assert_eq!(model.move_caret(KeyStep::LineEnd), CaretMove::Moved);
    assert_eq!(model.place.a11y_caret, Some((0, 6)));
    assert_eq!(model.move_caret(KeyStep::LineStart), CaretMove::Moved);
    assert_eq!(model.place.a11y_caret, Some((0, 0)));
    model.place.a11y_caret = Some((0, 15));
    assert_eq!(model.move_caret(KeyStep::LineStart), CaretMove::Moved);
    assert_eq!(model.place.a11y_caret, Some((0, 8)));
    assert_eq!(model.move_caret(KeyStep::LineEnd), CaretMove::Moved);
    assert_eq!(model.place.a11y_caret, Some((0, 17)));
    model.place.a11y_caret = Some((0, 14));
    assert!(model.select_by_key(KeyStep::LineStart));
    assert_eq!(model.marks.selection, Some(8..14));
    assert!(model.select_by_key(KeyStep::LineEnd));
    assert_eq!(model.marks.selection, Some(14..18));
    let mut model = self::model();
    model.place.a11y_caret = Some((0, 14));
    model.move_caret(KeyStep::LineStart);
    assert!(model.select_by_key(KeyStep::NextWord));
    assert_eq!(model.marks.selection, Some(8..13));
}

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
    let serial = model.said.serial;
    model.move_caret(KeyStep::LineEnd);
    assert_eq!(model.said.serial, serial);
}

#[test]
fn a_caret_that_the_screen_reader_puts_in_another_cell_says_the_cell() {
    let mut model = table_model();
    model.place.a11y_caret = Some((0, 1));
    model.say_caret_reach(0, 10);
    assert_eq!(model.said.words.as_deref(), Some("Row 2, column 1, Day"));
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

#[test]
fn a_caret_key_into_a_highlight_says_its_colour_once() {
    use ryn_api::{HighlightColor, PlacedHighlight, RenderBlock, RenderChapter};
    let mut model = model();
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
    model.move_caret(KeyStep::NextWord);
    assert_eq!(model.place.a11y_caret, Some((0, 8)));
    model.move_caret(KeyStep::NextWord);
    assert_eq!(model.said.serial, serial);
    model.move_caret(KeyStep::PreviousWord);
    assert_eq!(model.said.words.as_deref(), Some("Pink highlight"));
    assert_ne!(model.said.serial, serial);
    let serial = model.said.serial;
    model.place.a11y_caret = Some((0, 0));
    model.move_caret(KeyStep::NextLine);
    assert_eq!(model.place.a11y_caret, Some((0, 8)));
    assert_eq!(model.said.serial, serial);
}

#[test]
fn shift_right_and_left_select_one_character() {
    let mut model = model();
    assert!(model.select_by_key(KeyStep::NextCharacter));
    assert_eq!(model.marks.selection, Some(0..1));
    model.select_by_key(KeyStep::NextCharacter);
    assert_eq!(model.marks.selection, Some(0..2));
    model.select_by_key(KeyStep::PreviousCharacter);
    assert_eq!(model.marks.selection, Some(0..1));
    model.select_by_key(KeyStep::NextWord);
    assert_eq!(model.marks.selection, Some(0..3));
}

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
    let mut caret = broken_model();
    assert_eq!(caret.move_caret(KeyStep::NextLine), CaretMove::Moved);
    assert_eq!(caret.place.a11y_caret, Some((0, 20)));
}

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
    let mut first_only = broken_pages_model(1);
    first_only.select_by_key(KeyStep::NextLine);
    assert_eq!(first_only.marks.selection, Some(0..19));
    let mut second_only = broken_pages_model(1);
    second_only.place.spread.page = 1;
    second_only.select_by_key(KeyStep::NextLine);
    assert_eq!(second_only.marks.selection, Some(20..28));
}

#[test]
fn shift_end_after_shift_down_selects_to_the_end_of_the_next_line() {
    let mut model = model();
    model.select_by_key(KeyStep::NextLine);
    assert_eq!(model.marks.selection, Some(0..7));
    assert!(model.select_by_key(KeyStep::LineEnd));
    assert_eq!(model.marks.selection, Some(0..18));
    let mut broken = broken_model();
    broken.select_by_key(KeyStep::NextLine);
    assert_eq!(broken.marks.selection, Some(0..19));
    assert!(broken.select_by_key(KeyStep::LineEnd));
    assert_eq!(broken.marks.selection, Some(0..28));
    let mut twice = self::model();
    twice.place.a11y_caret = Some((0, 2));
    assert!(twice.select_by_key(KeyStep::LineEnd));
    assert_eq!(twice.marks.selection, Some(2..7));
    assert!(!twice.select_by_key(KeyStep::LineEnd));
    assert_eq!(twice.marks.selection, Some(2..7));
}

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

#[test]
fn up_from_the_end_of_the_chapter_goes_to_the_line_before_the_last() {
    let mut model = model();
    model.place.a11y_caret = Some((0, 19));
    assert_eq!(model.move_caret(KeyStep::PreviousLine), CaretMove::Moved);
    assert_eq!(model.place.a11y_caret, Some((0, 0)));
}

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

fn three_lines_model() -> ReaderModel {
    let mut model = model();
    let mut second = line(&[("shows", 8), ("a", 14), ("dis", 16)]);
    second.hyphen = Some(fragment("-", 19));
    model.pages.layouts.insert(
        0,
        Arc::new(ChapterLayout {
            pages: vec![Arc::new(Page {
                lines: vec![
                    line(&[("one", 0), ("two", 4)]),
                    second,
                    line(&[("tance", 19), ("of", 25), ("four", 28)]),
                ],
                start: 0,
                end: 32,
                height: 100.0,
                ..Page::default()
            })],
            complete: true,
        }),
    );
    model
}

#[test]
fn up_after_a_turn_back_reads_the_line_before_a_line_that_starts_with_the_rest_of_a_word() {
    let mut model = three_lines_model();
    let spread = model.place.spread;
    model.put_caret_at_end(spread, false);
    assert_eq!(model.move_caret(KeyStep::PreviousLine), CaretMove::Moved);
    assert_eq!(model.place.a11y_caret, Some((0, 8)), "\"shows a distance\"");
    model.put_caret_at_end(spread, false);
    assert_eq!(model.place.a11y_caret, Some((0, 25)), "\"of four\"");
}

#[test]
fn a_turn_back_by_word_puts_the_caret_at_the_start_of_a_word_that_two_lines_share() {
    let mut model = broken_model();
    let mut only_the_rest = ChapterLayout::clone(&model.pages.layouts[&0]);
    Arc::make_mut(&mut only_the_rest.pages[0]).lines[1] = line(&[("tance", 14)]);
    model.pages.layouts.insert(0, Arc::new(only_the_rest));
    let spread = model.place.spread;
    model.put_caret_at_end(spread, true);
    assert_eq!(model.move_caret(KeyStep::PreviousWord), CaretMove::Moved);
    assert_eq!(model.place.a11y_caret, Some((0, 9)), "\"a\"");
}

fn second_chapter_model() -> ReaderModel {
    let mut model = model();
    model.doc.book.chapters = vec!["a".into(), "b".into()];
    model.doc.book.chapter_lengths = vec![18, 18];
    let layout = model.pages.layouts[&0].clone();
    model.pages.layouts.insert(1, layout);
    model.place.spread.chapter = 1;
    model.place.a11y_caret = Some((1, 0));
    model
}

fn turn(model: &mut ReaderModel, direction: Direction) -> SpreadRef {
    let to = model.turn_destination(direction, None).expect("a spread");
    model.begin_turn(to, direction, std::time::Instant::now());
    to
}

fn frame(model: &mut ReaderModel) {
    let geometry = model.pages.geometry.expect("a geometry");
    model.update_spread_layouts(geometry, &crate::reader::layout::tests::FakeMeasure);
}

#[test]
fn up_at_the_start_of_a_chapter_puts_the_caret_at_the_end_of_the_chapter_before() {
    for (by_word, step, last, before) in [
        (false, KeyStep::PreviousLine, 8, 0),
        (true, KeyStep::PreviousWord, 14, 8),
    ] {
        let mut model = second_chapter_model();
        assert_eq!(model.move_caret(step), CaretMove::PreviousSpread);
        let to = turn(&mut model, Direction::Backward);
        model.put_caret_at_end(to, by_word);
        frame(&mut model);
        model.finish_turn();
        assert_eq!(model.place.a11y_caret, Some((0, last)));
        assert_eq!(model.move_caret(step), CaretMove::Moved);
        assert_eq!(model.place.a11y_caret, Some((0, before)));
        frame(&mut model);
        assert_eq!(model.place.a11y_caret, Some((0, before)));
    }
}

#[test]
fn the_caret_goes_to_the_end_of_a_chapter_that_loads_after_the_turn() {
    let turned_back = || {
        let mut model = second_chapter_model();
        let first = model.pages.layouts.remove(&0).expect("a layout");
        let to = turn(&mut model, Direction::Backward);
        model.put_caret_at_end(to, false);
        frame(&mut model);
        model.finish_turn();
        frame(&mut model);
        (model, first)
    };
    let (mut model, first) = turned_back();
    model.pages.layouts.insert(0, first);
    frame(&mut model);
    assert_eq!(model.place.a11y_caret, Some((0, 8)));
    let (mut left, first) = turned_back();
    left.go_to(0, 0);
    left.pages.layouts.insert(0, first);
    frame(&mut left);
    assert_eq!(left.place.a11y_caret, None, "a jump sets its own caret");
}

#[test]
fn an_empty_selection_of_the_keyboard_ends_with_a_turn_a_jump_and_a_scroll() {
    let mut turned = broken_pages_model(1);
    turned.select_by_key(KeyStep::LineStart);
    turn(&mut turned, Direction::Forward);
    turned.finish_turn();
    turned.select_by_key(KeyStep::NextLine);
    assert_eq!(turned.marks.selection, Some(20..28), "after a turn");

    let mut jumped = second_chapter_model();
    jumped.place.a11y_caret = Some((1, 14));
    jumped.select_by_key(KeyStep::NextWord);
    jumped.select_by_key(KeyStep::PreviousWord);
    jumped.go_to(0, 0);
    frame(&mut jumped);
    jumped.select_by_key(KeyStep::NextCharacter);
    assert_eq!(jumped.marks.selection, Some(0..1), "after a jump");

    let mut scrolled = model();
    scrolled.place.a11y_caret = Some((0, 8));
    scrolled.select_by_key(KeyStep::LineStart);
    scrolled.place.a11y_caret = None;
    scrolled.leave_place();
    scrolled.select_by_key(KeyStep::NextWord);
    assert_eq!(scrolled.marks.selection, Some(0..3), "after a scroll");
}

#[test]
fn an_empty_selection_of_the_keyboard_keeps_its_start_on_the_same_pages() {
    let mut model = model();
    model.place.a11y_caret = Some((0, 8));
    model.select_by_key(KeyStep::NextWord);
    model.select_by_key(KeyStep::PreviousWord);
    assert_eq!(model.marks.selection, None);
    model.select_by_key(KeyStep::PreviousWord);
    assert_eq!(model.marks.selection, Some(4..8));
}

#[test]
fn shift_down_in_a_table_over_two_pages_stops_at_the_end_of_the_line_of_the_cell() {
    use crate::reader::layout::tests::{FakeMeasure, chapter, table};
    let left = format!("Monday Monday so {}", ["unaccountableness"; 12].join(" "));
    let right = format!("Friday {}", ["incomprehensibility"; 12].join(" "));
    let config = crate::reader::layout::LayoutConfig {
        width: 100.0,
        height: 60.0,
        font_size: 10.0,
        line_spacing: 1.5,
        hyphenate: true,
        scroll: false,
    };
    let row = chapter(vec![table(&[&left, &right])]);
    let layout = crate::reader::layout::paginate(&row, &config, &FakeMeasure);
    let cell = left.chars().count() as u32;
    let line = layout.pages[0]
        .lines
        .iter()
        .rfind(|line| line.fragments[0].start < cell)
        .expect("a line of the first cell");
    assert!(line.hyphen.is_some(), "{line:?}");
    let end = line.fragments.last().map(Fragment::end);
    let mut model = model();
    model.pages.layouts.insert(0, Arc::new(layout));
    let mut ends = Vec::new();
    while model.select_by_key(KeyStep::NextLine) {
        ends.push(model.marks.selection.clone().map(|range| range.end));
    }
    assert!(ends.contains(&end), "{end:?} is not in {ends:?}");
}
