use super::*;

fn close(got: &[f32], want: &[f32]) {
    assert_eq!(got.len(), want.len(), "{got:?} {want:?}");
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() < 0.2, "{got:?} is not {want:?}");
    }
}

/// The natural widths and the widths that Chrome gives the table of a board at 1280 px
/// (988 px of table): title, the column of the device (`.tbl .dv`, 96 px), then the
/// other columns.
#[test]
fn the_room_goes_to_the_columns_in_proportion_to_their_natural_widths() {
    // `LibraryList.dc.html`: the longest title, "Tomorrow, and Tomorrow, and Tomorrow",
    // makes the title column 304.3 px wide; the status, progress, rating, last read, and
    // added columns follow.
    let list = [
        Column::natural(304.3),
        Column::fixed(96.),
        Column::natural(111.6),
        Column::natural(134.0),
        Column::natural(90.0),
        Column::natural(92.0),
        Column::natural(96.6),
    ];
    close(
        &widths(988., &list),
        &[327.6, 96., 120.1, 144.3, 96.9, 99.1, 104.0],
    );

    // `LibraryGroupSeriesList.dc.html`: shorter titles, so a narrower title column and
    // wider other columns.
    let series = [
        Column::natural(215.5),
        Column::fixed(96.),
        Column::natural(111.6),
        Column::natural(134.0),
        Column::natural(90.0),
        Column::natural(92.0),
        Column::natural(96.6),
    ];
    close(
        &widths(988., &series),
        &[259.8, 96., 134.5, 161.6, 108.5, 111.0, 116.5],
    );

    // `LibrarySortAuthor.dc.html`: author, status, progress, rating, last read.
    let author = [
        Column::natural(304.3),
        Column::fixed(96.),
        Column::natural(152.1),
        Column::natural(81.9),
        Column::natural(133.0),
        Column::natural(90.0),
        Column::natural(78.0),
    ];
    close(
        &widths(988., &author),
        &[323.4, 96., 161.6, 87.0, 141.4, 95.6, 83.0],
    );
}

#[test]
fn in_a_narrow_table_the_title_gives_up_its_room_first() {
    let columns = [
        Column::natural(300.),
        Column::fixed(96.),
        Column::natural(100.),
        Column::natural(140.),
    ];
    // 600 px: the other columns keep their natural widths, and the title takes the rest.
    close(&widths(600., &columns), &[264., 96., 100., 140.]);
    // Too narrow for the other columns: the title has nothing left.
    close(&widths(300., &columns), &[0., 96., 100., 140.]);
    // The widths fill the table exactly when the natural widths fit.
    let wide = widths(1000., &columns);
    assert!((wide.iter().sum::<f32>() - 1000.).abs() < 0.01, "{wide:?}");
}

/// A translation with longer headers and statuses (Tamil): the natural widths do not fit.
/// The columns that can wrap (a status, a date) give room down to their least widths, so
/// that the title keeps its natural width before it cuts a title.
#[test]
fn in_a_narrow_table_the_columns_that_wrap_give_room_to_the_title() {
    let columns = [
        Column::natural(302.),
        Column::fixed(117.),
        Column::shrinking(140., 128.),
        Column::natural(134.),
        Column::natural(89.),
        Column::shrinking(124., 102.),
        Column::shrinking(105., 82.),
    ];
    // The title needs 23 px of the 57 px that the others can give: each gives in
    // proportion to what it can give.
    let got = widths(988., &columns);
    close(&got, &[302., 117., 135.2, 134., 89., 115.1, 95.7]);
    assert!((got.iter().sum::<f32>() - 988.).abs() < 0.01, "{got:?}");
    // Narrower: the others are at their least widths, and the title takes the rest.
    close(
        &widths(900., &columns),
        &[248., 117., 128., 134., 89., 102., 82.],
    );
}

#[test]
fn a_table_of_set_columns_keeps_them() {
    close(
        &widths(500., &[Column::fixed(96.), Column::fixed(40.)]),
        &[96., 40.],
    );
    assert!(widths(500., &[]).is_empty());
}
