use super::mark::{mark_overhang_after, mark_row};
use super::*;

#[test]
fn a_kept_range_stays_in_the_new_text() {
    assert_eq!(kept_range("one\ntwo three", 6..6), 6..6);
    assert_eq!(kept_range("one", 6..9), 3..3);
    assert_eq!(kept_range("one two", 2..5), 2..5);
    // Inside a Tamil letter: the boundary before it.
    let tamil = "அறம்";
    assert_eq!(kept_range(tamil, 4..4), 3..3);
}

#[test]
fn line_breaks_are_drawn_as_spaces_and_offsets_stay_valid() {
    let text = "First line.\nSecond line.\r\nஅறம்";
    let shown = display_text(text);
    assert!(!shown.contains(['\n', '\r']));
    assert_eq!(shown.len(), text.len());
    assert_eq!(&shown[..11], "First line.");
    assert_eq!(display_text("plain").as_ref(), "plain");
}

#[test]
fn line_start_and_end_find_the_hard_line_around_an_offset() {
    let text = "one\ntwo words\n\nஅறம்";
    assert_eq!(line_start(text, 0), 0);
    assert_eq!(line_end(text, 0), 3);
    assert_eq!(line_start(text, 6), 4);
    assert_eq!(line_end(text, 6), 13);
    assert_eq!(line_start(text, 14), 14);
    assert_eq!(line_end(text, 14), 14);
    assert_eq!(line_start(text, text.len()), 15);
    assert_eq!(line_end(text, 15), text.len());
}

#[test]
fn double_click_selects_the_word_under_the_pointer() {
    let text = "Fear is the mind-killer. அறம் என்பது";
    let word = |at| &text[word_range(text, at)];
    assert_eq!(word(0), "Fear");
    assert_eq!(word(3), "Fear");
    assert_eq!(word(4), " ");
    assert_eq!(word(13), "mind");
    assert_eq!(word(16), "-");
    assert_eq!(word(20), "killer");
    assert_eq!(word(23), ".");
    // Tamil letters and vowel signs make one word.
    let tamil = text.find("அறம்").unwrap();
    assert_eq!(word(tamil + 3), "அறம்");
    assert_eq!(word(text.len()), "என்பது");
    assert_eq!(&""[word_range("", 0)], "");
}

#[test]
fn triple_click_selects_the_line() {
    let text = "First paragraph.\nSecond paragraph here.\nThird.";
    let second = text.find("here").unwrap();
    assert_eq!(
        &text[line_range(text, second, true)],
        "Second paragraph here."
    );
    assert_eq!(&text[line_range(text, 0, true)], "First paragraph.");
    assert_eq!(line_range(text, second, false), 0..text.len());
}

#[test]
fn the_text_menu_offers_what_the_field_allows() {
    use MenuCommand::*;
    let names = |items: Vec<(MenuCommand, bool)>| -> Vec<(MenuCommand, bool)> { items };
    assert_eq!(
        names(menu_items(false, true, true)),
        [(Cut, true), (Copy, true), (Paste, true), (SelectAll, true)]
    );
    assert_eq!(
        names(menu_items(false, false, false)),
        [
            (Cut, false),
            (Copy, false),
            (Paste, false),
            (SelectAll, true)
        ]
    );
    assert_eq!(
        names(menu_items(true, true, true)),
        [(Copy, true), (SelectAll, true)]
    );
}

#[test]
fn option_arrows_move_over_whole_words_and_skip_punctuation() {
    let text = "Fear is the mind-killer. அறம் என்பது";
    let at = |s: &str| text.find(s).unwrap();
    let end_of = |s: &str| at(s) + s.len();
    assert_eq!(word_left(text, text.len()), at("என்பது"));
    assert_eq!(word_left(text, at("என்பது")), at("அறம்"));
    assert_eq!(word_left(text, at("killer") + 3), at("killer"));
    assert_eq!(word_left(text, at("killer")), at("mind"));
    assert_eq!(word_left(text, 4), 0);
    assert_eq!(word_left(text, 0), 0);
    assert_eq!(word_right(text, 0), 4);
    assert_eq!(word_right(text, 4), end_of("is"));
    assert_eq!(word_right(text, at("mind")), end_of("mind"));
    assert_eq!(word_right(text, end_of("mind")), end_of("killer"));
    assert_eq!(word_right(text, end_of("killer")), end_of("அறம்"));
    assert_eq!(word_right(text, text.len()), text.len());
    assert_eq!(word_left("one\ntwo", 4), 0);
    assert_eq!(word_right("one\n\ntwo", 3), 8);
}

#[test]
fn text_fields_take_the_macos_editing_keys() {
    let bound: Vec<(String, &str)> = bindings()
        .iter()
        .map(|b| {
            let keys: Vec<String> = b.keystrokes().iter().map(|k| k.unparse()).collect();
            (keys.join(" "), b.action().name())
        })
        .collect();
    let expected = [
        ("alt-left", "text_input::WordLeft"),
        ("alt-right", "text_input::WordRight"),
        ("alt-shift-left", "text_input::SelectWordLeft"),
        ("alt-shift-right", "text_input::SelectWordRight"),
        ("cmd-left", "text_input::Home"),
        ("cmd-right", "text_input::End"),
        ("ctrl-a", "text_input::Home"),
        ("ctrl-e", "text_input::End"),
        ("cmd-shift-left", "text_input::SelectToLineStart"),
        ("cmd-shift-right", "text_input::SelectToLineEnd"),
        ("cmd-up", "text_input::DocumentStart"),
        ("cmd-down", "text_input::DocumentEnd"),
        ("cmd-shift-up", "text_input::SelectToDocumentStart"),
        ("cmd-shift-down", "text_input::SelectToDocumentEnd"),
        ("alt-backspace", "text_input::DeleteWordLeft"),
        ("alt-delete", "text_input::DeleteWordRight"),
        ("cmd-backspace", "text_input::DeleteToLineStart"),
        ("cmd-delete", "text_input::DeleteToLineEnd"),
        ("ctrl-k", "text_input::DeleteToLineEnd"),
        ("cmd-enter", "text_input::SubmitAlways"),
    ];
    for (mac, action) in expected {
        let Some(keys) = crate::keys::keystroke(mac) else {
            continue;
        };
        let keys = gpui::Keystroke::parse(&keys).unwrap().unparse();
        assert!(
            bound.iter().any(|(k, a)| *k == keys && *a == action),
            "{keys} is bound to {action}"
        );
    }
}

/// The text fields on Linux (`docs/platforms/linux.md`, "Shortcuts"): Ctrl+← and Ctrl+→ move by
/// a word, Ctrl+Backspace deletes a word, Home and End go to the line start and end,
/// Ctrl+Home and Ctrl+End to the text start and end, and Ctrl+A selects all. Ctrl+E
/// and Ctrl+K are not keys of the text fields.
#[cfg(target_os = "linux")]
#[test]
fn text_fields_take_the_linux_editing_keys() {
    let bound: Vec<(String, &str)> = bindings()
        .iter()
        .map(|b| {
            let keys: Vec<String> = b.keystrokes().iter().map(|k| k.unparse()).collect();
            (keys.join(" "), b.action().name())
        })
        .collect();
    let has = |keys: &str, action: &str| {
        let keys = gpui::Keystroke::parse(keys).unwrap().unparse();
        bound.iter().any(|(k, a)| *k == keys && *a == action)
    };
    for (keys, action) in [
        ("ctrl-left", "text_input::WordLeft"),
        ("ctrl-right", "text_input::WordRight"),
        ("ctrl-shift-left", "text_input::SelectWordLeft"),
        ("ctrl-backspace", "text_input::DeleteWordLeft"),
        ("home", "text_input::Home"),
        ("end", "text_input::End"),
        ("ctrl-home", "text_input::DocumentStart"),
        ("ctrl-end", "text_input::DocumentEnd"),
        ("ctrl-a", "text_input::SelectAll"),
        ("ctrl-c", "text_input::Copy"),
        ("ctrl-v", "text_input::Paste"),
    ] {
        assert!(has(keys, action), "{keys} is bound to {action}");
    }
    for keys in ["ctrl-e", "ctrl-k", "alt-left", "cmd-left", "cmd-a"] {
        let keys = gpui::Keystroke::parse(keys).unwrap().unparse();
        assert!(
            !bound.iter().any(|(k, _)| *k == keys),
            "{keys} is not bound"
        );
    }
}

#[test]
fn pasted_line_breaks_become_line_feeds() {
    assert_eq!(normalize_newlines("a\r\nb\rc\nd"), "a\nb\nc\nd");
}

/// The runs of a multi-line field give the caret to the screen reader in the run that
/// holds the character after it: "A calm book" wraps after "calm ", and a line break
/// follows "book".
#[test]
fn the_caret_of_a_multi_line_field_is_in_the_run_after_it() {
    // "A calm " | "book\n" | "Second"
    let rows = [0..7, 7..12, 12..18];
    let caret = |at: usize| row_selections(&rows, &(at..at));
    assert_eq!(caret(0), [Some(0..0), None, None]);
    // The end of a wrapped row is the start of the next row.
    assert_eq!(caret(7), [None, Some(0..0), None]);
    // Before the line break, the caret stays on its row.
    assert_eq!(caret(11), [None, Some(4..4), None]);
    // The end of the text is the end of the last run.
    assert_eq!(caret(18), [None, None, Some(6..6)]);
    // After a line break that ends the text, the caret is after the break.
    assert_eq!(
        row_selections(std::slice::from_ref(&(0..5)), &(5..5)),
        [Some(5..5)],
        "\"book\\n\" and an empty last line"
    );
    assert!(row_selections(&[], &(0..0)).is_empty());
}

/// A selection over rows gives each run its part of the selection.
#[test]
fn a_selection_of_a_multi_line_field_is_in_each_run_that_it_covers() {
    let rows = [0..7, 7..12, 12..18];
    assert_eq!(
        row_selections(&rows, &(3..14)),
        [Some(3..7), Some(0..5), Some(0..2)]
    );
    assert_eq!(row_selections(&rows, &(7..12)), [None, Some(0..5), None]);
}

/// `NotebookContext.dc.html`: the paragraphs of the context are 12 px apart. The text
/// holds an empty line between them; with a gap, that line is 12 px high, not a whole
/// line of 26 px. A line with text keeps its rows.
#[test]
fn the_empty_line_between_two_paragraphs_takes_the_gap() {
    let line = px(26.);
    assert_eq!(hard_line_height(1, true, line, Some(px(12.))), px(12.));
    assert_eq!(hard_line_height(1, true, line, None), px(26.));
    assert_eq!(hard_line_height(3, false, line, Some(px(12.))), px(78.));
}

/// `BookDetails.dc.html`: the 64 px field of Progress shows "22" at its right edge. A
/// text wider than the field scrolls as in a field aligned left.
#[test]
fn a_field_aligned_right_moves_a_short_text_to_its_right_edge() {
    let caret = px(1.5);
    let (width, text) = (px(64.), px(14.));
    assert_eq!(
        field_scroll(px(0.), text, width, caret, true),
        -(width - caret - text)
    );
    assert_eq!(field_scroll(px(0.), text, width, caret, false), px(0.));
    let long = px(100.);
    assert_eq!(field_scroll(px(50.), long, width, caret, true), px(37.5));
    assert_eq!(field_scroll(px(50.), long, width, caret, false), px(37.5));
}

/// `NotebookContext.dc.html`: the label of a footnote ("¹") is a `<sup>` in `accent-ink`.
/// The runs of the text split at the ends of the label, and only the label takes its
/// style; a highlight that the label follows keeps its own run.
#[test]
fn a_footnote_label_takes_its_own_run() {
    let run = |len: usize, color: Hsla| TextRun {
        len,
        font: gpui::font("Literata"),
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let (ink_2, ink, accent) = (
        gpui::hsla(0., 0., 0.4, 1.),
        gpui::hsla(0., 0., 0., 1.),
        gpui::hsla(0.6, 1., 0.5, 1.),
    );
    // "Fear is " + the highlight "the mind-killer" + ".¹ Next."
    let runs = vec![run(8, ink_2), run(15, ink), run(9, ink_2)];
    // "¹" is 2 bytes, after the "." at 23.
    let label = 24..26;
    let runs = restyle(runs, &label, |run| {
        run.color = accent;
        run.font.family = "Geist".into();
    });
    let parts: Vec<(usize, Hsla, &str)> = runs
        .iter()
        .map(|r| (r.len, r.color, r.font.family.as_ref()))
        .collect();
    assert_eq!(
        parts,
        [
            (8, ink_2, "Literata"),
            (15, ink, "Literata"),
            (1, ink_2, "Literata"),
            (2, accent, "Geist"),
            (6, ink_2, "Literata"),
        ]
    );
    // A range outside the text changes nothing.
    let same = restyle(vec![run(4, ink)], &(10..12), |run| run.color = accent);
    assert_eq!(same.len(), 1);
    assert_eq!((same[0].len, same[0].color), (4, ink));
}

/// `NotebookContext.dc.html`: the label of a footnote is a `<sup>` of 11 px, raised as a
/// browser raises `vertical-align: super`: its baseline stands a third of the size of the
/// text and 1 px over the baseline of the row. In the eighth capture check the label was
/// the superscript glyph "¹" of the text, 6 px high, where the board draws "1" 8 px high.
#[test]
fn a_footnote_label_stands_raised_over_the_baseline_of_its_row() {
    // A row of 26 px at 100, text of 15.5 px with an ascent of 15 and a descent of 4: the
    // baseline of the row is at 100 + 3.5 + 15.
    let row = NoteRow {
        top: px(100.),
        line_height: px(26.),
        ascent: px(15.),
        descent: px(4.),
        font_size: px(15.5),
    };
    let baseline = 100. + 3.5 + 15.;
    let raised = baseline - (15.5 / 3. + 1.);
    // The label of 11 px has an ascent of 10: its top is 10 px over its baseline.
    let top = f32::from(row.label_top(px(10.)));
    assert!((top - (raised - 10.)).abs() < 0.01, "{top}");
}

/// The glyph of the label in the text keeps its room in the line, and draws nothing: the
/// label of 11 px is drawn over it.
#[test]
fn the_glyph_of_a_footnote_label_keeps_its_room_and_draws_nothing() {
    let mut run = TextRun {
        len: 2,
        font: gpui::font("Literata"),
        color: gpui::hsla(0., 0., 0.4, 1.),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    note_label_room(&mut run, &"Geist".into());
    assert_eq!(run.color.a, 0.);
    assert_eq!(run.font.family.as_ref(), "Geist");
    assert_eq!(run.font.weight, gpui::FontWeight(600.));
}

/// `NotebookContext.dc.html`: the label follows `</mark>`, so the wash ends where the
/// highlight ends. Elsewhere the wash is 1 px wider than the text at each end.
#[test]
fn the_wash_of_a_highlight_ends_before_the_label_after_it() {
    let label = 24..26;
    let labels = [label];
    assert_eq!(mark_overhang_after(24, &labels), px(0.));
    assert_eq!(mark_overhang_after(23, &labels), px(1.));
    assert_eq!(mark_overhang_after(24, &[]), px(1.));
}

/// The boxes of a highlight of several rows meet on a pixel of the screen (`.quote mark`, 29 px
/// in lines of 29 px): the app drew white stripes between the rows (2026-12-22). A box that is
/// lower than its line stays in the middle of it (`.ctx mark`, 25 px in lines of 26 px).
#[test]
fn the_rows_of_a_highlight_meet_without_a_stripe() {
    use crate::book::actions::{CONTEXT_MARK_HEIGHT, QUOTE_MARK_HEIGHT};
    for scale in [1., 1.25, 1.5, 1.7, 2.] {
        let line = px(29.);
        let row = |n: f32| mark_row(px(10.3) + line * n, line, px(QUOTE_MARK_HEIGHT), scale);
        for n in 0..6 {
            let (above, below) = (row(n as f32), row(n as f32 + 1.));
            assert_eq!(above.1, below.0, "row {n} at the scale {scale}");
            let pixel = f32::from(above.1) * scale;
            assert!((pixel - pixel.round()).abs() < 0.001, "{pixel}");
        }
    }
    let (top, bottom) = mark_row(px(0.), px(26.), px(CONTEXT_MARK_HEIGHT), 2.);
    assert_eq!((top, bottom), (px(0.5), px(25.5)));
}
