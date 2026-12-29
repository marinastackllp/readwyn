use super::kept_in_area;

#[test]
fn a_window_that_grows_stays_in_the_work_area_and_moves_only_if_it_must() {
    for (case, (top, height), (start, end), kept) in [
        ("it fits", (200., 600.), (0., 1032.), (200., 600.)),
        (
            "it grows past the end",
            (300., 864.),
            (0., 1032.),
            (168., 864.),
        ),
        ("it is taller", (300., 1200.), (0., 1032.), (0., 1032.)),
        (
            "it is above the start",
            (-40., 600.),
            (25., 1080.),
            (25., 600.),
        ),
    ] {
        assert_eq!(kept_in_area(top, height, start, end), kept, "{case}");
    }
}
