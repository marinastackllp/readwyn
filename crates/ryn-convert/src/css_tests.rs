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
    let css = "@import url(a.css);\n@media print { p { color: red } }\n@media screen { @supports (display: grid) { p { color: red } } }\na::after { content: \"}\" }\n@font-face { font-family: X; src: url(x.ttf) }";
    let out = clean(css);
    assert!(out.contains("@import url(a.css);"), "{out}");
    assert!(
        out.contains("@media print {\np { color: red; }\n}"),
        "{out}"
    );
    assert!(
        out.contains("@media screen {\n@supports (display: grid) {\np { color: red; }\n}\n}"),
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

#[test]
fn a_comment_in_a_rule_changes_no_declaration() {
    for css in [
        "p { color: red; /* .x { } */ }",
        "p { /* background: url(gone.png) */ color: red }",
        "p { /* a <b> */ color: red; /* margin: 0; */ }",
        "p { color: /* blue; } */ red }",
        "p { /* it's */ color: red /* \" */ }",
    ] {
        let css = format!("{css}\n.b {{ font-style: italic }}");
        let out = clean_with(&css, &|_| false);
        let words = out.split_whitespace().collect::<Vec<_>>().join(" ");
        assert_eq!(
            words, "p { color: red; } .b { font-style: italic; }",
            "{css}"
        );
    }
    assert_eq!(
        clean("q { quotes: \"/*\" \"*/\"; background: url(a/*b*/c.png) }"),
        "q { quotes: \"/*\" \"*/\"; background: url(a/*b*/c.png); }\n"
    );
}

#[test]
fn a_brace_in_a_string_starts_no_nested_block() {
    assert_eq!(
        clean("a::before { content: \"{\"; color: red }"),
        "a::before { content: \"{\"; color: red; }\n"
    );
}

#[test]
fn a_string_without_its_last_quote_takes_only_its_declaration() {
    let rest = ".b { font-style: italic }";
    for (rule, kept) in [
        ("p { font-family: \"Georgia;\n }", "p { }"),
        (
            "p { color: red; font-family: 'Georgia, serif\r\n }",
            "p { color: red; }",
        ),
        (
            "p { font-family: \"Georgia;\u{C}; color: red }",
            "p { color: red; }",
        ),
        (
            "p { content: \"\\\"\"; color: red }",
            "p { content: \"\\\"\"; color: red; }",
        ),
        (
            "p { content: \"\\201C\n}\" }",
            "p { content: \"\\201C }\"; }",
        ),
        ("p { content: \"a\\\r\n}\" }", "p { content: \"a\\ }\"; }"),
        (
            "@media screen { p { font-family: \"Georgia;\n } }",
            "@media screen { p { } }",
        ),
    ] {
        let out = clean(&format!("{rule}\n{rest}"));
        let words = out.split_whitespace().collect::<Vec<_>>().join(" ");
        assert_eq!(
            words,
            format!("{kept} .b {{ font-style: italic; }}"),
            "{rule}"
        );
    }
}

#[test]
fn a_url_with_escapes_or_a_quoted_bracket_keeps_its_declaration() {
    let css = r#"p { background: url(Old\ Map.png); } q { background: url("King (1).png"); }"#;
    let out = clean_with(css, &|u| ["Old Map.png", "King (1).png"].contains(&u));
    assert_eq!(
        out,
        "p { background: url(Old\\ Map.png); }\nq { background: url(\"King (1).png\"); }\n"
    );
}

#[test]
fn a_url_with_folders_after_backslashes_keeps_its_declaration() {
    let css = r"p { background: #fff url(..\images\a.png); }";
    let out = clean_with(css, &|u| u.replace('\\', "/") == "../images/a.png");
    assert_eq!(out, format!("{css}\n"));
}
