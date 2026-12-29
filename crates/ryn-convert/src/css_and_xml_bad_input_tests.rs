use super::*;

#[test]
fn fuzz_css_clean_odd_input_does_not_panic() {
    let inputs = [
        "",
        "/",
        "/*",
        "a{/*",
        "a{\"\\",
        "a{'",
        "{",
        "}",
        "{}",
        "a{}}}",
        "@",
        "@;",
        "@charset \"x\";",
        "&lt;!--&gt;",
        "&amp;lt;p{x:y}",
        "é{ü:ß}",
        "a{b{c{",
        "a{ content: \"{\" }",
        "a{ b: url( }",
        "a{ b: URL(é) url(",
        "\u{1F600}{\u{1F600}:url(\u{1F600})}",
    ];
    for css in inputs {
        let _ = clean(css);
        let _ = clean_with(css, &|u| u.len() % 2 == 0);
        let _ = urls(css);
    }
}

#[test]
fn fuzz_css_urls_with_multibyte_text() {
    assert_eq!(urls("src: URL(é.ttf) url('İ.png')"), ["é.ttf", "İ.png"]);
    assert_eq!(urls("x: url("), Vec::<String>::new());
}

#[test]
fn fuzz_xml_parse_odd_input_does_not_panic() {
    let inputs = [
        "",
        "<",
        "</a>",
        "<a",
        "<a b>",
        "<a b=>",
        "<a b='",
        "<a/></a></a>",
        "text<a>more</A>end",
        "<x:a><y:A></b:a>",
        "<![CDATA[",
        "<!--",
        "<?xml",
        "<script>",
        "<style></style",
    ];
    for src in inputs {
        let doc = crate::xml::parse(src);
        let _ = doc.find("a");
        let _ = doc.text();
    }
}
