use super::*;

fn run(source: &str, content: &str) -> PageContent {
    run_with(source, content, &FontCache::default())
}

fn run_with(source: &str, content: &str, cache: &FontCache) -> PageContent {
    run_after(source, content, cache, |_| ())
}

/// `spend` changes the interpreter before the content runs.
fn run_after(
    source: &str,
    content: &str,
    cache: &FontCache,
    spend: impl FnOnce(&mut Interpreter),
) -> PageContent {
    let doc = Document::load(source.as_bytes()).unwrap();
    let pages = doc.pages();
    let mut interpreter = Interpreter::new(&doc, cache, 600.0, 800.0);
    spend(&mut interpreter);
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
    interpreter.run(content.as_bytes(), pages[0].resources, state.clone(), 0);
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

/// ISO 32000-1, 9.3 and 9.4: the letters are 10 points high and "A" is 7.22 points wide.
#[test]
fn each_text_operator_moves_the_letters_as_the_specification_says() {
    for (what, content, places) in [
        (
            "TL and T*",
            "14 TL (A) Tj T* (A) Tj",
            &[(72.0, 100.0), (72.0, 114.0)][..],
        ),
        (
            "TD",
            "(A) Tj 5 -14 TD (A) Tj",
            &[(72.0, 100.0), (77.0, 114.0)],
        ),
        (
            "TD and T*",
            "0 -14 TD (A) Tj T* (A) Tj",
            &[(72.0, 114.0), (72.0, 128.0)],
        ),
        (
            "the apostrophe",
            "14 TL (A) Tj (A) '",
            &[(72.0, 100.0), (72.0, 114.0)],
        ),
        (
            "the quotation mark",
            "14 TL (A) Tj 0 30 (AA) \"",
            &[(72.0, 100.0), (72.0, 114.0), (109.22, 114.0)],
        ),
        (
            "Tm and T*",
            "14 TL 1 0 0 1 90 600 Tm (A) Tj T* (A) Tj",
            &[(90.0, 200.0), (90.0, 214.0)],
        ),
        (
            "Ts",
            "(A) Tj 0 -30 Td 5 Ts (A) Tj",
            &[(72.0, 100.0), (72.0, 125.0)],
        ),
        ("Tc", "30 Tc (AA) Tj", &[(72.0, 100.0), (109.22, 100.0)]),
        ("Tw", "30 Tw (A A) Tj", &[(72.0, 100.0), (111.72, 100.0)]),
        (
            "Tz",
            "200 Tz (A) Tj [-3000 (A)] TJ",
            &[(72.0, 100.0), (146.44, 100.0)],
        ),
        (
            "BT",
            "0 -50 Td ET BT 72 600 Td (A) Tj 0 -9 Td (A) Tj",
            &[(72.0, 200.0), (72.0, 209.0)],
        ),
    ] {
        let page = run(DOC, &format!("BT /F1 10 Tf 72 700 Td {content} ET"));
        let letters = page.spans.iter().flat_map(|s| {
            let starts = s.text.chars().zip(&s.starts).filter(|(c, _)| *c != ' ');
            starts.map(|(_, x)| (f64::from(*x), s.baseline))
        });
        let found: Vec<(f64, f64)> = letters.collect();
        let near = |(a, b): (&(f64, f64), &(f64, f64))| {
            (a.0 - b.0).abs() < 1e-4 && (a.1 - b.1).abs() < 1e-4
        };
        assert!(
            found.len() == places.len() && found.iter().zip(places).all(near),
            "{what}: {found:?}, not {places:?}"
        );
    }
}

/// A scan with recognized words has them in mode 3 over its picture.
#[test]
fn words_that_a_scan_hides_are_marked() {
    for (mode, invisible) in [(0, false), (2, false), (3, true), (7, true)] {
        let page = run(
            DOC,
            &format!("BT /F1 10 Tf {mode} Tr 72 700 Td (Word) Tj ET"),
        );
        assert_eq!(page.spans[0].text, "Word");
        assert_eq!(page.spans[0].invisible, invisible, "{mode} Tr");
    }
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
    assert_eq!(
        line("(Bei) -333 (d) -250 (e) -250 (m,) -333 (der)"),
        "Bei dem, der"
    );
    assert_eq!(
        line("(in) -250 (S) -250 (e) -250 (i) -250 (n) -250 (Bild)"),
        "in Sein Bild"
    );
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
    let page = run(
        &doc,
        "BT /F3 10 Tf 72 700 Td [(d\\264) 500 (ea) 500 (\\250) (\\210) 500 (o) -2000 (\\250)] TJ ET",
    );
    let span = &page.spans[0];
    assert_eq!(span.text, "déäô \u{a8}");
    assert_eq!(span.starts, [72.0, 77.0, 82.0, 87.0, 92.0, 112.0]);
    assert_eq!(compose('\u{131}', '\u{302}'), "î");
    assert_eq!(compose('c', '\u{327}'), "ç");
}

#[test]
fn records_images_and_rules() {
    let page = run(
        DOC,
        "q 100 0 0 50 72 600 cm /Im Do Q 72 500 m 300 500 l S \
             10 10 200 100 re f 72 400 200 1 re f 72 450 200 1 re n BI /W 1 /H 1 /BPC 8 /CS /G ID \x7f EI",
    );
    assert_eq!(page.images.len(), 2);
    let image = &page.images[0];
    assert_eq!(image.source, ImageSource::XObject(11));
    assert!((image.y0 - 150.0).abs() < 1e-6 && (image.y1 - 200.0).abs() < 1e-6);
    let rules: Vec<_> = page
        .rules
        .iter()
        .map(|r| [r.x0, r.y0, r.x1, r.y1])
        .collect();
    assert_eq!(
        rules,
        [[72.0, 300.0, 300.0, 300.0], [72.0, 399.0, 272.0, 400.0]]
    );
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
    let page = run(DOC, "BI /W 5 /H 1 /BPC 8 /CS /G ID a>EI b EI");
    assert_eq!(page.inline_images[0].1, b"a>EI b");
}

#[test]
fn a_font_without_an_object_number_loads_once() {
    let source = "%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
         2 0 obj << /Type /Pages /Kids [3 0 R] /MediaBox [0 0 600 800] >> endobj\n\
         3 0 obj << /Type /Page /Resources << /Font << /F1 << /Subtype /Type1 >> >> >> \
         /Contents 4 0 R >> endobj\n\
         4 0 obj << /Length 45 >>\nstream\n\
         BT /F1 10 Tf /F1 10 Tf 72 700 Td (Hello) Tj ET\nendstream endobj\n\
         5 0 obj << /Subtype /Type1 /Encoding << /Differences [72 /J] >> >> endobj\n";
    let doc = Document::load(source.as_bytes()).unwrap();
    let pages = doc.pages();
    let cache = FontCache::default();
    let shown = || page_content(&doc, &cache, &pages[0]).spans[0].text.clone();
    assert_eq!(shown(), "Hello");
    let other = doc.object(5).as_dict().unwrap();
    let other = Arc::new(Font::load_with(&doc, other, &cache.streams));
    for font in cache.direct.lock().values_mut() {
        *font = other.clone();
    }
    assert_eq!(shown(), "Jello", "the page does not use the loaded font");
}

#[test]
fn sec_the_contents_of_a_page_end_at_their_limit() {
    let doc = Document::load(
        b"%PDF-1.4\n1 0 obj << /Contents [2 0 R 3 0 R 2 0 R 2 0 R 2 0 R] >> endobj\n\
          2 0 obj << /Length 4 >>\nstream\n1 w \nendstream endobj\n\
          3 0 obj << /Length 4 /Filter /None >>\nstream\n2 w \nendstream endobj\n",
    )
    .unwrap();
    let page = doc.object(1).as_dict().unwrap();
    let joined = |limit| String::from_utf8(joined_contents_within(&doc, page, limit)).unwrap();
    assert_eq!(joined(1_000), "1 w \n1 w \n1 w \n1 w \n");
    assert_eq!(joined(12), "1 w \n1 w \n1 \n");
    assert_eq!(joined(10), "1 w \n1 w \n");
    assert_eq!(joined(2), "1 \n");
}

#[test]
fn sec_the_inline_images_of_a_page_share_one_limit_of_bytes() {
    let image = "BI /W 1 /H 1 /BPC 8 /CS /G ID abcd EI ";
    let page = run_after(
        DOC,
        &image.repeat(3),
        &FontCache::default(),
        |interpreter| {
            interpreter.inline_bytes = MAX_INLINE_IMAGE_BYTES - 8;
        },
    );
    assert_eq!(page.inline_images.len(), 2);
    assert_eq!(page.images.len(), 2);
}

#[test]
fn sec_the_forms_of_a_page_and_of_a_document_have_limits() {
    let form = "BT /F1 10 Tf 72 700 Td (a) Tj ET";
    let source = DOC.replace("/XObject <<", "/XObject << /Fm 12 0 R")
        + &format!(
            "12 0 obj << /Subtype /Form /Length {} >>\nstream\n{form}\nendstream endobj\n",
            form.len()
        );
    let content = "/Fm Do 1 0 0 1 0 -20 cm ".repeat(4);
    let forms = |spent_runs: usize, spend: &dyn Fn(&mut Interpreter)| {
        let cache = FontCache::default();
        cache.form_runs.store(spent_runs, Ordering::Relaxed);
        run_after(&source, &content, &cache, spend).spans.len()
    };
    assert_eq!(forms(0, &|_| ()), 4);
    assert_eq!(forms(0, &|page| page.form_runs = MAX_FORM_RUNS - 3), 3);
    assert_eq!(forms(0, &|page| page.form_bytes = MAX_FORM_BYTES - 1), 1);
    assert_eq!(forms(MAX_DOCUMENT_FORM_RUNS - 2, &|_| ()), 2);
}

#[test]
fn a_form_that_draws_itself_runs_once() {
    let form = "BT /F1 10 Tf 72 700 Td (a) Tj ET 1 0 0 1 0 -20 cm /Fm Do";
    let source = DOC.replace("/XObject <<", "/XObject << /Fm 12 0 R")
        + &format!(
            "12 0 obj << /Subtype /Form /Length {} >>\nstream\n{form}\nendstream endobj\n",
            form.len()
        );
    assert_eq!(run(&source, "/Fm Do").spans.len(), 1);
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

pub(super) fn texts(content: &str) -> Vec<String> {
    let spans = run(DOC, content).spans;
    spans.into_iter().map(|span| span.text).collect()
}

#[test]
fn text_that_is_drawn_twice_for_a_bold_look_or_a_shadow_comes_out_once() {
    let line = "BT /F1 12 Tf 50 700 Td (Chapter One) Tj 0.3 0 Td (Chapter One) Tj ET";
    assert_eq!(texts(line), ["Chapter One"]);

    let shadow_first = "BT /F1 12 Tf 50.8 699.2 Td (Chapter One) Tj 0 -14 Td (The Station) Tj \
         -0.8 14.8 Td (Chapter One) Tj 0 -14 Td (The Station) Tj ET";
    assert_eq!(texts(shadow_first), ["Chapter One", "The Station"]);

    let word_by_word = "BT /F1 10 Tf 50 700 Td (I ) Tj 0.3 0 Td (I ) Tj \
         5.53 0 Td (am ) Tj 0.3 0 Td (am ) Tj 14.42 0 Td (here) Tj 0.3 0 Td (here) Tj ET";
    assert_eq!(texts(word_by_word), ["I am here"]);

    let one_word_of_a_line = "BT /F1 10 Tf 50 700 Td (am ) Tj 14.72 0 Td (here) Tj \
         0.3 0 Td (here) Tj ET BT /F1 10 Tf 81.93 700 Td ( and there) Tj ET";
    assert_eq!(texts(one_word_of_a_line), ["am here and there"]);
}

#[test]
fn an_accented_letter_that_is_drawn_twice_comes_out_once() {
    let font = DOC.replace(
        "/Encoding /WinAnsiEncoding",
        "/Encoding << /Differences [35 /acute] >>",
    );
    let font = font.replace("/Widths [250 0 0 0", "/Widths [250 0 0 333");
    let content =
        "BT /F1 10 Tf 50 700 Td (n#) Tj 5.6 0 Td (e) Tj -5.3 0 Td (n#) Tj 5.6 0 Td (e) Tj ET";
    let page = run(&font, content);
    let text: String = page.spans.iter().map(|span| span.text.as_str()).collect();
    assert_eq!(text, "n\u{e9}");
}

#[test]
fn equal_letters_side_by_side_all_stay() {
    let content = "BT /F1 10 Tf 50 700 Td (all illness) Tj ET \
         BT /F1 10 Tf 50 680 Td (l) Tj 2.2 0 Td (l) Tj 2.2 0 Td (l) Tj ET";
    assert_eq!(texts(content), ["all illness", "lll"]);
}

#[test]
fn a_bitmap_font_keeps_the_equal_letters_of_two_lines() {
    // A pixel of a 10 pt bitmap font of TeX at 600 dpi.
    let matrix = "/FontMatrix [0.012 0 0 0.012 0 0]";
    let widths = DOC.find("/Widths [250 0").unwrap();
    let end = widths + DOC[widths..].find(']').unwrap();
    let font = format!(
        "{}{matrix} /Widths [{}{}",
        DOC[..widths].replace("/Subtype /Type1", "/Subtype /Type3"),
        "42 ".repeat(91),
        &DOC[end..]
    );
    let page = run(
        &font,
        "BT /F1 9.96 Tf 72 700 Td (then the station) Tj 0 -11 Td (that the lantern) Tj \
         0.3 0 Td (that the lantern) Tj -0.3 -11 Td (there) Tj ET",
    );
    let texts: Vec<&str> = page.spans.iter().map(|s| s.text.as_str()).collect();
    assert_eq!(texts, ["then the station", "that the lantern", "there"]);
}

fn type3_page(font: &str, content: &str) -> PageContent {
    let source = format!(
        "%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
         2 0 obj << /Type /Pages /Kids [3 0 R] /MediaBox [0 0 600 800] >> endobj\n\
         3 0 obj << /Type /Page /Resources << /Font << /F1 9 0 R >> >> >> endobj\n\
         9 0 obj << /Type /Font /Subtype /Type3 /FirstChar 97 {font} >> endobj\n"
    );
    run(&source, content)
}

#[test]
fn the_words_of_a_type3_font_have_the_size_of_the_text() {
    let fonts = [
        "/FontMatrix [0.001 0 0 0.001 0 0] /Widths [500 500 500 500]",
        "/FontMatrix [0.012 0 0 0.012 0 0] /Widths [42 42 42 42]",
        "/FontMatrix [0.00048828 0 0 -0.00048828 0 0] /Widths [1024 1024 1024 1024]",
    ];
    for font in fonts {
        let page = type3_page(
            font,
            "BT /F1 10 Tf 72 700 Td [(ab) -330 (c) -100 (d)] TJ ET",
        );
        assert_eq!(page.spans[0].text, "ab cd", "{font}");
        assert!((page.spans[0].size - 10.0).abs() < 0.1, "{font}");
    }
}

#[test]
fn a_type3_font_in_pixels_has_the_size_of_its_glyphs() {
    for bbox in ["[0 -20 80 63]", "[0 0 0 0]"] {
        let font = format!("/FontMatrix [1 0 0 1 0 0] /FontBBox {bbox} /Widths [42 42 42 80]");
        let page = type3_page(
            &font,
            "q 0.12 0 0 0.12 72 700 cm BT /F1 1 Tf [(ab) -28000 (c) -3000 (d)] TJ ET Q",
        );
        assert_eq!(page.spans[0].text, "ab cd", "{bbox}");
        let size = page.spans[0].size;
        assert!((9.0..11.0).contains(&size), "{bbox}: {size}");
    }
}

#[test]
fn a_mark_of_a_letter_that_is_drawn_twice_comes_out_once() {
    let font = DOC
        .replace(
            "/Encoding /WinAnsiEncoding",
            "/Encoding << /Differences [35 /uni0301 /uni0E17 /uni0E35 /uni0E48] >>",
        )
        .replace("/Widths [250 0 0 0 0", "/Widths [250 0 0 0 500");
    let shown = |content: &str| -> Vec<String> {
        let spans = run(&font, content).spans;
        spans.into_iter().map(|span| span.text).collect()
    };
    let text = "ne\u{301}n \u{e17}\u{e35}\u{e48}\u{e17}\u{e35}\u{e48}";
    for spacing in ["0", "0.4"] {
        let line = format!("BT /F1 10 Tf {spacing} Tc 50 700 Td (ne#n $%&$%&) Tj");
        assert_eq!(shown(&format!("{line} ET")), [text]);
        assert_eq!(
            shown(&format!("{line} 0.3 0 Td (ne#n $%&$%&) Tj ET")),
            [text]
        );
        let twice = |shown: &str, x: f64| {
            format!(
                "1 0 0 1 {x} 680 Tm ({shown}) Tj 1 0 0 1 {} 680 Tm ({shown}) Tj",
                x + 0.3
            )
        };
        let (mut parts, mut x) = (String::new(), 50.0);
        for (part, width) in [
            ("n", 5.0),
            ("e", 4.44),
            ("#", 0.0),
            ("n", 5.0),
            (" ", 2.5),
            ("$", 5.0),
            ("%", 0.0),
            ("&", 0.0),
            ("$", 5.0),
            ("%", 0.0),
            ("&", 0.0),
        ] {
            parts += &format!("{} ", twice(part, x));
            x += width;
        }
        assert_eq!(
            shown(&format!("BT /F1 10 Tf {spacing} Tc {parts} ET")),
            [text]
        );
    }
}

fn vertical_page(encoding: &str, metrics: &str, content: &str) -> PageContent {
    let writes_down = "/WMode 1 def 1 begincodespacerange <0000> <FFFF> endcodespacerange";
    let map = "1 beginbfrange <4E00> <4EFF> <4E00> endbfrange";
    let source = DOC.replace("/F2 10 0 R", "/F2 10 0 R /F3 12 0 R")
        + &format!(
            "12 0 obj << /Type /Font /Subtype /Type0 /BaseFont /Mincho /Encoding {encoding} \
             /DescendantFonts [13 0 R] /ToUnicode 14 0 R >> endobj\n\
             13 0 obj << /Type /Font /Subtype /CIDFontType0 /DW 1000 {metrics} >> endobj\n\
             14 0 obj << /Length {} >>\nstream\n{map}\nendstream endobj\n\
             15 0 obj << /Length {} >>\nstream\n{writes_down}\nendstream endobj\n",
            map.len(),
            writes_down.len()
        );
    run(&source, content)
}

#[test]
fn text_of_a_vertical_font_goes_down_the_page() {
    let near = |a: f64, b: f64| (a - b).abs() < 1e-3;
    for encoding in ["/Identity-V", "/UniJIS-UTF16-V", "15 0 R"] {
        let page = vertical_page(
            encoding,
            "",
            "BT /F3 10 Tf 300 700 Td [<4E004E01> 500 <4E02>] TJ -20 0 Td <4E03> Tj ET",
        );
        let columns: Vec<(&str, u16)> = page
            .spans
            .iter()
            .map(|s| (s.text.as_str(), s.rotation))
            .collect();
        assert_eq!(columns, [("一丁 丂", 90), ("七", 90)], "{encoding}");
        let (first, second) = (&page.spans[0], &page.spans[1]);
        assert!(near(first.x0, 100.0) && near(first.x1, 135.0), "{first:?}");
        assert!(near(second.x0, 100.0), "{second:?}");
        assert!(near(second.baseline - first.baseline, 20.0));
    }
}

#[test]
fn a_vertical_font_can_give_the_height_of_each_glyph() {
    let page = vertical_page(
        "/Identity-V",
        "/DW2 [880 -900] /W2 [19969 [-500 500 880] 19970 19971 -700 500 880]",
        "BT /F3 10 Tf 300 700 Td <4E004E014E024E03> Tj ET",
    );
    let span = &page.spans[0];
    assert_eq!(span.starts, [100.0, 109.0, 114.0, 121.0]);
    assert!((span.x1 - 128.0).abs() < 1e-3);
}
