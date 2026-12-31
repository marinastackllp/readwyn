use crate::common;
use crate::common::speech_of_a_word::with_two_readings;
use crate::reader_last_pictures::{PLATE, open_book};

use common::*;
use gpui::TestAppContext;
use ryn_api::ReadingView;
use ryn_view::reader::keyselect::KeyStep;
use std::ops::Range;

/// The words of the menu, of a drag, and of the caret are `words`.
fn has_words(body: &str, words: &[Range<u32>]) {
    let mut cx = TestAppContext::single();
    let fake = with_two_readings();
    let (view, vcx) = open_book(&mut cx, fake, (0, body), ReadingView::Pages, (900., 900.));
    update_reader(&view, vcx, |r, _, _| {
        r.model.place.a11y_caret = Some((0, 0));
        for (n, word) in words.iter().enumerate() {
            assert_eq!(r.model.caret_word(), Some(word.clone()), "{body}: caret");
            for at in word.clone() {
                assert_eq!(r.model.bare_word(0, at..at + 1), *word, "{body}: menu");
            }
            r.model
                .select_drag(0, Some(word.end - 1), word.end - 1, word.end - 1);
            assert_eq!(r.model.marks.selection, Some(word.clone()), "{body}: drag");
            r.model.marks.selection = None;
            if n + 1 < words.len() {
                r.model.move_caret(KeyStep::NextWord);
            }
        }
    });
}

fn capital(style: &str) -> String {
    format!("<p><span style=\"font-size:3em;{style}\">T</span>he first words.</p>")
}

const THE_FIRST: [Range<u32>; 2] = [0..3, 4..9];

#[test]
fn a_floating_first_letter_is_a_part_of_its_word() {
    has_words(&capital("float:left"), &THE_FIRST);
    has_words(&capital("float:left;display:block"), &THE_FIRST);
}

#[test]
fn a_first_letter_in_a_box_of_the_line_is_a_part_of_its_word() {
    has_words(&capital("display:inline-block"), &THE_FIRST);
    let style = "<style>p::first-letter { float: left; font-size: 3em }</style>";
    has_words(&format!("{style}<p>The first words.</p>"), &THE_FIRST);
}

#[test]
fn a_first_letter_in_a_table_is_a_part_of_its_word() {
    let cell = capital("float:left;display:block").replace('.', "");
    let table = format!("<table><tr><td>{cell}</td><td>Next</td></tr></table>");
    has_words(&table, &[0..3, 4..9, 10..15, 16..20]);
}

#[test]
fn a_first_letter_before_small_capitals_is_a_part_of_its_word() {
    let small = "<span style=\"font-variant:small-caps\">he first</span>";
    let body = capital("float:left;display:block").replace("he first", small);
    has_words(&body, &THE_FIRST);
}

#[test]
fn a_first_letter_after_a_quote_mark_is_a_part_of_its_word() {
    let capital = capital("float:left;display:block");
    for body in [
        capital.replace("<p>", "<p>“"),
        capital.replace(">T<", ">“T<"),
    ] {
        let mut cx = TestAppContext::single();
        let fake = with_two_readings();
        let (view, vcx) = open_book(&mut cx, fake, (0, &body), ReadingView::Pages, (900., 900.));
        update_reader(&view, vcx, |r, _, _| {
            assert_eq!(r.model.bare_word(0, 3..4), 1..4, "{body}");
            r.model.select_drag(0, Some(3), 3, 3);
            assert_eq!(r.model.marks.selection, Some(0..4), "{body}");
        });
    }
}

#[test]
fn a_box_in_a_word_does_not_divide_it() {
    let word = "<p>ex<span style=\"display:inline-block\">tra</span>ordinary words</p>";
    has_words(word, &[0..13, 14..19]);
}

#[test]
fn a_picture_as_the_first_letter_is_no_letter_of_the_word() {
    let picture = PLATE.replace("<div>", "").replace("</div>", "");
    has_words(&format!("<p>{picture}he first words.</p>"), &[0..2, 3..8]);
}

#[test]
fn two_blocks_without_a_space_between_them_have_two_words() {
    let two = [0..5, 6..12];
    has_words("<p>First</p><p>Second</p>", &two);
    has_words("<div>First</div><div>Second</div>", &two);
}

#[test]
fn two_lines_or_cells_without_a_space_between_them_have_two_words() {
    let two = [0..5, 6..12];
    has_words("<p>First<br/>Second</p>", &two);
    has_words(
        "<table><tr><td>First</td><td>Second</td></tr></table>",
        &two,
    );
}
