use super::*;

#[test]
fn a_quote_is_cut_at_a_word_boundary() {
    assert_eq!(quote("gave up", QUOTE_LENGTH), "gave up");
    assert_eq!(
        quote("well wadded with stupidity.", QUOTE_LENGTH),
        "well wadded with…"
    );
    assert_eq!(
        quote("However, Dorothea was crying", QUOTE_LENGTH),
        "However, Dorothea…"
    );
    assert_eq!(
        quote("abcd efgh ijkl mnop qrst", 19),
        "abcd efgh ijkl mnop…"
    );
    assert_eq!(quote("one, two, three, four, five", 10), "one, two…");
    assert_eq!(quote("incomprehensibilities", 10), "incomprehe…");
    assert_eq!(quote("quickest\n\nof us", QUOTE_LENGTH), "quickest of us");
}

#[test]
fn a_quote_without_word_spaces_keeps_its_length() {
    let text = format!("1 {}", "字".repeat(40));
    assert_eq!(
        quote(&text, QUOTE_LENGTH),
        format!("1 {}…", "字".repeat(QUOTE_LENGTH - 2))
    );
    assert_eq!(
        quote_end(&format!("{} 1", "字".repeat(40)), QUOTE_LENGTH),
        format!("…{} 1", "字".repeat(QUOTE_LENGTH - 2))
    );
}

#[test]
fn the_menu_of_a_selection_offers_highlight_copy_and_find() {
    let target = MenuTarget::Selection(3..9);
    assert_eq!(
        menu_items(&target, 2),
        [
            Some(MenuItem::LookUp(0)),
            Some(MenuItem::LookUp(1)),
            None,
            Some(MenuItem::Highlight),
            Some(MenuItem::AddNote),
            None,
            Some(MenuItem::Copy),
            Some(MenuItem::Find),
        ]
    );
    assert_eq!(menu_items(&target, 0)[0], Some(MenuItem::Highlight));
}

#[test]
fn the_menu_of_a_highlight_ends_with_delete() {
    let target = |has_note| MenuTarget::Highlight {
        id: "h".into(),
        range: 3..9,
        has_note,
    };
    assert_eq!(
        menu_items(&target(false), 1),
        [
            Some(MenuItem::LookUp(0)),
            None,
            Some(MenuItem::AddNote),
            Some(MenuItem::Copy),
            Some(MenuItem::Find),
            None,
            Some(MenuItem::DeleteHighlight),
        ]
    );
    assert_eq!(menu_items(&target(true), 0)[0], Some(MenuItem::EditNote));
    assert_eq!(target(true).range(), 3..9);
}

#[test]
fn private_reading_menus_change_nothing() {
    let selection = without_changes(menu_items(&MenuTarget::Selection(0..4), 1));
    assert_eq!(
        selection,
        [
            Some(MenuItem::LookUp(0)),
            None,
            Some(MenuItem::Copy),
            Some(MenuItem::Find)
        ]
    );
    let highlight = MenuTarget::Highlight {
        id: "h".into(),
        range: 0..4,
        has_note: true,
    };
    let items = without_changes(menu_items(&highlight, 0));
    assert_eq!(items, [Some(MenuItem::Copy), Some(MenuItem::Find)]);
}

mod whole_words {
    use std::sync::Arc;

    use ryn_api::{BookId, LibraryId, ReaderBook, ReaderSettings, ReadingView};

    use crate::reader::geometry::geometry;
    use crate::reader::layout::{ChapterLayout, Fragment, FragmentFont, Line, Page};
    use crate::reader::model::ReaderModel;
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
            picture: None,
        }
    }

    fn page(words: &[(&str, u32)], start: u32, end: u32) -> Arc<Page> {
        Arc::new(Page {
            lines: vec![Line {
                top: 0.0,
                height: 20.0,
                baseline: 16.0,
                fragments: words.iter().map(|&(w, s)| fragment(w, s)).collect(),
                marker: None,
                hyphen: None,
                goes_on: false,
                generated: Vec::new(),
            }],
            start,
            end,
            height: 100.0,
            ..Page::default()
        })
    }

    fn model() -> ReaderModel {
        let book = ReaderBook {
            opened_from_device: None,
            book: BookId(1),
            title: "A book".into(),
            chapters: vec!["a".into(), "b".into()],
            chapter_lengths: vec![100, 100],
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
                pages: vec![
                    page(&[("one", 0), ("two", 4)], 0, 8),
                    page(&[("three", 8)], 8, 14),
                    page(&[("four", 14)], 14, 18),
                ],
                complete: true,
            }),
        );
        model
    }

    fn show_pages(model: &mut ReaderModel, pages: usize) {
        let mut shown = geometry(1280.0, 694.0, &ReaderSettings::default(), false);
        shown.scroll = false;
        shown.pages = pages;
        model.pages.geometry = Some(shown);
    }

    #[test]
    fn the_pages_of_the_spread_widen_a_range_to_whole_words() {
        let mut model = model();
        assert_eq!(model.whole_words(0, 5..6), 5..6);
        show_pages(&mut model, 1);
        assert_eq!(model.whole_words(0, 5..6), 4..7);
        assert_eq!(model.whole_words(0, 9..10), 9..10);
        assert_eq!(model.whole_words(1, 5..6), 5..6);
        show_pages(&mut model, 2);
        assert_eq!(model.whole_words(0, 9..10), 8..13);
        let shown: Vec<(u32, u32)> = model
            .shown_layout_pages()
            .iter()
            .map(|(chapter, page)| (*chapter, page.start))
            .collect();
        assert_eq!(shown, vec![(0, 0), (0, 8)]);
    }

    #[test]
    fn the_word_of_a_right_click_leaves_out_the_punctuation_at_its_ends() {
        let mut model = model();
        model.pages.layouts.insert(
            0,
            Arc::new(ChapterLayout {
                pages: vec![page(
                    &[("any", 0), ("partickler,", 4), ("“so”", 16), ("—", 21)],
                    0,
                    22,
                )],
                complete: true,
            }),
        );
        show_pages(&mut model, 1);
        assert_eq!(model.whole_words(0, 6..7), 4..15);
        assert_eq!(model.bare_word(0, 6..7), 4..14);
        assert_eq!(model.bare_word(0, 17..18), 17..19);
        assert_eq!(model.bare_word(0, 21..22), 21..22);
        assert_eq!(model.bare_word(1, 6..7), 6..7);
    }

    #[test]
    fn the_word_of_a_right_click_keeps_the_marks_of_its_last_letter() {
        let mut model = model();
        show_pages(&mut model, 1);
        for (word, end) in [
            ("தமிழ்,", 5),
            ("“नमन्”", 5),
            ("cafe\u{301}.", 5),
            ("e\u{301}\u{323}", 3),
            ("so”", 2),
        ] {
            model.pages.layouts.insert(
                0,
                Arc::new(ChapterLayout {
                    pages: vec![page(&[(word, 0)], 0, 9)],
                    complete: true,
                }),
            );
            let start = u32::from(word.starts_with('“'));
            assert_eq!(model.bare_word(0, 1..2), start..end, "{word}");
        }
    }

    #[test]
    fn a_right_click_in_japanese_takes_one_character_and_a_latin_word_whole() {
        let mut model = model();
        show_pages(&mut model, 1);
        let mut bare_word = |words: &[(&str, u32)], at: u32| {
            model.pages.layouts.insert(
                0,
                Arc::new(ChapterLayout {
                    pages: vec![page(words, 0, 9)],
                    complete: true,
                }),
            );
            model.bare_word(0, at..at + 1)
        };
        let weather = [("今", 0), ("日", 1), ("は", 2), ("天", 3), ("気。", 4)];
        assert_eq!(bare_word(&weather, 3), 3..4);
        assert_eq!(bare_word(&weather, 4), 4..5);
        assert_eq!(bare_word(&weather, 5), 5..6);
        let coffee = [("コー", 0), ("ヒー", 2)];
        assert_eq!(bare_word(&coffee, 0), 0..1);
        assert_eq!(bare_word(&coffee, 3), 3..4);
        let marked = [("か\u{3099}", 0), ("く", 2)];
        assert_eq!(bare_word(&marked, 0), 0..2);
        let mixed = [("私", 0), ("は", 1), ("Readwyn", 2), ("を", 9)];
        assert_eq!(bare_word(&mixed, 4), 2..9);
    }

    #[test]
    fn the_view_scroll_widens_with_the_pages_at_the_ends_of_the_range() {
        let mut model = model();
        model.doc.settings.view = ReadingView::Scroll;
        assert_eq!(model.whole_words(0, 9..10), 8..13);
        assert_eq!(model.whole_words(0, 1..16), 0..18);
    }

    #[test]
    fn a_drag_selects_the_pressed_word_and_whole_words() {
        let mut model = model();
        show_pages(&mut model, 1);
        model.select_drag(0, Some(1), 1, 5);
        assert_eq!(model.marks.selection, Some(0..7));
        model.select_drag(0, Some(5), 5, 1);
        assert_eq!(model.marks.selection, Some(0..7));
        model.select_drag(0, None, 3, 3);
        assert_eq!(model.marks.selection, None);
    }

    #[test]
    fn a_drag_stays_in_the_chapter_of_its_press() {
        let mut model = model();
        model.place.pressed_chapter = Some(1);
        assert_eq!(model.in_text_chapter(1, 42), 42);
        assert_eq!(model.in_text_chapter(0, 42), 0);
        assert_eq!(model.in_text_chapter(2, 42), 100);
        model.place.pressed_chapter = None;
        assert_eq!(model.in_text_chapter(0, 42), 42);
        assert_eq!(model.in_text_chapter(1, 42), 18);
    }

    #[test]
    fn a_drag_past_a_chapter_that_ends_with_hidden_text_ends_at_the_last_shown_word() {
        let mut model = model();
        model.doc.settings.view = ReadingView::Scroll;
        let past = model.in_text_chapter(1, 0);
        model.select_drag(0, Some(9), 9, past);
        assert_eq!(model.marks.selection, Some(8..18));
        let below = model.scroll_drag_end(700.0, 52.0, 600.0).expect("the end");
        model.select_drag(0, Some(9), 9, below);
        assert_eq!(model.marks.selection, Some(8..18));
    }

    #[test]
    fn a_drag_past_a_chapter_takes_the_longer_cell_that_ends_on_an_earlier_page() {
        let mut model = model();
        model.pages.layouts.insert(
            0,
            Arc::new(ChapterLayout {
                pages: vec![
                    page(&[("left", 0), ("right", 10)], 0, 15),
                    page(&[("rest", 5)], 5, 9),
                ],
                complete: true,
            }),
        );
        assert_eq!(model.in_text_chapter(1, 0), 15);
    }

    #[test]
    fn a_scroll_drag_out_of_the_view_reaches_the_edge_of_a_chapter_that_it_shows() {
        let model = model();
        assert!(model.drag_at_chapter_edge(-1.0, 600.0));
        assert!(model.drag_at_chapter_edge(1.0, 600.0));
        assert_eq!(model.scroll_drag_end(10.0, 52.0, 600.0), Some(0));
        assert_eq!(model.scroll_drag_end(300.0, 52.0, 600.0), None);
        assert_eq!(model.scroll_drag_end(700.0, 52.0, 600.0), Some(18));
    }

    #[test]
    fn a_scroll_drag_under_the_view_waits_while_the_chapter_is_not_laid_out() {
        let mut model = model();
        model.place.pressed_chapter = Some(1);
        assert!(!model.drag_at_chapter_edge(1.0, 600.0));
        assert_eq!(model.scroll_drag_end(700.0, 52.0, 600.0), None);
    }
}

#[test]
fn each_menu_item_acts_on_its_target() {
    let selection = || MenuTarget::Selection(4..9);
    let highlight = || MenuTarget::Highlight {
        id: "h".into(),
        range: 4..9,
        has_note: false,
    };
    for target in [selection(), highlight()] {
        assert_eq!(
            menu_action(MenuItem::LookUp(1), target.clone()),
            Some(MenuAction::LookUp(1))
        );
        assert_eq!(
            menu_action(MenuItem::Copy, target.clone()),
            Some(MenuAction::Copy)
        );
        assert_eq!(menu_action(MenuItem::Find, target), Some(MenuAction::Find));
    }
    assert_eq!(
        menu_action(MenuItem::Highlight, selection()),
        Some(MenuAction::Highlight {
            range: 4..9,
            edit: false
        })
    );
    assert_eq!(
        menu_action(MenuItem::AddNote, selection()),
        Some(MenuAction::Highlight {
            range: 4..9,
            edit: true
        })
    );
    for item in [MenuItem::AddNote, MenuItem::EditNote] {
        assert_eq!(
            menu_action(item, highlight()),
            Some(MenuAction::EditNote("h".into()))
        );
    }
    assert_eq!(
        menu_action(MenuItem::DeleteHighlight, highlight()),
        Some(MenuAction::DeleteHighlight("h".into()))
    );
    assert_eq!(menu_action(MenuItem::Highlight, highlight()), None);
    assert_eq!(menu_action(MenuItem::EditNote, selection()), None);
    assert_eq!(menu_action(MenuItem::DeleteHighlight, selection()), None);
}

#[test]
fn a_private_menu_drops_the_items_that_change_a_highlight() {
    let target = MenuTarget::Selection(0..4);
    assert_eq!(shown_menu_items(&target, 1, false), menu_items(&target, 1));
    assert_eq!(
        shown_menu_items(&target, 1, true),
        without_changes(menu_items(&target, 1))
    );
}

#[test]
fn the_menu_of_a_highlight_marks_the_last_reading() {
    let ranges = [2..9, 5..9];
    let highlight = MenuTarget::Highlight {
        id: "h".into(),
        range: 0..12,
        has_note: false,
    };
    assert_eq!(marked_range(&highlight, &ranges), Some(5..9));
    assert_eq!(marked_range(&highlight, &[]), None);
    assert_eq!(marked_range(&MenuTarget::Selection(0..12), &ranges), None);
}

#[test]
fn the_menu_labels_quote_the_text() {
    assert_eq!(look_up_label("ardent"), "Look up “ardent”");
    assert_eq!(find_label("ardent"), "Find “ardent” in the book");
}

#[test]
fn the_menu_says_the_words_that_it_acts_on() {
    let selection = MenuTarget::Selection(0..40);
    assert_eq!(
        spoken_menu(
            &selection,
            "It is a truth universally acknowledged",
            None,
            None
        ),
        "Selection: “It is a truth universally acknowledged”"
    );
    let highlight = MenuTarget::Highlight {
        id: "h".into(),
        range: 0..12,
        has_note: false,
    };
    assert_eq!(
        spoken_menu(&highlight, "06:58", None, None),
        "Highlight, no note: “06:58”"
    );
}

#[test]
fn the_menu_says_the_colour_of_a_highlight_and_both_ends_of_a_long_text() {
    let highlight = MenuTarget::Highlight {
        id: "h".into(),
        range: 0..12,
        has_note: false,
    };
    assert_eq!(
        spoken_menu(&highlight, "06:58", Some(HighlightColor::Pink), None),
        "Pink highlight, no note: “06:58”"
    );
    let sentence = "I went to the woods because I wished to live deliberately, to front only \
                    the essential facts of life, and see if I could not learn what it had to \
                    teach, and not, when I came to die, discover that I had not lived.";
    let selection = MenuTarget::Selection(0..200);
    assert_eq!(
        spoken_menu(&selection, sentence, None, None),
        "Selection from “I went to the woods because I…” to “…discover that I had not lived.”"
    );
}

#[test]
fn the_menu_of_a_highlight_says_its_note_or_that_it_has_none() {
    let highlight = MenuTarget::Highlight {
        id: "h".into(),
        range: 0..18,
        has_note: true,
    };
    assert_eq!(
        spoken_menu(
            &highlight,
            "My dear Mr. Bennet",
            Some(HighlightColor::Green),
            Some("Mrs. Bennet starts the plot."),
        ),
        "Green highlight: “My dear Mr. Bennet”, with the note “Mrs. Bennet starts the plot.”"
    );
    let long = "word ".repeat(60);
    let said = spoken_menu(
        &highlight,
        "My dear Mr. Bennet",
        Some(HighlightColor::Green),
        Some(&long),
    );
    assert!(said.ends_with("…”"), "a long note is cut: {said}");
    assert_eq!(
        spoken_menu(
            &highlight,
            "My dear Mr. Bennet",
            Some(HighlightColor::Green),
            Some("  ")
        ),
        "Green highlight, no note: “My dear Mr. Bennet”"
    );
    let selection = MenuTarget::Selection(0..18);
    assert_eq!(
        spoken_menu(&selection, "My dear Mr. Bennet", None, Some("A note")),
        "Selection: “My dear Mr. Bennet”"
    );
}

#[test]
fn the_name_of_a_highlight_without_a_note_does_not_end_with_it() {
    let highlight = MenuTarget::Highlight {
        id: "h".into(),
        range: 0..200,
        has_note: false,
    };
    let sentence = "I went to the woods because I wished to live deliberately, to front only \
                    the essential facts of life, and see if I could not learn what it had to \
                    teach, and not, when I came to die, discover that I had not lived.";
    let said = spoken_menu(&highlight, sentence, Some(HighlightColor::Yellow), None);
    assert_eq!(
        said,
        "Yellow highlight, no note, from “I went to the woods because I…” to “…discover that I \
         had not lived.”"
    );
    let short = spoken_menu(
        &highlight,
        "Gulls settled on the gallery rail",
        Some(HighlightColor::Yellow),
        None,
    );
    assert_eq!(
        short,
        "Yellow highlight, no note: “Gulls settled on the gallery rail”"
    );
    assert!(!short.ends_with("no note"));
}
