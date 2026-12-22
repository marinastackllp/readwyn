use gpui::{Pixels, px};

use super::mark_spans;

/// Glyphs of 10 px with these indices, from the left to the right.
fn glyphs(indices: &[usize]) -> Vec<(usize, Pixels)> {
    let xs = (0..).map(|at| px(10. * at as f32));
    indices.iter().copied().zip(xs).collect()
}

#[test]
fn a_mark_covers_its_letters() {
    let line = glyphs(&[0, 1, 2, 3, 4]);
    assert_eq!(mark_spans(&line, px(50.), &(1..3)), [(px(10.), px(30.))]);
    assert_eq!(mark_spans(&line, px(50.), &(3..5)), [(px(30.), px(50.))]);
}

/// The first letters of a Hebrew title are at the right. The lookup of a position by its
/// index gives 0 for each letter there, so a mark had no width.
#[test]
fn a_mark_covers_its_letters_in_a_right_to_left_text() {
    let line = glyphs(&[8, 6, 4, 2, 0]);
    assert_eq!(mark_spans(&line, px(50.), &(0..4)), [(px(30.), px(50.))]);
    assert_eq!(mark_spans(&line, px(50.), &(6..10)), [(px(0.), px(20.))]);
}

#[test]
fn a_mark_over_two_directions_has_two_parts() {
    // Three letters from left to right, then three from right to left.
    let line = glyphs(&[0, 1, 2, 7, 5, 3]);
    assert_eq!(
        mark_spans(&line, px(60.), &(2..5)),
        [(px(20.), px(30.)), (px(50.), px(60.))]
    );
}

#[test]
fn a_mark_behind_the_end_of_a_cut_text_has_no_box() {
    assert!(mark_spans(&glyphs(&[0, 1, 2]), px(30.), &(3..6)).is_empty());
}
