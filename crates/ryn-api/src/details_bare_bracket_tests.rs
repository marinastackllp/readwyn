use super::{description_text, is_html};

#[test]
fn a_description_with_tags_keeps_the_words_after_a_bare_bracket() {
    assert_eq!(
        description_text("<p>For ages < 10 and their parents.</p><p>We <3 it.</p>"),
        "For ages < 10 and their parents.\nWe <3 it."
    );
    assert_eq!(
        description_text("<p>One</p> a<b holds"),
        "One\na<b holds",
        "no \">\" ends a tag"
    );
}

#[test]
fn a_text_whose_bracket_opens_no_tag_is_not_html() {
    assert!(!is_html("Better than X<Y in every way.\nRead it."));
    assert!(!is_html("The end </3 broke me, 5 > 4"));
    assert!(is_html("One<br/>two"));
    assert!(is_html("One<!-- two -->"));
}

#[test]
fn a_comment_and_an_instruction_of_a_word_processor_do_not_show() {
    assert_eq!(
        description_text("<?xml:namespace prefix = o /><!--StartFragment--><p>One</p>"),
        "One"
    );
}

#[test]
fn a_comment_that_holds_tags_does_not_show() {
    for (html, shown) in [
        (
            "<!--[if gte mso 9]><xml><w:View>Normal</w:View></xml><![endif]--><p>A quiet book.</p>",
            "A quiet book.",
        ),
        ("One<!-- <b>not</b> > shown --> two", "One two"),
        ("One<!-- <script> --> two", "One two"),
        ("One<script>'<!--'</script> two <b>-->", "One two -->"),
        ("One<!-- two <b>three</b>", "Onethree"),
    ] {
        assert_eq!(description_text(html), shown, "{html}");
    }
}

#[test]
fn many_comments_without_an_end_are_read_in_one_pass() {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(description_text(&"x<!--a>".repeat(300_000)));
    });
    let shown = rx.recv_timeout(std::time::Duration::from_secs(10));
    assert_eq!(shown.map(|text| text.len()), Ok(300_000));
}
