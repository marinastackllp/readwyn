use super::*;

#[test]
fn each_row_converts_both_ways() {
    let rows = [
        (0, HighlightColor::Yellow),
        (1, HighlightColor::Pink),
        (2, HighlightColor::Blue),
        (3, HighlightColor::Green),
    ];
    for (kobo, app) in rows {
        assert_eq!(from_kobo(Some(kobo)), app, "Kobo {kobo} to the app");
        assert_eq!(to_kobo(app), kobo, "{app:?} to the Kobo");
    }
    for color in HighlightColor::ALL {
        assert_eq!(from_kobo(Some(to_kobo(color))), color);
    }
}

#[test]
fn a_value_that_is_not_in_the_table_is_yellow() {
    assert_eq!(from_kobo(Some(4)), HighlightColor::Yellow);
    assert_eq!(from_kobo(Some(-1)), HighlightColor::Yellow);
    assert_eq!(from_kobo(Some(255)), HighlightColor::Yellow);
    assert_eq!(from_kobo(None), HighlightColor::Yellow);
}
