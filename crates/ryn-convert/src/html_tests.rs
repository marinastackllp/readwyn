use super::*;
use ryn_formats::ChapterText;

fn canonical(html: &str) -> String {
    ChapterText::parse(html).text()
}

fn clean_html(html: &str) -> String {
    let (nodes, head) = take_head(parse(html));
    let cleaned = Cleaner::new().clean(nodes);
    let doc = Document {
        title: head.title.unwrap_or_default(),
        nodes: cleaned.nodes,
        body_attrs: head.body_attrs,
        ..Document::default()
    };
    doc.to_xhtml()
}

fn body(xhtml: &str) -> &str {
    let start = xhtml.find("<body").unwrap();
    let start = start + xhtml[start..].find('>').unwrap() + 1;
    let end = xhtml.rfind("</body>").unwrap();
    xhtml[start..end].trim()
}

fn assert_same_text(html: &str) -> String {
    let out = clean_html(html);
    assert_eq!(
        canonical(&out),
        canonical(&xml_text(html)),
        "\n{html}\n=>\n{out}"
    );
    out
}

#[test]
fn safe_boundaries_follow_the_gaps_of_the_canonical_text() {
    let nodes = parse("a<center>b</center>c <center>d</center> <p>x</p><center>e</center>");
    let centers: Vec<&Element> = nodes
        .iter()
        .filter_map(|n| match n {
            Node::Element(e) if e.name == "center" => Some(e),
            _ => None,
        })
        .collect();
    assert_eq!(
        centers
            .iter()
            .map(|e| (e.start_safe, e.end_safe))
            .collect::<Vec<_>>(),
        vec![(false, false), (true, true), (true, true)]
    );
}

#[test]
fn a_center_becomes_a_div_only_where_a_gap_is() {
    let out = assert_same_text("<p>x</p><center>Chapter 1</center><p>y</p>");
    assert!(
        out.contains("<div class=\"ryn-center\">Chapter 1</div>"),
        "{out}"
    );
    let out = assert_same_text("a<center>b</center>c");
    assert!(
        out.contains("a<span class=\"ryn-center\">b</span>c"),
        "{out}"
    );
}

#[test]
fn a_block_inside_a_paragraph_splits_the_paragraph() {
    let out = assert_same_text("<p id=\"x\">a<table><tr><td>t</td></tr></table>b</p>");
    assert_eq!(
        body(&out),
        "<p id=\"x\">a</p>\n<table><tr><td>t</td>\n</tr>\n</table>\n<p>b</p>"
    );
}

#[test]
fn formatting_split_around_blocks_carries_into_them() {
    let out = assert_same_text("<i>a<p>b</p><p>c</p>d</i>");
    assert_eq!(
        body(&out),
        "<i>a</i><p><i>b</i></p>\n<p><i>c</i></p>\n<i>d</i>"
    );
}

#[test]
fn unclosed_tags_and_stray_end_tags_keep_the_text() {
    assert_same_text("<p>a<p>b</p>c</p><b>x<p>y</b>z<font size=4>w</div>");
    assert_same_text("<html><head><title>T</title></head><body><p>A</p></body></html>");
    assert_same_text("x<body>y</body>z");
    assert_same_text("<p>a<br>b<hr>c</p><ul>loose<li>i</li>after</ul>");
    assert_same_text("<table>t<td>c</td><caption>late</caption></table>");
    assert_same_text("<dl><p>p</p><dt>t</dt>x</dl><li>orphan</li><td>cell</td>");
    assert_same_text("<h2>Chapter<p>One</p></h2><a href=x>o<a href=y>i</a>o</a>");
    let out = assert_same_text("<a href=x>o<a id=n></a>i</a>");
    assert!(
        out.contains("<a href=\"x\">o<span id=\"n\"></span>i</a>"),
        "{out}"
    );
    let out = assert_same_text("<a name=n><a href=\"#n\">link</a></a>");
    assert!(
        out.contains("<span id=\"n\"><a href=\"#n\">link</a></span>"),
        "{out}"
    );
    assert_same_text("a\u{1}b\u{c}c&nbsp;d &amp; <e> </e>");
}

#[test]
fn a_link_that_is_not_closed_ends_at_the_next_link() {
    let out = assert_same_text(
        "<p><a href=\"#a\">One<br><a href=\"#b\">Two</a><br><a href=\"#c\">Three</a></p>",
    );
    assert_eq!(
        body(&out),
        "<p><a href=\"#a\">One<br/></a><a href=\"#b\">Two</a><br/><a href=\"#c\">Three</a></p>"
    );
}

#[test]
fn a_link_ends_at_a_deeper_link_and_each_id_stays_once() {
    let out = assert_same_text(
        "<p><a id=o href=\"#a\">One<b id=x class=k>and<a href=\"#b\">Two</a>then</b>end</a></p>",
    );
    assert_eq!(
        body(&out),
        "<p><a id=\"o\" href=\"#a\">One<b id=\"x\" class=\"k\">and</b></a>\
         <b class=\"k\"><a href=\"#b\">Two</a>then</b>end</p>"
    );
    let out = assert_same_text("<p><a href=\"#a\"><i><a href=\"#b\">Two</a></i></a></p>");
    assert_eq!(body(&out), "<p><i><a href=\"#b\">Two</a></i></p>");
}

#[test]
fn head_and_title_text_is_not_kept() {
    let out = clean_html("<head><title>The Title</title><style>p{}</style></head><p>A</p>");
    assert!(out.contains("<title>The Title</title>"));
    assert_eq!(body(&out), "<p>A</p>");
}

#[test]
fn old_attributes_become_css_and_ids_become_valid() {
    let out = assert_same_text(
        "<p align=center id=\"1 x\">a</p><img src=a.jpg width=100% border=0><a name=n1>b</a><font color=red face=\"Times New Roman\" size=5>c</font>",
    );
    assert!(
        out.contains("<p id=\"id-1_x\" style=\"text-align: center\">a</p>"),
        "{out}"
    );
    assert!(
        out.contains("<img src=\"a.jpg\" style=\"width: 100%\" alt=\"\"/>"),
        "{out}"
    );
    assert!(out.contains("<a id=\"n1\">b</a>"), "{out}");
    assert!(
        out.contains(
            "style=\"color: red; font-family: &quot;Times New Roman&quot;; font-size: x-large\""
        ),
        "{out}"
    );
}

#[test]
fn only_ordered_list_items_keep_a_value() {
    let out = assert_same_text(
        "<ul><li value=3>a</li></ul><ol><li value=3>b</li></ol><li value=4>c</li>",
    );
    assert_eq!(out.matches("value=").count(), 1, "{out}");
}

#[test]
fn duplicate_ids_keep_the_first() {
    let out = assert_same_text("<p id=a>1</p><p id=a>2</p>");
    assert_eq!(out.matches("id=\"a\"").count(), 1);
}

#[test]
fn splits_at_markers_and_reopens_the_elements_around_them() {
    let nodes = parse("<div id=d><p>a</p><mbp:pagebreak/><p>b</p></div><p>c</p>");
    let parts = split(nodes, &|e| {
        if e.name == "pagebreak" {
            Split::Marker
        } else {
            Split::No
        }
    });
    assert_eq!(parts.len(), 2);
    let texts: Vec<String> = parts
        .iter()
        .map(|p| {
            let doc = Document {
                nodes: p.clone(),
                ..Document::default()
            };
            canonical(&doc.to_xhtml())
        })
        .collect();
    assert_eq!(texts, vec!["a", "b c"]);
    let second = Document {
        nodes: parts[1].clone(),
        ..Document::default()
    }
    .to_xhtml();
    assert!(!second.contains("id=\"d\""));
}

#[test]
fn svg_keeps_its_names_and_namespace() {
    let out = clean_html(
        "<div><svg viewBox=\"0 0 10 10\"><linearGradient id=\"g\"/><image xlink:href=\"a.jpg\"/></svg></div>",
    );
    assert!(out.contains("<svg viewBox=\"0 0 10 10\" xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\">"), "{out}");
    assert!(
        out.contains("<linearGradient id=\"g\"/><image xlink:href=\"a.jpg\"/></svg>"),
        "{out}"
    );
}

#[test]
fn declarations_keep_only_well_formed_css() {
    assert_eq!(
        clean_declarations("color: red; bad; font-family: \"a;b\"; x{: y; margin:(1"),
        "color: red; font-family: \"a;b\""
    );
}

#[test]
fn a_comment_in_a_style_attribute_changes_no_declaration() {
    assert_eq!(
        clean_declarations("/* margin: 0; */ color: red; /* a (b */ content: \"/*x*/\""),
        "color: red; content: \"/*x*/\""
    );
}

#[test]
fn declarations_split_as_css_does() {
    for css in [
        "quotes:'\\'; y:';background:url(http://zoo.invalid/x.png);z:'",
        "a:'\\'\n;b:'x;background:url(http://zoo.invalid/x.png);c:'",
    ] {
        let out = clean_declarations(css);
        assert!(!out.contains("zoo.invalid"), "{css:?} gives {out:?}");
    }
}

#[test]
fn the_direction_of_the_html_element_goes_to_the_body() {
    let direction = |html: &str| {
        let (_, head) = take_head(parse(html));
        crate::mobi6::body_attributes(&head.body_attrs)
    };
    let dir = |value: &str| vec![("dir".to_owned(), value.to_owned())];
    assert_eq!(
        direction("<html dir=\"RTL\"><head></head><body><p>a</p></body></html>"),
        dir("rtl")
    );
    assert_eq!(
        direction("<html dir=\"rtl\"><body dir=\"ltr\"><p>a</p></body></html>"),
        dir("ltr")
    );
    assert_eq!(
        direction("<html dir=\"rtl\"><body dir=\"left\"><p>a</p></body></html>"),
        dir("rtl")
    );
    assert_eq!(direction("<html dir=\"rtl\"><p>a</p></html>"), dir("rtl"));
    assert_eq!(
        direction("<html dir=\"left\"><body><p>a</p></body></html>"),
        []
    );
}

#[test]
fn an_alternate_style_sheet_is_left_out() {
    let link = "<link rel='stylesheet' href='day.css'/>\
                <link rel='Alternate StyleSheet' type='text/css' href='night.css'/>";
    let in_head = format!("<html><head>{link}</head><body><p>x</p></body></html>");
    let in_body = format!("<html><body>{link}<p>x</p></body></html>");
    for html in [in_head, in_body] {
        assert_eq!(take_head(parse(&html)).1.stylesheets, ["day.css"]);
    }
}

fn unbound_prefixes(xhtml: &str) -> Vec<String> {
    fn walk(nodes: &[Node], declared: &[String], out: &mut Vec<String>) {
        for node in nodes {
            let Node::Element(e) = node else { continue };
            let mut declared = declared.to_vec();
            declared.extend(
                e.attrs
                    .iter()
                    .filter_map(|(n, _)| n.strip_prefix("xmlns:").map(str::to_owned)),
            );
            let names = e.attrs.iter().map(|(n, _)| n).chain([&e.raw_name]);
            for (prefix, _) in names.filter_map(|n| n.split_once(':')) {
                if !matches!(prefix, "xmlns" | "xml") && !declared.iter().any(|d| d == prefix) {
                    out.push(prefix.to_owned());
                }
            }
            walk(&e.children, &declared, out);
        }
    }
    let mut out = Vec::new();
    walk(&parse(xhtml), &[], &mut out);
    out
}

#[test]
fn a_formula_and_a_drawing_declare_their_prefix() {
    let out = clean_html(
        "<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:m=\"http://www.w3.org/1998/Math/MathML\" \
         xmlns:svg=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\"><body>\
         <p>So <m:math><m:mi xlink:href=\"#a\">x</m:mi></m:math></p>\
         <svg:svg><svg:image xlink:href=\"a.jpg\"/><svg:foreignObject><m:math><m:mi>y</m:mi></m:math>\
         </svg:foreignObject></svg:svg></body></html>",
    );
    assert!(out.contains("<m:mi>y</m:mi>"), "{out}");
    assert_eq!(unbound_prefixes(&out), Vec::<String>::new(), "{out}");
    assert_eq!(
        out.matches("xmlns:m=\"http://www.w3.org/1998/Math/MathML\"")
            .count(),
        2,
        "{out}"
    );
    assert!(
        out.contains("<svg:svg xmlns:svg=\"http://www.w3.org/2000/svg\""),
        "{out}"
    );
}

#[test]
fn a_term_with_blocks_stays_a_term() {
    let out = assert_same_text(
        "<dl><dt class=\"t\"><p>Term</p></dt><dd><p>Meaning</p></dd>\
         <dt><h3 id=\"b\">Other</h3></dt><dd>Text</dd></dl><h3>Next</h3>",
    );
    assert_eq!(
        body(&out),
        "<dl><dt class=\"t\"><p>Term</p>\n</dt>\n<dd><p>Meaning</p>\n</dd>\n\
         <dt><div id=\"b\">Other</div>\n</dt>\n<dd>Text</dd>\n</dl>\n<h3>Next</h3>"
    );
}

#[test]
fn a_term_without_its_end_tag_holds_no_definition() {
    for html in [
        "<dl><dt>Term<dd>Meaning</dl>",
        "<dl><dt><p>Term</p><dd>Meaning</dl>",
        "<dl><dt><b>Term<dd>Meaning</dl>",
    ] {
        let out = assert_same_text(html);
        let term = out.split("<dt>").nth(1).unwrap();
        let term = term.split("</dt>").next().unwrap();
        assert!(term.contains("Term") && !term.contains("Meaning"), "{out}");
    }
}

#[test]
fn a_block_in_a_pre_keeps_its_lines() {
    let out = assert_same_text("<pre>x\n  y<div style=\"color: red\">a\n    b</div></pre>");
    assert_eq!(
        body(&out),
        "<pre>x\n  y</pre><div style=\"white-space: pre-wrap; color: red\">a\n    b</div>"
    );
    let out = assert_same_text("<pre><ol><li>a</li><li>b\n  c</li></ol></pre>");
    assert_eq!(
        body(&out),
        "<ol style=\"white-space: pre-wrap\"><li>a</li><li>b\n  c</li></ol>"
    );
    let out = assert_same_text("<pre><p style=\"white-space: normal\">a\n b</p></pre>");
    assert!(out.contains("white-space: normal\">a"), "{out}");
}

#[test]
fn a_column_group_without_its_end_tag_keeps_the_rows() {
    let out =
        assert_same_text("<table><colgroup width=\"50%\"><tr><td>First cell</td></tr></table>");
    assert_eq!(
        body(&out),
        "<table><colgroup style=\"width: 50%\"></colgroup><tr><td>First cell</td>\n</tr>\n</table>"
    );
    assert_same_text("<table><colgroup><col><col><tr><td>a</td></tr></table>");
    assert_same_text("<table><colgroup><col><colgroup><col><tbody><tr><td>a</td></table>");
    assert_same_text("<table><tr><td>a</td></tr><colgroup><tr><td>b</td></tr></table>");
    assert_same_text("<table><colgroup>loose<caption>title</caption></table>");
    assert_same_text("<p>a<colgroup>b</colgroup>c</p><colgroup><tr><td>d</td></tr></colgroup>");
}

#[test]
fn a_figure_keeps_its_caption() {
    let caption = "<figcaption>Cap</figcaption>";
    for html in [
        format!("<figure><img src=\"a.png\"/>{caption} </figure>"),
        format!("<figure> {caption}<img src=\"a.png\"/></figure>"),
    ] {
        let out = assert_same_text(&html);
        assert!(out.contains(caption), "{out}");
    }
    let out = assert_same_text(&format!("<figure>{caption}<p>x</p>{caption}</figure>"));
    assert_eq!(
        body(&out),
        "<figure><figcaption>Cap</figcaption>\n<p>x</p>\n<div>Cap</div>\n</figure>"
    );
    let out = assert_same_text(&format!("<p>x</p>{caption}"));
    assert!(out.contains("<div>Cap</div>"), "{out}");
    let out = assert_same_text(&format!(
        "<b><figure><img src=\"a.png\"/>{caption}</figure></b>"
    ));
    assert!(
        out.contains("<figure><b><img src=\"a.png\" alt=\"\"/></b><figcaption><b>Cap</b>"),
        "{out}"
    );
}

#[test]
fn a_column_group_keeps_its_columns() {
    let out = assert_same_text(
        "<table><colgroup span=\"2\"><col width=\"20%\"/><col width=\"80%\"/></colgroup>\
         <tr><td>a</td><td>b</td></tr></table>",
    );
    assert!(
        out.contains(
            "<table><colgroup><col style=\"width: 20%\"/><col style=\"width: 80%\"/></colgroup><tr>"
        ),
        "{out}"
    );
}

#[test]
fn a_line_break_of_text_that_keeps_its_line_ends_stays_one_line_break() {
    // The style sheet of the book can give the class any `white-space`.
    for attr in ["class=\"verse\"", "style=\"white-space: pre-line\""] {
        let html = format!("<p {attr}>one<br/>two<br/>three</p>");
        assert_eq!(body(&assert_same_text(&html)), html);
    }
}

#[test]
fn a_document_whose_head_has_no_end_tag_keeps_its_body() {
    for head in [
        "<head><title>T</title>",
        "<head><title>T",
        "<head><head><title>T</title><meta name=\"a\">",
    ] {
        let html = format!("<html>{head}<body class=\"c\"><p>Text</p></body></html>");
        let out = assert_same_text(&html);
        assert_eq!(body(&out), "<p>Text</p>", "{html}");
        assert!(out.contains("<title>T</title>"), "{out}");
        assert!(out.contains("<body class=\"c\">"), "{out}");
    }
}
