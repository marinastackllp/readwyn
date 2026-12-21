//! The note of the sheet "Create audiobook" and the notes of the book details in Tamil: the
//! faults W7 and W8 of the Windows captures (`docs/ui/text.md`, "The check of the screens
//! in each language"). The fonts of Windows have other widths than the fonts of Linux, so
//! each test takes the widths where the fault shows with the text of the tests. The
//! language of a process is set once, before its first text, so these tests have a binary
//! of their own. Each test sets Tamil at its start: the call is a no-op after the first.
//!
//! The text of these tests is 0.6 em a letter, and each letter and vowel sign of Tamil
//! counts.

mod common;

use common::*;
use gpui::{TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_text::text;
use ryn_view::state::BookTab;

fn in_tamil() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ta".to_owned(),
        wanted: "ta".to_owned(),
    });
    assert_eq!(
        text!("stats-screen-stats"),
        "புள்ளிவிவரங்கள்",
        "the process is in Tamil"
    );
}

/// The width of `text` at `size` px in the text system of the tests.
fn width_of(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * 0.6 * size
}

/// The book screen of Middlemarch in a window `width` px wide, with the sheet "Create
/// audiobook" open: two ready voices of English.
fn audiobook_voice_sheet(cx: &mut TestAppContext, width: f32) -> &mut VisualTestContext {
    in_tamil();
    let (view, vcx) = open(
        cx,
        Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]),
        Appearance::default(),
        width,
        800.,
    );
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| {
        v.set_book_tab(BookTab::Overview, w, cx)
    });
    let voice = |id: &str, name: &str, quality: VoiceQuality| VoiceOption {
        id: id.into(),
        name: name.into(),
        tag: "en-US".into(),
        accent: "American".into(),
        quality,
        pack: "natural-en".into(),
        ready: true,
        prepares_ahead: false,
    };
    let heart = voice("natural-heart", "Heart", VoiceQuality::Natural);
    let voices = vec![
        heart.clone(),
        voice("standard-cori", "Cori", VoiceQuality::Standard),
    ];
    update(&view, vcx, |v, _, cx| {
        let target = v.state.book_target().expect("the book is on screen");
        v.state.apply_audiobook(
            &target,
            AudiobookState::None {
                voice: Some(heart),
                voices,
                kept: None,
                automatic: false,
            },
        );
        assert!(v.state.book.ask_audiobook_voice(BookId(1)));
        cx.notify();
    });
    settle(vcx);
    vcx
}

/// W7: the note of the foot "பிற குரல்கள்: அமைப்புகள்\u{a0}› வாசிப்பு\u{a0}› கேள்." is at
/// least as wide as its widest unit "அமைப்புகள்\u{a0}›", so that no line breaks inside a
/// step of the path. If the note and the buttons do not fit on one row, the buttons go to
/// a row of their own, together, with the 24 px of `.sh-f` at their right.
#[test]
fn the_note_of_the_audiobook_voice_sheet_keeps_each_step_of_the_path_whole() {
    let widest = width_of("அமைப்புகள்\u{a0}›", 12.5);
    for width in [1280., 640., 560., 520.] {
        let mut cx = TestAppContext::single();
        let vcx = audiobook_voice_sheet(&mut cx, width);
        let sheet = bounds(vcx, "audiobook-voice");
        let note = bounds(vcx, "audiobook-voice-other");
        let cancel = bounds(vcx, "audiobook-voice-cancel");
        let create = bounds(vcx, "audiobook-voice-create");
        assert!(
            f(note.size.width) >= widest - 0.5,
            "{width}: the note {note:?} holds \"அமைப்புகள்\u{a0}›\" ({widest} px)"
        );
        assert_eq!(
            f(cancel.top()),
            f(create.top()),
            "{width}: {cancel:?} on the row of {create:?}"
        );
        assert!(
            (f(sheet.right()) - f(create.right()) - 24.).abs() < 0.5,
            "{width}: {create:?} 24 px from the right of {sheet:?}"
        );
        assert!(
            f(note.right()) <= f(cancel.left()) - 20. + 0.5 || f(note.bottom()) <= f(cancel.top()),
            "{width}: the note {note:?} beside or over {cancel:?}"
        );
    }
}

/// The book screen of `detail` on the Details tab, `width` px wide, scrolled to its end.
fn details_at_end(
    cx: &mut TestAppContext,
    detail: BookDetail,
    width: f32,
) -> &mut VisualTestContext {
    in_tamil();
    let (view, vcx) = open(
        cx,
        Fake::new(vec![detail]),
        Appearance::default(),
        width,
        800.,
    );
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| {
        v.set_book_tab(BookTab::Details, w, cx)
    });
    update(&view, vcx, |v, _, _| v.scroll_book_to_end());
    settle(vcx);
    vcx
}

/// W8: "In the library" says "since <date> · imported from calibre, book 12". In Tamil the
/// note does not fit beside the value and wraps under it. The separator dot stays on the
/// line of the value, after it: no line starts with "·" (`docs/ui/text.md`, "Line
/// breaks", "A separator dot").
#[test]
fn the_separator_dot_of_a_note_of_the_details_stays_on_the_line_of_the_value() {
    let mut wrapped = 0;
    for width in [960., 1100., 1280., 1600.] {
        let mut cx = TestAppContext::single();
        let mut book = detail(row(1, "Middlemarch", &["George Eliot"]));
        book.origin = BookOrigin::Calibre { book: 412 };
        let vcx = details_at_end(&mut cx, book, width);
        let value = bounds(vcx, "book-in-library-value");
        let dot = bounds(vcx, "book-in-library-dot");
        let note = bounds(vcx, "book-in-library-note");
        assert!(
            f(dot.top()) < f(value.bottom()) && f(dot.left()) >= f(value.right()),
            "{width}: the dot {dot:?} after the value {value:?}"
        );
        assert!(
            f(note.top()) >= f(dot.bottom()) || f(note.left()) >= f(dot.right()),
            "{width}: the note {note:?} after the dot {dot:?}"
        );
        if f(note.top()) >= f(value.bottom()) {
            wrapped += 1;
        }
    }
    assert!(wrapped > 0, "the note wraps under the value at some width");
}
