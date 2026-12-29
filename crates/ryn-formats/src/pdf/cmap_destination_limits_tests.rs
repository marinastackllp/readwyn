use super::*;

fn destination(units: usize, last: &str) -> String {
    let mut hex = "0041".repeat(units - 1);
    hex.push_str(last);
    hex
}

#[test]
fn sec_bfrange_destination_over_the_limit_maps_no_text() {
    let source = format!(
        "1 begincodespacerange <0000> <FFFF> endcodespacerange\n\
         1 beginbfrange <0000> <0003> <{}> endbfrange\n",
        destination(MAX_CODE_TEXT_UNITS + 1, "0000")
    );
    let cmap = CMap::parse(source.as_bytes());
    assert_eq!(cmap.lookup(b"\x00\x01"), None);
}

#[test]
fn sec_bfchar_destination_over_the_limit_maps_no_text() {
    let source = format!(
        "2 beginbfchar <01> <{}> <02> <{}> endbfchar\n",
        destination(MAX_CODE_TEXT_UNITS + 1, "0042"),
        destination(MAX_CODE_TEXT_UNITS, "0042"),
    );
    let cmap = CMap::parse(source.as_bytes());
    assert_eq!(cmap.lookup(b"\x01"), None);
    let kept = cmap.lookup(b"\x02").unwrap();
    assert_eq!(kept.len(), MAX_CODE_TEXT_UNITS);
    assert!(kept.ends_with("AB"));
}

#[test]
fn bfrange_destination_at_the_limit_maps_each_code() {
    let source = format!(
        "1 beginbfrange <00> <03> <{}> endbfrange\n",
        destination(MAX_CODE_TEXT_UNITS, "0041")
    );
    let cmap = CMap::parse(source.as_bytes());
    let text = cmap.lookup(b"\x02").unwrap();
    assert_eq!(text.len(), MAX_CODE_TEXT_UNITS);
    assert!(text.ends_with("AC"));
}

#[test]
fn sec_range_expansion_stops_at_its_byte_limit() {
    const BYTES_OF_A_CODE: usize = 3 * MAX_CODE_TEXT_UNITS;
    let first_code_over = MAX_RANGE_TEXT_BYTES / BYTES_OF_A_CODE;
    let source = format!(
        "1 begincodespacerange <0000> <FFFF> endcodespacerange\n\
         1 beginbfrange <0000> <{first_code_over:04X}> <{}1000> endbfrange\n",
        "0B85".repeat(MAX_CODE_TEXT_UNITS - 1)
    );
    let cmap = CMap::parse(source.as_bytes());
    assert!(
        cmap.range_texts.is_none(),
        "the ranges expanded to more than {MAX_RANGE_TEXT_BYTES} bytes of text"
    );
    let text = cmap.lookup(b"\x00\x41").unwrap();
    assert_eq!(text.chars().count(), MAX_CODE_TEXT_UNITS);
    assert!(text.ends_with("அ\u{1041}"));
}
