use super::*;
use crate::ChapterText;

const PATH: &str = "OEBPS/text/ch1.xhtml";

fn clean(html: &str) -> String {
    clean_document(html, PATH)
}

#[test]
fn a_safe_document_keeps_every_byte() {
    let html = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xml:lang=\"en\"><head><title>T</title><link rel=\"stylesheet\" href=\"../styles/a.css\"/><style>p { background: url(../images/a.png); } a > b { color: red; }</style></head><body class=\"b\"><!-- a note --><p id=\"p1\" style=\"margin: 0\">One &amp; <a href=\"ch2.xhtml#x\">two</a> <a href=\"https://example.com/?a=1&amp;b=2\">web</a> <a href=\"mailto:a@example.com\">mail</a></p><p><img src=\"../images/a.png\" alt=\"A\"/><![CDATA[ a > b ]]></p><svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\"><use xlink:href=\"#g\"/><rect fill=\"url(#grad)\"/><image href=\"data:image/png;base64,AA\"/></svg><details open=\"open\"><summary>S</summary></details></body></html>";
    assert_eq!(clean(html), html);
}

#[test]
fn scripts_go_with_their_content_in_any_case_and_with_any_prefix() {
    let html = "<html><head><script>document.title = \"RAN\";</script></head><body><p>Before.</p><SCRIPT>window.location = \"RAN\";</SCRIPT><svg:svg xmlns:svg=\"http://www.w3.org/2000/svg\"><svg:script type=\"text/ecmascript\"><![CDATA[ alert(\"RAN\"); ]]></svg:script><svg:foreignObject><div><script>alert(\"RAN\")</script></div></svg:foreignObject><handler type=\"application/ecmascript\">alert(\"RAN\")</handler></svg:svg><script src=\"https://zoo.invalid/a.js\"/><p>After.</p></body></html>";
    let out = clean(html);
    assert!(!out.contains("RAN"), "{out}");
    assert!(!out.to_ascii_lowercase().contains("<script"), "{out}");
    assert!(!out.contains("handler"), "{out}");
    assert!(!out.contains("zoo.invalid"), "{out}");
    assert!(
        out.contains("<p>Before.</p>") && out.contains("<p>After.</p>"),
        "{out}"
    );
    assert!(
        out.contains("<svg:foreignObject><div></div></svg:foreignObject>"),
        "{out}"
    );
    assert_eq!(ChapterText::parse(&out).text(), "Before. After.");
}

#[test]
fn an_unclosed_prefixed_script_ends_with_its_parent() {
    let html = "<body><div><svg:script>alert(1)</div><p>Kept.</p></body>";
    assert_eq!(clean(html), "<body><div></div><p>Kept.</p></body>");
}

#[test]
fn event_attributes_and_script_links_go() {
    let html = "<body onload=\"x()\"><p onclick=\"x()\" ONMOUSEOVER=\"x()\" class=\"c\">Text</p><a href=\"javascript:alert(1)\">one</a><a href=\"JaVaScRiPt:alert(1)\">two</a><a href=\"java&#x09;script:alert(1)\">three</a><a href=\" javascript:alert(1)\">four</a><a href=\"vbscript:msgbox(1)\">five</a><a href=\"data:text/html;base64,PHNjcmlwdD4=\">six</a><a href=\"javascript&amp;colon;alert(1)\">seven</a><area href=\"javascript:alert(1)\" alt=\"\"/></body>";
    let out = clean(html);
    let lower = out.to_ascii_lowercase();
    for gone in [
        "onload",
        "onclick",
        "onmouseover",
        "javascript",
        "vbscript",
        "data:",
    ] {
        assert!(!lower.contains(gone), "{gone} in {out}");
    }
    assert!(out.contains("<p class=\"c\">Text</p>"), "{out}");
    assert!(out.contains("<a>one</a><a>two</a>"), "{out}");
}

#[test]
fn forms_frames_plug_ins_base_and_refresh_lose_their_tags_and_keep_their_text() {
    let html = "<html><head><base href=\"https://zoo.invalid/\"/><meta http-equiv=\"refresh\" content=\"0; url=https://zoo.invalid/\"/><meta http-equiv=\"Content-Type\" content=\"text/html; charset=utf-8\"/></head><body><form action=\"https://zoo.invalid/post\"><input name=\"q\" value=\"V\"/><button formaction=\"https://zoo.invalid/b\">Send</button></form><iframe src=\"https://zoo.invalid/frame\">Frame text</iframe><embed src=\"https://zoo.invalid/e.swf\"/><object data=\"https://zoo.invalid/o\"><param name=\"a\" value=\"b\"/>Fallback</object><p><a href=\"ch2.xhtml\">Next</a></p></body></html>";
    let out = clean(html);
    for gone in [
        "<base",
        "refresh",
        "<form",
        "<input",
        "<iframe",
        "<embed",
        "<object",
        "<param",
        "zoo.invalid",
        "</form",
        "</iframe",
        "</object",
    ] {
        assert!(!out.contains(gone), "{gone} in {out}");
    }
    assert!(out.contains("http-equiv=\"Content-Type\""), "{out}");
    assert!(
        out.contains("<button>Send</button>Frame textFallback"),
        "{out}"
    );
    assert!(out.contains("<a href=\"ch2.xhtml\">Next</a>"), "{out}");
    assert_eq!(
        ChapterText::parse(&out).text(),
        ChapterText::parse(html).text()
    );
}

#[test]
fn resources_stay_inside_the_book() {
    let html = "<body><img src=\"https://zoo.invalid/a.png\" alt=\"\"/><img src=\"../../../etc/passwd\" alt=\"\"/><img src=\"/etc/passwd\" alt=\"\"/><img src=\"file:///etc/passwd\" alt=\"\"/><img src=\"//zoo.invalid/a.png\" alt=\"\"/><img src=\"..\\..\\..\\win.ini\" alt=\"\"/><img src=\"%2e%2e/%2e%2e/%2e%2e/etc/hosts\" alt=\"\"/><img src=\"C:/zoo/a.png\" alt=\"\"/><img src=\"../images/ok.png\" alt=\"\"/><link rel=\"stylesheet\" href=\"https://zoo.invalid/a.css\"/><a href=\"../../../etc/passwd\">out</a><a href=\"file:///etc/passwd\">file</a></body>";
    let out = clean(html);
    for gone in ["zoo.invalid", "passwd", "win.ini", "hosts", "C:/", "<link"] {
        assert!(!out.contains(gone), "{gone} in {out}");
    }
    assert!(
        out.contains("<img src=\"../images/ok.png\" alt=\"\"/>"),
        "{out}"
    );
    assert!(out.contains("<a>out</a><a>file</a>"), "{out}");
}

#[test]
fn svg_references_and_animations_of_links_go() {
    let html = "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\"><a xlink:href=\"javascript:alert(1)\"><text>link</text></a><set attributeName=\"href\" to=\"javascript:alert(1)\"/><animate attributeName=\"xlink:href\" values=\"javascript:alert(1)\"/><image xlink:href=\"https://zoo.invalid/a.png\"/><use href=\"https://zoo.invalid/s.svg#a\"/><filter id=\"f\"><feImage href=\"http://zoo.invalid/f.png\"/></filter><rect fill=\"url(https://zoo.invalid/p.svg#p)\" width=\"1\"/></svg>";
    let out = clean(html);
    for gone in ["javascript", "zoo.invalid", "<set", "<animate"] {
        assert!(!out.contains(gone), "{gone} in {out}");
    }
    assert!(out.contains("<text>link</text>"), "{out}");
    assert!(out.contains("<rect width=\"1\"/>"), "{out}");
}

#[test]
fn style_sheets_lose_their_remote_and_outside_urls() {
    let html = "<html><head><style>@import url(https://zoo.invalid/a.css); @import \"https://zoo.invalid/b.css\"; p { background: url(\"file:///etc/passwd\") no-repeat; color: red; } q { background: u\\72l(https://zoo.invalid/c.png); } r { background-image: -webkit-image-set(\"https://zoo.invalid/d.png\" 1x); }</style></head><body><p style=\"color: red; background-image: url(javascript:alert(1)); width: expression(alert(1)); behavior: url(x.htc)\">T</p><svg><style>@import url(https://zoo.invalid/svg.css);</style></svg></body></html>";
    let out = clean(html);
    for gone in [
        "zoo.invalid",
        "file:",
        "javascript",
        "expression",
        "behavior",
    ] {
        assert!(!out.contains(gone), "{gone} in {out}");
    }
    assert!(out.contains("color: red; }"), "{out}");
    assert!(out.contains("<p style=\"color: red\">T</p>"), "{out}");
}

#[test]
fn a_style_element_is_safe_also_after_its_references_are_decoded() {
    let html = "<style>p { background: &#x75;rl(https://zoo.invalid/a.png); }</style>";
    let out = clean(html);
    assert!(!out.contains("zoo.invalid"), "{out}");
}

#[test]
fn markup_that_an_html_parser_reads_otherwise_goes() {
    let html = "<?xml version=\"1.0\"?><?xml-stylesheet href=\"https://zoo.invalid/a.css\"?><!DOCTYPE html [<!ENTITY x \"<script>alert(1)</script>\">]><html><body><!--><script>alert(1)</script>--><p>A<![CDATA[ x > <img src=x onerror=alert(1)> ]]></p><!-- safe --></body></html><b class=\"x";
    let out = clean(html);
    assert!(
        out.starts_with("<?xml version=\"1.0\"?><!DOCTYPE html><html>"),
        "{out}"
    );
    for gone in ["xml-stylesheet", "ENTITY", "<script", "<img", "<b class"] {
        assert!(!out.contains(gone), "{gone} in {out}");
    }
    assert!(out.contains("<!-- safe -->"), "{out}");
    assert!(out.contains("A x &gt; &lt;img"), "{out}");
}

#[test]
fn urls_follow_their_use() {
    let folder = Some("OEBPS/text/");
    assert!(safe_url("https://example.com/", folder, UrlUse::Link));
    assert!(safe_url("mailto:a@example.com", folder, UrlUse::Link));
    assert!(!safe_url(
        "https://example.com/a.png",
        folder,
        UrlUse::Resource
    ));
    assert!(safe_url(
        "data:image/png;base64,AA",
        folder,
        UrlUse::Resource
    ));
    assert!(!safe_url(
        "data:image/svg+xml,<svg/>",
        folder,
        UrlUse::Resource
    ));
    assert!(!safe_url("data:text/html,<p>", folder, UrlUse::Link));
    assert!(safe_url("../../a.png", folder, UrlUse::Resource));
    assert!(!safe_url("../../../a.png", folder, UrlUse::Resource));
    assert!(safe_url("../../../a.png", None, UrlUse::Resource));
    assert!(safe_url("#note", folder, UrlUse::Link));
    assert!(safe_url("Q&A.xhtml", folder, UrlUse::Link));
    for name in ["Chairs&Tables.xhtml", "Q&Colon.xhtml", "Old&Newlines.xhtml"] {
        assert!(safe_url(name, folder, UrlUse::Resource), "{name}");
    }
    for url in [
        "javascript&colon;alert(1)",
        "java&Tab;script:alert(1)",
        "java&NewLine;script:alert(1)",
    ] {
        assert!(!safe_url(url, folder, UrlUse::Link), "{url}");
    }
    assert!(!safe_url("javascript&#58alert(1)", folder, UrlUse::Link));
    assert!(!safe_url("java\nscript:alert(1)", None, UrlUse::Link));
}

#[test]
fn a_style_sheet_with_safe_urls_keeps_its_bytes() {
    let css = "@font-face { src: url(../fonts/a.ttf) format(\"truetype\"); }\np::before { content: \"\\201C\"; }\n.a\\:b { background: url('data:image/png;base64,AA'); }";
    assert!(matches!(
        clean_css(css, "OEBPS/styles/a.css"),
        Cow::Borrowed(_)
    ));
    let out = clean_css("@font-face { src: url(file:///etc/passwd); }", "a.css");
    assert_eq!(out, "@font-face { src: /**/; }");
}

#[test]
fn a_tag_with_too_many_attributes_keeps_only_the_checked_ones() {
    let many: String = (0..crate::markup::MAX_TAG_ATTRIBUTES)
        .map(|i| format!(" a{i}=\"\""))
        .collect();
    let html = format!(
        "<img{many} src=\"http://zoo.invalid/x.png\" onerror=\"x()\"/><meta{many} http-equiv=\"refresh\" content=\"0; url=http://zoo.invalid/\"/><p>Kept.</p>"
    );
    let package = format!("<item id=\"i\" href=\"a.png\"{many} onload=\"x()\"/>");
    let out = clean(&html);
    let package = clean_package(&package, "OEBPS/book.opf");
    for gone in ["zoo.invalid", "onerror", "http-equiv"] {
        assert!(!out.contains(gone), "the page keeps {gone}");
    }
    assert!(!package.contains("onload"), "the package keeps onload");
    assert!(package.contains("href=\"a.png\""));
    assert!(out.starts_with("<img a0=\"\" a1=\"\"") && out.ends_with("<p>Kept.</p>"));
}

#[test]
fn the_text_after_an_instruction_without_its_question_mark_stays() {
    let html = "<html><body><p>One<?xml:namespace prefix = o ns = \"urn:schemas-microsoft-com:office:office\" /><o:p></o:p></p><p>Two</p></body></html>";
    let out = clean(html);
    assert_eq!(
        out,
        "<html><body><p>One<o:p></o:p></p><p>Two</p></body></html>"
    );
    assert_eq!(ChapterText::parse(html).text(), "One Two");
    assert_eq!(ChapterText::parse(&out).text(), "One Two");
}

#[test]
fn an_xml_declaration_without_its_question_mark_is_removed() {
    let html = "<?xml version=\"1.0\" encoding=\"utf-8\"><html><body><p>One</p></body></html>";
    assert_eq!(clean(html), "<html><body><p>One</p></body></html>");
}

#[test]
fn an_end_tag_of_a_void_element_goes_with_its_start_tag() {
    for (html, kept) in [
        (
            "<head><meta http-equiv=\"Content-Style-Type\" content=\"text/css\"></meta><title>T</title></head>",
            "<head><title>T</title></head>",
        ),
        (
            "<head><link rel=\"stylesheet\" href=\"https://zoo.invalid/a.css\"></link></head>",
            "<head></head>",
        ),
        (
            "<head><base href=\"a/\"></base><meta name=\"a\" content=\"b\"></meta></head>",
            "<head><meta name=\"a\" content=\"b\"></meta></head>",
        ),
        (
            "<p>A<input type=\"text\"></input><embed src=\"a.swf\"></embed>B</p>",
            "<p>AB</p>",
        ),
        (
            "<head><meta http-equiv=\"refresh\"><meta name=\"a\"></meta></meta></head>",
            "<head><meta name=\"a\"></meta></head>",
        ),
        (
            "<head><meta name=\"a\"><meta http-equiv=\"refresh\"/></meta></head>",
            "<head><meta name=\"a\"></meta></head>",
        ),
        (
            "<p>A<script><link href=\"a\"></script></p><p>B<br></br></p>",
            "<p>A</p><p>B<br></br></p>",
        ),
    ] {
        assert_eq!(clean(html), kept);
    }
}
