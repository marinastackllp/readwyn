use super::*;
use std::io::Write;

fn paragraphs(paragraphs: &[&str]) -> String {
    let body: String = paragraphs.iter().map(|p| format!("<p>{p}</p>\n")).collect();
    format!(
        "<?xml version=\"1.0\"?><html><head><title>T</title><style>p {{}}</style></head><body>{body}</body></html>"
    )
}

fn kobo(paragraphs: &[&str]) -> String {
    let body: String = paragraphs
        .iter()
        .enumerate()
        .map(|(p, text)| {
            let mut spans = String::new();
            let mut rest = *text;
            let mut s = 1;
            while !rest.is_empty() {
                let cut = rest.find(". ").map_or(rest.len(), |i| i + 2);
                spans.push_str(&format!(
                    "<span class=\"koboSpan\" id=\"kobo.{}.{s}\">{}</span>",
                    p + 1,
                    &rest[..cut]
                ));
                rest = &rest[cut..];
                s += 1;
            }
            format!("<p>{spans}</p>\n")
        })
        .collect();
    format!(
        "<html><head><title>T</title></head><body><div id=\"book-columns\"><div id=\"book-inner\">{body}</div></div></body></html>"
    )
}

const TEXT: [&str; 4] = [
    "The first paragraph. It has two sentences.",
    "I must not fear. Fear is the mind-killer. Fear is the little-death.",
    "Fear is the mind-killer. Again, in another paragraph.",
    "The last paragraph.",
];

/// The samples must touch every canonical-text rule.
const FROZEN_SAMPLES: [&str; 4] = [
    "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\"><head><title>Not text</title><meta charset=\"utf-8\"/><link rel=\"stylesheet\" href=\"s.css\"/><style>p { margin: 0 }</style></head>\n<body class=\"c\">\n  <section><header><h1>One</h1><h2>Two</h2><h3>Three</h3><h4>Four</h4><h5>Five</h5><h6>Six</h6></header>\n  <p>A<em>b</em>c<strong>d</strong>e<i>f</i>g<b>h</b>i<span class=\"x\">j</span>k<small>l</small>m<sup>1</sup>n<sub>2</sub>o<code>p</code>q<abbr>r</abbr>s<a href=\"#n\">t</a>u<q>v</q>w<cite>x</cite>y<u>z</u>a<s>b</s>c<mark>d</mark>e<ruby>f<rp>(</rp><rt>g</rt><rp>)</rp></ruby>h<bdi>i</bdi>j<bdo>k</bdo>l<time>m</time>n<var>o</var>p<kbd>q</kbd>r<samp>s</samp>t<dfn>u</dfn>v<del>w</del>x<ins>y</ins>z<font>a</font>b<big>c</big>d<tt>e</tt>f<label>g</label>h<object>i</object>j<svg><text>k</text></svg>l<math><mi>m</mi></math>n<button>o</button>p<select><option>q</option></select>r<textarea>s</textarea>t<noscript>u</noscript>v<center>w</center>x.</p>\n  <p>Line<br/>break<br>again<wbr/>word <img src=\"i.png\" alt=\"alt text\"/>after<hr/>rule</p>\n  <blockquote><p>Quoted</p></blockquote><pre>  pre   formatted\n  text </pre><address>Addr</address><article>Art</article><aside>Aside</aside><nav>Nav</nav><footer>Foot</footer><figure><img src=\"f.png\"/><figcaption>Cap</figcaption></figure>\n  <div>Div<div>Inner</div>tail</div></section>\n<script>var x = \"<p>no</p>\";</script></body></html>",
    "<html><body><ul><li>One</li><li>Two <ol><li>Nested</li></ol></li></ul><dl><dt>Term</dt><dd>Definition</dd></dl><table><caption>Cap</caption><tr><th>H1</th><th>H2</th></tr><tr><td>C1</td><td>C2</td></tr></table></body></html>",
    "<html><body><p>Fish &amp; chips&#160;&#x2014; &lt;tag&gt; &quot;q&quot; &apos;a&apos; &nbsp;&hellip;&mdash;&rsquo;&#8220;x&#8221; don&#146;t&#x85; &alpha;</p>\n\t<p>  \t lots\n\n of   \u{a0} space\u{2003}here  </p><p></p><p>   </p><p>after empty</p></body></html>",
    "<html><body><p>அறம் <span class=\"koboSpan\" id=\"kobo.1.1\">என்பது</span> 😀 ஒரு கதை.</p><p>Caf\u{e9} cafe\u{301} ﬁ</p><h2 epub:type=\"title\">Chapter <span epub:type=\"pagebreak\" title=\"7\"/>Two</h2><p>Note<a epub:type=\"noteref\" href=\"#n1\">1</a> here.</p><aside epub:type=\"footnote\" id=\"n1\"><p>The note.</p></aside></body></html>",
];

const FROZEN_TEXTS: [&str; 4] = [
    "One Two Three Four Five Six Abcdefghijklm1n2opqrstuvwxyzabcdef(g)hijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwx. Line break againword after rule Quoted pre formatted text Addr Art Aside Nav Foot Cap Div Inner tail",
    "One Two Nested Term Definition Cap H1 H2 C1 C2",
    "Fish & chips \u{2014} <tag> \"q\" 'a' \u{2026}\u{2014}\u{2019}\u{201c}x\u{201d} don\u{2019}t\u{2026} \u{3b1} lots of space here after empty",
    "அறம\u{bcd} என\u{bcd}பது 😀 ஒரு கதை. Caf\u{e9} cafe\u{301} \u{fb01} Chapter Two Note1 here. The note.",
];

#[test]
fn canonical_text_rules_are_frozen() {
    assert_eq!(CANONICAL_RULES, 2, "update FROZEN_TEXTS for the new rules");
    for (sample, frozen) in FROZEN_SAMPLES.iter().zip(FROZEN_TEXTS) {
        assert_eq!(ChapterText::parse(sample).text(), frozen);
    }
    let fourth = ChapterText::parse(FROZEN_SAMPLES[3]);
    assert_eq!(fourth.element("kobo.1.1"), Some(5..11));
    assert_eq!(fourth.position_in_element("kobo.1.1", 3), Some(8));
    assert_eq!(fourth.page_breaks, vec![(44, "7".to_owned())]);
    assert_eq!(
        fourth.breaks.iter().copied().collect::<Vec<_>>(),
        vec![22, 35, 47, 59]
    );
}

#[test]
fn the_walk_reports_canonical_positions() {
    for sample in FROZEN_SAMPLES {
        let text: Vec<char> = ChapterText::parse(sample).text().chars().collect();
        let mut opened = Vec::new();
        let mut closed = Vec::new();
        let mut styles = Vec::new();
        walk(sample, &mut |event| match event {
            WalkEvent::Char { c, position } if !c.is_whitespace() => {
                assert_eq!(text[position], c, "{sample}")
            }
            WalkEvent::Char { position, .. } => assert!(position <= text.len()),
            WalkEvent::Open { name, in_head, .. } => opened.push((name.to_owned(), in_head)),
            WalkEvent::Close { name, .. } => closed.push(name.to_owned()),
            WalkEvent::Style(css) => styles.push(css.to_owned()),
        });
        let mut names: Vec<String> = opened.iter().map(|(n, _)| n.clone()).collect();
        names.sort();
        closed.sort();
        assert_eq!(names, closed);
        if sample == FROZEN_SAMPLES[0] {
            assert_eq!(styles, ["p { margin: 0 }"]);
            assert!(opened.contains(&("link".to_owned(), true)));
            assert!(opened.contains(&("p".to_owned(), false)));
        }
    }
    let mut starts = Vec::new();
    walk("<p>One <em>two</em></p><p>three</p>", &mut |event| {
        if let WalkEvent::Open { name, position, .. } = event {
            starts.push((name.to_owned(), position));
        }
    });
    assert_eq!(
        starts,
        [
            ("p".to_owned(), 0),
            ("em".to_owned(), 4),
            ("p".to_owned(), 8)
        ]
    );
}

#[test]
fn tags_are_ignored_and_whitespace_is_one_space() {
    let chapter = ChapterText::parse(
        "<html><head><title>Not text</title><style>p { x }</style></head><body>\n<div>\n  <p>  One <b>two</b>\n three.</p><p>Fish &amp; chips&#160;&#x2014;<br/>done</p></div><script>no()</script></body></html>",
    );
    assert_eq!(chapter.text(), "One two three. Fish & chips — done");
    assert_eq!(
        chapter.render(0..chapter.len(), &|_| false),
        "One two three.\nFish & chips —\ndone"
    );
}

#[test]
fn a_kepub_and_its_epub_have_the_same_text() {
    let plain = ChapterText::parse(&paragraphs(&TEXT));
    let kepub = ChapterText::parse(&kobo(&TEXT));
    assert_eq!(plain.text(), kepub.text());
    assert_eq!(
        carry_range(&kepub, &plain, 5..9),
        Some(5..9),
        "equal texts keep the range"
    );
}

#[test]
fn the_position_comes_from_the_span_not_from_the_text() {
    let chapter = ChapterText::parse(&kobo(&TEXT));
    let text = chapter.text();
    let first = chapter.position_in_element("kobo.2.2", 0).unwrap();
    let second = chapter.position_in_element("kobo.3.1", 0).unwrap();
    assert_eq!(first, text.find("Fear is").unwrap());
    assert_eq!(second, text.rfind("Fear is the mind").unwrap());
    let end = chapter.position_in_element("kobo.3.1", 24).unwrap();
    assert_eq!(
        chapter.quote(second..end, "Fear is the mind-killer."),
        Some(second..end)
    );
    let after_space = chapter.position_in_element("kobo.2.2", 25).unwrap();
    assert_eq!(
        chapter.quote(first..after_space, "Fear is the mind-killer."),
        Some(first..first + 24)
    );
    assert_eq!(chapter.position_in_element("kobo.2.2", 26), None);
    assert_eq!(chapter.position_in_element("kobo.9.9", 0), None);
}

#[test]
fn a_crlf_of_the_file_counts_as_one_unit_and_a_cr_reference_stays() {
    let chapter = ChapterText::parse("<p><span id=\"kobo.1.1\">One\r\ntwo&#13;\nthree</span></p>");
    let text = chapter.text();
    assert_eq!(chapter.position_in_element("kobo.1.1", 4), text.find("two"));
    assert_eq!(
        chapter.span_position(text.find("two").unwrap(), false),
        Some(("kobo.1.1".to_owned(), 4))
    );
    assert_eq!(
        chapter.span_position(text.find("three").unwrap(), false),
        Some(("kobo.1.1".to_owned(), 9))
    );
}

#[test]
fn byte_offsets_map_to_canonical_positions() {
    let html = "<p>Caf&eacute; one.</p>\n<p>  Two <b>words</b>.</p><![CDATA[x]]>";
    let chapter = ChapterText::parse_with_bytes(html);
    assert_eq!(chapter.text(), "Café one. Two words. x");
    assert_eq!(chapter.position_at_byte(3), Some(0));
    assert_eq!(chapter.position_at_byte(6), Some(3));
    assert_eq!(&html[15..18], "one");
    assert_eq!(chapter.position_at_byte(15), Some(5));
    assert_eq!(chapter.byte_at_position(5), Some(15));
    let two = html.find("Two").unwrap();
    assert_eq!(chapter.position_at_byte(two), Some(10));
    assert_eq!(chapter.byte_at_position(10), Some(two));
    let bold = html.find("<b>").unwrap();
    assert_eq!(chapter.position_at_byte(bold + 1), Some(14));
    assert_eq!(chapter.position_at_byte(html.find('x').unwrap()), Some(21));
    assert_eq!(chapter.position_at_byte(html.len()), Some(22));
    assert_eq!(ChapterText::parse(html).position_at_byte(3), None);
}

#[test]
fn a_text_for_reading_keeps_no_file_text() {
    let samples = FROZEN_SAMPLES
        .iter()
        .map(|s| s.to_string())
        .chain([kobo(&TEXT), paragraphs(&TEXT)]);
    for html in samples {
        let full = ChapterText::parse(&html);
        let reading = ChapterText::parse_for_reading(&html);
        assert_eq!(reading.chars, full.chars);
        assert_eq!(reading.breaks, full.breaks);
        assert_eq!(reading.duplicated, full.duplicated);
        assert_eq!(format!("{:?}", reading.links), format!("{:?}", full.links));
        assert_eq!(reading.page_breaks, full.page_breaks);
        let extents = |t: &ChapterText| {
            let mut e: Vec<(String, usize, usize, bool)> = t
                .elements
                .iter()
                .map(|(id, x)| (id.clone(), x.start, x.end, x.block))
                .collect();
            e.sort();
            e
        };
        assert_eq!(extents(&reading), extents(&full));
        assert!(reading.raw.is_empty() && reading.raw_to_text.is_empty());
    }
    let reading = ChapterText::parse_for_reading(&kobo(&TEXT));
    assert_eq!(reading.position_in_element("kobo.1.1", 3), None);
    assert_eq!(reading.span_position(0, false), None);
}

#[test]
fn span_positions_invert_element_positions() {
    let chapter = ChapterText::parse(&kobo(&TEXT));
    let text: Vec<char> = chapter.text().chars().collect();
    for (p, c) in text.iter().enumerate() {
        if *c == ' ' {
            continue;
        }
        let (id, offset) = chapter.span_position(p, false).unwrap();
        assert_eq!(
            chapter.position_in_element(&id, offset),
            Some(p),
            "start {p}"
        );
        let (id, offset) = chapter.span_position(p + 1, true).unwrap();
        assert_eq!(
            chapter.position_in_element(&id, offset),
            Some(p + 1),
            "end {}",
            p + 1
        );
    }
    let start = chapter.text().find("Fear is").unwrap();
    assert_eq!(
        chapter.span_position(start, false),
        Some(("kobo.2.2".into(), 0))
    );
    assert_eq!(
        chapter.span_position(start + 24, true),
        Some(("kobo.2.2".into(), 24))
    );
    let plain = ChapterText::parse(&paragraphs(&TEXT));
    assert_eq!(plain.span_position(0, false), None);
    let tamil = ChapterText::parse(&kobo(&["அறம் என்பது 😀 ஒரு கதை."]));
    let after = tamil.text().find("ஒரு").unwrap();
    let after = tamil.text()[..after].chars().count();
    assert_eq!(
        tamil.span_position(after, false),
        Some(("kobo.1.1".into(), 15))
    );
}

#[test]
fn element_offsets_count_utf16_units() {
    let chapter = ChapterText::parse(&kobo(&["அறம் என்பது 😀 ஒரு கதை."]));
    let start = chapter.position_in_element("kobo.1.1", 5).unwrap();
    let end = chapter.position_in_element("kobo.1.1", 11).unwrap();
    assert_eq!(chapter.quote(start..end, "என்பது"), Some(start..end));
    let after_emoji = chapter.position_in_element("kobo.1.1", 14).unwrap();
    assert_eq!(chapter.slice(after_emoji..after_emoji + 4), " ஒரு");
    assert_eq!(chapter.position_in_element("kobo.1.1", 13), None);
}

#[test]
fn only_the_exact_text_is_a_quote() {
    let chapter = ChapterText::parse(&paragraphs(&TEXT));
    let start = chapter.text().find("Fear is").unwrap();
    assert!(
        chapter
            .quote(start..start + 24, "Fear is the mind killer.")
            .is_none()
    );
    assert!(chapter.quote(start..start + 400, "Fear").is_none());
    assert!(chapter.quote(start + 4..start, "").is_none());
    assert!(
        chapter
            .quote(start..start + 24, " Fear  is the\nmind-killer. ")
            .is_some()
    );
    let composed = ChapterText::parse(&paragraphs(&["Caf\u{e9} au lait."]));
    assert!(composed.quote(0..4, "Cafe\u{301}").is_some());
    let twice = ChapterText::parse(
        "<body><p><span id=\"kobo.1.1\">Fear.</span></p><p><span id=\"kobo.1.1\">Fear.</span></p></body>",
    );
    assert_eq!(twice.position_in_element("kobo.1.1", 0), None);
    assert_eq!(twice.element("kobo.1.1"), None);
}

#[test]
fn context_is_the_paragraph_before_and_after() {
    let chapter = ChapterText::parse(&kobo(&TEXT));
    let none = |_: &Link| None;
    let first = chapter.position_in_element("kobo.2.2", 0).unwrap();
    let context = chapter.context(first..first + 24, &none);
    assert_eq!(
        context.before,
        "The first paragraph. It has two sentences.\nI must not fear. "
    );
    assert_eq!(
        context.after,
        " Fear is the little-death.\nFear is the mind-killer. Again, in another paragraph."
    );
    let second = chapter.position_in_element("kobo.3.1", 0).unwrap();
    let context = chapter.context(second..second + 24, &none);
    assert_eq!(
        context.before,
        "I must not fear. Fear is the mind-killer. Fear is the little-death.\n"
    );
    assert_eq!(
        context.after,
        " Again, in another paragraph.\nThe last paragraph."
    );
    assert!(context.notes.is_empty());
}

#[test]
fn long_context_is_shortened_at_a_word() {
    let long = format!("{}. ", ["word"; 600].join(" "));
    let target = format!("{long}Target sentence. {long}");
    let chapter = ChapterText::parse(&paragraphs(&[&target]));
    let start = chapter.text().find("Target").unwrap();
    let context = chapter.context(start..start + 15, &|_| None);
    assert!(context.before.starts_with('…'));
    assert!(context.after.ends_with('…'));
    assert!(context.before.chars().count() <= MAX_CONTEXT + 1);
    assert!(context.after.chars().count() <= MAX_CONTEXT + 1);
    assert!(context.before.ends_with("word. "));
    assert!(context.before[3..].starts_with("word"));
}

#[test]
fn the_context_in_a_text_without_spaces_reaches_into_the_next_paragraphs() {
    for space in ["", "\u{3000}"] {
        let own = "本".repeat(10);
        let chapter = ChapterText::parse(&paragraphs(&[
            &"前".repeat(800),
            &format!("{own}{space}対象{space}{own}"),
            &"後".repeat(800),
        ]));
        let start = chapter.chars().iter().position(|&c| c == '対').unwrap();
        let context = chapter.context(start..start + 2, &|_| None);
        for (side, far) in [(&context.before, '前'), (&context.after, '後')] {
            let length = side.chars().count();
            assert!((600..=MAX_CONTEXT + 1).contains(&length), "{length}");
            assert!(side.contains(far));
        }
        assert!(context.before.starts_with('…'));
        assert!(context.after.ends_with('…'));
    }
}

#[test]
fn footnote_references_show_as_labels_and_bring_their_notes() {
    let chapter = ChapterText::parse(&paragraphs(&[
        "Captain Vale<a epub:type=\"noteref\" href=\"notes.xhtml#n47\" id=\"r47\">fn47</a> joined the queue.",
        "More than anyone counted.<a role=\"doc-noteref\" href=\"#n50\">†</a> And <a href=\"x.xhtml\">a link</a>.",
    ]));
    assert!(chapter.text().starts_with("Captain Valefn47 joined"));
    let start = chapter.text().find("joined").unwrap();
    let note = |link: &Link| Some(format!("note for {}", link.href));
    let context = chapter.context(start..start + 6, &note);
    assert_eq!(context.before, "Captain Vale⁴⁷ ");
    assert_eq!(
        context.after,
        " the queue.\nMore than anyone counted.† And a link."
    );
    assert_eq!(
        context.notes,
        vec![
            Footnote {
                label: "⁴⁷".into(),
                text: "note for notes.xhtml#n47".into(),
                place: Some(LabelPlace::Before(12)),
            },
            Footnote {
                label: "†".into(),
                text: "note for #n50".into(),
                place: Some(LabelPlace::After(37)),
            },
        ]
    );
    assert!(
        chapter
            .context(start..start + 6, &|_| None)
            .notes
            .is_empty()
    );
}

#[test]
fn a_note_is_read_without_its_backlink() {
    let notes = ChapterText::parse(
        "<body><aside epub:type=\"footnote\" id=\"n47\"><p><a class=\"backlink\" href=\"ch2.xhtml#r47\">fn47</a> Vale was <i>very</i> tall.</p></aside>\
             <p id=\"para\"><a id=\"n48\" href=\"ch2.xhtml#r48\">48</a>. Moss was an archer.</p>\
             <aside id=\"n49\"><p><a role=\"doc-backlink\" href=\"ch2.xhtml#r49\">↩</a>Third.</p><p>Second paragraph.</p></aside></body>",
    );
    assert_eq!(
        notes.note("n47", Some("r47")).as_deref(),
        Some("Vale was very tall.")
    );
    assert_eq!(
        notes.note("n48", Some("r48")).as_deref(),
        Some(". Moss was an archer.")
    );
    assert_eq!(
        notes.note("n49", None).as_deref(),
        Some("Third.\nSecond paragraph.")
    );
    assert_eq!(notes.note("missing", None), None);
}

#[test]
fn the_name_of_an_old_anchor_is_a_target_if_no_element_has_it_as_its_id() {
    let chapter = ChapterText::parse(
        "<p>One</p><p><a name=\"n\"></a>Two</p><p><a name=\"x\">Three</a></p>\
         <p id=\"x\">Four</p><p><a name=\"n\"></a>Five</p><p><a id=\"y\" name=\"y\">Six</a></p>\
         <p><b name=\"z\">Seven</b></p>",
    );
    let text = |id| chapter.element(id).map(|r| chapter.slice(r));
    assert_eq!(chapter.element("n"), Some(4..4));
    assert_eq!(chapter.note("n", None).as_deref(), Some("Two"));
    assert_eq!(text("x").as_deref(), Some("Four"));
    assert_eq!(text("y").as_deref(), Some("Six"));
    assert_eq!(chapter.element("z"), None);
    let linked = ChapterText::parse(
        "<p>See<a name=\"r\" epub:type=\"noteref\" href=\"#m\">1</a>.</p>\
         <p><a name=\"m\" href=\"#r\">1</a> The note.</p>",
    );
    let reference = linked.links()[0].id.as_deref();
    assert_eq!(linked.note("m", reference).as_deref(), Some("The note."));
}

#[test]
fn a_range_carries_over_text_that_both_versions_share() {
    let kepub = ChapterText::parse(&paragraphs(&[
        "Wait\u{e2}\u{20ac}\u{a6} said she. Then he left.",
    ]));
    let epub = ChapterText::parse(&paragraphs(&["Wait… said she. Then he left."]));
    assert_eq!(carry_range(&kepub, &epub, 0..4), Some(0..4));
    let then = kepub.len() - "Then he left.".len();
    assert_eq!(kepub.slice(then..then + 4), "Then");
    let carried = carry_range(&kepub, &epub, then..then + 4).unwrap();
    assert_eq!(carried.start, epub.len() - "Then he left.".len());
    assert_eq!(epub.slice(carried), "Then");
    assert_eq!(carry_range(&kepub, &epub, 2..8), None);
}

fn zip_book(files: &[(&str, &str)]) -> tempfile::NamedTempFile {
    let file = tempfile::NamedTempFile::new().unwrap();
    let mut zip = zip::ZipWriter::new(file.reopen().unwrap());
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file("META-INF/container.xml", options).unwrap();
    zip.write_all(b"<container><rootfiles><rootfile full-path=\"OPS/content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>").unwrap();
    for (name, content) in files {
        zip.start_file(*name, options).unwrap();
        zip.write_all(content.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    file
}

const OPF: &str = "<package><manifest>\
        <item id=\"a\" href=\"text/one.xhtml\" media-type=\"application/xhtml+xml\"/>\
        <item id=\"b\" href=\"text/two%20b.xhtml\" media-type=\"application/xhtml+xml\"/>\
        <item id=\"n\" href=\"text/notes.xhtml\" media-type=\"application/xhtml+xml\"/>\
        <item id=\"nav\" href=\"nav.xhtml\" properties=\"nav\" media-type=\"application/xhtml+xml\"/>\
        <item id=\"ncx\" href=\"toc.ncx\" media-type=\"application/x-dtbncx+xml\"/>\
        </manifest><spine toc=\"ncx\"><itemref idref=\"a\"/><itemref idref=\"b\"/><itemref idref=\"n\" linear=\"no\"/></spine></package>";

fn book(nav: &str, ncx: &str, marker: &str) -> tempfile::NamedTempFile {
    zip_book(&[
        ("OPS/content.opf", OPF),
        ("OPS/nav.xhtml", nav),
        ("OPS/toc.ncx", ncx),
        (
            "OPS/text/one.xhtml",
            &paragraphs(&[&format!(
                "Ten chars. {marker}Second page<a epub:type=\"noteref\" id=\"r1\" href=\"notes.xhtml#n1\">1</a> here."
            )]),
        ),
        (
            "OPS/text/two b.xhtml",
            &paragraphs(&["<span id=\"p3\"/>Third page."]),
        ),
        (
            "OPS/text/notes.xhtml",
            "<body><aside epub:type=\"footnote\" id=\"n1\"><p><a href=\"one.xhtml#r1\">1</a> The note.</p></aside></body>",
        ),
    ])
}

const NAV: &str = "<html><body><nav epub:type=\"toc\"><ol><li><a href=\"text/one.xhtml\">One</a></li></ol></nav>\
        <nav epub:type=\"page-list\"><ol><li><a href=\"text/one.xhtml\">i</a></li><li><a href=\"text/one.xhtml#p2\">2</a></li><li><a href=\"text/two%20b.xhtml#p3\"> 3 </a></li></ol></nav></body></html>";

const NCX: &str = "<ncx><navMap/><pageList><pageTarget id=\"x\" type=\"normal\" value=\"7\"><navLabel><text>7</text></navLabel><content src=\"text/one.xhtml#p2\"/></pageTarget></pageList></ncx>";

#[test]
fn a_book_text_for_reading_keeps_no_file_text() {
    let file = book(NAV, NCX, "<span id=\"p2\"/>");
    let full = BookText::open(file.path()).unwrap();
    let reading = BookText::open_for_reading(file.path()).unwrap();
    assert_eq!(reading.spine, full.spine);
    assert_eq!(reading.offsets, full.offsets);
    assert_eq!(reading.total, full.total);
    assert_eq!(reading.pages, full.pages);
    let mut paths: Vec<&String> = full.chapters.keys().collect();
    paths.sort();
    let mut reading_paths: Vec<&String> = reading.chapters.keys().collect();
    reading_paths.sort();
    assert_eq!(reading_paths, paths);
    for path in paths {
        assert_eq!(
            reading.chapters[path].chars, full.chapters[path].chars,
            "{path}"
        );
        assert!(reading.chapters[path].raw.is_empty(), "{path}");
    }
}

#[test]
fn the_print_page_comes_from_the_nav_page_list() {
    let file = book(NAV, NCX, "<span id=\"p2\"/>");
    let text = BookText::open(file.path()).unwrap();
    let one = text.chapter("OPS/text/one.xhtml").unwrap();
    let second = one.text().find("Second").unwrap();
    let page = |path: &str, at: usize| text.location(path, at).unwrap().print_page;
    assert_eq!(page("OPS/text/one.xhtml", 0).as_deref(), Some("i"));
    assert_eq!(page("OPS/text/one.xhtml", second - 1).as_deref(), Some("i"));
    assert_eq!(page("OPS/text/one.xhtml", second).as_deref(), Some("2"));
    assert_eq!(page("OPS/text/two b.xhtml", 3).as_deref(), Some("3"));
}

#[test]
fn without_a_nav_page_list_the_ncx_or_the_markers_give_the_page() {
    let file = book(
        "<html><body><nav epub:type=\"toc\"/></body></html>",
        NCX,
        "<span id=\"p2\"/>",
    );
    let text = BookText::open(file.path()).unwrap();
    let second = text
        .chapter("OPS/text/one.xhtml")
        .unwrap()
        .text()
        .find("Second")
        .unwrap();
    assert_eq!(
        text.location("OPS/text/one.xhtml", 0).unwrap().print_page,
        None
    );
    assert_eq!(
        text.location("OPS/text/one.xhtml", second)
            .unwrap()
            .print_page
            .as_deref(),
        Some("7")
    );
    let file = book(
        "<html><body/></html>",
        "<ncx><navMap/></ncx>",
        "<span epub:type=\"pagebreak\" id=\"p2\" title=\"12\"/>",
    );
    let text = BookText::open(file.path()).unwrap();
    assert_eq!(
        text.location("OPS/text/one.xhtml", second)
            .unwrap()
            .print_page
            .as_deref(),
        Some("12")
    );
}

#[test]
fn the_position_counts_the_text_before_in_reading_order() {
    let file = book(NAV, NCX, "");
    let text = BookText::open(file.path()).unwrap();
    let one = text.chapter("OPS/text/one.xhtml").unwrap().len();
    let two = text.chapter("OPS/text/two b.xhtml").unwrap().len();
    let notes = text.chapter("OPS/text/notes.xhtml").unwrap().len();
    let total = (one + 1 + two + 1 + notes + 1) as f32;
    assert_eq!(
        text.location("OPS/text/one.xhtml", 0).unwrap().position,
        0.0
    );
    let position = text.location("OPS/text/two b.xhtml", 5).unwrap().position;
    assert!((position - (one + 1 + 5) as f32 / total).abs() < 1e-6);
    assert!(text.location("ops/TEXT/one.xhtml", 0).is_some());
    assert!(text.location("OPS/text/missing.xhtml", 0).is_none());
}

#[test]
fn a_footnote_has_the_place_of_its_reference_also_in_a_highlight_and_after_a_cut() {
    let reference = |label: &str| format!("<a epub:type=\"noteref\" href=\"#n\">{label}</a>");
    let chapter = ChapterText::parse(&paragraphs(&[&format!(
        "{} said{} in the beginning{} was good{}.",
        "What was long ".repeat(60),
        reference("a"),
        reference("b"),
        reference("c"),
    )]));
    let start = chapter.text().find("beginning").unwrap();
    let context = chapter.context(start..start + 14, &|_| Some("A note.".into()));
    assert!(context.before.starts_with('…'), "{}", context.before);
    let parts: Vec<&str> = context
        .notes
        .iter()
        .map(|note| match note.place.expect("a place") {
            LabelPlace::Before(at) => &context.before[at as usize..],
            LabelPlace::Marked(at) => &"beginningb was"[at as usize..],
            LabelPlace::After(at) => &context.after[at as usize..],
        })
        .collect();
    assert_eq!(parts, ["a in the ", "b was", "c."]);
}

#[test]
fn a_footnote_in_another_file_comes_with_the_context() {
    let file = book(NAV, NCX, "");
    let text = BookText::open(file.path()).unwrap();
    let one = text.chapter("OPS/text/one.xhtml").unwrap();
    let start = one.text().find("Second").unwrap();
    let context = text
        .context("OPS/text/one.xhtml", start..start + 6)
        .unwrap();
    assert_eq!(context.after, " page¹ here.");
    assert_eq!(
        context.notes,
        vec![Footnote {
            label: "¹".into(),
            text: "The note.".into(),
            place: Some(LabelPlace::After(5)),
        }]
    );
}

#[test]
fn a_body_ends_a_head_without_its_end_tag() {
    for head in ["<head><title>T</title>", "<head><title>T", "<head><head>"] {
        let html = format!("<html>{head}<body><p id=\"p\">Text</p></body></html>");
        let chapter = ChapterText::parse(&html);
        assert_eq!(chapter.text(), "Text", "{html}");
        assert_eq!(chapter.element("p"), Some(0..4), "{html}");
    }
}

#[test]
fn an_element_inside_a_heading_is_in_the_heading_and_the_next_one_is_not() {
    let text = ChapterText::parse(
        "<body><p id=\"before\">a</p><h2>b <em>c <span id=\"inside\">d</span></em></h2>\
         <p id=\"after\">e</p><div id=\"open\"><h1>f</div><p id=\"unclosed\">g</p></body>",
    );
    let found = ["before", "inside", "after", "open", "unclosed"]
        .map(|id| text.is_heading_or_page_break(id));
    assert_eq!(found, [false, true, false, false, false]);
}

#[test]
fn a_highlight_has_no_space_at_its_ends_and_no_place_outside_the_text() {
    let chapter = ChapterText::parse("<body><p>The lanterns</p><p>go out</p></body>");
    let of = |range| chapter.highlighted(range);
    assert_eq!(of(3..13), Some((4..12, "lanterns".to_owned())));
    assert_eq!(of(16..19), Some((16..19, "out".to_owned())));
    for range in [3..4, 5..5, 16..20, 20..21] {
        assert_eq!(of(range.clone()), None, "{range:?}");
    }
}
