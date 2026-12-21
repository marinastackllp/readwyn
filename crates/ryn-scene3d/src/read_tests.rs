use super::*;

#[test]
fn the_farthest_read_takes_at_most_read_max() {
    let start = Pose::looking_at(Vec3::new(0.0, EYE, 0.0), Vec3::new(0.0, EYE, -1.0));
    let reach = ryn_library3d::layout::READ_REACH;
    let walk = Walk::new(start, &[Vec3::new(0.0, EYE, reach)], 0.0);
    let seated = Pose::looking_at(
        Vec3::new(0.0, 1.1, reach - 1.0),
        Vec3::new(0.0, 0.8, reach - 1.4),
    );
    let sit = Sit::down(walk.end(), seated);
    let times = Times::new(0.0, walk.duration(), sit.duration());
    println!("the farthest read: {:.2} s", times.end);
    assert!(times.end <= READ_MAX, "{}", times.end);
}
