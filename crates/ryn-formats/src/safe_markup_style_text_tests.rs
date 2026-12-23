//! The CSS of a `style` element is safe as each parser reads it: without comments and
//! CDATA markers and with its references decoded (XML), and as it is (HTML).

use super::*;

const REMOTE: &str = "q{background:url(https://zoo.invalid/a.png)}";

fn clean(html: &str) -> String {
    let out = clean_document(html, "OEBPS/text/ch1.xhtml");
    assert_eq!(
        clean_document(&out, "OEBPS/text/ch1.xhtml"),
        out,
        "a second pass changes the result of {html:?}"
    );
    out
}

fn assert_no_remote_url(html: &str) {
    let out = clean(html);
    assert!(!out.contains("zoo.invalid"), "{html:?} gives {out:?}");
}

/// The `style` element of the document is one text, and no reading of it loads a remote URL.
fn assert_inert(html: &str) {
    let out = clean(html);
    let (_, rest) = out.split_once("style>").unwrap_or_default();
    let (css, _) = rest.split_once("</").unwrap_or_default();
    assert!(
        !css.is_empty() && !css.contains('<'),
        "{html:?} gives {out:?}"
    );
    for css in [css, &entities::decode(css)] {
        let again = clean_css(css, "a.css");
        assert!(matches!(again, Cow::Borrowed(_)), "{html:?} gives {out:?}");
    }
}

#[test]
fn comments_and_cdata_sections_hide_no_url_of_a_style_element() {
    for css in [
        "@import <![CDATA[\"https://zoo.invalid/a.css\"]]>;",
        "p{background:u<!-- x -->rl(https://zoo.invalid/a.png)}",
        "p{background:u<![CDATA[rl(https://zoo.invalid/a.png)]]>}",
    ] {
        for name in ["style", "svg:style"] {
            assert_no_remote_url(&format!("<{name}>{css}</{name}>"));
        }
    }
    for css in [
        "p{background:u<?x y?>rl(https://zoo.invalid/a.png)}",
        "p{background:u<b/>rl(https://zoo.invalid/a.png)}",
    ] {
        for name in ["style", "svg:style"] {
            assert_inert(&format!("<{name}>{css}</{name}>"));
        }
    }
    let out = clean(
        "<svg:style>p{color:red}@import <![CDATA[\"https://zoo.invalid/a.css\"]]>;</svg:style><p>T</p>",
    );
    assert_eq!(
        out,
        "<svg:style>p{color:red}@import /**/;</svg:style><p>T</p>"
    );
}

#[test]
fn a_style_element_ends_at_the_same_place_for_each_parser() {
    for html in [
        format!("<style><![CDATA[</style>{{}}]]>{REMOTE}</style>"),
        format!("<style><!--</style>-->{REMOTE}</style>"),
        format!("<style>p{{content:\"</stylex>\"}}{REMOTE}</style>"),
    ] {
        let out = clean(&html);
        let style = out.split("</style>").next().unwrap_or_default();
        assert!(!style.contains("zoo.invalid"), "{html:?} gives {out:?}");
        assert!(!style.contains("<!"), "{html:?} gives {out:?}");
    }
    // An HTML parser ends these comments early in the `style` of an SVG image.
    for comment in ["<!-->", "<!--->", "<!-- --!>"] {
        assert_inert(&format!(
            "<svg><style>p{{background:u{comment}rl(https://zoo.invalid/a.png)}}--></style></svg>"
        ));
    }
    // An HTML parser knows more references there, and also without `;`.
    for reference in ["&#114l(", "rl&lpar;", "rl&#40", "&#x72l("] {
        let out = clean(&format!(
            "<svg><style>p{{background:u{reference}//zoo.invalid/a);}}</style></svg>"
        ));
        assert!(!out.contains(reference), "{out}");
    }
}

#[test]
fn a_style_element_holds_no_other_element() {
    let html = "<style><script>x()</script><img src=\"https://zoo.invalid/a.png\"/></style><svg:style><img src=\"a.png\"/></svg:style><p>T</p>";
    let out = clean(html);
    assert!(!out.contains("<script") && !out.contains("<img"), "{out}");
    assert!(out.ends_with("<p>T</p>"), "{out}");
    // Without its end tag, a prefixed `style` holds the text of the book.
    assert_eq!(
        clean("<div><svg:style><p>One</p></div><p>Two</p>"),
        "<div><p>One</p></div><p>Two</p>"
    );
    assert_eq!(
        clean("<svg:style><p>One</p><p>Two</p>"),
        "<p>One</p><p>Two</p>"
    );
    let nested = clean(&format!(
        "<div><x:style><svg:style>{REMOTE}</svg:style></div>"
    ));
    assert!(!nested.contains("style"), "{nested}");
}

#[test]
fn an_empty_style_element_starts_no_style_sheet() {
    // An HTML parser reads the text after `<style/>` as CSS.
    let out = clean(&format!("<style/>{REMOTE}<p>T</p>"));
    assert_eq!(out, format!("{REMOTE}<p>T</p>"));
}

#[test]
fn a_tag_has_only_references_that_each_parser_decodes() {
    for tag in [
        "<a href=\"javascript&#58alert(1);\">T</a>",
        "<img src=\"&#47/zoo.invalid/a;\"/>",
        "<img src=\"&#x2F/zoo.invalid/images/a-long-name.png\"/>",
        "<p style=\"background:u&#114l(https://zoo.invalid/images/a.png)\">T</p>",
    ] {
        let out = clean(tag);
        assert!(!out.contains("&#"), "{out}");
    }
    let out = clean("<img src=\"&sol;/zoo.invalid/a.png\"/>");
    assert!(!out.contains("&sol;"), "{out}");
    let out = clean("<p style=\"--a:&#+34;;background:url(//zoo.invalid/a);--b:&#+34;\">T</p>");
    assert!(!out.contains("&#"), "{out}");
    let out = clean("<set attributeName=\"hre&#102\" to=\"a.png\"/>");
    assert!(!out.contains("&#"), "{out}");
    let out = clean(
        "<animate attributeName=\"filter\" values=\"none&#x;url(http://zoo.invalid/a.svg#a)\"/>",
    );
    assert!(!out.contains("&#"), "{out}");
    // A name that the app does not know stays in an attribute with text.
    let text = "<img src=\"a.png\" alt=\"&alpha;\"/><mfenced open=\"&lang;\" close=\"&rang;\"><mi>x</mi></mfenced><a href=\"ch2.xhtml?a=1&amp;b=2\" title=\"&beta;\" aria-label=\"&gamma;\">T</a>";
    assert_eq!(clean(text), text);
    assert_eq!(
        clean("<a onclick=\"x()\" title='&beta;' lang=en href=\"b.xhtml\">T</a>"),
        "<a title='&beta;' lang=\"en\" href=\"b.xhtml\">T</a>"
    );
    assert_eq!(
        clean("<a href=\"https://example.com/?a=1&b=2\" title=\"&#8217;\">T</a>"),
        "<a href=\"https://example.com/?a=1&amp;b=2\" title=\"&#8217;\">T</a>"
    );
}

#[test]
fn an_escaped_style_sheet_is_safe_also_without_its_references_decoded() {
    assert_no_remote_url(&format!("<style>&lt;!--url(a')'{REMOTE}'</style>"));
}

#[test]
fn a_safe_style_element_keeps_its_bytes() {
    for css in [
        "<!-- p > a { color: red; } -->",
        "/*<![CDATA[*/ p > a { color: red; } /*]]>*/",
        "<![CDATA[ p > a { background: url(a.png); } ]]>",
        "p { background: url(a.png?b=1&amp;c=2); } <!-- a note --> &gt;",
        "@media (width &lt; 600px) { p { color: red; } }",
    ] {
        for name in ["style", "svg:style"] {
            let html = format!("<{name}>{css}</{name}><p>T</p>");
            assert_eq!(clean(&html), html);
        }
    }
    // A `<` in a page that is no XML loses no rule.
    let out = clean("<style>/* h1<h2 */ p{color:red}</style>");
    assert_eq!(out, "<style>/* h1&lt;h2 */ p{color:red}</style>");
    // The rules in a comment stay for the readers that use them.
    let out = clean(&format!(
        "<style><!-- p{{}} b{{color:red}}{REMOTE} --></style>"
    ));
    assert!(out.contains("b{color:red}q{background:/**/}"), "{out}");
}

#[test]
fn a_nul_hides_no_url_of_a_style_element() {
    for css in [
        "@im\0port url(https://zoo.invalid/a.css);",
        "@import u\0rl(https://zoo.invalid/a.css);",
        "@import \"ht\0tps://zoo.invalid/a.css\";",
        "@import ht\0tps://zoo.invalid/a.css;",
        "p{background:u\0rl(https://zoo.invalid/a.png)}",
    ] {
        for name in ["style", "svg:style"] {
            assert_no_remote_url(&format!("<{name}>{css}</{name}>"));
            assert_no_remote_url(&format!("<svg><{name}>{css}</{name}></svg>"));
        }
    }
    assert_eq!(
        clean("<style>p{co\0lor:red}</style><p>T</p>"),
        "<style>p{color:red}</style><p>T</p>"
    );
}
