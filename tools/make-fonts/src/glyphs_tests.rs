use super::*;

#[test]
fn tracking_moves_every_advance_but_the_empty_ones_and_the_hair_space() {
    let mut advances = vec![(0, 0), (600, 10), (20, 0), (580, -5)];
    track_advances(&mut advances, -15, Some(2));
    assert_eq!(advances, vec![(0, 0), (585, 10), (20, 0), (565, -5)]);
}

#[test]
fn a_slant_moves_x_by_a_share_of_y() {
    let contours = vec![vec![(0.0, 0.0, true), (100.0, 400.0, false)]];
    assert_eq!(
        slant(&contours, 0.25),
        vec![vec![(0.0, 0.0, true), (200.0, 400.0, false)]]
    );
}
