//! The grid of the card of the top author and of the card of the highest rated books
//! ([`super::card_grid`]).

use super::*;

/// The width of the covers on a card of 640 px, and the room under the words of the card
/// of the top author with a headline and a line of two lines each.
const WIDTH: f32 = 356.;
const ROOM: f32 = 312.;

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

/// The grid of the card of the top author for each count of covers
/// (`docs/reading/stats.md`, "The grid of a card"): the covers, the rows from the top, and
/// the width of a cover. The short row is on top.
const TABLE: [(usize, &[usize], f32); 12] = [
    (1, &[1], 96.),
    (2, &[2], 96.),
    (3, &[3], 96.),
    (4, &[2, 2], 96.),
    (5, &[2, 3], 96.),
    (6, &[3, 3], 96.),
    (7, &[3, 4], 81.),
    (8, &[4, 4], 81.),
    (9, &[4, 5], 64.),
    (10, &[5, 5], 64.),
    (11, &[5, 6], 53.),
    (12, &[6, 6], 53.),
];

#[test]
fn each_count_takes_the_shape_with_the_largest_covers() {
    for (count, rows, cover_w) in TABLE {
        let grid = card_grid(count, WIDTH, ROOM);
        assert_eq!(
            (row_lengths(&grid).as_slice(), grid.cover_w),
            (rows, cover_w),
            "{count}: {grid:?}"
        );
        assert_eq!(grid.rows, rows.len(), "{count}");
        assert_eq!(grid.columns, rows[rows.len() - 1], "{count}: a full row");
        assert_eq!((grid.cover_h, grid.gap), (cover_w * 1.5, cover_w / 8.));
        assert!(grid.width() <= WIDTH && grid.height() <= ROOM, "{count}");
    }
}

#[test]
fn one_to_three_covers_keep_the_width_of_96_px_at_the_left() {
    for count in 1..=3 {
        let grid = card_grid(count, WIDTH, ROOM);
        assert_eq!(
            (grid.rows, grid.cover_w, grid.gap),
            (1, 96., 12.),
            "{count}"
        );
        assert_eq!(grid.left, 0., "the grid starts under the words");
        assert_eq!(grid.place(0), (0., 0.));
    }
}

/// 5 covers make a row of 2 over a row of 3: the short row on top, the first book first,
/// and every row at the left.
#[test]
fn five_covers_make_a_row_of_2_over_a_row_of_3_at_the_left() {
    let grid = card_grid(5, WIDTH, ROOM);
    assert_eq!(grid.short_row, ShortRow::FirstLeft);
    let step = grid.cover_h + grid.gap;
    for i in 0..2 {
        assert_eq!(grid.place(i).1, 0., "cover {i} is in the first row");
    }
    for i in 2..5 {
        assert_eq!(grid.place(i).1, step, "cover {i} is in the second row");
    }
    assert_eq!(grid.place(0).0, 0., "the first row starts at the left");
    assert_eq!(grid.place(2).0, 0., "the second row starts at the left");
    assert_eq!(grid.place(1).0, grid.cover_w + grid.gap);
    assert_eq!(grid.place(4).0, 2. * (grid.cover_w + grid.gap));
    assert_eq!(grid.width(), 3. * grid.cover_w + 2. * grid.gap);
}

#[test]
fn the_grid_holds_at_most_12_covers_in_2_rows() {
    let grid = card_grid(20, WIDTH, ROOM);
    assert_eq!(
        (grid.count, grid.rows, grid.columns),
        (CARD_GRID_COVERS, 2, 6)
    );
    assert_eq!(card_grid(0, WIDTH, ROOM).height(), 0.);
    assert_eq!(card_grid(0, WIDTH, ROOM).width(), 0.);
}

#[test]
fn a_low_card_makes_the_covers_smaller_to_fit_its_room() {
    let grid = card_grid(12, WIDTH, 80.);
    assert!(grid.height() <= 80., "{grid:?}");
    assert!(grid.cover_w >= SUMMARY_COVER_MIN_W);
    for count in 1..=12 {
        let grid = card_grid(count, WIDTH, 80.);
        assert!(
            grid.height() <= 80. && grid.width() <= WIDTH,
            "{count}: {grid:?}"
        );
    }
}
