use super::*;

fn widths_of(w: &str, budget: usize) -> HashMap<u32, f64> {
    let source = format!("%PDF-1.4\n1 0 obj << /W [{w}] >> endobj");
    let doc = Document::load(source.as_bytes()).unwrap();
    cid_widths(&doc, doc.object(1).as_dict().unwrap(), b"W", 1, budget)
}

#[test]
fn sec_a_cid_past_16_bits_has_no_width() {
    for w in [
        "65534 4000000000 700",
        "65534 [700 700 700]",
        "65534 65535 700 65536 [700]",
    ] {
        let widths = widths_of(w, MAX_CID_WIDTH_ASSIGNMENTS);
        assert_eq!(
            widths,
            HashMap::from([(65_534, 700.0), (65_535, 700.0)]),
            "{w}"
        );
    }
}

#[test]
fn sec_repeated_cid_width_ranges_have_a_work_limit() {
    let widths = widths_of("0 9 1 0 9 2 0 9 3 20 [4]", 25);
    assert_eq!(widths.len(), 10);
    assert_eq!((widths[&4], widths[&5]), (3.0, 2.0));
    let widths = widths_of("0 [1 1 1] 0 [2 2 2]", 4);
    assert_eq!((widths[&0], widths[&1]), (2.0, 1.0));
}
