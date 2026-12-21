use super::*;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn reverse_z_maps_near_to_one_and_far_to_zero() {
    let p = Mat4::perspective_reverse_z(1.0, 1.0, 0.1, 100.0);
    let n = p.transform(Vec3::new(0.0, 0.0, -0.1));
    let f = p.transform(Vec3::new(0.0, 0.0, -100.0));
    assert!(close(n[2] / n[3], 1.0));
    assert!(close(f[2] / f[3], 0.0));
}

#[test]
fn the_camera_looks_along_minus_z_at_yaw_zero_and_left_at_positive_yaw() {
    let mut c = Camera::default();
    assert!(close(c.forward().z, -1.0));
    c.yaw = std::f32::consts::FRAC_PI_2;
    assert!(close(c.forward().x, -1.0));
}

#[test]
fn a_point_ahead_projects_to_the_middle_of_the_image() {
    let c = Camera {
        position: [0.0, 0.0, 0.0],
        ..Camera::default()
    };
    let p = c.project([0.0, 0.0, -5.0], 200, 100).unwrap();
    assert!(close(p[0], 100.0) && close(p[1], 50.0));
    // Up in the world is up in the image (a smaller row).
    assert!(c.project([0.0, 1.0, -5.0], 200, 100).unwrap()[1] < 50.0);
    assert!(c.project([1.0, 0.0, -5.0], 200, 100).unwrap()[0] > 100.0);
    assert!(c.project([0.0, 0.0, 5.0], 200, 100).is_none());
}

#[test]
fn a_levelled_camera_shows_the_point_of_its_pitch_in_the_middle_with_straight_verticals() {
    let c = Camera {
        position: [0.0, 0.0, 0.0],
        pitch: 0.2,
        ..Camera::default()
    };
    let level = c.levelled(0.35);
    assert_eq!(level.pitch, 0.0);
    let p = [0.0, 5.0 * 0.2f32.tan(), -5.0];
    let q = level.project(p, 200, 100).unwrap();
    assert!(close(q[1], 50.0), "{q:?}");
    let a = level.project([2.0, -1.0, -5.0], 200, 100).unwrap();
    let b = level.project([2.0, 3.0, -5.0], 200, 100).unwrap();
    assert!(close(a[0], b[0]), "{a:?} {b:?}");
    let a = c.project([2.0, -1.0, -5.0], 200, 100).unwrap();
    let b = c.project([2.0, 3.0, -5.0], 200, 100).unwrap();
    assert!((a[0] - b[0]).abs() > 1.0);
}

#[test]
fn the_frustum_keeps_boxes_in_view_and_drops_boxes_behind() {
    let c = Camera {
        position: [0.0, 0.0, 0.0],
        ..Camera::default()
    };
    let f = Frustum::from_view_projection(&c.view_projection(1.5));
    let ahead = Aabb {
        min: Vec3::new(-0.5, -0.5, -6.0),
        max: Vec3::new(0.5, 0.5, -5.0),
    };
    let behind = Aabb {
        min: Vec3::new(-0.5, -0.5, 5.0),
        max: Vec3::new(0.5, 0.5, 6.0),
    };
    let far_left = Aabb {
        min: Vec3::new(-60.0, -0.5, -6.0),
        max: Vec3::new(-50.0, 0.5, -5.0),
    };
    let beyond_far = Aabb {
        min: Vec3::new(-0.5, -0.5, -400.0),
        max: Vec3::new(0.5, 0.5, -300.0),
    };
    assert!(f.intersects(&ahead));
    assert!(!f.intersects(&behind));
    assert!(!f.intersects(&far_left));
    assert!(!f.intersects(&beyond_far));
}

#[test]
fn a_rotated_box_has_the_expected_bounds() {
    let q = quat_from_yaw(std::f32::consts::FRAC_PI_2);
    let b = Aabb::of_rotated_box(Vec3::ZERO, q, Vec3::new(2.0, 1.0, 4.0));
    assert!(close(b.max.x, 2.0) && close(b.max.z, 1.0) && close(b.max.y, 0.5));
}
