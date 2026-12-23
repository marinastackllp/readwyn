use super::*;

fn run(source: &str, content: &str) -> PageContent {
    run_with(source, content, &FontCache::default())
}

fn run_with(source: &str, content: &str, cache: &FontCache) -> PageContent {
    let doc = Document::load(source.as_bytes()).unwrap();
    let pages = doc.pages();
    let page = Page {
        dict: pages[0].dict,
        resources: pages[0].resources,
        id: pages[0].id,
        area: pages[0].area,
        rotate: pages[0].rotate,
    };
    let mut interpreter = Interpreter::new(&doc, cache, 600.0, 800.0);
    let font = cache.get(&doc, &Object::Ref(9, 0));
    let state = GraphicsState {
        ctm: view_matrix([0.0, 0.0, 600.0, 800.0], 0).0,
        face: Arc::new(font.face.clone()),
        font,
        font_size: 0.0,
        char_spacing: 0.0,
        word_spacing: 0.0,
        horizontal_scaling: 1.0,
        leading: 0.0,
        rise: 0.0,
        render_mode: 0,
    };
    interpreter.run(content.as_bytes(), page.resources, state.clone(), 0);
    interpreter.flush_accent(&state);
    interpreter.flush();
    interpreter.out
}

const DOC: &str = "%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
        2 0 obj << /Type /Pages /Kids [3 0 R] /MediaBox [0 0 600 800] >> endobj\n\
        3 0 obj << /Type /Page /Resources << /Font << /F1 9 0 R /F2 10 0 R >> \
        /XObject << /Im 11 0 R >> >> >> endobj\n\
        9 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Times-Roman /FirstChar 32 \
        /Widths [250 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 500 500 500 500 500 500 500 500 500 500 \
        0 0 0 0 0 0 0 722 667 667 722 611 556 722 722 333 389 722 611 889 722 722 556 722 667 \
        556 611 722 722 944 722 722 611 0 0 0 0 0 0 444 500 444 500 444 333 500 500 278 278 \
        500 278 778 500 500 500 500 333 389 278 500 500 722 500 500 444] \
        /Encoding /WinAnsiEncoding >> endobj\n\
        10 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Times-Italic /FirstChar 32 \
        /Widths [250] >> endobj\n\
        11 0 obj << /Type /XObject /Subtype /Image /Width 1 /Height 1 /Length 1 >>\nstream\nx\nendstream endobj\n";

#[test]
fn records_spans_with_positions() {
    let page = run(
        DOC,
        "BT /F1 10 Tf 72 700 Td (Hello) Tj ( world) Tj 0 -12 Td (Next) Tj ET",
    );
    let texts: Vec<&str> = page.spans.iter().map(|s| s.text.as_str()).collect();
    assert_eq!(texts, ["Hello world", "Next"]);
    let first = &page.spans[0];
    assert!((first.x0 - 72.0).abs() < 1e-6);
    assert!((first.baseline - 100.0).abs() < 1e-6);
    assert!((first.size - 10.0).abs() < 1e-6);
    // "Hello world" in Times-Roman: 722+444+278+278+500+250+722+500+333+278+500.
    assert!((first.x1 - (72.0 + 4.805 * 10.0)).abs() < 1e-6);
    assert!((page.spans[1].baseline - 112.0).abs() < 1e-6);
}

#[test]
fn a_large_tj_gap_is_a_word_space() {
    let page = run(
        DOC,
        "BT /F1 10 Tf 72 700 Td [(Wo) -20 (rd) -300 (two)] TJ ET",
    );
    assert_eq!(page.spans[0].text, "Word two");
}

#[test]
fn a_font_change_starts_a_span() {
    let page = run(DOC, "BT /F1 10 Tf 72 700 Td (A ) Tj /F2 10 Tf (B) Tj ET");
    let texts: Vec<&str> = page.spans.iter().map(|s| s.text.as_str()).collect();
    assert_eq!(texts, ["A", "B"]);
    assert!(page.spans[1].face.italic);
}

#[test]
fn the_ctm_scales_and_rotates_text() {
    let page = run(
        DOC,
        "q 2 0 0 2 0 0 cm BT /F1 10 Tf 10 300 Td (Big) Tj ET Q \
             q 0 1 -1 0 300 300 cm BT /F1 10 Tf 0 0 Td (Up) Tj ET Q",
    );
    assert!((page.spans[0].size - 20.0).abs() < 1e-6);
    assert!((page.spans[0].baseline - 200.0).abs() < 1e-6);
    assert_eq!(page.spans[0].rotation, 0);
    assert_eq!(page.spans[1].rotation, 270);
}

#[test]
fn joins_letter_spaced_words() {
    let text = "Bei d e m F u ß und";
    let gaps: Vec<(usize, f64)> = text
        .match_indices(' ')
        .map(|(i, _)| i)
        .zip([0.33, 0.25, 0.25, 0.6, 0.25, 0.25, 0.33])
        .collect();
    assert_eq!(join_letter_spacing(text, &gaps), "Bei dem Fuß und");
    // Two single letters are not a run.
    let text = "i w domu";
    let gaps: Vec<(usize, f64)> = text.match_indices(' ').map(|(i, _)| (i, 0.3)).collect();
    assert_eq!(join_letter_spacing(text, &gaps), "i w domu");
}

#[test]
fn initials_and_single_letters_keep_the_word_spaces_of_the_line() {
    let line = |shown: &str| {
        let page = run(DOC, &format!("BT /F1 10 Tf 72 700 Td [{shown}] TJ ET"));
        assert_eq!(page.spans.len(), 1);
        page.spans[0].text.clone()
    };
    assert_eq!(
        line("(by) -333 (J.) -333 (R.) -333 (R.) -333 (Tolkien)"),
        "by J. R. R. Tolkien"
    );
    assert_eq!(
        line("(by) -333 (J) -333 (R) -333 (R) -333 (Tolkien)"),
        "by J R R Tolkien"
    );
    assert_eq!(
        line("(vitamins) -333 (A,) -333 (C,) -333 (D) -333 (and) -333 (more)"),
        "vitamins A, C, D and more"
    );
    assert_eq!(line("(J.) -333 (R.) -333 (R.)"), "J. R. R.");
    // Letter spacing is narrower than the word spaces of its line.
    assert_eq!(
        line("(Bei) -333 (d) -250 (e) -250 (m,) -333 (der)"),
        "Bei dem, der"
    );
    // Four lowercase letters are a word, also with the word spaces of a tight line.
    assert_eq!(
        line("(in) -250 (S) -250 (e) -250 (i) -250 (n) -250 (Bild)"),
        "in Sein Bild"
    );
    // The spaces of a spaced number are no word spaces.
    assert_eq!(
        line("(v) -250 (o) -250 (m) -600 (1) -250 (9) -250 (1) -250 (4)"),
        "vom 1 9 1 4"
    );
}

#[test]
fn spaced_japanese_and_chinese_characters_join_beside_a_number() {
    for (text, joined) in [
        ("日 本 語 12 月", "日本語 12 月"),
        ("中 国 A 股 市 场 2024 年", "中国A股市场 2024 年"),
    ] {
        let gaps: Vec<(usize, f64)> = text.match_indices(' ').map(|(i, _)| (i, 0.2)).collect();
        assert_eq!(join_letter_spacing(text, &gaps), joined);
    }
}

#[test]
fn a_letter_keeps_its_place_if_the_spaces_of_its_word_go() {
    let page = run(
        DOC,
        "BT /F1 10 Tf 72 700 Td [(d) -250 (e) -250 (m) -700 (d)] TJ ET",
    );
    let span = &page.spans[0];
    assert_eq!(span.text, "dem d");
    let places = [72.0, 79.5, 86.44, 94.22, 101.22];
    assert_eq!(span.starts.len(), places.len());
    for (start, place) in span.starts.iter().zip(places) {
        assert!((start - place).abs() < 0.01, "{:?}", span.starts);
    }
}

#[test]
fn composes_accents_drawn_over_letters() {
    let widths = vec!["500"; 256].join(" ");
    let doc = DOC
        .replace(
            "/Widths [250] >> endobj",
            &format!(
                "/Widths [250] >> endobj\n12 0 obj << /Type /Font /Subtype /Type1 /BaseFont /CMR10 \
             /FirstChar 0 /Widths [{widths}] /Encoding /WinAnsiEncoding >> endobj"
            ),
        )
        .replace("/F2 10 0 R", "/F2 10 0 R /F3 12 0 R");
    // TeX: the accent, a kern back, the letter; then an accent after its letter; then
    // another accent before its letter; then an accent over nothing.
    let page = run(
        &doc,
        "BT /F3 10 Tf 72 700 Td [(d\\264) 500 (ea) 500 (\\250) (\\210) 500 (o) -2000 (\\250)] TJ ET",
    );
    let span = &page.spans[0];
    assert_eq!(span.text, "déäô \u{a8}");
    // Each letter starts at its own place, not at that of its accent. The last start is
    // that of the accent over nothing.
    assert_eq!(span.starts, [72.0, 77.0, 82.0, 87.0, 92.0, 112.0]);
    assert_eq!(compose('\u{131}', '\u{302}'), "î");
    assert_eq!(compose('c', '\u{327}'), "ç");
}

#[test]
fn records_images_and_rules() {
    let page = run(
        DOC,
        "q 100 0 0 50 72 600 cm /Im Do Q 72 500 m 300 500 l S \
             10 10 200 100 re f BI /W 1 /H 1 /BPC 8 /CS /G ID \x7f EI",
    );
    assert_eq!(page.images.len(), 2);
    let image = &page.images[0];
    assert_eq!(image.source, ImageSource::XObject(11));
    assert!((image.y0 - 150.0).abs() < 1e-6 && (image.y1 - 200.0).abs() < 1e-6);
    assert_eq!(page.rules.len(), 1);
    assert!((page.rules[0].y0 - 300.0).abs() < 1e-6);
    assert_eq!(page.inline_images[0].1, b"\x7f");
    assert_eq!(page.images[1].source, ImageSource::Inline(0));
}

#[test]
fn an_inline_image_ends_at_an_ei_directly_after_the_end_mark_of_its_ascii_data() {
    for (filter, data) in [
        ("/F /AHx", "7f>"),
        ("/Filter [/ASCIIHexDecode]", "7f>"),
        ("/F /A85", "J,~>"),
        ("/F [/ASCII85Decode /Fl]", "J,~>"),
    ] {
        let page = run(
            DOC,
            &format!(
                "BI /W 1 /H 1 /BPC 8 /CS /G {filter} ID {data}EI \
                 BT /F1 10 Tf 72 700 Td (Hello) Tj ET"
            ),
        );
        assert_eq!(page.spans.len(), 1, "{filter}");
        assert_eq!(page.spans[0].text, "Hello");
        assert_eq!(page.inline_images.len(), 1);
        assert_eq!(page.inline_images[0].1, data.as_bytes());
    }
    // In binary data, `>EI` is not the end.
    let page = run(DOC, "BI /W 5 /H 1 /BPC 8 /CS /G ID a>EI b EI");
    assert_eq!(page.inline_images[0].1, b"a>EI b");
}

#[test]
fn a_spent_held_budget_of_the_document_records_nothing_more() {
    let content = "BT /F1 10 Tf 72 700 Td (Hello) Tj ET q 100 0 0 50 72 600 cm /Im Do Q \
             72 500 m 300 500 l S BI /W 1 /H 1 /BPC 8 /CS /G ID \x7f EI";
    let cache = FontCache::default();
    let page = run_with(DOC, content, &cache);
    assert_eq!(page.spans.len(), 1);
    assert_eq!(page.images.len(), 2);
    assert_eq!(page.rules.len(), 1);
    assert_eq!(page.inline_images.len(), 1);
    assert!(cache.held.load(Ordering::Relaxed) > 0);

    let cache = FontCache::default();
    cache.held.store(MAX_DOCUMENT_HELD - 1, Ordering::Relaxed);
    let page = run_with(DOC, content, &cache);
    assert!(page.spans.is_empty());
    assert!(page.images.is_empty());
    assert!(page.rules.is_empty());
    assert!(page.inline_images.is_empty());
    assert_eq!(cache.held.load(Ordering::Relaxed), MAX_DOCUMENT_HELD - 1);
}

#[test]
fn a_spent_content_budget_of_the_document_runs_no_more_pages() {
    let stream = "BT /F1 10 Tf 72 700 Td (Hello) Tj ET";
    let source = DOC.replace(
        "/XObject << /Im 11 0 R >> >> >>",
        "/XObject << /Im 11 0 R >> >> /Contents 12 0 R >>",
    ) + &format!(
        "12 0 obj << /Length {} >>\nstream\n{stream}\nendstream endobj\n",
        stream.len()
    );
    let doc = Document::load(source.as_bytes()).unwrap();
    let pages = doc.pages();

    let cache = FontCache::default();
    let page = page_content(&doc, &cache, &pages[0]);
    assert_eq!(page.spans.len(), 1);
    let ran = cache.decoded.load(Ordering::Relaxed);
    assert!(ran >= stream.len() as u64);

    cache.decoded.store(MAX_DOCUMENT_CONTENT, Ordering::Relaxed);
    let page = page_content(&doc, &cache, &pages[0]);
    assert!(page.spans.is_empty());
    assert!((page.width - 600.0).abs() < 1e-6 && (page.height - 800.0).abs() < 1e-6);
    assert_eq!(cache.decoded.load(Ordering::Relaxed), MAX_DOCUMENT_CONTENT);
}

#[test]
fn a_spent_content_budget_of_the_document_runs_no_more_forms() {
    let form = "BT /F1 10 Tf 72 700 Td (Form) Tj ET";
    let source = DOC.replace(
        "/XObject << /Im 11 0 R >>",
        "/XObject << /Im 11 0 R /Fm 12 0 R >>",
    ) + &format!(
        "12 0 obj << /Type /XObject /Subtype /Form /BBox [0 0 600 800] /Length {} >>\n\
                 stream\n{form}\nendstream endobj\n",
        form.len()
    );
    let cache = FontCache::default();
    let page = run_with(&source, "/Fm Do", &cache);
    assert_eq!(page.spans.len(), 1);
    assert!(cache.decoded.load(Ordering::Relaxed) >= form.len() as u64);

    let cache = FontCache::default();
    cache.decoded.store(MAX_DOCUMENT_CONTENT, Ordering::Relaxed);
    let page = run_with(&source, "/Fm Do", &cache);
    assert!(page.spans.is_empty());
}
