use super::*;

fn all(text: &str, full: &str, css: bool) -> Vec<String> {
    let mut paths = Vec::new();
    references(text, full, css, &mut |path, _| paths.push(path.to_owned()));
    paths
}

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
fn sec_many_references_to_a_file_with_a_long_path_give_no_large_file() {
    let html = "<img src=\"p\"/>".repeat(500_000) + "<a href=\"gone\">Zoo</a>";
    let size = html.len();
    let long = "f".repeat(1_000);
    let limit = std::time::Duration::from_secs(30);
    let out = ryn_test_rules::cpu::within(limit, "500,000 references", move || {
        rewrite_markup(&html, "c", "c", &mut |path, _| match path {
            "gone" => Target::Gone,
            _ => Target::Moved(long.clone(), None),
        })
    });
    assert!(out.starts_with("<img src=\"ffff"));
    assert!(out.len() < size + (2 << 20), "{size} gave {}", out.len());
    assert!(out.ends_with("<a>Zoo</a>"));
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
    let refs = all(css, "s/style.css", true);
    assert_eq!(refs, ["s/base.css", "fonts/F.ttf", "s/i.png"]);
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
    let refs = all(html, "c.xhtml", false);
    assert!(refs.is_empty(), "{refs:?}");
}

#[test]
fn a_css_url_with_escapes_names_its_file() {
    let css = r#"@import "Old\ Base.css"; p { background: url(../Images/Old\ Map.png) } q { background: url('King\'s \28 1\29.png') } b { background: url(a\).png) } i { mask: url(m.svg#a\.b) }"#;
    let refs = all(css, "OEBPS/Styles/a.css", true);
    for file in [
        "OEBPS/Styles/Old Base.css",
        "OEBPS/Images/Old Map.png",
        "OEBPS/Styles/King's (1).png",
        "OEBPS/Styles/a).png",
    ] {
        assert!(refs.iter().any(|path| path == file), "{file}: {refs:?}");
    }
    let out = rewrite_css(
        css,
        "b2/Styles/a.css",
        "b2/Styles/a.css",
        &mut |path, fragment| match path {
            "b2/Styles/Old Base.css" | "b2/Images/Old Map.png" | "b2/Styles/m.svg" => {
                Target::Moved(path.replacen("b2", "b1", 1), fragment.map(str::to_owned))
            }
            _ => Target::Keep,
        },
    );
    assert_eq!(
        out,
        r#"@import "../../b1/Styles/Old%20Base.css"; p { background: url(../../b1/Images/Old%20Map.png) } q { background: url('King\'s \28 1\29.png') } b { background: url(a\).png) } i { mask: url(../../b1/Styles/m.svg#a.b) }"#
    );
}

#[test]
fn a_moved_css_url_keeps_its_brackets_and_quotes_encoded() {
    let css = "@import 'King%27s.css'; @font-face { src: url(../Fonts/G%20%281%29.ttf) } p { background: url('King%27s.png') }";
    let out = rewrite_css(css, "b2/s/a.css", "b2/s/a.css", &mut |path, _| {
        Target::Moved(path.replacen("b2", "b1", 1), None)
    });
    assert_eq!(
        out,
        "@import '../../b1/s/King%27s.css'; @font-face { src: url(../../b1/Fonts/G%20%281%29.ttf) } p { background: url('../../b1/s/King%27s.png') }"
    );
}
