use super::*;

fn start() -> Pose {
    Pose {
        eye: Vec3::new(0.0, 1.65, 0.0),
        yaw: 0.0,
        pitch: 0.0,
    }
}

fn path() -> Vec<Vec3> {
    vec![
        Vec3::new(0.0, 1.65, -6.0),
        Vec3::new(4.0, 1.65, -8.0),
        Vec3::new(20.0, 1.65, -8.0),
    ]
}

#[test]
fn a_glide_passes_its_way_points_and_ends_looking_at_the_target() {
    let target = Vec3::new(20.0, 1.2, -9.0);
    let g = Glide::new(start(), &path(), target, GlideOptions::default());
    let end = g.pose_at(g.duration());
    assert!(end.eye.distance(Vec3::new(20.0, 1.65, -8.0)) < 1e-9);
    let d = end.direction();
    let want = target - end.eye;
    let want = want * (1.0 / want.length());
    assert!(d.distance(want) < 1e-9, "{d:?} {want:?}");
    for w in path() {
        let nearest = (0..=2000)
            .map(|i| g.pose_at(g.duration() * i as f64 / 2000.0).eye.distance(w))
            .fold(f64::MAX, f64::min);
        assert!(nearest < 0.05, "{nearest}");
    }
    for i in 0..=100 {
        assert!((g.pose_at(g.duration() * i as f64 / 100.0).eye.y - 1.65).abs() < 1e-9);
    }
}

#[test]
fn the_speed_rises_and_falls_smoothly_and_has_a_cap() {
    let far = vec![Vec3::new(0.0, 1.65, -200.0)];
    let g = Glide::new(
        start(),
        &far,
        Vec3::new(0.0, 1.65, -210.0),
        GlideOptions::default(),
    );
    assert_eq!(g.cruise_speed(), 8.0);
    let dt = 1.0 / 120.0;
    let mut last_speed = 0.0;
    let mut top: f64 = 0.0;
    let n = (g.duration() / dt).ceil() as usize;
    for i in 1..=n {
        let t = (i as f64 * dt).min(g.duration());
        let speed = (g.distance_at(t) - g.distance_at(t - dt)) / dt;
        top = top.max(speed);
        // No sudden change of speed: at most 8π/2 m/s² with a ramp of 1 s.
        assert!(
            (speed - last_speed).abs() < 13.0 * dt,
            "{t}: {last_speed} → {speed}"
        );
        last_speed = speed;
    }
    assert!(top <= 8.0 + 1e-6);
    assert!((g.distance_at(g.duration()) - g.length()).abs() < 1e-9);
    let near = Glide::new(
        start(),
        &[Vec3::new(0.0, 1.65, -1.0)],
        Vec3::new(0.0, 1.0, -2.0),
        GlideOptions::default(),
    );
    assert!(near.duration() < 1.0, "{}", near.duration());
}

#[test]
fn a_glide_that_stops_hands_over_its_current_pose() {
    let mut g = Glide::new(
        start(),
        &path(),
        Vec3::new(20.0, 1.2, -9.0),
        GlideOptions::default(),
    );
    let mid = g.advance(1.5);
    assert_eq!(g.pose(), mid);
    assert!(!g.is_done());
    g.advance(100.0);
    assert!(g.is_done());
}

#[test]
fn reduce_motion_fades_from_the_start_to_the_end() {
    let target = Vec3::new(20.0, 1.2, -9.0);
    let t = Transition::new(start(), &path(), target, true);
    let Transition::Fade(fade) = t else {
        panic!("not a fade")
    };
    assert_eq!(
        fade.at(0.0),
        FadeFrame {
            pose: start(),
            cover: 0.0
        }
    );
    assert_eq!(fade.at(fade.out - 1e-9).pose, start());
    assert!(fade.at(fade.out - 1e-9).cover > 0.99);
    assert!(fade.at(fade.out + 1e-9).cover > 0.99);
    let end = fade.at(fade.duration());
    assert_eq!(end.cover, 0.0);
    let glide = Glide::new(start(), &path(), target, GlideOptions::default());
    assert_eq!(end.pose, glide.pose_at(glide.duration()));
    assert!(fade.duration() < 0.5);
}

#[test]
fn an_ease_moves_and_turns_straight_to_its_end_in_a_short_time() {
    let from = start();
    let to = Pose::looking_at(Vec3::new(0.3, 1.65, -0.1), Vec3::new(0.3, 1.2, -1.2));
    let g = Glide::ease(from, to);
    assert!(
        g.duration() >= 0.25 && g.duration() <= 0.6,
        "{}",
        g.duration()
    );
    assert_eq!(g.pose_at(0.0).eye, from.eye);
    let end = g.pose_at(g.duration());
    assert!(end.eye.distance(to.eye) < 1e-9);
    assert!((end.yaw - to.yaw).abs() < 1e-9 && (end.pitch - to.pitch).abs() < 1e-9);
    // No turn to the direction of the path: the yaw goes from the start to the end
    // without a swing past either.
    let (lo, hi) = (from.yaw.min(to.yaw), from.yaw.max(to.yaw));
    for i in 0..=50 {
        let p = g.pose_at(g.duration() * f64::from(i) / 50.0);
        assert!(p.yaw >= lo - 1e-9 && p.yaw <= hi + 1e-9, "{i}: {}", p.yaw);
        assert!(p.eye.distance(from.eye.lerp(to.eye, 0.5)) <= from.eye.distance(to.eye));
    }
    // A turn in place.
    let turn = Glide::ease(from, Pose { yaw: 0.5, ..from });
    assert!(turn.duration() > 0.0);
    assert!((turn.pose_at(turn.duration()).yaw - 0.5).abs() < 1e-9);
}
