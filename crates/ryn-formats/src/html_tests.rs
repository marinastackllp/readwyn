use super::*;

#[test]
fn keeps_body_text_and_skips_head_and_style() {
    let html = "<?xml version=\"1.0\"?><!DOCTYPE html><html><head><title>T</title>\
            <style>p { margin: 0 }</style></head><body><p>Hello <b>wor</b>ld</p>\n\
            <p>Second&nbsp;para &amp; more</p></body></html>";
    assert_eq!(html_to_text(html), "Hello world\nSecond\u{a0}para & more");
}

#[test]
fn skips_script_content_with_markup_inside() {
    let html = "<body><script>if (a < b) { x = \"</p>\"; }</script><p>Text</p></body>";
    assert_eq!(html_to_text(html), "Text");
    let html = "<body><SCRIPT type='x'>var a = '<p>no</p>';</SCRIPT>yes</body>";
    assert_eq!(html_to_text(html), "yes");
}

#[test]
fn decodes_entities() {
    assert_eq!(html_to_text("<p>&#2949;&#x0B85;&#X0b85;</p>"), "அஅஅ");
    assert_eq!(
        html_to_text("<p>&lt;a&gt; &quot;q&quot; &apos;s&apos;</p>"),
        "<a> \"q\" 's'"
    );
    assert_eq!(html_to_text("<p>&eacute;&mdash;&hellip;</p>"), "é—…");
    assert_eq!(html_to_text("<p>&unknown; &amp</p>"), "&unknown; &amp");
    assert_eq!(
        html_to_text("<p>&#0; &#xFFFFFFFF;</p>"),
        "\u{FFFD} \u{FFFD}"
    );
}

#[test]
fn a_broken_reference_in_a_book_stays_or_becomes_a_replacement_character() {
    assert_eq!(
        html_to_text("<p>&#xZZ; &#x; &#xD800; &#x110000; &#99999999999;</p>"),
        "\u{FFFD} \u{FFFD} \u{FFFD} \u{FFFD} \u{FFFD}"
    );
    assert_eq!(html_to_text("<p>&#; a & b &amp c</p>"), "&#; a & b &amp c");
    assert_eq!(html_to_text("<p>&#+65;</p>"), "A");
    let far = format!("&#{};", "0".repeat(30));
    assert_eq!(html_to_text(&format!("<p>{far}</p>")), "\u{FFFD}");
    let too_far = format!("&#{};", "0".repeat(31));
    assert_eq!(html_to_text(&format!("<p>{too_far}</p>")), too_far);
}

#[test]
fn skips_comments_and_keeps_cdata() {
    assert_eq!(html_to_text("<p>a<!-- hidden <p>x</p> -->b</p>"), "ab");
    assert_eq!(html_to_text("<p><![CDATA[x<y]]></p>"), "x<y");
}

#[test]
fn block_elements_start_new_lines() {
    assert_eq!(
        html_to_text("<div>one<br/>two</div><div>three</div><h1>four</h1>five"),
        "one\ntwo\nthree\nfour\nfive"
    );
    assert_eq!(html_to_text("<p>a</p><mbp:pagebreak/><p>b</p>"), "a\nb");
}

#[test]
fn collapses_ascii_whitespace() {
    assert_eq!(html_to_text("<p>  a \n\t b  </p>\n\n<p> c </p>"), "a b\nc");
}

#[test]
fn keeps_tamil_text_unchanged() {
    let text = "அறம் என்பது ஒரு சிறுகதைத் தொகுப்பு.";
    assert_eq!(html_to_text(&format!("<body><p>{text}</p></body>")), text);
}

#[test]
fn tolerates_malformed_markup() {
    assert_eq!(html_to_text("<p>unclosed <b>bold"), "unclosed bold");
    assert_eq!(html_to_text("a < b and c<"), "a < b and c<");
    assert_eq!(html_to_text("<p attr=\"unterminated>text"), "");
    assert_eq!(html_to_text("<head><title>x</title><body><p>y</p>"), "y");
    assert_eq!(html_to_text("</p></div>text"), "text");
    assert_eq!(html_to_text("<p>a<!-- open comment"), "a");
}

#[test]
fn the_text_of_a_book_has_the_symbols_that_html_4_names() {
    assert_eq!(html_to_text("<p>&alpha; &ne; &hearts;</p>"), "α ≠ ♥");
}
