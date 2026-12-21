//! The expansion of the `bfrange` entries of a ToUnicode CMap must take time in proportion
//! to the number of codes, not to the number of codes times the number of ranges.

use std::time::Duration;

use crate::pdf::cmap::CMap;

/// A ToUnicode CMap with 4 `bfrange` sections of 32,768 ranges each. Each range holds
/// one 3-byte code, and each code maps to "A". The ranges expand to 131,072 codes, the
/// limit of the expansion. The code of range N is found only after N earlier ranges.
fn many_single_code_ranges() -> Vec<u8> {
    let mut data = String::from("1 begincodespacerange <000000> <FFFFFF> endcodespacerange\n");
    let mut code = 0u32;
    for _ in 0..4 {
        data.push_str("32768 beginbfrange\n");
        for _ in 0..32_768 {
            data.push_str(&format!("<{code:06X}> <{code:06X}> <0041>\n"));
            code += 1;
        }
        data.push_str("endbfrange\n");
    }
    data.into_bytes()
}

#[test]
fn sec_tounicode_single_code_ranges_expand_in_linear_time() {
    let data = many_single_code_ranges();
    let (first, last) = ryn_test_rules::cpu::within(
        Duration::from_secs(10),
        "CMap::parse of 131,072 single-code bfrange entries",
        move || {
            let cmap = CMap::parse(&data);
            (cmap.lookup(b"\x00\x00\x00"), cmap.lookup(b"\x01\xFF\xFF"))
        },
    );
    assert_eq!(first.as_deref(), Some("A"));
    assert_eq!(last.as_deref(), Some("A"));
}
