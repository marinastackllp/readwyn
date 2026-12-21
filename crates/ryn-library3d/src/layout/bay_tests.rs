use super::*;

#[test]
fn a_bay_has_seven_shelves_with_clear_space_and_maps_local_points() {
    let bay = Bay::new(
        Vec3::new(1.0, 0.0, 2.0),
        Vec3::new(0.0, 0.0, -1.0),
        Vec3::new(1.0, 0.0, 0.0),
        BayRole::Nook,
    );
    assert_eq!(bay.shelves.len(), 7);
    assert!((bay.shelves[4].y - 1.28).abs() < 1e-12);
    assert!((bay.shelves[0].clear - 0.28).abs() < 1e-12);
    assert!((bay.shelves[6].clear - 0.30).abs() < 1e-12);
    assert_eq!(bay.up(), Vec3::new(0.0, 1.0, 0.0));
    let p = bay.point(0.9, 1.0, -0.32);
    assert!(p.distance(Vec3::new(0.68, 1.0, 1.1)) < 1e-12, "{p:?}");
    assert!((bay.facing() - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
    let rect = bay.rect();
    for (a, b) in rect.iter().zip([0.68, 1.1, 1.0, 2.0]) {
        assert!((a - b).abs() < 1e-12, "{rect:?}");
    }
}
