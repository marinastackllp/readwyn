use super::*;

fn close(got: &[f32], want: &[f32]) {
    assert_eq!(got.len(), want.len(), "{got:?} {want:?}");
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() < 0.2, "{got:?} is not {want:?}");
    }
}

/// The expected widths are those that Chrome gives the tables of the boards at 1280 px (988 px of
/// table).
#[test]
fn the_room_goes_to_the_columns_in_proportion_to_their_natural_widths() {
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
    close(&widths(600., &columns), &[264., 96., 100., 140.]);
    close(&widths(300., &columns), &[0., 96., 100., 140.]);
    let wide = widths(1000., &columns);
    assert!((wide.iter().sum::<f32>() - 1000.).abs() < 0.01, "{wide:?}");
}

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
    let got = widths(988., &columns);
    close(&got, &[302., 117., 135.2, 134., 89., 115.1, 95.7]);
    assert!((got.iter().sum::<f32>() - 988.).abs() < 0.01, "{got:?}");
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
