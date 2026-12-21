use super::*;

#[test]
fn numbers_have_at_most_three_decimals_and_no_trailing_zeros() {
    assert_eq!(num(1024.0), "1024");
    assert_eq!(num(12.875), "12.875");
    assert_eq!(num(1.773584), "1.774");
    assert_eq!(num(0.55), "0.55");
    assert_eq!(num(-0.0001), "0");
    assert_eq!(num(-54.0), "-54");
}

#[test]
fn the_gradient_line_crosses_the_square_at_165_degrees() {
    let theme = &crate::theme::THEMES[0].1;
    let g = gradient("lit", theme, 0.0, 0.0, 64.0);
    assert!(
        g.contains("x1=\"21.856\" y1=\"-5.856\" x2=\"42.144\" y2=\"69.856\""),
        "{g}"
    );
}

#[test]
fn the_squircle_starts_at_the_right_edge_and_closes() {
    let path = squircle(512.0, 512.0, 412.0, 5.0, 720);
    assert!(path.starts_with("M924 512L"), "{}", &path[..20]);
    assert!(path.ends_with('Z'));
    assert_eq!(path.matches('L').count(), 719);
}
