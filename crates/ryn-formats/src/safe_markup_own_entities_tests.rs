use usvg::roxmltree::{Document, ParsingOptions};

use super::*;

const ILLUSTRATOR: &str = r##"<?xml version="1.0" encoding="utf-8"?>
<!-- Generator: a drawing program -->
<!DOCTYPE svg PUBLIC "-//W3C//DTD SVG 1.1//EN" "http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd" [
	<!ENTITY ns_svg "http://www.w3.org/2000/svg">
	<!ENTITY ns_xlink "http://www.w3.org/1999/xlink">
]>
<svg version="1.1" xmlns="&ns_svg;" xmlns:xlink="&ns_xlink;" width="20" height="20"><image onload="x()" xmlns:xlink="&ns_xlink;" xlink:href="a.png"/></svg>"##;

fn clean(text: &str, path: &str) -> String {
    let out = clean_document(text, path);
    assert_eq!(clean_document(&out, path), out);
    out
}

fn chapter(subset: &str, body: &str) -> String {
    let html = format!("<!DOCTYPE html [{subset}]><html><body>{body}</body></html>");
    clean(&html, "OEBPS/text/ch1.xhtml")
}

fn parsed(xml: &str) -> Document<'_> {
    let options = ParsingOptions {
        allow_dtd: true,
        ..ParsingOptions::default()
    };
    Document::parse_with_options(xml, options).unwrap_or_else(|error| panic!("{error}: {xml}"))
}

fn text_of(xml: &str) -> String {
    let document = parsed(xml);
    let texts = document.descendants().filter(|n| n.is_text());
    texts.filter_map(|n| n.text()).collect()
}

#[test]
fn an_svg_image_of_illustrator_stays_a_drawing() {
    let out = clean(ILLUSTRATOR, "OEBPS/images/art.svg");
    let document = parsed(&out);
    let svg = "http://www.w3.org/2000/svg";
    assert!(document.root_element().has_tag_name((svg, "svg")), "{out}");
    let image = document.descendants().find(|n| n.has_tag_name("image"));
    let href = image.and_then(|n| n.attribute(("http://www.w3.org/1999/xlink", "href")));
    assert_eq!(href, Some("a.png"), "{out}");
    assert!(!out.contains("onload"), "{out}");
}

#[test]
fn a_chapter_keeps_the_text_of_its_own_entities() {
    let out = chapter(
        "<!-- <!ENTITY co \"no\"> --><!ENTITY nbsp \"&#160;\"><!ENTITY co 'Zoo &amp; \"Sons\"'><!ENTITY co \"later\"><!ENTITY full \"&co;, 1&#x2013;2\">",
        "<!-- &co; --><p title='&co;'>A&nbsp;B &full; &lt;b&gt; <![CDATA[&co;]]></p>",
    );
    assert_eq!(
        text_of(&out),
        "A\u{A0}B Zoo & \"Sons\", 1\u{2013}2 <b> &co;"
    );
    let document = parsed(&out);
    let title = document.descendants().find_map(|n| n.attribute("title"));
    assert_eq!(title, Some("Zoo & \"Sons\""), "{out}");
    assert!(out.contains("<!-- &co; -->"), "{out}");
}

#[test]
fn a_name_of_html_that_the_subset_loads_from_a_file_stays_as_its_letter() {
    let out = chapter(
        "<!ENTITY % latin1 PUBLIC \"-//W3C//ENTITIES Latin 1//EN\" \"xhtml-lat1.ent\"> %latin1;",
        "<p>Caf&eacute;</p>",
    );
    assert_eq!(text_of(&out), "Caf\u{E9}");
}

#[test]
fn an_entity_that_is_no_plain_text_goes_with_its_references() {
    let out = chapter(
        "<!ENTITY file SYSTEM \"a.txt\"><!ENTITY tag \"<b>x</b>\"><!ENTITY hidden \"&#60;script>\"><!ENTITY open \"&unknown;\"><!ENTITY loop \"&loop;\">",
        "<p title=\"&tag;\">A&file;&tag;&hidden;&open;&loop;B</p>",
    );
    assert_eq!(text_of(&out), "AB");
    assert!(!out.contains("script"), "{out}");
}

#[test]
fn sec_a_url_in_an_entity_is_checked() {
    let subset = "<!ENTITY web \"https://zoo.invalid/\"><!ENTITY run \"java&#115;cript:\">";
    let out = chapter(
        subset,
        "<p><img src=\"&web;a.png\"/><a href=\"&run;x()\">T</a><i style=\"background:url(&web;a.png)\">I</i></p><style>p{background:url(&web;b.png)}</style>",
    );
    assert!(
        !out.contains("zoo.invalid") && !out.contains("script:"),
        "{out}"
    );
    parsed(&out);
    let package = format!(
        "<!DOCTYPE package [{subset}]><package><manifest><item id=\"a\" href=\"&web;a.png\"/></manifest></package>"
    );
    let out = clean_package(&package, "OEBPS/book.opf");
    assert_eq!(
        out,
        "<!DOCTYPE package><package><manifest></manifest></package>"
    );
}

#[test]
fn sec_many_references_to_a_long_entity_take_little_time() {
    let entity = "zoo ".repeat(1_000);
    let references = "&a;&b;".repeat(10_000);
    let src = format!("<!DOCTYPE html [<!ENTITY a \"{entity}\">]><p>{references}</p>");
    let budget = std::time::Duration::from_millis(300);
    let out = ryn_test_rules::cpu::within(budget, "20,000 references", move || {
        own_entities::expand_within(&src, 10_000).into_owned()
    });
    assert!(
        out.contains(&format!("<p>{entity}&b;")),
        "{} bytes",
        out.len()
    );
}

#[test]
fn sec_entities_of_entities_give_no_large_file() {
    const LIMIT: usize = 10_000;
    let ten = |name: &str| format!("&{name};").repeat(10);
    let subset = format!(
        "<!ENTITY a \"zoo zoo zoo \"><!ENTITY b \"{}\"><!ENTITY c \"{}\"><!ENTITY d \"{}\">",
        ten("a"),
        ten("b"),
        ten("c")
    );
    let html = |body: &str| format!("<!DOCTYPE html [{subset}]><p>{body}</p>");
    let expanded = |body: &str, limit: usize| {
        let out = own_entities::expand_within(&html(body), limit).into_owned();
        out[html("").len() - "</p>".len()..].to_owned()
    };
    let zoo = |count: usize| "zoo zoo zoo ".repeat(count) + "</p>";
    assert_eq!(expanded("&c;", LIMIT), zoo(100));
    assert_eq!(
        expanded("&d;", LIMIT),
        zoo(0),
        "the value is over its limit"
    );
    let out = expanded(&"&c;".repeat(100), LIMIT);
    assert!(out.len() > LIMIT / 2, "{} bytes", out.len());
    assert!(out.len() < 2 * LIMIT, "{} bytes", out.len());
}
