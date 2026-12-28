use super::*;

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
    assert_eq!(lines("我们的心情。容易", 50., 4), ["我们的心", "情。容易"]);
    assert_eq!(lines("Romeo罗马城", 50., 2), ["Romeo", "罗马城"]);
}

#[test]
fn line_breaks_become_spaces() {
    assert_eq!(lines("one\ntwo", 70., 1), ["one two"]);
    assert_eq!(
        lines("one\u{2029}two\u{85}three", 70., 3),
        ["one two", "three"]
    );
}

#[test]
fn korean_wraps_at_spaces_and_japanese_keeps_its_closing_marks() {
    assert_eq!(lines("한국어 책을 읽다", 50., 3), ["한국어", "책을 읽다"]);
    assert_eq!(lines("あいうえきょう", 50., 3), ["あいうえ", "きょう"]);
    assert_eq!(lines("あいうえお…", 50., 3), ["あいうえ", "お…"]);
}

#[test]
fn the_paint_keeps_the_lines_of_the_layout() {
    let text = "one two";
    assert_eq!(lines(text, 69.6, 2), ["one", "two"]);
    let mut count = |width| lines(text, width, 2).len();
    let of_two_lines = width_of_paint(69.6, 2, &mut count);
    assert_eq!(lines(text, of_two_lines, 2), ["one", "two"]);
    let of_one_line = width_of_paint(69.6, 1, &mut count);
    assert_eq!(lines(text, of_one_line, 2), ["one two"]);
}

#[test]
fn a_text_that_wraps_can_fill_its_room() {
    let room = gpui::px(400.);
    assert_eq!(box_width(gpui::px(380.2), room, 3, true), room);
    assert_eq!(box_width(gpui::px(380.2), room, 3, false), gpui::px(381.));
    assert_eq!(box_width(gpui::px(120.5), room, 1, true), gpui::px(121.));
}

#[test]
fn the_widest_word_is_the_width_at_which_no_word_breaks() {
    let text = "இணைக்கப்பட்டது · மதிப்பாய்வுசெய்ய 13 மாற்றங்கள்";
    let widest = widest_word(text, &mut measure);
    assert_eq!(widest, measure("மதிப்பாய்வுசெய்ய"));
    let wrapped = lines(text, widest, 3);
    assert_eq!(wrapped, ["இணைக்கப்பட்டது ·", "மதிப்பாய்வுசெய்ய", "13 மாற்றங்கள்"]);
    assert_eq!(widest_word("日本語", &mut measure), 10.);
}

#[test]
fn a_word_wider_than_its_room_gets_a_smaller_size() {
    assert_eq!(size_for_words(12., 140., 131., 10.), 11.0);
    assert_eq!(size_for_words(12., 100., 131., 10.), 12.0);
    assert_eq!(size_for_words(12., 300., 131., 10.), 10.0);
}

#[test]
fn a_centred_line_moves_by_whole_pixels() {
    assert_eq!(centred_offset(181., 180.6), 0.);
    assert_eq!(centred_offset(300., 200.), 50.);
    assert_eq!(centred_offset(300., 201.), 49.);
    assert_eq!(centred_offset(100., 120.), 0.);
}

#[test]
fn a_separator_dot_stays_on_the_line_of_the_word_before_it() {
    let text = ryn_api::text_units::dots_after_words("Luisterboek wordt gemaakt · 34%");
    let fitted = lines(&text, 270., usize::MAX);
    assert_eq!(fitted.len(), 2, "{fitted:?}");
    assert!(
        fitted.iter().all(|line| !line.starts_with('·')),
        "{fitted:?}"
    );
    let short = ryn_api::text_units::dots_after_words("ab gemaakt · 34%");
    assert_eq!(widest_word(&short, &mut measure), 100.);
}

#[test]
fn the_wrap_of_a_long_text_measures_only_the_text_near_each_line() {
    let text = "word ".repeat(10_000);
    let mut measured = 0;
    let wrapped = fit_lines(text.trim(), 400., usize::MAX, &mut |part| {
        measured += part.len();
        measure(part)
    });
    assert_eq!(wrapped.len(), 1_250);
    assert_eq!(wrapped.join(" "), text.trim());
    assert!(measured < 100 * text.len(), "{measured} bytes");
}

#[test]
fn the_cache_of_the_lines_keeps_a_text_that_the_frames_still_ask_for() {
    let key = |at: usize| LinesKey {
        text: at.to_string().into(),
        font: FontId(0),
        size: 0,
        width: None,
        indent: 0,
        max: 1,
    };
    let mut cache = LinesCache::default();
    let lines = |widest| {
        Rc::new(Lines {
            texts: Vec::new(),
            widest: px(widest),
        })
    };
    for at in 0..=3 * LinesCache::LIMIT {
        cache.keep(key(at), lines(at as f32));
        let shown = cache.get(&key(0)).expect("each frame asks for this text");
        assert_eq!(shown.widest, px(0.));
    }
    assert!(cache.get(&key(1)).is_none(), "an old text stays for ever");
    assert!(cache.new.len() + cache.old.len() <= 2 * LinesCache::LIMIT);
}
