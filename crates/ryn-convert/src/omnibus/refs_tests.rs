use super::*;

#[test]
fn a_moved_image_gets_a_relative_reference_and_the_text_stays() {
    let html = "<p>A &amp; b<img src=\"../images/a.jpg\" alt=\"\"/> and <a href=\"c2.xhtml#n1\">note</a>.</p>";
    let out = rewrite_markup(
        html,
        "book-2/OEBPS/text/c1.xhtml",
        "book-2/OEBPS/text/c1.xhtml",
        &mut |path, _| {
            if path == "book-2/OEBPS/images/a.jpg" {
                Target::Moved("book-1/images/a.jpg".into(), None)
            } else {
                Target::Keep
            }
        },
    );
    assert_eq!(
        out,
        "<p>A &amp; b<img src=\"../../../book-1/images/a.jpg\" alt=\"\"/> and <a href=\"c2.xhtml#n1\">note</a>.</p>"
    );
}

#[test]
fn a_link_out_of_the_book_loses_its_href() {
    let html = "<p><a class=\"x\" href=\"other.xhtml#a\">See</a> <a href=\"#b\">here</a></p>";
    let out = rewrite_markup(
        html,
        "t/c.xhtml",
        "t/c.xhtml",
        &mut |path, fragment| match (path, fragment) {
            ("t/other.xhtml", _) => Target::Gone,
            ("t/c.xhtml", Some("b")) => Target::Moved("t/d.xhtml".into(), Some("b".into())),
            _ => Target::Keep,
        },
    );
    assert_eq!(
        out,
        "<p><a class=\"x\">See</a> <a href=\"d.xhtml#b\">here</a></p>"
    );
}

#[test]
fn css_urls_and_imports_change() {
    let css = "@import 'base.css';\n@font-face { src: url( \"../fonts/F.ttf\" ) } p { background: url(i.png) }";
    let refs = references(css, "s/style.css", true);
    assert_eq!(
        refs.iter().map(|(p, _)| p.as_str()).collect::<Vec<_>>(),
        ["s/base.css", "fonts/F.ttf", "s/i.png"]
    );
    let out = rewrite_css(css, "s/style.css", "s/style.css", &mut |path, _| {
        if path == "fonts/F.ttf" {
            Target::Moved("x/F.ttf".into(), None)
        } else {
            Target::Keep
        }
    });
    assert_eq!(
        out,
        "@import 'base.css';\n@font-face { src: url( \"../x/F.ttf\" ) } p { background: url(i.png) }"
    );
}

#[test]
fn external_references_and_data_attributes_stay() {
    let html = "<a href=\"https://example.com/a\" data-x=\"y.png\">x</a><img src=\"data:image/png;base64,AA\"/>";
    let refs = references(html, "c.xhtml", false);
    assert!(refs.is_empty(), "{refs:?}");
}
