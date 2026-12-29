use std::time::Duration;

use crate::pdf::cmap::CMap;

fn bfranges(ranges: impl Iterator<Item = String>) -> String {
    let ranges: Vec<String> = ranges.collect();
    let sections = ranges
        .chunks(8_000)
        .map(|part| format!("{} beginbfrange\n{}endbfrange\n", part.len(), part.concat()));
    sections.collect()
}

#[test]
fn sec_the_ranges_of_a_tounicode_cmap_parse_in_linear_time() {
    const RANGES: u32 = 16_000;
    let single = bfranges((0..RANGES).map(|code| format!("<{code:08X}> <{code:08X}> <0041>\n")));
    let unmatched = bfranges(
        (0..RANGES)
            .map(|_| "<0000000000> <0000000000> <00>\n".to_owned())
            .chain(["<00000000> <00003FFF> <0041>\n".to_owned()]),
    );
    for (what, ranges) in [
        ("ranges of one code each", single),
        (
            "ranges of a code length that no text has, before one large range",
            unmatched,
        ),
    ] {
        let source =
            format!("1 begincodespacerange <00000000> <FFFFFFFF> endcodespacerange\n{ranges}");
        let first = ryn_test_rules::cpu::within(
            Duration::from_secs(2),
            &format!("CMap::parse of {RANGES} {what}"),
            move || CMap::parse(source.as_bytes()).lookup(&[0; 4]),
        );
        assert_eq!(first.as_deref(), Some("A"), "{what}");
    }
}
