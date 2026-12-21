use super::*;

const ALL: &str = "a&b<c>d\"e'f\tg\nh\ri\u{1}j\u{fffe}k\u{ffff}lé";

#[test]
fn each_function_has_its_own_set() {
    assert_eq!(
        text(ALL),
        "a&amp;b&lt;c&gt;d\"e'f\tg\nh\ri\u{1}j\u{fffe}k\u{ffff}lé"
    );
    let mut attr = String::new();
    write_attr(ALL, &mut attr);
    assert_eq!(
        attr,
        "a&amp;b&lt;c>d&quot;e'f&#9;g&#10;h&#13;i\u{1}j\u{fffe}k\u{ffff}lé"
    );
    assert_eq!(
        quoted(ALL),
        "a&amp;b&lt;c&gt;d&quot;e'f\tg\nh\ri\u{1}j\u{fffe}k\u{ffff}lé"
    );
    assert_eq!(xml(ALL), "a&amp;b&lt;c&gt;d&quot;e&apos;f\tg\nh\rijklé");
    let mut style = String::new();
    write_style(ALL, &mut style);
    assert_eq!(
        style,
        "a&amp;b&lt;c>d\"e'f\tg\nh\ri\u{1}j\u{fffe}k\u{ffff}lé"
    );
}

#[test]
fn a_writer_adds_to_what_is_there() {
    let mut out = "x".to_owned();
    write_text("<", &mut out);
    write_attr("\"", &mut out);
    assert_eq!(out, "x&lt;&quot;");
}

#[test]
fn empty_text_stays_empty() {
    assert_eq!(text(""), "");
    assert_eq!(quoted(""), "");
    assert_eq!(xml(""), "");
}

#[test]
fn only_the_characters_of_xml_1_0_stay_in_xml() {
    for allowed in [
        '\t',
        '\n',
        '\r',
        ' ',
        '\u{D7FF}',
        '\u{E000}',
        '\u{FFFD}',
        '\u{10000}',
    ] {
        assert!(is_xml_char(allowed), "{allowed:?}");
    }
    for refused in [
        '\u{0}', '\u{8}', '\u{B}', '\u{C}', '\u{1F}', '\u{FFFE}', '\u{FFFF}',
    ] {
        assert!(!is_xml_char(refused), "{refused:?}");
    }
}

#[test]
fn a_style_keeps_a_child_selector_and_never_ends_a_cdata_section() {
    let mut out = String::new();
    write_style("div > p { content: \"]]>\" } a]]>b", &mut out);
    assert_eq!(out, "div > p { content: \"]]&gt;\" } a]]&gt;b");
}
