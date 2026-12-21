use super::*;

#[test]
fn a_line_breaks_between_two_characters_of_japanese_or_chinese() {
    assert!(breaks_between(None, '日', '本'));
    assert!(breaks_between(None, 'ひ', 'ら'));
    assert!(breaks_between(None, 'カ', 'タ'));
    assert!(breaks_between(None, '中', '文'));
    // Bopomofo and a full-width letter
    assert!(breaks_between(None, 'ㄅ', 'ㄆ'));
    assert!(breaks_between(None, 'Ａ', 'Ｂ'));
    // An ideograph of Extension B
    assert!(breaks_between(None, '\u{20000}', '字'));
}

#[test]
fn a_line_breaks_between_an_ideograph_and_a_neighbour_of_another_script() {
    assert!(breaks_between(None, '本', 'B'));
    assert!(breaks_between(None, 'k', '本'));
    assert!(breaks_between(None, '3', '冊'));
    assert!(breaks_between(None, '冊', '3'));
    assert!(breaks_between(None, '本', '한'));
    assert!(breaks_between(None, '한', '本'));
}

#[test]
fn a_run_of_latin_letters_or_digits_and_a_word_of_korean_do_not_break() {
    assert!(!breaks_between(None, 'a', 'b'));
    assert!(!breaks_between(None, '1', '2'));
    assert!(!breaks_between(None, '한', '국'));
    assert!(!breaks_between(None, 'த', 'ம'));
    assert!(break_points("Readwyn 2026").is_empty());
    assert!(break_points("한국어 책").is_empty());
}

#[test]
fn a_space_is_not_a_break_of_this_rule() {
    assert!(!breaks_between(None, ' ', '本'));
    assert!(!breaks_between(None, '本', ' '));
    // The ideographic space is a space.
    assert!(!breaks_between(None, '\u{3000}', '本'));
}

/// A word joiner (U+2060) joins the characters on both sides of it: "プライベート読\u{2060}書"
/// breaks neither before nor after it (`window-guest-private` of Japanese).
#[test]
fn a_word_joiner_joins_the_characters_beside_it() {
    assert!(!breaks_between(None, '読', '\u{2060}'));
    assert!(!breaks_between(None, '\u{2060}', '書'));
    assert_eq!(break_points("読\u{2060}書"), Vec::<usize>::new());
    assert_eq!(break_points("12\u{2060}月"), Vec::<usize>::new());
}

#[test]
fn a_closing_mark_never_starts_a_line() {
    for c in "」』）］｝〕〉》】〙〗〟’”｠»、。，．・：；？！ー々〻ゝゞヽヾ…‥".chars()
    {
        assert!(may_not_start_line(c), "{c}");
        assert!(!breaks_between(None, '本', c), "before {c}");
    }
    for c in "ぁぃぅぇぉっゃゅょゎゕゖァィゥェォッャュョヮヵヶㇰㇿ".chars()
    {
        assert!(may_not_start_line(c), "small kana {c}");
        assert!(!breaks_between(None, '本', c), "before {c}");
    }
    // The voiced sound mark as a combining character stays with its kana.
    assert!(!breaks_between(None, 'か', '\u{3099}'));
}

#[test]
fn an_opening_mark_never_ends_a_line() {
    for c in "「『（［｛〔〈《【〘〖〝‘“｟«".chars() {
        assert!(may_not_end_line(c), "{c}");
        assert!(!breaks_between(None, c, '本'), "after {c}");
    }
    // A break before the opening mark is allowed.
    assert!(breaks_between(None, '本', '「'));
}

#[test]
fn hangul_is_a_script_of_words() {
    assert!(is_hangul('한'));
    assert!(is_hangul('ㄱ'));
    assert!(is_hangul('\u{1100}'));
    assert!(!breaks_between_characters('한'));
    assert!(!is_hangul('本'));
    assert!(breaks_between_characters('本'));
    assert!(breaks_between_characters('。'));
    assert!(!breaks_between_characters('a'));
}

#[test]
fn the_break_points_of_a_japanese_sentence() {
    // 「本」です。 : no break after 「, before 」, or before 。.
    let text = "「本」です。";
    let points: Vec<&str> = break_points(text).iter().map(|&at| &text[at..]).collect();
    assert_eq!(points, ["です。", "す。"]);
}

#[test]
fn the_unbreakable_parts_keep_the_words_and_the_spaces() {
    assert_eq!(
        unbreakable_parts("「本」です。 two words"),
        [
            (false, "「本」"),
            (false, "で"),
            (false, "す。"),
            (true, "two"),
            (true, "words"),
        ]
    );
    assert_eq!(
        unbreakable_parts("  한국어 책  "),
        [(false, "한국어"), (true, "책")]
    );
    assert_eq!(
        unbreakable_parts("全3巻"),
        [(false, "全"), (false, "3"), (false, "巻")]
    );
    assert!(unbreakable_parts("").is_empty());
}

/// A no-break space joins two words into one part: a date ("20\u{a0}Oct") and a separator
/// dot with the word before it (`ryn_api::text_units::dots_after_words`).
#[test]
fn a_no_break_space_joins_two_words_into_one_part() {
    assert!(breaks_at_space(' '));
    assert!(!breaks_at_space('\u{a0}'));
    assert!(!breaks_at_space('\u{202f}'));
    assert_eq!(
        unbreakable_parts("last freed 20\u{a0}Oct"),
        [(false, "last"), (true, "freed"), (true, "20\u{a0}Oct")]
    );
    assert_eq!(
        unbreakable_parts("gemaakt\u{a0}\u{2060}· 34%"),
        [(false, "gemaakt\u{a0}\u{2060}·"), (true, "34%")]
    );
}

/// The low quotation marks of German and Polish open a quote: no line ends with them
/// ("„Middlemarch“").
#[test]
fn a_low_quotation_mark_never_ends_a_line() {
    assert!(may_not_end_line('\u{201E}'));
    assert!(may_not_end_line('\u{201A}'));
    assert!(!breaks_beside_cjk('\u{201E}', '本'));
}

/// A line breaks after the hyphen of a compound, as the boards break "heart-" / "beats"
/// (`BookHighlights.dc.html`).
#[test]
fn a_line_breaks_after_a_hyphen_before_a_letter() {
    assert!(breaks_between(Some('t'), '-', 'b'));
    assert!(breaks_between(Some('t'), '\u{2010}', 'b'));
    assert!(breaks_between(Some('é'), '-', 'é'));
    assert!(breaks_between(Some('2'), '-', 'b'));
    assert!(breaks_between(Some('ь'), '-', 'б'));
    assert!(breaks_after_hyphen('t', '-', 'b'));
    assert!(!breaks_beside_cjk('-', 'b'));
    // Not before the hyphen, not before a digit, a mark, or another hyphen, not after a
    // non-breaking hyphen or a dash, and not after a hyphen at the start of the text.
    assert!(!breaks_between(Some('a'), 't', '-'));
    assert!(!breaks_between(Some('t'), '-', '1'));
    assert!(!breaks_between(Some('t'), '-', '-'));
    assert!(!breaks_between(Some('t'), '-', '.'));
    assert!(!breaks_between(Some('t'), '\u{2011}', 'b'));
    assert!(!breaks_between(Some('t'), '\u{2014}', 'b'));
    assert!(!breaks_between(None, '-', 'b'));
    let text = "loving heart-beats";
    let points: Vec<&str> = break_points(text).iter().map(|&at| &text[at..]).collect();
    assert_eq!(points, ["beats"]);
    assert!(break_points("1990-1995").is_empty());
    assert_eq!(
        unbreakable_parts("loving heart-beats"),
        [(false, "loving"), (true, "heart-"), (false, "beats")]
    );
}

/// A hyphen that joins a Latin name or a number to a suffix of another script is not a
/// place of a line break: "calibre-" / "இலிருந்து" reads as two words (U21). A compound
/// of one script still breaks after its hyphen.
#[test]
fn a_line_does_not_break_between_a_latin_name_and_a_suffix_of_another_script() {
    assert!(!breaks_after_hyphen('e', '-', 'இ'));
    assert!(!breaks_after_hyphen('5', '-', 'இ'));
    assert!(!breaks_after_hyphen(')', '-', 'ஐ'));
    assert!(!breaks_after_hyphen('F', '-', 'ф'));
    assert!(!breaks_after_hyphen('்', '-', 'b'));
    // Two letters of Tamil, with the pulli before the hyphen; two of Cyrillic.
    assert!(breaks_after_hyphen('்', '-', 'ப'));
    assert!(breaks_after_hyphen('о', '-', 'б'));
    for text in [
        "“calibre-இலிருந்து இறக்குமதிசெய்”",
        "Kobo-இல்",
        "Kindle-க்கு",
        "5-இல்",
        "PDF-файл",
    ] {
        assert!(break_points(text).is_empty(), "{text}");
    }
    let text = "அறிவியல்-புனைவு";
    let points: Vec<&str> = break_points(text).iter().map(|&at| &text[at..]).collect();
    assert_eq!(points, ["புனைவு"]);
}

/// An opening parenthesis right after a letter of a script that separates its words with
/// spaces belongs to the word: the Korean particle pair "을(를)" and the Latin plural
/// "Transcript(s)" (W21). GPUI holds the same rule (`LineWrapper::may_break_before`). After
/// an ideograph, a line still breaks before it.
#[test]
fn a_parenthesis_after_a_letter_stays_with_its_word() {
    assert!(!breaks_between(Some('책'), '을', '('));
    assert!(!breaks_between(Some('p'), 't', '('));
    assert!(breaks_between(Some('本'), '本', '('));
    assert_eq!(
        unbreakable_parts("“Middlemarch”을(를) 제거하겠습니까?"),
        [(false, "“Middlemarch”을(를)"), (true, "제거하겠습니까?")]
    );
    assert_eq!(
        unbreakable_parts("하이라이트 3개이(가) 전송됩니다."),
        [
            (false, "하이라이트"),
            (true, "3개이(가)"),
            (true, "전송됩니다.")
        ]
    );
    assert!(break_points("Transcript(s) provided").is_empty());
}

/// A separator dot ("·") never starts a line (`ryn_api::text_units::dots_after_words`): a
/// line that starts with it reads as a list item. The Korean genre "어린이·청소년" and the
/// Chinese name "列夫·托尔斯泰" may break after the dot only after an ideograph, and
/// Korean breaks only at a space.
#[test]
fn a_separator_dot_never_starts_a_line() {
    assert!(may_not_start_line('·'));
    assert!(!breaks_between(None, '夫', '·'));
    assert!(breaks_between(None, '·', '托'));
    assert_eq!(break_points("어린이·청소년"), Vec::<usize>::new());
    assert_eq!(break_points("列夫·托"), vec!["列".len(), "列夫·".len()]);
}

/// A word wider than its line breaks after the separators of an address or a path, not
/// after a letter.
#[test]
fn a_long_word_breaks_after_the_separators_of_an_address() {
    for c in ['/', '.', '-', '?', '&'] {
        assert!(breaks_after_in_long_word(c), "{c}");
    }
    for c in ['a', 'Z', '1', ' '] {
        assert!(!breaks_after_in_long_word(c), "{c}");
    }
}
