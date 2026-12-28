use std::io::Write;

use ryn_api::{
    Annotation, AnnotationKind, BlockRole, HighlightColor, Inline, RenderBlock, StyledRun,
    TextAlignment, TextBlock,
};
use ryn_reader::ReaderDoc;

fn showcase() -> (tempfile::TempDir, ReaderDoc) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.epub");
    let spec = ryn_fixtures::books::showcase("Piranesi", "Susanna Clarke");
    std::fs::write(&path, ryn_fixtures::books::epub(&spec)).unwrap();
    let doc = ReaderDoc::open(&path, &dir.path().join("images")).unwrap();
    (dir, doc)
}

fn text_blocks(blocks: &[RenderBlock]) -> Vec<&TextBlock> {
    let mut out = Vec::new();
    for block in blocks {
        match block {
            RenderBlock::Text(text) => out.push(text),
            RenderBlock::Table { rows, .. } => out.extend(rows.iter().flatten().flatten()),
            _ => {}
        }
    }
    out
}

fn runs(block: &TextBlock) -> Vec<&StyledRun> {
    block
        .inlines
        .iter()
        .filter_map(|i| match i {
            Inline::Text(run) => Some(run),
            Inline::LineBreak => None,
        })
        .collect()
}

fn block_text(block: &TextBlock) -> String {
    block
        .inlines
        .iter()
        .map(|i| match i {
            Inline::Text(run) => run.text.clone(),
            Inline::LineBreak => "\n".to_owned(),
        })
        .collect()
}

#[test]
fn every_run_is_the_canonical_text_at_its_offset() {
    let (_dir, doc) = showcase();
    let lengths = doc.chapter_lengths();
    assert_eq!(lengths.len(), doc.chapters().len());
    for (index, length) in lengths.iter().enumerate() {
        let chapter = doc.chapter(index).unwrap();
        let text = doc.chapter_text(index).unwrap();
        assert_eq!(chapter.length as usize, text.len());
        assert_eq!(chapter.length, *length);
        let mut last_end = 0;
        for block in text_blocks(&chapter.blocks) {
            for run in runs(block) {
                let start = run.start as usize;
                let end = start + run.text.chars().count();
                assert_eq!(text.slice(start..end), run.text, "chapter {index}");
                assert!(start >= last_end, "runs follow reading order");
                last_end = end;
            }
        }
    }
}

#[test]
fn the_tree_keeps_headings_emphasis_quotes_lists_images_and_tables() {
    let (_dir, doc) = showcase();
    let chapter = doc.chapter(0).unwrap();
    let blocks = &chapter.blocks;
    let RenderBlock::Text(heading) = &blocks[0] else {
        panic!("a heading first")
    };
    assert_eq!(heading.role, BlockRole::Heading(1));
    assert_eq!(heading.align, TextAlignment::Center);
    assert_eq!(block_text(heading), "The First Hall");
    assert!(heading.scale > 1.0 && runs(heading)[0].style.bold);
    let texts = text_blocks(blocks);
    let paragraph = texts
        .iter()
        .find(|b| block_text(b).starts_with("I call it") || block_text(b).contains("I call it"))
        .unwrap();
    assert_eq!(paragraph.text_indent, 1.5);
    let all: Vec<&StyledRun> = runs(paragraph);
    let house = all.iter().find(|r| r.text == "the House").unwrap();
    assert!(house.style.italic);
    let other = all.iter().find(|r| r.text == "Other").unwrap();
    assert!(other.style.small_caps);
    let quote = texts
        .iter()
        .find(|b| block_text(b).starts_with("The beauty of the house"))
        .unwrap();
    assert_eq!(quote.margin_left, 2.0);
    let items: Vec<&&TextBlock> = texts
        .iter()
        .filter(|b| b.role == BlockRole::ListItem)
        .collect();
    assert_eq!(items.len(), 3);
    assert!(items.iter().all(|b| b.marker.as_deref() == Some("•")));
    let (image_index, image) = blocks
        .iter()
        .enumerate()
        .find_map(|(i, b)| match b {
            RenderBlock::Image(image) => Some((i, image)),
            _ => None,
        })
        .unwrap();
    assert!(image.path.is_file());
    assert!(image.width.is_some() && image.height.is_some());
    assert_eq!(image.alt.as_deref(), Some("A hall of statues"));
    let RenderBlock::Text(caption) = &blocks[image_index + 1] else {
        panic!("a caption after the image")
    };
    assert_eq!(block_text(caption), "The First Vestibule");
    assert_eq!(caption.align, TextAlignment::Center);
    assert!(runs(caption)[0].style.italic);
    let rows = blocks
        .iter()
        .find_map(|b| match b {
            RenderBlock::Table { rows, .. } => Some(rows),
            _ => None,
        })
        .unwrap();
    assert_eq!(rows.len(), 3);
    assert!(rows.iter().all(|r| r.len() == 2));
    assert_eq!(block_text(&rows[0][0][0]), "Hall");
    assert!(runs(&rows[0][0][0])[0].style.bold);
    assert_eq!(block_text(&rows[2][1][0]), "112");
    assert!(texts.iter().any(|b| block_text(b).starts_with("அறம் என்பது")));
}

#[test]
fn the_note_of_a_reference_has_the_words_of_its_formulas() {
    let (_dir, doc) = zip_book(
        "<html xmlns:epub=\"http://www.idpf.org/2007/ops\"><body>\
         <p>See<a epub:type=\"noteref\" href=\"#n1\">1</a>.</p>\
         <aside epub:type=\"footnote\" id=\"n1\"><p>Because \
         <math><msup><mi>x</mi><mn>2</mn></msup></math> is \
         <math><mfrac><mn>1</mn><mn>2</mn></mfrac></math>.</p></aside></body></html>",
    );
    let chapter = doc.chapter(0).unwrap();
    let note = text_blocks(&chapter.blocks)
        .into_iter()
        .flat_map(runs)
        .find_map(|r| r.link.clone())
        .unwrap();
    let words = "Because x squared is one half.";
    assert_eq!(note.footnote.as_deref(), Some(words));
    let drawn: Vec<&str> = note
        .note_formulas
        .iter()
        .map(|f| &words[f.start as usize..f.end as usize])
        .collect();
    assert_eq!(drawn, ["x squared", "one half"]);
}

#[test]
fn a_link_of_many_runs_sends_the_formulas_of_its_note_a_limited_number_of_times() {
    let link = "<b>a</b><i>b</i>".repeat(1_000);
    let sum = "<mi>x</mi><mo>+</mo>".repeat(130);
    let (_dir, doc) = zip_book(&format!(
        "<html xmlns:epub=\"http://www.idpf.org/2007/ops\"><body>\
         <p>See <a epub:type=\"noteref\" href=\"#n1\">{link}</a>.</p>\
         <aside epub:type=\"footnote\" id=\"n1\"><p>Because \
         <math>{sum}<mn>1</mn></math>.</p></aside></body></html>"
    ));
    let chapter = doc.chapter(0).unwrap();
    let links: Vec<_> = text_blocks(&chapter.blocks)
        .into_iter()
        .flat_map(runs)
        .filter_map(|r| r.link.clone())
        .collect();
    assert_eq!(links.len(), 2_000);
    assert_eq!(links[0].note_formulas.len(), 1);
    assert!(links.iter().all(|l| l.footnote == links[0].footnote));
    let sent = links.iter().flat_map(|l| &l.note_formulas);
    let sent: usize = sent.map(|f| f.mathml.len()).sum();
    assert!(sent <= 4 * 1024 * 1024, "{sent} bytes of MathML");
}

#[test]
fn a_short_link_to_no_note_goes_to_its_place() {
    let (_dir, doc) = zip_book(
        "<html xmlns:epub=\"http://www.idpf.org/2007/ops\"><body>\
         <h3 id=\"c3\">3</h3>\
         <p>The boat <span id=\"page_245\" epub:type=\"pagebreak\"></span>left the \
         harbour<a id=\"ref1\" href=\"#n1\">1</a> at noon<sup id=\"ref2\">\
         <a href=\"#n2\">2</a></sup> and <a id=\"ref4\"></a><a href=\"#n4\">4</a>.</p>\
         <p>Harbour <a href=\"#page_245\">245</a> Chapter <a href=\"#c3\">3</a></p>\
         <p id=\"n1\"><a epub:type=\"backlink\" href=\"#ref1\">[1]</a> The first note.</p>\
         <p id=\"n2\"><a href=\"#ref2\">[2]</a> The second note.</p>\
         <p>Later <a id=\"n4\" href=\"#ref4\">[4]</a> The fourth note.</p></body></html>",
    );
    let chapter = doc.chapter(0).unwrap();
    let links: Vec<(String, Option<String>)> = text_blocks(&chapter.blocks)
        .into_iter()
        .flat_map(runs)
        .filter_map(|r| Some((r.text.clone(), r.link.as_ref()?.footnote.clone())))
        .collect();
    let note = |words: &str| Some(words.to_owned());
    let expected = [
        ("1", note("The first note.")),
        ("2", note("[2] The second note.")),
        ("4", note("Later [4] The fourth note.")),
        ("245", None),
        ("3", None),
        ("[1]", None),
        ("[2]", None),
        ("[4]", None),
    ];
    assert_eq!(links, expected.map(|(text, note)| (text.to_owned(), note)));
}

#[test]
fn a_short_number_opens_a_note_in_body_text_only_if_the_note_links_back() {
    let (_dir, doc) = zip_book(
        "<html xmlns:epub=\"http://www.idpf.org/2007/ops\"><body>\
         <p>Verses <a href=\"#v1\">1</a> <a href=\"#v2\">2</a> <a href=\"#v3\">3</a></p>\
         <p>In the beginning <span id=\"v1\"></span>the text goes on.</p>\
         <p><span id=\"v2\">2</span> See <a href=\"#end\">the end</a>.</p>\
         <p><span id=\"v3\">3</span> Go to <a href=\"#v4\">4</a>, <span id=\"v4\">4</span> here.</p>\
         <p>Harbour<a id=\"back5\"></a><a href=\"#fn5\">[5]</a> and<a href=\"#fn6\">6</a> \
         and<a epub:type=\"noteref\" href=\"#fn7\">7</a>.</p>\
         <p id=\"p11\">Sail <a href=\"#v8\">8</a> <a href=\"#fn9\">9</a> <a href=\"#fn10\">10</a> \
         <a href=\"#fn11\">11</a></p>\
         <p><a id=\"fn5\"></a><a href=\"#back5\">[5]</a> The fifth note.</p>\
         <aside epub:type=\"footnote\"><p><a id=\"fn6\"></a>The sixth note.</p></aside>\
         <p><a id=\"fn7\"></a>The seventh note.</p>\
         <p id=\"v8\">The paragraph of a verse.</p>\
         <section epub:type=\"endnotes\"><ol><li id=\"fn9\">The ninth note.</li></ol></section>\
         <div role=\"doc-endnotes\"><p id=\"fn10\">The tenth note.</p></div>\
         <ol><li id=\"fn11\"><p>The eleventh note. <a href=\"#p11\">Back</a></p></li></ol>\
         <p id=\"end\">The end.</p></body></html>",
    );
    let chapter = doc.chapter(0).unwrap();
    let length = chapter.length;
    let links: Vec<(String, Option<String>)> = text_blocks(&chapter.blocks)
        .into_iter()
        .flat_map(runs)
        .filter_map(|r| {
            let link = r.link.as_ref()?;
            assert!(link.offset > 0 && link.offset < length, "{}", r.text);
            Some((r.text.clone(), link.footnote.clone()))
        })
        .collect();
    let note = |words: &str| Some(words.to_owned());
    let expected = [
        ("1", None),
        ("2", None),
        ("3", None),
        ("the end", None),
        ("4", None),
        ("[5]", note("[5] The fifth note.")),
        ("6", note("The sixth note.")),
        ("7", note("The seventh note.")),
        ("8", None),
        ("9", note("The ninth note.")),
        ("10", note("The tenth note.")),
        ("11", note("The eleventh note. Back")),
        ("[5]", None),
        ("Back", None),
    ];
    assert_eq!(links, expected.map(|(text, note)| (text.to_owned(), note)));
}

#[test]
fn footnote_references_carry_their_note_and_the_notes_chapter_prints_its_notes() {
    let (_dir, doc) = showcase();
    let chapter = doc.chapter(0).unwrap();
    let reference = text_blocks(&chapter.blocks)
        .into_iter()
        .flat_map(runs)
        .find(|r| r.link.is_some())
        .unwrap()
        .clone();
    assert_eq!(reference.text, "fn1");
    let link = reference.link.unwrap();
    assert_eq!(
        link.footnote.as_deref(),
        Some("The Other comes on Tuesdays and Fridays.")
    );
    let notes = doc
        .chapters()
        .iter()
        .position(|p| p.ends_with("notes.xhtml"))
        .unwrap();
    assert_eq!(link.chapter as usize, notes);
    let printed = doc.chapter(notes).unwrap();
    let blocks = text_blocks(&printed.blocks);
    let note = blocks
        .iter()
        .find(|b| block_text(b).contains("The Other comes on Tuesdays and Fridays."))
        .unwrap_or_else(|| panic!("the note prints: {:?}", printed.blocks));
    assert_eq!(note.marker.as_deref(), Some("1"));
    assert_eq!(note.align, TextAlignment::Start);
    assert!(note.scale < 1.0, "a small note: {}", note.scale);
    assert!(
        runs(note).iter().any(|r| r.link.is_some()),
        "the link back stays"
    );
}

#[test]
fn the_table_of_contents_comes_from_the_ncx() {
    let (_dir, doc) = showcase();
    let toc: Vec<(String, u32)> = doc
        .toc()
        .iter()
        .map(|e| (e.title.clone(), e.chapter))
        .collect();
    assert_eq!(
        toc,
        [
            ("The First Hall".to_owned(), 0),
            ("The Drowned Halls".to_owned(), 1),
            ("Notes on the Tides".to_owned(), 2)
        ]
    );
    let third = doc.chapter(2).unwrap();
    let markers: Vec<Option<String>> = text_blocks(&third.blocks)
        .iter()
        .filter(|b| b.role == BlockRole::ListItem)
        .map(|b| b.marker.clone())
        .collect();
    assert_eq!(markers, [Some("1.".to_owned()), Some("2.".to_owned())]);
    assert!(
        third
            .blocks
            .iter()
            .any(|b| matches!(b, RenderBlock::Rule { .. }))
    );
}

fn zip_book(chapter: &str) -> (tempfile::TempDir, ReaderDoc) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("b.epub");
    let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
    let options = zip::write::SimpleFileOptions::default();
    for (name, content) in [
        (
            "META-INF/container.xml",
            "<container><rootfiles><rootfile full-path=\"c.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
        ),
        (
            "c.opf",
            "<package><manifest><item id=\"a\" href=\"a.xhtml\" media-type=\"application/xhtml+xml\"/></manifest><spine><itemref idref=\"a\"/></spine></package>",
        ),
        ("a.xhtml", chapter),
        ("s.css", "p { text-indent: 2em }"),
    ] {
        zip.start_file(name, options).unwrap();
        zip.write_all(content.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    let doc = ReaderDoc::open(&path, &dir.path().join("img")).unwrap();
    (dir, doc)
}

#[test]
fn line_breaks_preformatted_text_and_hidden_elements() {
    let (_dir, doc) = zip_book(
        "<html><body><p>Roses are red,<br/>\n violets   are blue.</p>\
         <pre>line one\nline  two</pre>\
         <p style=\"display:none\">Hidden.</p><p hidden=\"hidden\">Also hidden.</p>\
         <p>After <a href=\"https://example.com\">a web link</a>.</p></body></html>",
    );
    let chapter = doc.chapter(0).unwrap();
    let texts = text_blocks(&chapter.blocks);
    assert_eq!(block_text(texts[0]), "Roses are red,\nviolets are blue.");
    assert_eq!(block_text(texts[1]), "line one\nline  two");
    assert!(runs(texts[1])[0].style.monospace);
    assert_eq!(texts.len(), 3);
    assert_eq!(block_text(texts[2]), "After a web link.");
    assert!(runs(texts[2]).iter().any(|r| r.link.is_some()));
    let text = doc.chapter_text(0).unwrap().text();
    assert!(text.contains("Hidden. Also hidden."));
    let after = runs(texts[2])[0];
    assert_eq!(after.start as usize, text.find("After").unwrap());
}

#[test]
fn highlights_are_placed_by_their_anchors() {
    let (_dir, doc) = showcase();
    let text = doc.chapter_text(0).unwrap();
    let quote = "The beauty of the house is immeasurable;";
    let start = text.text().find(quote).unwrap();
    let start = text.text()[..start].chars().count();
    let anchor = ryn_formats::make_anchor(
        &doc.chapters()[0],
        text,
        start..start + quote.chars().count(),
        "hash-a",
    );
    let annotation = |id: &str, text: &str, anchor| Annotation {
        id: id.into(),
        source: "kobo".into(),
        color: HighlightColor::Yellow,
        kind: AnnotationKind::Highlight,
        text: text.into(),
        note: None,
        chapter_title: None,
        chapter_index: Some(0),
        chapter_progress: 0.0,
        created: None,
        modified: None,
        context: None,
        anchor,
        location: None,
        page: None,
    };
    let placed = doc.place_highlights(
        0,
        &["hash-a"],
        &[
            annotation("a", quote, Some(anchor.clone())),
            annotation("unanchored", quote, None),
            annotation("wrong", "Something else entirely.", Some(anchor.clone())),
        ],
    );
    assert_eq!(placed.len(), 1);
    assert_eq!(placed[0].id, "a");
    assert_eq!(
        (placed[0].start as usize, placed[0].end as usize),
        (start, start + quote.chars().count())
    );
    assert!(
        doc.place_highlights(1, &["hash-a"], &[annotation("a", quote, Some(anchor))])
            .is_empty()
    );
}

#[test]
fn a_link_that_leaves_the_book_keeps_its_address() {
    let (_dir, doc) = zip_book(
        "<html><body><p>Ask <a href=\"https://example.com/tides?day=1\">the tide office</a>, \
         <a href=\"HTTP://example.com\">the old office</a>, or \
         <a href=\"mailto:keeper@example.com\">the keeper</a>. \
         Not <a href=\"javascript:alert(1)\">a script</a>, \
         <a href=\"file:///etc/hosts\">a file</a>, or <a href=\"ftp://example.com\">a site</a>.\
         </p></body></html>",
    );
    let chapter = doc.chapter(0).unwrap();
    let texts = text_blocks(&chapter.blocks);
    let links: Vec<(String, Option<String>, u32, u32)> = runs(texts[0])
        .iter()
        .filter_map(|run| {
            run.link.as_ref().map(|link| {
                (
                    run.text.clone(),
                    link.web.clone(),
                    link.chapter,
                    link.offset,
                )
            })
        })
        .collect();
    assert_eq!(
        links,
        [
            (
                "the tide office".to_owned(),
                Some("https://example.com/tides?day=1".to_owned()),
                0,
                0
            ),
            (
                "the old office".to_owned(),
                Some("HTTP://example.com".to_owned()),
                0,
                0
            ),
            (
                "the keeper".to_owned(),
                Some("mailto:keeper@example.com".to_owned()),
                0,
                0
            ),
        ],
        "only http, https, and mailto are links; the app opens their address, and they have no \
         place in the book"
    );
}

#[test]
fn a_chapter_with_a_reversed_list_keeps_its_linked_style_sheet() {
    let (_dir, doc) = zip_book(
        "<html><head><link rel=\"stylesheet\" href=\"s.css\"/></head><body><p>Top two</p>\
         <ol reversed=\"\"><li>Second</li><li>First</li></ol></body></html>",
    );
    let chapter = doc.chapter(0).unwrap();
    let texts = text_blocks(&chapter.blocks);
    assert_eq!(texts[0].text_indent, 2.0);
    assert_eq!(texts[1].marker.as_deref(), Some("2."));
    assert_eq!(texts[2].marker.as_deref(), Some("1."));
}
