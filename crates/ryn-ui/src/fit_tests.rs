use super::*;

/// Every character is 10 px wide.
fn measure(text: &str) -> f32 {
    text.chars().count() as f32 * 10.
}

fn lines(text: &str, width: f32, max: usize) -> Vec<String> {
    fit_lines(text, width, max, &mut measure)
}

#[test]
fn a_text_that_fits_is_one_line() {
    assert_eq!(lines("one two", 70., 1), ["one two"]);
    assert_eq!(lines("one two", 70., 3), ["one two"]);
}

#[test]
fn a_text_wraps_at_spaces_and_the_last_line_ends_with_a_mark() {
    assert_eq!(
        lines("one two three four", 90., 3),
        ["one two", "three", "four"]
    );
    // The last line ends after the words that wrap onto it, as a browser's
    // `-webkit-line-clamp` does (`.tile b` of the Library board): "Tomorrow, and…".
    assert_eq!(
        lines("one two three four five six", 90., 2),
        ["one two", "three…"]
    );
    assert_eq!(
        lines("Tomorrow, and Tomorrow, and Tomorrow", 140., 2),
        ["Tomorrow, and", "Tomorrow, and…"]
    );
    assert_eq!(
        lines("On the Unaccountableness of Everything", 200., 2),
        ["On the", "Unaccountableness o…"]
    );
    assert_eq!(lines("one two three", 90., 1), ["one two…"]);
}

/// The first line leaves room for an icon before it (the kept book of
/// `LibraryOffline.dc.html`); the next lines start at the left edge.
#[test]
fn the_first_line_can_start_after_an_indent() {
    let indented = |text: &str, width: f32, indent: f32, max: usize| {
        fit_lines_indented(text, width, indent, max, &mut measure)
    };
    assert_eq!(
        indented("Tomorrow, and Tomorrow, and Tomorrow", 220., 20., 2),
        ["Tomorrow, and", "Tomorrow, and Tomorrow"]
    );
    assert_eq!(indented("Middlemarch", 220., 20., 2), ["Middlemarch"]);
    assert_eq!(indented("abcd efgh", 90., 20., 2), ["abcd", "efgh"]);
    assert_eq!(indented("one two", 70., 0., 1), ["one two"]);
    assert_eq!(indented("abcdefgh ij", 90., 20., 2), ["", "abcdefgh…"]);
    assert_eq!(indented("abcdefghijkl", 90., 20., 2)[0], "abcdefg");
    assert_eq!(
        indented("日本語日本語日本語", 90., 20., 2)[0],
        "日本語日本語日"
    );
}

#[test]
fn one_line_is_cut_between_graphemes() {
    assert_eq!(lines("abcdefghij", 50., 1), ["abcd…"]);
    assert_eq!(
        lines("e\u{301}e\u{301}e\u{301}e\u{301}", 30., 1),
        ["e\u{301}…"]
    );
    assert_eq!(lines("abc", 5., 1), ["…"]);
}

#[test]
fn a_word_wider_than_the_box_breaks_between_graphemes() {
    assert_eq!(lines("abcdefghij kl", 40., 4), ["abcd", "efgh", "ij", "kl"]);
}

#[test]
fn text_without_spaces_breaks_between_wide_characters() {
    assert_eq!(
        lines("我们的心情容易带来一连串的画面", 50., 4),
        ["我们的心情", "容易带来一", "连串的画面"]
    );
    // No line starts with "。": the character before it goes with it.
    assert_eq!(lines("我们的心情。容易", 50., 4), ["我们的心", "情。容易"]);
    assert_eq!(lines("Romeo罗马城", 50., 2), ["Romeo", "罗马城"]);
}

#[test]
fn line_breaks_become_spaces() {
    assert_eq!(lines("one\ntwo", 70., 1), ["one two"]);
}

#[test]
fn korean_wraps_at_spaces_and_japanese_keeps_its_closing_marks() {
    // Korean separates its words with spaces: a word moves to the next line whole.
    assert_eq!(lines("한국어 책을 읽다", 50., 3), ["한국어", "책을 읽다"]);
    // A small kana and an ellipsis never start a line.
    assert_eq!(lines("あいうえきょう", 50., 3), ["あいうえ", "きょう"]);
    assert_eq!(lines("あいうえお…", 50., 3), ["あいうえ", "お…"]);
}

/// The paint draws the lines that the layout made room for. The paint measures with 1 px
/// more, for a box that the layout rounded narrower than its widest line; a text that
/// is wider than the box by less than 1 px then fits on fewer lines than the layout gave
/// it, and a gap stayed under the line ("The Remains of the Day" on Windows).
#[test]
fn the_paint_keeps_the_lines_of_the_layout() {
    // 7 characters: 70 px, in a box of 69.6 px. The layout wraps it onto two lines.
    let text = "one two";
    assert_eq!(lines(text, 69.6, 2), ["one", "two"]);
    assert_eq!(
        paint_lines(text, 69.6, 0., 2, 2, &mut measure),
        ["one", "two"]
    );
    // A box that the layout rounded 0.4 px narrower than the one line: one line.
    assert_eq!(paint_lines(text, 69.6, 0., 2, 1, &mut measure), ["one two"]);
}

/// `HealthMissingReview.dc.html`: the chip of a description that wraps fills its column;
/// a value on one line keeps the width of its line.
#[test]
fn a_text_that_wraps_can_fill_its_room() {
    let room = gpui::px(400.);
    assert_eq!(box_width(gpui::px(380.2), room, 3, true), room);
    assert_eq!(box_width(gpui::px(380.2), room, 3, false), gpui::px(381.));
    assert_eq!(box_width(gpui::px(120.5), room, 1, true), gpui::px(121.));
}

/// The smallest width of a text that keeps its words (`FitText::keeps_words`): its widest
/// word, so that the text breaks no word at that width.
#[test]
fn the_widest_word_is_the_width_at_which_no_word_breaks() {
    let text = "இணைக்கப்பட்டது · மதிப்பாய்வுசெய்ய 13 மாற்றங்கள்";
    let widest = widest_word(text, &mut measure);
    assert_eq!(widest, measure("மதிப்பாய்வுசெய்ய"));
    let wrapped = lines(text, widest, 3);
    assert_eq!(wrapped, ["இணைக்கப்பட்டது ·", "மதிப்பாய்வுசெய்ய", "13 மாற்றங்கள்"]);
    // Japanese breaks between its characters: its widest part is one character.
    assert_eq!(widest_word("日本語", &mut measure), 10.);
}

/// The line of the library switcher in Tamil: "இறக்குமதிசெய்கிறது" is 140 px at 12 px in
/// a column of 131 px. The text gets smaller in half pixels until the word fits, and an
/// English word that fits keeps its size.
#[test]
fn a_word_wider_than_its_room_gets_a_smaller_size() {
    assert_eq!(size_for_words(12., 140., 131., 10.), 11.0);
    assert_eq!(size_for_words(12., 100., 131., 10.), 12.0);
    assert_eq!(size_for_words(12., 300., 131., 10.), 10.0);
}

/// A centred line stands in the middle of its box, at a whole pixel: a line on its own,
/// whose box is its width rounded up, keeps its place (`no_bookmarks`).
#[test]
fn a_centred_line_moves_by_whole_pixels() {
    assert_eq!(centred_offset(181., 180.6), 0.);
    assert_eq!(centred_offset(300., 200.), 50.);
    assert_eq!(centred_offset(300., 201.), 49.);
    assert_eq!(centred_offset(100., 120.), 0.);
}

/// A separator dot stays on the line of the word before it
/// (`ryn_api::text_units::dots_after_words`): "Luisterboek wordt gemaakt ·" / "34%" in Dutch
/// (`listen-audiobook-creating`), and the widest part keeps the dot with its word.
#[test]
fn a_separator_dot_stays_on_the_line_of_the_word_before_it() {
    let text = ryn_api::text_units::dots_after_words("Luisterboek wordt gemaakt · 34%");
    let fitted = lines(&text, 270., usize::MAX);
    assert_eq!(fitted.len(), 2, "{fitted:?}");
    assert!(
        fitted.iter().all(|line| !line.starts_with('·')),
        "{fitted:?}"
    );
    // "gemaakt", the no-break space, the word joiner, and the dot: 10 characters.
    let short = ryn_api::text_units::dots_after_words("ab gemaakt · 34%");
    assert_eq!(widest_word(&short, &mut measure), 100.);
}
