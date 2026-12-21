use super::*;

#[test]
fn a_wall_splits_around_its_openings() {
    let wall = Wall {
        min: Vec3::new(0.0, 0.0, 0.0),
        max: Vec3::new(10.0, 3.0, 0.2),
        inward: Vec3::new(0.0, 0.0, 1.0),
        openings: vec![
            Opening {
                kind: OpeningKind::Window,
                from: 6.0,
                to: 8.0,
                bottom: 1.0,
                top: 2.5,
            },
            Opening {
                kind: OpeningKind::Doorway,
                from: 2.0,
                to: 3.0,
                bottom: 0.0,
                top: 2.1,
            },
        ],
    };
    let pieces = wall.pieces();
    // Before the door, over the door, between, under and over the window, after it.
    assert_eq!(pieces.len(), 6, "{pieces:?}");
    let area: f64 = pieces.iter().map(|(a, b)| (b.x - a.x) * (b.y - a.y)).sum();
    assert!((area - (30.0 - 2.1 - 3.0)).abs() < 1e-9, "{area}");
    assert!((facing_vector(std::f64::consts::FRAC_PI_2).x - 1.0).abs() < 1e-12);
    assert!((facing_right(std::f64::consts::FRAC_PI_2).z + 1.0).abs() < 1e-12);
}
