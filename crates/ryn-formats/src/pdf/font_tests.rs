use super::*;

fn font(source: &str) -> Font {
    let doc = Document::load(source.as_bytes()).unwrap();
    let dict = doc.resolve(&Object::Ref(1, 0)).as_dict().unwrap();
    Font::load(&doc, dict)
}

#[test]
fn reads_simple_font_widths_and_text() {
    let f = font(
        "%PDF-1.4\n1 0 obj << /Type /Font /Subtype /Type1 /BaseFont /ABCDEF+Minion-BoldIt \
             /FirstChar 65 /Widths [600 700] /Encoding /WinAnsiEncoding >> endobj",
    );
    assert_eq!(f.face.name, "Minion-BoldIt");
    assert!(f.face.bold && f.face.italic && !f.face.monospace);
    let chars = f.decode(b"AB ");
    assert_eq!(chars[0].text, "A");
    assert!((chars[0].width - 0.6).abs() < 1e-9);
    assert!((chars[1].width - 0.7).abs() < 1e-9);
    assert!(chars[2].word_space);
}

/// The widths of the font metrics files (AFM) that Adobe gives for the standard fonts.
#[test]
fn a_standard_font_without_widths_has_the_widths_of_its_metrics() {
    for (name, text, widths) in [
        (
            "Times-Roman",
            "aiAW 0.",
            [444, 278, 722, 944, 250, 500, 250],
        ),
        ("Helvetica", "aiAW 0.", [556, 222, 667, 944, 278, 556, 278]),
        ("Courier", "aiAW 0.", [600; 7]),
    ] {
        let f = font(&format!(
            "%PDF-1.4\n1 0 obj << /Type /Font /Subtype /Type1 /BaseFont /{name} >> endobj"
        ));
        let found: Vec<i32> = f
            .decode(text.as_bytes())
            .iter()
            .map(|c| (c.width * 1000.0).round() as i32)
            .collect();
        assert_eq!(found, widths, "{name}");
    }
}

#[test]
fn reads_tex_font_styles() {
    assert_eq!(style_from_name("CMBX12"), (true, false, false));
    assert_eq!(style_from_name("CMTI10"), (false, true, false));
    assert_eq!(style_from_name("CMTT10"), (false, false, true));
    assert_eq!(style_from_name("CMR10"), (false, false, false));
    assert_eq!(
        style_from_name("NimbusRomNo9L-MediItal"),
        (true, true, false)
    );
    assert_eq!(
        style_from_name("TimesNewRomanPS-ItalicMT"),
        (false, true, false)
    );
}

#[test]
fn reads_the_builtin_encoding_of_a_type1_program() {
    let program = b"%!PS-AdobeFont-1.0: CMR10\n/Encoding 256 array\n0 1 255 {1 index exch /.notdef put} for\n\
            dup 12 /fi put\ndup 65 /A put\nreadonly def\ncurrentfile eexec\x80\x81";
    let table = type1_builtin_encoding(program).unwrap();
    assert_eq!(table[12].as_deref(), Some(&b"fi"[..]));
    assert_eq!(table[65].as_deref(), Some(&b"A"[..]));
    assert_eq!(table[66], None);
    assert!(type1_builtin_encoding(b"/Encoding StandardEncoding def eexec").is_none());
}

#[test]
fn reads_composite_font_widths() {
    let f = font(
        "%PDF-1.4\n1 0 obj << /Type /Font /Subtype /Type0 /BaseFont /X /Encoding /Identity-H \
             /DescendantFonts [2 0 R] >> endobj\n\
             2 0 obj << /Subtype /CIDFontType2 /DW 500 /W [3 [250 260] 10 12 700] >> endobj",
    );
    let chars = f.decode(b"\x00\x03\x00\x04\x00\x0b\x00\x20");
    let widths: Vec<f64> = chars.iter().map(|c| (c.width * 1000.0).round()).collect();
    assert_eq!(widths, [250.0, 260.0, 700.0, 500.0]);
}

#[test]
fn fonts_of_one_document_share_their_streams() {
    let doc = Document::load(
        b"%PDF-1.4\n1 0 obj << /Subtype /Type1 /ToUnicode 3 0 R /FontDescriptor \
              << /Flags 4 /FontFile 4 0 R >> >> endobj\n\
              2 0 obj << /Subtype /TrueType /ToUnicode 3 0 R /FontDescriptor \
              << /Flags 4 /FontFile2 4 0 R >> >> endobj\n\
              3 0 obj << /Length 0 >>\nstream\n\nendstream endobj\n\
              4 0 obj << /Length 32 >>\nstream\n/Encoding 256 array dup 65 /B put\nendstream endobj",
    )
    .unwrap();
    let streams = FontStreams::default();
    let load = |id: u32| Font::load_with(&doc, doc.object(id).as_dict().unwrap(), &streams);
    let fonts = [load(1), load(2), load(1), load(2)];
    let first = fonts[0].to_unicode.as_ref().unwrap();
    assert!(
        fonts
            .iter()
            .all(|font| Arc::ptr_eq(font.to_unicode.as_ref().unwrap(), first)),
        "a font reads the CMap again"
    );
    assert_eq!(
        fonts[0].decode(b"A")[0].text,
        "B",
        "the encoding of the program"
    );
    assert_eq!(streams.cmaps.lock().len(), 1);
    assert_eq!(streams.builtin.lock().len(), 1);
    assert_eq!(streams.truetype.lock().len(), 1);
}

#[test]
fn type3_widths_use_the_font_matrix() {
    let f = font(
        "%PDF-1.4\n1 0 obj << /Type /Font /Subtype /Type3 /FontMatrix [0.01 0 0 0.01 0 0] \
             /FirstChar 97 /Widths [50] /Encoding << /Differences [97 /a] >> >> endobj",
    );
    let chars = f.decode(b"a");
    assert_eq!(chars[0].text, "a");
    assert!((chars[0].width - 0.5).abs() < 1e-9);
    assert!((f.size_scale - 1.0).abs() < 1e-9);
}

#[test]
fn a_glyph_name_that_holds_its_code_keeps_the_text_of_the_code() {
    let f = font(
        "%PDF-1.4\n1 0 obj << /Type /Font /Subtype /Type3 /FontMatrix [0.012 0 0 0.012 0 0] \
             /FirstChar 65 /Widths [70 70 70] \
             /Encoding << /Differences [65 /a65 /a66 /a1] >> >> endobj",
    );
    let chars = f.decode(b"ABC");
    let texts: Vec<&str> = chars.iter().map(|c| c.text.as_ref()).collect();
    assert_eq!(texts, ["A", "B", ""]);
}

#[test]
fn a_symbol_font_without_an_encoding_has_its_own_letters() {
    let texts = |font_dict: &str, bytes: &[u8]| -> String {
        let f = font(&format!(
            "%PDF-1.4\n1 0 obj << /Type /Font /Subtype /Type1 {font_dict} >> endobj"
        ));
        f.decode(bytes).iter().map(|c| c.text.as_ref()).collect()
    };
    assert_eq!(texts("/BaseFont /Symbol", b"abm W \xA3\xE5"), "αβμ Ω ≤∑");
    assert_eq!(texts("/BaseFont /Symbol,Bold", b"p"), "π");
    assert_eq!(texts("/BaseFont /ABCDEF+SymbolMT", b"p"), "π");
    assert_eq!(texts("/BaseFont /ZapfDingbats", b"ln4\xAC\xD5"), "●■✔①→");
    assert_eq!(
        texts(
            "/BaseFont /Symbol /Encoding << /Differences [34 /universal 97 /beta 109 /.notdef] >>",
            b"\"abm"
        ),
        "∀ββ"
    );
    assert_eq!(
        texts("/BaseFont /Symbol /Encoding /WinAnsiEncoding", b"abm"),
        "abm"
    );
    assert_eq!(texts("/BaseFont /SymbolicSans", b"abm"), "abm");
}

#[test]
fn an_identity_encoding_has_codes_of_two_bytes() {
    for (encoding, code, width) in [
        ("Identity-H", "<0003>", 0.25),
        ("Identity-V", "<0003>", -1.0),
        ("Identity-H", "<03>", 0.25),
    ] {
        let cmap = format!(
            "1 begincodespacerange <00> <FF> endcodespacerange \
             1 beginbfchar {code} <0041> endbfchar"
        );
        let f = font(&format!(
            "%PDF-1.4\n1 0 obj << /Type /Font /Subtype /Type0 /BaseFont /X /Encoding /{encoding} \
             /DescendantFonts [2 0 R] /ToUnicode 3 0 R >> endobj\n\
             2 0 obj << /Subtype /CIDFontType2 /DW 500 /W [3 [250]] >> endobj\n\
             3 0 obj << /Length {} >>\nstream\n{cmap}\nendstream endobj",
            cmap.len()
        ));
        let chars = f.decode(b"\x00\x03\x00\x03");
        let texts: Vec<&str> = chars.iter().map(|c| c.text.as_ref()).collect();
        assert_eq!(texts, ["A", "A"], "{encoding} {code}");
        assert!(
            (chars[0].width - width).abs() < 1e-9,
            "{encoding} {code}: {} and not {width}",
            chars[0].width
        );
    }
}
