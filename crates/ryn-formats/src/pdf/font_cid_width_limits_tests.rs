use super::*;

const MAX_WIDTH_ENTRIES: usize = 1 << 20;

#[test]
fn sec_cid_width_ranges_have_a_total_limit() {
    let mut w = String::new();
    for n in 0..64i64 {
        let first = n * 65536;
        w.push_str(&format!("{} {} 1 ", first, first + 65535));
    }
    let source = format!(
        "%PDF-1.4\n1 0 obj << /Type /Font /Subtype /Type0 /BaseFont /X /Encoding /Identity-H \
         /DescendantFonts [2 0 R] >> endobj\n\
         2 0 obj << /Subtype /CIDFontType2 /DW 500 /W [{w}] >> endobj"
    );
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let doc = Document::load(source.as_bytes()).unwrap();
        let dict = doc.resolve(&Object::Ref(1, 0)).as_dict().unwrap();
        let font = Font::load(&doc, dict);
        let count = match &font.kind {
            Kind::Composite { widths, .. } => Some(widths.len()),
            Kind::Simple { .. } => None,
        };
        let _ = tx.send(count);
    });
    let count = rx
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("Font::load of a /W array of 64 range triples did not end in 10 s");
    let count = count.expect("the Type0 font must load as a composite font");
    assert!(
        count <= MAX_WIDTH_ENTRIES,
        "the /W array of 64 range triples gave {count} width entries, more than \
         {MAX_WIDTH_ENTRIES}: the 65,536 cap applies to one triple, not to the array, \
         so a larger array exhausts memory"
    );
}

#[test]
fn sec_repeated_cid_width_ranges_have_a_work_limit() {
    let w = "0 65535 1 ".repeat(2_000);
    let source = format!(
        "%PDF-1.4\n1 0 obj << /Type /Font /Subtype /Type0 /BaseFont /X /Encoding /Identity-H \
         /DescendantFonts [2 0 R] >> endobj\n\
         2 0 obj << /Subtype /CIDFontType2 /DW 500 /W [{w}] >> endobj"
    );
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let doc = Document::load(source.as_bytes()).unwrap();
        let dict = doc.resolve(&Object::Ref(1, 0)).as_dict().unwrap();
        let font = Font::load(&doc, dict);
        let widths: Vec<f64> = font
            .decode(b"\x00\x00\xff\xff")
            .iter()
            .map(|c| (c.width * 1000.0).round())
            .collect();
        let _ = tx.send(widths);
    });
    let widths = rx
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("Font::load of a /W array of 2,000 repeated ranges did not end in 10 s");
    assert_eq!(widths, [1.0, 1.0]);
}
