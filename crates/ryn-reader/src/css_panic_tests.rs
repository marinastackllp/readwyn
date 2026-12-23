use super::*;

#[test]
fn a_block_that_never_closes_before_a_wide_last_character_ends_with_the_sheet() {
    let center = Some(TextAlignment::Center);
    let mut sheet = Stylesheet::default();
    sheet.add("p { text-align: center } @media screen { h1 { text-align: center } é");
    assert_eq!(sheet.declarations("p", &[]).align, center);
    assert_eq!(sheet.declarations("h1", &[]).align, center);
    for css in [
        "p { text-align: center } @font-face { font-family: \"é",
        "p { text-align: center } @page { margin: 0 \u{fffd}",
        "p { text-align: center } @media print { h1 { color: red } “ /* cut",
    ] {
        let mut sheet = Stylesheet::default();
        sheet.add(css);
        assert_eq!(sheet.declarations("p", &[]).align, center, "{css}");
    }
}
