use super::*;

fn floor() -> Solid {
    Solid::cuboid(Vec3::new(-10.0, -0.2, -10.0), Vec3::new(10.0, 0.0, 10.0))
}

#[test]
fn the_ground_is_the_highest_top_under_the_circle_within_the_limit() {
    let step = Solid::cuboid(Vec3::new(1.0, 0.0, -1.0), Vec3::new(2.0, 0.15, 1.0));
    let world = World::new(vec![floor(), step]);
    assert_eq!(world.ground(0.0, 0.0, 0.0), Some(0.0));
    // The circle overlaps the step from 0.72 m.
    assert_eq!(world.ground(0.8, 0.0, 0.36), Some(0.15));
    assert_eq!(world.ground(0.8, 0.0, 0.1), Some(0.0));
    assert_eq!(world.ground(0.7, 0.0, 0.36), Some(0.0));
    assert_eq!(world.ground(30.0, 0.0, 5.0), None);
}

#[test]
fn a_ramp_rises_under_the_circle() {
    let ramp = Solid::ramp(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(2.0, 0.5, 1.0),
        Rise::PosX,
        0.0,
    );
    let at = |x: f64| ramp.top_under(x, 0.5);
    assert_eq!(at(-0.28), 0.0);
    assert!((at(0.72) - 0.25).abs() < 1e-12);
    assert_eq!(at(1.9), 0.5);
}

#[test]
fn a_solid_higher_than_a_step_blocks_and_pushes_out() {
    let wall = Solid::cuboid(Vec3::new(1.0, 0.0, -5.0), Vec3::new(1.2, 3.0, 5.0));
    let world = World::new(vec![floor(), wall]);
    assert!(!world.is_free(0.8, 0.0, 0.0));
    assert!(world.is_free(0.7, 0.0, 0.0));
    let (x, z, normals) = world.resolve(0.9, 0.3, 0.0).unwrap();
    assert!((x - 0.72).abs() < 1e-3 && z == 0.3, "{x}");
    assert_eq!(normals, [(-1.0, 0.0)]);
    assert!(world.is_inside(Vec3::new(0.9, 0.0, 0.0)));
    assert!(!world.is_inside(Vec3::new(x, 0.0, z)));
    // A player who stands on the floor is not inside it.
    assert!(!world.is_inside(Vec3::new(0.0, 0.0, 0.0)));
    // A shelf above the head does not block.
    let shelf = Solid::cuboid(Vec3::new(-1.0, 2.0, -1.0), Vec3::new(1.0, 2.1, 1.0));
    assert!(World::new(vec![floor(), shelf]).is_free(0.0, 0.0, 0.0));
}

#[test]
fn a_point_near_a_solid_is_found_within_the_margin() {
    let shelf = Solid::cuboid(Vec3::new(-1.0, 1.86, -1.0), Vec3::new(1.0, 2.2, 1.0));
    let world = World::new(vec![floor(), shelf]);
    assert!(!world.is_near(Vec3::new(0.0, 1.65, 0.0), 0.05));
    assert!(world.is_near(Vec3::new(0.0, 1.82, 0.0), 0.05));
    assert!(world.is_near(Vec3::new(1.04, 1.9, 0.0), 0.05));
    assert!(!world.is_near(Vec3::new(1.06, 1.9, 0.0), 0.05));
    assert!(world.is_near(Vec3::new(0.0, 0.0, 0.0), 0.05));
    // Over a ramp, the slope at the point counts.
    let ramp = Solid::ramp(
        Vec3::new(2.0, 0.0, -1.0),
        Vec3::new(6.0, 2.0, 1.0),
        Rise::PosX,
        0.0,
    );
    let world = World::new(vec![floor(), ramp]);
    assert!(!world.is_near(Vec3::new(2.5, 1.65, 0.0), 0.05));
    assert!(world.is_near(Vec3::new(5.9, 1.65, 0.0), 0.05));
}

#[test]
fn a_segment_finds_where_it_enters_the_first_solid() {
    let wall = Solid::cuboid(Vec3::new(-2.0, 0.0, -1.2), Vec3::new(2.0, 3.0, -1.0));
    let world = World::new(vec![floor(), wall]);
    let eye = Vec3::new(0.0, 1.65, 0.0);
    // Into the wall: it enters at 1.0 m of 2.0 m.
    let t = world.segment_hit(eye, Vec3::new(0.0, 1.65, -2.0)).unwrap();
    assert!((t - 0.5).abs() < 1e-9, "{t}");
    assert_eq!(world.segment_hit(eye, Vec3::new(0.0, 1.65, -0.9)), None);
    assert_eq!(world.segment_hit(eye, Vec3::new(1.5, 1.65, -0.5)), None);
    let t = world.segment_hit(eye, Vec3::new(0.0, -0.35, 0.0)).unwrap();
    assert!((t - 1.65 / 2.0).abs() < 1e-9, "{t}");
}

#[test]
fn a_gap_narrower_than_the_player_does_not_let_it_through() {
    let a = Solid::cuboid(Vec3::new(-5.0, 0.0, -0.1), Vec3::new(-0.25, 3.0, 0.1));
    let b = Solid::cuboid(Vec3::new(0.25, 0.0, -0.1), Vec3::new(5.0, 3.0, 0.1));
    let world = World::new(vec![floor(), a, b]);
    assert!(world.resolve(0.0, 0.0, 0.0).is_none());
}
