use super::*;

#[test]
fn the_first_line_of_a_notice_is_in_the_regular_weight() {
    // `.notice .tx > span` sets no weight (`Sync.dc.html`, `SettingsMacsOff.dc.html`).
    assert_eq!(title_weight(Title::Plain), FontWeight(400.));
}

#[test]
fn a_strong_notice_draws_its_first_line_semibold() {
    // `<b style="font-weight: 600">` of `LibraryOffline.dc.html`.
    assert_eq!(title_weight(Title::Strong), FontWeight(600.));
}
