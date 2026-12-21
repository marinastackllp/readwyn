use super::*;

#[test]
fn a_ray_meets_a_box_and_a_plate_from_the_front() {
    let t = ray_box(
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, -1.0),
        Vec3::new(-1.0, -1.0, -5.0),
        Vec3::new(1.0, 1.0, -4.0),
    );
    assert_eq!(t, Some(4.0));
    assert_eq!(
        ray_box(
            Vec3::ZERO,
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(-1.0, -1.0, -5.0),
            Vec3::new(1.0, 1.0, -4.0)
        ),
        None
    );
    // A plate on a wall at z = -3 that faces +z (facing 0).
    let hit = ray_plate(
        Vec3::new(0.2, 0.1, 0.0),
        Vec3::new(0.0, 0.0, -1.0),
        Vec3::new(0.0, 0.0, -3.0),
        0.0,
        1.0,
        0.5,
    );
    let (t, u, up) = hit.unwrap();
    assert!((t - 3.0).abs() < 1e-12 && (u - 0.2).abs() < 1e-12 && (up - 0.1).abs() < 1e-12);
    assert!(
        ray_plate(
            Vec3::new(0.0, 0.0, -6.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, 0.0, -3.0),
            0.0,
            1.0,
            0.5
        )
        .is_none()
    );
}

#[test]
fn markers_follow_the_status() {
    let mut b = crate::order::tests::book(1, "T", "A B", Genre::Fantasy);
    assert_eq!(marker_of(&b), Marker::None);
    b.status = Some(ReadingStatus::CurrentlyReading);
    b.percent_read = Some(50.0);
    assert_eq!(
        marker_of(&b),
        Marker::Ribbon {
            length: 0.012 + 0.085
        }
    );
    b.status = Some(ReadingStatus::NextUp);
    assert_eq!(marker_of(&b), Marker::Slip { accent: true });
    b.status = Some(ReadingStatus::ToRead);
    assert_eq!(marker_of(&b), Marker::Slip { accent: false });
    b.status = Some(ReadingStatus::Read);
    assert_eq!(marker_of(&b), Marker::None);
}
