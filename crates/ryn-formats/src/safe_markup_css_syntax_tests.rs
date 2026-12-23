//! The cleaner reads CSS in the same tokens as a reading system, so no text of a book
//! hides a remote URL from it.

use super::*;

const REMOTE: &str = "q{background:url(http://zoo.invalid/x.png)}";

fn assert_no_remote_url(css: &str) {
    let out = clean_css(css, "OEBPS/styles/a.css");
    assert!(!out.contains("zoo.invalid"), "{css:?} gives {out:?}");
}

#[test]
fn a_string_ends_at_each_line_break_of_css() {
    for css in [
        format!("p{{content:\"x\r}}{REMOTE}"),
        format!("p{{content:\"x\u{C}}}{REMOTE}"),
        format!("p{{content:\"x\r\n}}{REMOTE}"),
        "q{background:\\75\r\nrl(http://zoo.invalid/x.png)}".to_owned(),
        // The white space after a hexadecimal escape and an escaped line break end no string.
        format!("p{{content:\"\\75\n\"}}{REMOTE}"),
        format!("p{{content:\"\\75\r\n\"}}{REMOTE}"),
        format!("p{{content:\"x\\\r\n\"}}{REMOTE}"),
    ] {
        assert_no_remote_url(&css);
    }
    let text = "p{content:\"x\\\r\nurl(http://zoo.invalid/x.png)\"}\r\n";
    assert_eq!(clean_css(text, "a.css"), text);
}

#[test]
fn a_url_without_quotes_ends_at_its_first_bracket() {
    for before in [
        "p{background:url(a'b)}",
        "p{background:url(a\"b)}",
        "p{background:url( a(b)}",
        "p{background:url(a\\)'b)}",
        "<!--url(a'b)",
        // These are no URL: a number with a unit, and a name after `#`, before a bracket.
        "p{x:1url(a'b) ')}",
        "p{x:#url(a'b) ')}",
        "p{x:-1.5e3url(a'b) ')}",
    ] {
        assert_no_remote_url(&format!("{before}{REMOTE}"));
    }
    let safe = "p{background:url(a'b)}q{background:url( images/a\\)b.png )}";
    assert_eq!(clean_css(safe, "a.css"), safe);
}

#[test]
fn a_comment_hides_no_url_of_an_import_or_an_image_set() {
    for css in [
        "@import/**/\"http://zoo.invalid/a.css\";",
        "@import /* a */ \"http://zoo.invalid/a.css\";",
        "@import/**/ /*'*/'http://zoo.invalid/a.css';",
        "p{background:image-set(/*'*/\"http://zoo.invalid/x.png\" 1x)}",
        "p{background:image-set(/*)*/\"http://zoo.invalid/x.png\" 1x)}",
        "p{background:image-set(url(a'b) 1x, \"http://zoo.invalid/x.png\" 2x)}",
    ] {
        assert_no_remote_url(css);
    }
    let safe = "/* \"http://zoo.invalid/\" */@import/**/\"b.css\";p{background:image-set(/*'*/\"b.png\" 1x)}";
    assert_eq!(clean_css(safe, "a.css"), safe);
}

#[test]
fn a_style_attribute_splits_as_css_does() {
    for style in [
        "quotes:'\\'; y:';background:url(http://zoo.invalid/x.png)",
        "/*'*/quotes:'; y:';background:url(http://zoo.invalid/x.png)",
        "background:url(a'b);background:url(http://zoo.invalid/x.png)",
        // An XML parser reads a line break of an attribute as a space.
        "a:'x\n';background:url(http://zoo.invalid/x.png);b:'y'",
        "a:'x\r\n';background:url(http://zoo.invalid/x.png);b:'y'",
        "a:'x\r';background:url(http://zoo.invalid/x.png);b:'y'",
    ] {
        let out = clean_document(&format!("<p style=\"{style}\">T</p>"), "ch1.xhtml");
        assert!(!out.contains("zoo.invalid"), "{style:?} gives {out:?}");
    }
    assert_eq!(
        clean_declarations(
            "quotes: '\\'; y:'; background: url(http://zoo.invalid/x.png); color: red",
            None
        ),
        "quotes: '\\'; y:'; color: red"
    );
    // The declarations that stay must not join to other tokens.
    let joined = "a:'x\n;behavior:x;b:';background:url(http://zoo.invalid/x.png)";
    assert_eq!(clean_declarations(joined, None), "");
    let fill = "<rect fill=\"'x\n' url(http://zoo.invalid/x.png) 'y'\"/>";
    assert_eq!(clean_document(fill, "a.svg"), "<rect/>");
    let lines = "<p style=\"margin: 0;\n  color: red\">T</p>";
    assert_eq!(clean_document(lines, "ch1.xhtml"), lines);
}

#[test]
fn a_cut_url_leaves_no_new_url_behind() {
    for css in [
        "p{}/url(https://zoo.invalid/a)*\"*/ q{background:url(https://zoo.invalid/b.png)}\"",
        "@import url(https://zoo.invalid/a.css) \"https://zoo.invalid/b.css\";",
        "@import image-set(\"https://zoo.invalid/a.css\")'https://zoo.invalid/b.css';",
        "@import \"https://zoo.invalid/a.css\" \"https://zoo.invalid/b.css\";",
        "q{background:u/**/url(https://zoo.invalid/a)rl(https://zoo.invalid/b.png)}",
        "@impor\\74\"https://zoo.invalid/a\"url(a'b)\"');q{background:url(https://zoo.invalid/b.png)}\"",
        "@impor\\74 \"https://zoo.invalid/a\"url(a'b)\"');q{background:url(https://zoo.invalid/b.png)}\"",
    ] {
        let out = clean_css(css, "a.css");
        let again = clean_css(&out, "a.css");
        assert!(matches!(again, Cow::Borrowed(_)), "{out:?} gives {again:?}");
    }
}

#[test]
fn each_value_of_an_animation_is_read_alone() {
    let hidden = "<animate attributeName=\"fill\" values=\"'x;url(http://zoo.invalid/x.png);y'\"/>";
    assert_eq!(
        clean_document(hidden, "a.svg"),
        "<animate attributeName=\"fill\"/>"
    );
    let safe = "<animate attributeName=\"fill\" values=\"red; url(#a);blue\"/>";
    assert_eq!(clean_document(safe, "a.svg"), safe);
}

#[test]
fn an_image_set_takes_no_url_from_another_place() {
    for css in [
        "p{--a:\"http://zoo.invalid/x.png\";background:image-set(var(--a) 1x)}",
        "p{--a:\"http://zoo.invalid/x.png\";background:-webkit-image-set(\"b.png\" 1x, V\\61r(--a) 2x)}",
        "p{background:image-set(attr(data-a) 1x)}",
        "@function --f(){result:\"http://zoo.invalid/x.png\"}p{background:image-set(--f() 1x)}",
    ] {
        let out = clean_css(css, "a.css");
        assert!(!out.contains("image-set"), "{css:?} gives {out:?}");
    }
    let safe = "p{--a:\"/\";--b:url(b.png);background:var(--b);color:var(--c)}q{background:image-set(\"b.png\" 1x)}";
    assert_eq!(clean_css(safe, "a.css"), safe);
}

#[test]
fn a_src_function_holds_a_url() {
    for css in [
        "p{background:src(\"http://zoo.invalid/x.png\")}",
        "p{background:S\\72 c( /**/ 'http://zoo.invalid/x.png' )}",
        "@import src(\"http://zoo.invalid/a.css\");",
    ] {
        assert_no_remote_url(css);
    }
    let out = clean_css(
        "p{--a:\"http://zoo.invalid/x.png\";background:src(var(--a))}",
        "a.css",
    );
    assert!(!out.contains("src("), "{out}");
    let safe = "@import src(\"b.css\");@font-face{src:src(\"b.ttf\") format(\"truetype\")}";
    assert_eq!(clean_css(safe, "a.css"), safe);
}

#[test]
fn an_import_of_a_bare_word_loads_no_remote_url() {
    for css in [
        "@import http://zoo.invalid/a.css;",
        "@import http://zoo.invalid/a.css",
        "@import //zoo.invalid/a.css;",
        "@import HTTP:\\\\zoo.invalid/a.css screen;",
        "@import /* a */ http://zoo.invalid/a.css http://zoo.invalid/b.css;",
        "@import\n\"http://zoo.invalid/a.css\" http://zoo.invalid/b.css;",
    ] {
        assert_no_remote_url(css);
    }
    assert_eq!(
        clean_css("@import http://zoo.invalid/a.css;p{color:red}", "a.css"),
        "@import /**/;p{color:red}"
    );
    let safe = "@import b.css;@import ;@import \"b.css\" screen;p{color:red}";
    assert_eq!(clean_css(safe, "a.css"), safe);
    // A read of each word again up to its end would take hours.
    let long = "@import:".repeat(200_000);
    assert_eq!(clean_css(&long, "a.css"), long);
}
