use super::*;

const WIDTH: f32 = 356.;
const ROOM: f32 = 312.;

pub(super) fn row_lengths(grid: &CoverGrid) -> Vec<usize> {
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
        assert_eq!(grid.left, 0., "{count}: the grid starts under the words");
    }
}

#[test]
fn five_covers_make_a_row_of_2_over_a_row_of_3_at_the_left() {
    let grid = card_grid(5, WIDTH, ROOM);
    assert_eq!((grid.cover_w, grid.cover_h, grid.gap), (96., 144., 12.));
    assert_eq!(
        [0, 1, 2, 3, 4].map(|i| grid.place(i)),
        [(0., 0.), (108., 0.), (0., 156.), (108., 156.), (216., 156.)]
    );
    assert_eq!((grid.width(), grid.height()), (312., 300.));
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
    for count in 1..=12 {
        let grid = card_grid(count, WIDTH, 80.);
        assert!(
            grid.height() <= 80. && grid.width() <= WIDTH,
            "{count}: {grid:?}"
        );
        assert!(grid.cover_w >= SUMMARY_COVER_MIN_W, "{count}: {grid:?}");
    }
}

#[test]
fn a_month_of_the_shelf_shows_10_covers_at_most_in_2_centred_rows() {
    for (count, rows, cover_w, left) in [
        (1, &[1][..], 96., 130.),
        (3, &[3], 96., 22.),
        (5, &[3, 2], 96., 22.),
        (10, &[5, 5], 64., 2.),
        (14, &[5, 5], 64., 2.),
    ] {
        let grid = shelf_grid(count, WIDTH, ROOM);
        assert_eq!(
            (row_lengths(&grid).as_slice(), grid.cover_w, grid.left),
            (rows, cover_w, left),
            "{count}: {grid:?}"
        );
    }
}
