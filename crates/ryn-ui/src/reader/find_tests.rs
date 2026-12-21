use super::*;

/// A row is as high as its one or two lines of context (`ReaderFind.dc.html`: `.frw` fits
/// its text): 59 px for one line, 80 px for two. The chapter line `.frw .m` is 12 px text in
/// the line of 20 px of `.rd-win`. In the Linux captures of 2026-12-02 every row was 76 px,
/// and a row of one line had an empty line under it; in the seventh check the chapter line
/// was 16 px, and each row was 4 px short.
#[test]
fn a_row_is_as_high_as_its_lines() {
    assert_eq!(row_height(1), 59.0);
    assert_eq!(row_height(2), 80.0);
    assert_eq!(row_height(0), 59.0, "a row without its context yet");
    assert_eq!(row_height(3), 80.0, "two lines at most");
}

/// The result list shows whole rows: a short list ends after its last row, and a long one
/// ends after the last row that fits, never in the middle of a row (`ReaderFind.dc.html`).
#[test]
fn the_result_list_shows_only_whole_rows() {
    let (one, two) = (row_height(1), row_height(2));
    assert_eq!(rows_height([two, two, one, one]), 2.0 * two + 2.0 * one);
    let most = rows_height(std::iter::repeat_n(one, 41));
    assert_eq!(most, 7.0 * one);
    assert!(most + LIST_CHROME <= LIST_MAX);
    assert!(most + one + LIST_CHROME > LIST_MAX);
    let mixed = rows_height([two, one, two, one, two, one, two]);
    assert_eq!(mixed, 3.0 * two + 3.0 * one);
    // A row taller than the list still shows.
    assert_eq!(rows_height([LIST_MAX]), LIST_MAX);
}

/// The list opens with the current match in the middle of its rows: at the start of the
/// list the first row is at the top (`ReaderFind.dc.html`: the second row is current),
/// and at its end the last row is at the bottom.
#[test]
fn the_list_opens_with_the_current_match_in_the_middle() {
    let height = |i: usize| row_height(if i.is_multiple_of(2) { 2 } else { 1 });
    assert_eq!(top_row(4, 1, height), 0);
    assert_eq!(top_row(0, 0, height), 0);
    // Far down a long list: the rows above the current one take at most half the room.
    let top = top_row(41, 20, height);
    let above: f32 = (top..20).map(height).sum();
    assert!(above <= (LIST_MAX - LIST_CHROME - height(20)) / 2.0);
    assert!(above + height(top - 1) > (LIST_MAX - LIST_CHROME - height(20)) / 2.0);
    // At the end, the rows from the top fill the list down to the last row.
    let top = top_row(41, 40, height);
    let shown = rows_height((top..41).map(height));
    assert_eq!(shown, (top..41).map(height).sum::<f32>());
    assert!(shown + height(top - 1) + LIST_CHROME > LIST_MAX);
}

/// The paths `d` of the first `<svg>` in `html` after `from`.
fn svg_paths(html: &str, from: &str) -> Vec<String> {
    let at = html.find(from).expect("the element of the board");
    let svg = &html[at..];
    let svg = &svg[..svg.find("</svg>").expect("the end of the svg")];
    svg.split("<path d=\"")
        .skip(1)
        .map(|rest| rest[..rest.find('"').expect("the end of d")].to_owned())
        .collect()
}

/// "Back to p. 196" draws the return arrow of `ReaderFind.dc.html`, not the chevron of
/// the way back to the library.
#[test]
fn the_back_button_draws_the_return_arrow_of_the_board() {
    use gpui::AssetSource;
    let board = include_str!("../../../../design/quire/ReaderFind.dc.html");
    let expected = svg_paths(board, "title=\"Back to where you were reading");
    let asset = crate::assets::Assets
        .load(BACK_ICON.path())
        .ok()
        .flatten()
        .expect("the icon asset");
    let asset = std::str::from_utf8(&asset).expect("an svg in UTF-8");
    assert_eq!(svg_paths(asset, "<svg"), expected);
}
