use ryn_reader::css::Stylesheet;

#[test]
fn sec_style_rule_matching_is_bounded() {
    ryn_test_rules::cpu::assert_linear(
        "a sheet of rules for one tag and a chapter of elements of another tag",
        500,
        |size| {
            (
                format!("{}x a {{ font-style: italic }}", "x a,".repeat(size)),
                size,
            )
        },
        |(css, elements)| {
            let mut sheet = Stylesheet::default();
            sheet.add(&css);
            assert_eq!(sheet.declarations("a", &[]).italic, None);
            for _ in 0..elements {
                assert_eq!(sheet.declarations("b", &[]).italic, None);
            }
        },
    );
}
