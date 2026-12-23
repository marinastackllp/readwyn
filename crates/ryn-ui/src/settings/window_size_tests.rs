use super::kept_in_area;

const AREA: (f64, f64) = (0., 1032.);

#[test]
fn a_window_that_fits_under_its_top_edge_keeps_its_top_edge() {
    assert_eq!(kept_in_area(200., 600., AREA.0, AREA.1), (200., 600.));
}

#[test]
fn a_window_that_grows_past_the_work_area_moves_up_into_it() {
    assert_eq!(kept_in_area(300., 864., AREA.0, AREA.1), (168., 864.));
}

#[test]
fn a_window_taller_than_the_work_area_takes_the_work_area() {
    assert_eq!(kept_in_area(300., 1200., AREA.0, AREA.1), (0., 1032.));
}

#[test]
fn a_window_above_the_work_area_moves_down_into_it() {
    assert_eq!(kept_in_area(-40., 600., 25., 1080.), (25., 600.));
}
