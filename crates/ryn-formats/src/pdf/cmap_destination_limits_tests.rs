//! The text of one code of a ToUnicode CMap is at most `MAX_CODE_TEXT_UNITS` UTF-16
//! units, and the expansion of the ranges stops at `MAX_RANGE_TEXT_BYTES`.

use super::*;

/// A destination string of `units` UTF-16 units: `A`, then the unit `last`.
fn destination(units: usize, last: &str) -> String {
    let mut hex = "0041".repeat(units - 1);
    hex.push_str(last);
    hex
}

#[test]
fn sec_bfrange_destination_over_the_limit_maps_no_text() {
    // A hostile CMap maps <0000> to <FFFF> to a destination of 262,145 units: 16 GiB of
    // copies. Here 4 codes and 1,000 units show the rule.
    let source = format!(
        "1 begincodespacerange <0000> <FFFF> endcodespacerange\n\
         1 beginbfrange <0000> <0003> <{}> endbfrange\n",
        destination(1_000, "0000")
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
    // 65,536 codes of 256 units each: about 16 MiB of text, over the limit. The CMap is
    // not expanded, and a lookup computes the text of its code.
    let source = format!(
        "1 begincodespacerange <0000> <FFFF> endcodespacerange\n\
         1 beginbfrange <0000> <FFFF> <{}> endbfrange\n",
        destination(MAX_CODE_TEXT_UNITS, "0000")
    );
    let cmap = CMap::parse(source.as_bytes());
    assert!(
        cmap.range_texts.is_none(),
        "the ranges expanded to more than {MAX_RANGE_TEXT_BYTES} bytes of text"
    );
    let text = cmap.lookup(b"\x00\x41").unwrap();
    assert_eq!(text.len(), MAX_CODE_TEXT_UNITS);
    assert!(text.ends_with("AA"));
}
