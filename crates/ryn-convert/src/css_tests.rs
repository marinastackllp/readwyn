use super::*;

#[test]
fn comment_markers_and_script_comments_go() {
    let css = "/**/\n&lt;!--\n body { text-align:justify}\n P { margin:10%; }\n // --&gt;\n/**/";
    assert_eq!(
        clean(css),
        "body { text-align:justify; }\nP { margin:10%; }\n"
    );
}

#[test]
fn a_sheet_decodes_only_its_few_references_and_each_only_once() {
    assert_eq!(
        clean("a::after { content: &quot;&#39;&amp;lt;&quot; }"),
        "a::after { content: \"'&lt;\"; }\n"
    );
    assert_eq!(
        clean("a::after { content: \"&nbsp;&apos;&#039;\" }"),
        "a::after { content: \"&nbsp;&apos;&#039;\"; }\n"
    );
}

#[test]
fn nested_blocks_strings_and_at_statements_stay() {
    let css = "@import url(a.css);\n@media print { p { color: red } }\na::after { content: \"}\" }\n@font-face { font-family: X; src: url(x.ttf) }";
    let out = clean(css);
    assert!(out.contains("@import url(a.css);"), "{out}");
    assert!(
        out.contains("@media print {\np { color: red; }\n}"),
        "{out}"
    );
    assert!(out.contains("a::after { content: \"}\"; }"), "{out}");
    assert!(
        out.contains("@font-face { font-family: X; src: url(x.ttf); }"),
        "{out}"
    );
}

#[test]
fn a_declaration_with_a_missing_file_is_dropped() {
    let css = "p { background: url('gone.png'); color: red }\n@font-face { src: url(x.ttf) }";
    assert_eq!(
        clean_with(css, &|u| u == "x.ttf"),
        "p { color: red; }\n@font-face { src: url(x.ttf); }\n"
    );
}

#[test]
fn an_unclosed_rule_and_stray_text_are_dropped() {
    assert_eq!(clean("& p { x: y }\nq { a: b"), "");
    assert_eq!(clean("} p { x: y }"), "p { x: y; }\n");
}
