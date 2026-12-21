use super::*;

/// The width of the card for the covers, and the room of the covers on the summary card of
/// 640 px with six figures of one line and a headline of one line, and on the lowest card
/// of 480 px (`docs/reading/stats.md`, "The grid of the summary"). A figure on two lines, as
/// the top genre "Historical fiction" of the boards, takes 28 px of the room. The values copy
/// the layout of `summary_covers` (`crates/ryn-ui/src/stats/story.rs`), which gives them.
const WIDTH: f32 = 356.;
const ROOM_640: f32 = 222.;
const ROOM_480: f32 = 62.;

/// The covers of each row, from the top: the covers with one y make one row.
fn row_lengths(grid: &CoverGrid) -> Vec<usize> {
    let mut rows: Vec<(f32, usize)> = Vec::new();
    for i in 0..grid.count {
        let y = grid.place(i).1;
        match rows.last_mut() {
            Some((last, n)) if *last == y => *n += 1,
            _ => rows.push((y, 1)),
        }
    }
    rows.into_iter().map(|(_, n)| n).collect()
}

/// The x of each cover of a row, from the left of the grid.
fn row_xs(grid: &CoverGrid, row: usize) -> Vec<f32> {
    let y = row as f32 * (grid.cover_h + grid.gap);
    (0..grid.count)
        .map(|i| grid.place(i))
        .filter(|p| p.1 == y)
        .map(|p| p.0)
        .collect()
}

/// The grid of the summary card for each count of covers
/// (`docs/reading/stats.md`, "The grid of the summary"): the covers, the rows from the top,
/// and the width of a cover.
const TABLE: [(usize, &[usize], f32); 27] = [
    (1, &[1], 64.),
    (2, &[2], 64.),
    (3, &[3], 64.),
    (4, &[4], 64.),
    (5, &[5], 64.),
    (6, &[3, 3], 64.),
    (7, &[4, 3], 64.),
    (8, &[4, 4], 64.),
    (9, &[5, 4], 64.),
    (10, &[5, 5], 64.),
    (11, &[6, 5], 53.),
    (12, &[6, 6], 53.),
    (13, &[5, 5, 3], 46.),
    (14, &[5, 5, 4], 46.),
    (15, &[5, 5, 5], 46.),
    (16, &[6, 6, 4], 46.),
    (17, &[6, 6, 5], 46.),
    (18, &[6, 6, 6], 46.),
    (19, &[7, 7, 5], 45.),
    (20, &[7, 7, 6], 45.),
    (21, &[7, 7, 7], 45.),
    (22, &[8, 8, 6], 40.),
    (23, &[8, 8, 7], 40.),
    (24, &[8, 8, 8], 40.),
    (25, &[9, 9, 7], 35.),
    (26, &[9, 9, 8], 35.),
    (27, &[9, 9, 9], 35.),
];

#[test]
fn each_count_takes_the_shape_with_the_largest_covers() {
    for (count, rows, cover_w) in TABLE {
        let grid = summary_grid(count, WIDTH, ROOM_640);
        assert_eq!(
            (row_lengths(&grid).as_slice(), grid.cover_w),
            (rows, cover_w),
            "{count}: {grid:?}"
        );
        assert_eq!(grid.rows, rows.len(), "{count}");
        assert_eq!(grid.columns, rows[0], "{count}: a full row");
        assert_eq!((grid.cover_h, grid.gap), (cover_w * 1.5, cover_w / 8.));
        assert!(
            grid.width() <= WIDTH && grid.height() <= ROOM_640,
            "{count}"
        );
    }
}

/// If two shapes give the same covers, the grid takes the one with fewer rows.
#[test]
fn five_covers_make_one_row_not_two() {
    let grid = summary_grid(5, WIDTH, ROOM_640);
    assert_eq!(grid.rows, 1);
}

/// The lowest card keeps one row as long as one row gives the largest covers.
#[test]
fn the_lowest_card_keeps_one_row_up_to_9_covers() {
    let nine = summary_grid(9, WIDTH, ROOM_480);
    assert_eq!(nine.rows, 1, "{nine:?}");
    let ten = summary_grid(10, WIDTH, ROOM_480);
    assert_eq!(row_lengths(&ten), [5, 5], "{ten:?}");
    assert_eq!(ten.cover_w, 19.);
}

#[test]
fn five_covers_make_one_row_of_64_px_centred_on_the_card() {
    let grid = summary_grid(5, WIDTH, ROOM_640);
    assert_eq!((grid.columns, grid.rows), (5, 1));
    assert_eq!((grid.cover_w, grid.cover_h, grid.gap), (64., 96., 8.));
    assert_eq!(grid.place(0), (0., 0.));
    assert_eq!(grid.place(4), (4. * 72., 0.));
    assert_eq!((grid.width(), grid.height()), (352., 96.));
    assert_eq!(grid.left, 2., "(356 - 352) / 2: the grid is centred");
}

/// 9 covers make rows of 5 and 4: the full row first, the latest book first, and the row
/// of 4 centred under it.
#[test]
fn nine_covers_make_a_row_of_5_and_a_row_of_4_centred_under_it() {
    let grid = summary_grid(9, WIDTH, ROOM_640);
    assert_eq!(grid.short_row, ShortRow::LastCentred);
    let step = grid.cover_h + grid.gap;
    for i in 0..5 {
        assert_eq!(grid.place(i).1, 0., "cover {i} is in the first row");
    }
    for i in 5..9 {
        assert_eq!(grid.place(i).1, step, "cover {i} is in the second row");
    }
    let last = row_xs(&grid, 1);
    assert_eq!(last.len(), 4);
    let right = grid.width() - (last[3] + grid.cover_w);
    assert_eq!(last[0], right, "the row of 4 is centred");
    assert_eq!(last[0], (grid.cover_w + grid.gap) / 2.);
}

#[test]
fn twenty_five_covers_make_rows_of_9_9_and_7_and_the_row_of_7_is_centred() {
    let grid = summary_grid(25, WIDTH, ROOM_640);
    assert_eq!((grid.columns, grid.rows), (9, 3));
    // 9 columns of 35 px and 8 gaps of 35 / 8 fit 356 px; 3 rows fit 222 px.
    assert_eq!((grid.cover_w, grid.cover_h), (35., 52.5));
    assert_eq!(grid.gap, grid.cover_w / 8., "the gap is 1/8 of a cover");
    assert_eq!(grid.width(), 9. * 35. + 8. * 35. / 8.);
    assert!(grid.height() <= ROOM_640, "{grid:?}");
    assert_eq!(grid.left, (WIDTH - grid.width()) / 2.);
    let step = grid.cover_w + grid.gap;
    assert_eq!(row_xs(&grid, 0).len(), 9);
    assert_eq!(row_xs(&grid, 1), row_xs(&grid, 0));
    let last = row_xs(&grid, 2);
    assert_eq!(last.len(), 7);
    assert_eq!(last[0], step, "one column of room at each side");
    let right = grid.width() - (last[6] + grid.cover_w);
    assert_eq!(
        last[0], right,
        "the row of 7 is centred under the rows of 9"
    );
    assert_eq!(grid.place(24).1, 2. * (grid.cover_h + grid.gap));
}

#[test]
fn every_grid_fits_the_lowest_card() {
    for count in 1..=27 {
        let grid = summary_grid(count, WIDTH, ROOM_480);
        assert!(grid.height() <= ROOM_480, "{count}: {grid:?}");
        assert!(grid.left + grid.width() <= WIDTH, "{count}: {grid:?}");
        assert!(grid.left >= 0., "{count}: {grid:?}");
        assert!(grid.cover_w >= 1., "{count}: {grid:?}");
    }
}

#[test]
fn more_than_27_covers_take_the_first_27() {
    let grid = summary_grid(40, WIDTH, ROOM_640);
    assert_eq!((grid.count, grid.rows, grid.columns), (27, 3, 9));
    assert_eq!(summary_grid(0, WIDTH, ROOM_640).height(), 0.);
}

/// A cover without a picture shows its title only, at a size at which its widest word
/// fits the cover: a title never breaks inside a word.
#[test]
fn the_title_of_a_blank_cover_fits_its_widest_word() {
    let grid = summary_grid(5, WIDTH, ROOM_640);
    // A short word fits at the largest size: 11 px, lines of 14 px, 8 px from the edges.
    let title = grid.title(30.).unwrap();
    assert_eq!(
        (title.size, title.line_height, title.padding),
        (11., 14., 8.)
    );
    assert_eq!(title.lines, 5, "(96 - 16) / 14");
    // "Middlemarch" is 66 px wide at 11 px: 8 px makes it 48 px, the room of the cover.
    let title = grid.title(66.).unwrap();
    assert_eq!((title.size, title.line_height), (8., 10.));
    assert!(66. * title.size / GRID_TITLE_MAX <= 64. - 2. * title.padding);
}

#[test]
fn a_cover_too_small_for_a_readable_title_shows_none() {
    let grid = summary_grid(25, WIDTH, ROOM_640);
    assert_eq!(
        grid.title(60.),
        None,
        "a word of 10 letters on a cover of 35 px"
    );
    let grid = summary_grid(5, WIDTH, ROOM_640);
    assert_eq!(
        grid.title(200.),
        None,
        "a word too long for a cover of 64 px"
    );
    assert_eq!(
        grid.title(0.).map(|t| t.size),
        Some(GRID_TITLE_MAX),
        "no word"
    );
}
