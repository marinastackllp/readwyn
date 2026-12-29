use super::*;

#[test]
fn a_clean_text_stays_as_it_is() {
    for text in [
        "Deep Water",
        "தமிழ் நூல்",
        "Zоо Аuthor",
        "Café\u{a0}Noir",
        "ab\u{200D}cd",
        "",
    ] {
        assert!(is_clean(text), "{text:?}");
        assert_eq!(clean_text(text), text);
    }
}

#[test]
fn characters_without_ink_go() {
    for (kind, text, clean) in [
        ("a control", "Zoo\u{7}Book\u{7f}", "ZooBook"),
        ("an escape sequence", "Un\u{1b}[2Jseen", "Un[2Jseen"),
        ("the ends of the controls", "\u{0}Zoo\u{1f}\u{9f}", "Zoo"),
        ("a backspace", "Book\u{8}\u{8}", "Book"),
        (
            "an override of the direction",
            "The Zoo \u{202e}fdp.exe",
            "The Zoo fdp.exe",
        ),
        (
            "an embedding",
            "\u{202a}\u{202b}\u{202c}\u{202d}Zoo\u{202e}",
            "Zoo",
        ),
        (
            "an isolate",
            "\u{2066}\u{2067}Zoo\u{2068}\u{2069} Author",
            "Zoo Author",
        ),
        (
            "a mark of the direction",
            "\u{200f}Anna\u{200e} Lind",
            "Anna Lind",
        ),
        ("an Arabic letter mark", "Zoo \u{61c}Press", "Zoo Press"),
        (
            "a space without width",
            "Zoo\u{200b}Author\u{2060}",
            "ZooAuthor",
        ),
        ("a tag", "\u{feff}Zoo\u{e0020}Writer\u{e007f}", "ZooWriter"),
        (
            "the first tags",
            "Tag\u{e0041}\u{e0000} Author",
            "Tag Author",
        ),
        (
            "a Hangul filler",
            "\u{115f}\u{1160}Deep\u{3164}Water\u{ffa0}",
            "DeepWater",
        ),
        ("a soft hyphen", "Deep\u{ad}Water", "DeepWater"),
        (
            "a noncharacter",
            "Deep\u{fdd0}\u{fdef}\u{fffe}\u{ffff}Water",
            "DeepWater",
        ),
        (
            "a noncharacter of a later plane",
            "Deep\u{1fffe}\u{10ffff}Water",
            "DeepWater",
        ),
        (
            "the characters beside the noncharacters stay",
            "Deep\u{fdcf}\u{fdf0}\u{fffd}",
            "Deep\u{fdcf}\u{fdf0}\u{fffd}",
        ),
    ] {
        assert_eq!(clean_text(text), clean, "{kind}");
    }
}

#[test]
fn an_unseen_character_has_no_ink_and_no_room() {
    for unseen in [
        '\u{7}', '\u{202e}', '\u{200b}', '\u{ad}', '\u{200C}', '\u{200D}',
    ] {
        assert!(is_unseen(unseen), "{unseen:?}");
    }
    for seen in ['a', ' ', '\n', '\t', '\u{85}', '\u{2028}', '\u{a0}'] {
        assert!(!is_unseen(seen), "{seen:?}");
    }
}

#[test]
fn a_break_of_the_line_becomes_one_space() {
    assert_eq!(clean_text("Zoo\t\nPress"), "Zoo Press");
    assert_eq!(clean_text("Book\r\nSecond line"), "Book Second line");
    assert_eq!(clean_text("Ti\u{85}tle"), "Ti tle");
    assert_eq!(clean_text("Deep\u{2028}Water\u{2029}"), "Deep Water ");
    assert_eq!(clean_text("\u{b}\u{c}Deep  Water \n"), "Deep  Water ");
    assert_eq!(clean_text("Zoo \r\n\tPress"), "Zoo Press");
}

#[test]
fn a_joiner_stays_only_between_two_letters() {
    assert_eq!(clean_text("می\u{200C}خواهم"), "می\u{200C}خواهم");
    assert_eq!(clean_text("ab\u{200D}cd"), "ab\u{200D}cd");
    assert_eq!(clean_text("\u{200D}Deep"), "Deep");
    assert_eq!(clean_text("Deep\u{200C}"), "Deep");
    assert_eq!(clean_text("Deep \u{200C} Water"), "Deep  Water");
    assert_eq!(clean_text("a\u{200D}\u{200C}b"), "ab");
    assert_eq!(clean_text("1\u{200D}2"), "12");
    assert_eq!(clean_text("a\u{200B}\u{200D}b"), "a\u{200D}b");
}

#[test]
fn a_text_of_only_such_characters_becomes_empty() {
    assert_eq!(clean_text("\u{200b}\u{200b}"), "");
    assert_eq!(clean_text("\u{202e}\u{2066} \t\n\u{feff}"), " ");
    assert_eq!(clean_text("\u{200D}"), "");
}

#[test]
fn each_cleaned_text_is_clean() {
    for text in [
        "Un\u{1b}[2Jseen\u{7} Ti\u{85}tle\u{2028}\u{200b}Book\u{2060}\u{feff}",
        "\u{e0043}\u{e0048}Chapter \u{b00}",
        "\u{61c}\u{200f}Chapter 3\u{2066}\u{202d}",
        "Zoo\u{7}˙[2J˙]0;owned\u{7} Book\u{8}\u{8}\u{8}\u{8}\r\nSecond line\u{7f}",
        " a \u{200D} b ",
    ] {
        let cleaned = clean_text(text);
        assert!(is_clean(&cleaned), "{cleaned:?}");
        assert_eq!(clean_text(&cleaned), cleaned);
    }
}

#[test]
fn a_value_of_only_such_characters_is_missing() {
    assert_eq!(clean_value("\u{200b}\u{200b}"), None);
    assert_eq!(clean_value(""), None);
    assert_eq!(clean_value("\u{202e}\u{2066} \t\n\u{feff}"), None);
    assert_eq!(
        clean_value(" \u{2067}Zoo Author\u{2069}\n"),
        Some("Zoo Author".to_owned())
    );
    assert_eq!(
        clean_value("Zoo\u{202e} Press"),
        Some("Zoo Press".to_owned())
    );
}

#[test]
fn a_joiner_stays_beside_a_virama() {
    for text in [
        "ශ්\u{200D}රී ලංකා",
        "क्\u{200D}ष",
        "क्\u{200C}ष",
        "ड\u{93C}्\u{200D}य",
        "ന്\u{200D}",
        "র\u{200D}্যাম",
    ] {
        assert_eq!(clean_text(text), text);
        assert!(is_clean(text), "{text:?}");
    }
}
