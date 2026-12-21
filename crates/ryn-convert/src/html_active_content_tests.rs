//! The cleaner of the converters keeps no active content: the rules of
//! `ryn_formats::safe_markup` hold for the HTML tree, for SVG and MathML, and for the HTML
//! inside a `foreignObject` (`docs/security.md`, "Files that the app writes from a book").

use super::*;

fn clean_html(html: &str) -> String {
    let (nodes, head) = take_head(parse(html));
    let cleaned = Cleaner::new().clean(nodes);
    Document {
        title: head.title.unwrap_or_default(),
        nodes: cleaned.nodes,
        ..Document::default()
    }
    .to_xhtml()
}

#[test]
fn an_inline_svg_keeps_no_script_link_frame_or_plug_in() {
    let out = clean_html(
        "<p>Zoo text.</p><svg xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"100\"><a xlink:href=\"javascript:document.title='ZOO'\"><text x=\"10\">svg link</text></a><a href=\"javascript:alert(1)\"><rect width=\"5\"/></a><set attributeName=\"href\" to=\"javascript:alert(1)\"/><animate attributeName=\"xlink:href\" values=\"javascript:alert(1)\"/><foreignObject width=\"100\"><iframe src=\"https://zoo.invalid/frame\"></iframe><object data=\"https://zoo.invalid/o.swf\"></object><p onclick=\"alert(1)\">ZOOFOREIGN</p></foreignObject><handler type=\"application/ecmascript\">alert(1)</handler><image xlink:href=\"https://zoo.invalid/a.png\"/></svg>",
    );
    for gone in [
        "javascript",
        "<set",
        "<animate",
        "<iframe",
        "<object",
        "zoo.invalid",
        "onclick",
        "handler",
        "alert",
    ] {
        assert!(!out.contains(gone), "{gone} in {out}");
    }
    assert!(out.contains("<text x=\"10\">svg link</text>"), "{out}");
    assert!(out.contains("ZOOFOREIGN"), "{out}");
}

#[test]
fn links_images_and_styles_of_html_keep_no_script_and_no_remote_file() {
    let out = clean_html(
        "<p style=\"color: red; background: url(javascript:alert(1)); width: expression(alert(1))\">A <a href=\"javascript:alert(1)\">one</a> <a href=\"data:text/html,x\">two</a> <a href=\"https://example.com/\">web</a> <img src=\"https://zoo.invalid/a.png\" alt=\"x\"/><img src=\"file:///etc/passwd\" alt=\"y\"/><img src=\"../images/a.png\" alt=\"z\"/></p>",
    );
    for gone in ["javascript", "expression", "data:", "zoo.invalid", "file:"] {
        assert!(!out.contains(gone), "{gone} in {out}");
    }
    assert!(out.contains("style=\"color: red\""), "{out}");
    assert!(
        out.contains("<a href=\"https://example.com/\">web</a>"),
        "{out}"
    );
    assert!(
        out.contains("<img src=\"../images/a.png\" alt=\"z\"/>"),
        "{out}"
    );
}
