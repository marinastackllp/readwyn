//! An HTML parser reads some markup as text: the content of an element such as `title`, and
//! a tag whose name starts with no ASCII letter. A tag in that text stays text.

use super::*;

fn clean(html: &str) -> String {
    let out = clean_document(html, "OEBPS/text/ch1.xhtml");
    assert_eq!(
        clean_document(&out, "OEBPS/text/ch1.xhtml"),
        out,
        "a second pass changes the result of {html:?}"
    );
    out
}

#[test]
fn an_element_of_text_ends_only_at_its_end_tag() {
    const IMAGE: &str = "<img src=http://zoo.invalid/a.png>";
    for name in ["title", "textarea", "xmp", "noscript", "TITLE"] {
        let end = format!("</{name}>");
        let content = |content: &str| clean(&format!("<{name}>{content}{end}<p>T</p>"));
        let kept = |content: &str| format!("<{name}>{content}{end}<p>T</p>");
        assert_eq!(
            content(&format!("<p title=\"{end}{IMAGE}\">A</p>")),
            kept(&format!(
                "<p title=\"&lt;/{name}>&lt;img src=http://zoo.invalid/a.png>\">A</p>"
            ))
        );
        assert_eq!(
            content(&format!("<p\nclass='c' title='&beta;{end}{IMAGE}'>A</p>")),
            kept(&format!(
                "<p class='c' title='&beta;&lt;/{name}>&lt;img src=http://zoo.invalid/a.png>'>A</p>"
            ))
        );
        assert_eq!(
            content(&format!("<!DOCTYPE html \"{end}{IMAGE}\">A")),
            kept("A")
        );
        assert_eq!(content(&format!("<?xml {end}{IMAGE}?>A")), kept("A"));
        for css in [
            format!("<!-- {end}{IMAGE} -->"),
            format!("<![CDATA[/* {end}{IMAGE} */]]>"),
        ] {
            for style in ["style", "svg:style"] {
                let out = content(&format!("<{style}>{css}</{style}>"));
                let (_, rest) = out.split_once("style>").unwrap_or_default();
                let (css, _) = rest.split_once("</").unwrap_or_default();
                assert!(css.contains("zoo.invalid"), "{out}");
                assert!(!css.contains('<'), "{out}");
            }
        }
    }
    let safe = "<title>A &lt;b&gt; <!-- a note --></title><noscript><p title=\"a > b\">A</p></noscript><textarea>B</textarea>";
    assert_eq!(clean(safe), safe);
}

#[test]
fn a_tag_that_an_html_parser_reads_as_text_holds_no_tag() {
    for name in ["_a", ":a", "é", "_a:b"] {
        assert_eq!(
            clean(&format!(
                "<{name} title=\"<img src=http://zoo.invalid/a.png>\">T</{name}>"
            )),
            format!("<{name} title=\"&lt;img src=http://zoo.invalid/a.png>\">T</{name}>")
        );
        assert_eq!(
            clean(&format!(
                "<{name}<script>x()</{name}<script><{name}<img onerror=\"x()\"/><p>T</p>"
            )),
            "x()<p>T</p>"
        );
        let safe = format!("<{name} title=\"a > b &amp; c\">T</{name}>");
        assert_eq!(clean(&safe), safe);
    }
}

#[test]
fn a_lone_bracket_joins_no_text_behind_removed_markup() {
    for removed in [
        "<_a<b>",
        "<!DOCTYPE html \"<\">",
        "<?xml <?>",
        "<?pi?>",
        "<!-- < -->",
        "<form>",
        "<script></script>",
        "<style/>",
    ] {
        assert_eq!(
            clean(&format!(
                "<p>a < b <{removed}img src=http://zoo.invalid/a.png></p>"
            )),
            "<p>a &lt; b &lt;img src=http://zoo.invalid/a.png></p>"
        );
    }
}
