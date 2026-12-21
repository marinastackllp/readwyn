use super::*;

#[test]
fn a_book_decodes_names_and_numbers() {
    assert_eq!(decode(""), "");
    assert_eq!(decode("no reference"), "no reference");
    assert_eq!(decode("&amp;&lt;&gt;&quot;&apos;"), "&<>\"'");
    assert_eq!(decode("&eacute;&mdash;&hellip;&nbsp;"), "é—…\u{a0}");
    assert_eq!(decode("&#2949;&#x0B85;&#X0b85;"), "அஅஅ");
    assert_eq!(decode("&amp;lt;"), "&lt;");
    assert_eq!(decode("&#+65;"), "A");
}

#[test]
fn a_book_gives_a_replacement_for_a_number_that_is_no_character() {
    for broken in [
        "&#0;",
        "&#x0;",
        "&#xD800;",
        "&#x110000;",
        "&#xZZ;",
        "&#x;",
        "&#X;",
    ] {
        assert_eq!(decode(broken), "\u{FFFD}", "{broken}");
    }
    assert_eq!(decode("&#99999999999;"), "\u{FFFD}");
    assert_eq!(decode("&#-1;"), "\u{FFFD}");
}

#[test]
fn a_book_keeps_what_is_no_reference() {
    for kept in [
        "&", "a & b", "&amp", "&#", "&#;", "&bogus;", "&;", "&é;", "&&",
    ] {
        assert_eq!(decode(kept), kept);
    }
    assert_eq!(decode("&&amp;"), "&&");
}

#[test]
fn a_book_looks_for_the_semicolon_at_31_characters_after_the_ampersand_at_most() {
    let near = format!("&#{};", "0".repeat(30));
    assert_eq!(decode(&near), "\u{FFFD}");
    let far = format!("&#{};", "0".repeat(31));
    assert_eq!(decode(&far), far);
    // The limit counts characters, not bytes.
    let wide = format!("&{};", "é".repeat(30));
    assert_eq!(decode(&wide), wide);
}

#[test]
fn each_character_has_the_offset_of_its_source() {
    let (text, offsets) = decode_with_offsets("a&amp;é&#65;b");
    assert_eq!(text, "a&éAb");
    assert_eq!(offsets, [0, 1, 6, 8, 13]);
    assert_eq!(decode_with_offsets(""), (String::new(), Vec::new()));
    assert_eq!(decode_with_offsets("&x"), ("&x".to_owned(), vec![0, 1]));
    // The last offset is inside the text, also with a reference at the end.
    assert_eq!(decode_with_offsets("a&amp;").1, [0, 1]);
}

#[test]
fn the_offsets_match_the_text_without_offsets() {
    for text in ["", "&amp;", "&#xZZ;&bogus;&", "a&mdash;அ&#2949;"] {
        let (with_offsets, offsets) = decode_with_offsets(text);
        assert_eq!(with_offsets, decode(text));
        assert_eq!(offsets.len(), with_offsets.chars().count());
        assert!(
            offsets
                .iter()
                .all(|&at| text.is_char_boundary(at) && at < text.len())
        );
    }
}

#[test]
fn a_description_knows_six_names_and_every_character_number() {
    assert_eq!(
        decode_description("&amp;&lt;&gt;&quot;&apos;&nbsp;&#39;&#x2014;"),
        "&<>\"' '—"
    );
    assert_eq!(decode_description("&amp;lt;"), "&lt;");
    assert_eq!(decode_description("a&#0;b"), "a\0b");
    assert_eq!(decode_description("&#+65;"), "A");
}

#[test]
fn a_description_keeps_every_other_reference() {
    for kept in [
        "&",
        "&amp",
        "&#;",
        "&#x;",
        "&#xZZ;",
        "&#xD800;",
        "&#x110000;",
        "&bogus;",
        "&eacute;",
        "&hellip;",
    ] {
        assert_eq!(decode_description(kept), kept);
    }
}

#[test]
fn a_description_looks_for_the_semicolon_at_10_bytes_after_the_ampersand_at_most() {
    assert_eq!(decode_description("&#000000065;"), "A");
    assert_eq!(decode_description("&#0000000065;"), "&#0000000065;");
    // `é` has two bytes.
    assert_eq!(decode_description("&ééééééééééé;"), "&ééééééééééé;");
}

#[test]
fn a_sheet_and_a_comment_know_only_their_references() {
    assert_eq!(decode_sheet("&lt;&gt;&quot;&#39;&amp;"), "<>\"'&");
    assert_eq!(decode_comment("&lt;&gt;&quot;&#39;&amp;"), "<>\"'&");
    assert_eq!(decode_sheet("&nbsp;"), "&nbsp;");
    assert_eq!(decode_comment("a&nbsp;b"), "a b");
    for kept in [
        "&", "&apos;", "&#039;", "&#x27;", "&#40;", "&eacute;", "&amp", "&#39",
    ] {
        assert_eq!(decode_sheet(kept), kept);
        assert_eq!(decode_comment(kept), kept);
    }
}

fn texts(pieces: &[&str], length: usize) -> Vec<String> {
    let mut all = vec![String::new()];
    let mut last = all.clone();
    for _ in 0..length {
        last = last
            .iter()
            .flat_map(|text| pieces.iter().map(move |piece| format!("{text}{piece}")))
            .collect();
        all.extend(last.iter().cloned());
    }
    all
}

/// One pass gives what a chain of replacements gives, with `&amp;` last: no replacement
/// makes a new reference, and two references never overlap.
#[test]
fn one_pass_decodes_each_reference_as_a_chain_of_replacements_does() {
    let pieces = [
        "&", ";", "amp", "lt", "gt", "quot", "#39", "nbsp", "&amp;", "&lt;", "&nbsp;", "#", "x",
        "é",
    ];
    for text in texts(&pieces, 4) {
        let sheet = text
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&#39;", "'")
            .replace("&amp;", "&");
        assert_eq!(decode_sheet(&text), sheet, "{text}");
        let comment = text
            .replace("&nbsp;", " ")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&#39;", "'")
            .replace("&amp;", "&");
        assert_eq!(decode_comment(&text), comment, "{text}");
    }
}

#[test]
fn latin_1_names_cover_their_whole_range_in_order() {
    assert_eq!(named("nbsp"), Some('\u{A0}'));
    assert_eq!(named("yuml"), Some('\u{FF}'));
    assert_eq!(named("minus"), Some('\u{2212}'));
    assert_eq!(named("bogus"), None);
}

#[test]
fn maths_decodes_the_names_of_greek_letters_operators_and_invisible_operators() {
    assert_eq!(
        decode_math("&alpha;&Omega;&sum;&int;&le;&ne;&infin;&rarr;"),
        "αΩ∑∫≤≠∞→"
    );
    assert_eq!(
        decode_math("&InvisibleTimes;&ApplyFunction;&InvisibleComma;&it;&af;&ic;"),
        "\u{2062}\u{2061}\u{2063}\u{2062}\u{2061}\u{2063}"
    );
    assert_eq!(decode_math("&PlusMinus;&pm;&times;&minus;"), "±±×−");
}

#[test]
fn maths_decodes_what_a_book_decodes() {
    for text in [
        "&amp;&lt;&eacute;",
        "&#x221A;&#8721;",
        "&#0;",
        "&bogus;",
        "a & b",
    ] {
        assert_eq!(decode_math(text), decode(text), "{text}");
    }
    assert_eq!(named_math("amp"), Some('&'));
    assert_eq!(named_math("bogus"), None);
}

#[test]
fn a_book_does_not_decode_the_names_of_maths() {
    assert_eq!(decode("&alpha;&InvisibleTimes;"), "&alpha;&InvisibleTimes;");
}
