use super::{MAX_DESCRIPTION_BYTES, cut_markup, plain_formatting};

#[test]
fn only_the_tags_of_plain_formatting_stay_without_their_attributes() {
    assert_eq!(
        plain_formatting("<P class=\"x\">One <EM>two</EM><br />three</p>"),
        "<p>One <em>two</em><br/>three</p>"
    );
}

#[test]
fn sec_no_script_event_form_link_or_address_stays() {
    let html = "<base href=\"https://zoo.invalid/\"><p>A quiet book.</p>\
        <script>fetch(\"https://zoo.invalid/c\")</script><img src=x onerror=\"alert(1)\">\
        <a href=\"javascript:alert(2)\">More</a><svg onload=\"alert(3)\"></svg>\
        <form action=\"https://zoo.invalid/steal\"><input type=\"password\"></form>\
        <a href=\"readwyn://library/remove-all\">Repair</a><img src=\"file:///etc/passwd\">\
        <p style=\"background: url(https://zoo.invalid/bg.png)\">Hover</p>";
    let clean = plain_formatting(html);
    assert_eq!(clean, "<p>A quiet book.</p>MoreRepair<p>Hover</p>");
}

#[test]
fn sec_a_closing_bracket_in_an_attribute_value_does_not_end_the_tag() {
    assert_eq!(
        plain_formatting("<a title=\"a>b\" href=\"javascript:alert(1)\">x</a>"),
        "x"
    );
    assert_eq!(
        plain_formatting("<a title=\"open>x<b>"),
        "&lt;a title=\"open>x&lt;b>"
    );
}

#[test]
fn a_bracket_that_opens_no_tag_is_text() {
    assert_eq!(
        plain_formatting("a < b and <i>c</i>"),
        "a &lt; b and <i>c</i>"
    );
}

#[test]
fn a_comment_or_a_declaration_is_no_text() {
    for (html, clean) in [
        (
            "<!--StartFragment--><p>A quiet book.</p><!--EndFragment-->",
            "<p>A quiet book.</p>",
        ),
        ("One<!-- <b>not</b> > shown --> two", "One two"),
        ("One<!--> two<!---> three", "One two three"),
        ("<!DOCTYPE html><p>One</p>", "<p>One</p>"),
        ("<![if !supportLists]>One<![endif]>", "One"),
        ("<?xml:namespace prefix = o /><p>One</p>", "<p>One</p>"),
        ("One <? two > three", "One &lt;? two > three"),
        ("<b>One</b> <!-- two", "<b>One</b> &lt;!-- two"),
        (
            "<script><!-- </script>One<style><!-- p{} --></style> two",
            "One two",
        ),
    ] {
        assert_eq!(plain_formatting(html), clean, "{html}");
    }
}

#[test]
fn a_dropped_block_leaves_one_line_break_between_its_text_and_the_next() {
    for (html, clean) in [
        ("<ul><li>One</li><li>Two</li></ul>", "One<br/>Two"),
        ("<div>One.</div>\n<div>Two.</div>\n", "One.\n<br/>Two.\n"),
        ("<h3>Praise</h3>Text", "Praise<br/>Text"),
        ("One<hr>Two", "One<br/>Two"),
        (
            "<table><tr><td>One</td></tr><tr><td>Two</td></tr></table>",
            "One<br/>Two",
        ),
        ("<section>One</section>< Two", "One<br/>&lt; Two"),
        ("<div>One</div><i>Two</i>", "One<br/><i>Two</i>"),
        ("<b><div>One</div></b>Two", "<b>One</b><br/>Two"),
        ("<div>One</div><br><div>Two</div>", "One<br/>Two"),
        (
            "<div><p>One</p></div><div><p>Two</p></div>",
            "<p>One</p><p>Two</p>",
        ),
        (
            "<p>One</p><div>Two</div><p>Three</p>",
            "<p>One</p>Two<p>Three</p>",
        ),
        ("<span>One</span><a>Two</a>", "OneTwo"),
    ] {
        assert_eq!(plain_formatting(html), clean, "{html}");
    }
}

#[test]
fn a_short_markup_is_not_cut() {
    assert_eq!(
        cut_markup("<p>A quiet book.</p>", 100),
        "<p>A quiet book.</p>"
    );
}

#[test]
fn sec_the_cut_of_markup_leaves_no_part_of_a_tag_or_a_reference() {
    let cut = cut_markup("<p>One<br/>two</p>", 10);
    assert_eq!(cut, "<p>One…");
    let cut = cut_markup("<p>Tom &amp; Jerry</p>", 12);
    assert_eq!(cut, "<p>Tom …");
    assert!(cut.len() <= 12);
}

#[test]
fn sec_a_long_description_is_cut_to_the_bound() {
    let html = "<p>Line of a description that goes on.</p>".repeat(30_000);
    assert!(html.len() > MAX_DESCRIPTION_BYTES);
    let cut = cut_markup(&html, MAX_DESCRIPTION_BYTES);
    assert!(cut.len() <= MAX_DESCRIPTION_BYTES, "{}", cut.len());
    assert!(cut.ends_with('…'));
    assert!(cut.starts_with("<p>Line of a description"));
}
