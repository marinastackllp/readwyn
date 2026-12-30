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
    let single = |ranges: usize| {
        bfranges((0..ranges).map(|code| format!("<{code:08X}> <{code:08X}> <0041>\n")))
    };
    let unmatched = |ranges: usize| {
        let of_no_text = "<0000000000> <0000000000> <00>\n".to_owned();
        let large = format!("<00000000> <{:08X}> <0041>\n", 4 * ranges);
        bfranges(std::iter::repeat_n(of_no_text, ranges).chain([large]))
    };
    let kinds: [(&str, usize, &dyn Fn(usize) -> String); 2] = [
        ("ranges of one code each", 150, &single),
        (
            "ranges of a code length that no text has, before one large range",
            240,
            &unmatched,
        ),
    ];
    for (what, size, ranges) in kinds {
        ryn_test_rules::cpu::assert_linear(
            what,
            size,
            |count| {
                format!(
                    "1 begincodespacerange <00000000> <FFFFFFFF> endcodespacerange\n{}",
                    ranges(count)
                )
            },
            |source| {
                let first = CMap::parse(source.as_bytes()).lookup(&[0; 4]);
                assert_eq!(first.as_deref(), Some("A"), "{what}");
            },
        );
    }
}
