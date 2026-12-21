use super::*;
use crate::movement::EYE;

const DT: f64 = 1.0 / 120.0;

fn start(yaw: f64) -> Pose {
    Pose {
        eye: Vec3::new(0.0, EYE, 0.0),
        yaw,
        pitch: 0.1,
    }
}

/// A way of `length` metres ahead along -z, with a bend to the left after its middle.
fn way(length: f64) -> Vec<Vec3> {
    let mut out = Vec::new();
    let n = length.ceil() as usize;
    for i in 1..=n {
        let s = length * i as f64 / n as f64;
        let bend = (s - length / 2.0).max(0.0) * 0.3;
        out.push(Vec3::new(-bend, EYE, -s));
    }
    out
}

fn speeds(w: &Walk) -> Vec<(f64, f64)> {
    let n = (w.duration() / DT).ceil() as usize;
    (1..=n)
        .map(|i| {
            let t = (i as f64 * DT).min(w.duration());
            let a = w.pose_at(t - DT).eye;
            let b = w.pose_at(t).eye;
            (t, (b - a).flat_length() / DT)
        })
        .collect()
}

#[test]
fn a_short_walk_goes_at_a_human_pace_and_the_longest_one_briskly() {
    for (length, low, high) in [
        (1.5, 0.9, 1.35),
        (2.5, 1.2, 1.35),
        (6.0, 1.4, 1.75),
        (12.0, 2.3, 2.41),
    ] {
        let w = Walk::new(start(0.0), &way(length), 0.0);
        let top = speeds(&w).iter().map(|s| s.1).fold(0.0, f64::max);
        println!("{length} m: top {top:.2} m/s, {:.2} s", w.duration());
        assert!((low..=high).contains(&top), "{length} m: {top:.2} m/s");
    }
}

#[test]
fn the_walk_starts_and_stops_smoothly() {
    let w = Walk::new(start(2.5), &way(4.0), 1.0);
    let all = speeds(&w);
    assert!(all[0].1 < 0.05, "{}", all[0].1);
    assert!(all.last().unwrap().1 < 0.05);
    for p in all.windows(2) {
        // At most 4 m/s², as a person starts and stops a walk.
        let a = (p[1].1 - p[0].1) / DT;
        assert!(a.abs() < 4.05, "{}: {a:.2} m/s²", p[1].0);
    }
    let end = w.pose_at(w.duration());
    assert!(end.eye.distance(*way(4.0).last().unwrap()) < 1e-6);
}

#[test]
fn the_body_turns_toward_the_way_first_and_the_view_looks_ahead_a_little_down() {
    // The way is behind the user.
    for yaw in [0.0, 1.2, PI - 0.1, -2.0] {
        let w = Walk::new(start(yaw), &way(5.0), 0.0);
        let n = (w.duration() / DT) as usize;
        let mut moved = false;
        for i in 1..n {
            let t = i as f64 * DT;
            let a = w.pose_at(t - DT);
            let b = w.pose_at(t);
            let d = b.eye - a.eye;
            let v = d.flat_length() / DT;
            if v > 0.5 {
                moved = true;
                // No sideways drift: the view looks where the feet go.
                let off = angle_delta(b.yaw, yaw_of(d)).abs();
                assert!(
                    off < 25f64.to_radians(),
                    "{yaw}: {t:.2} s: {:.0}° off the way",
                    off.to_degrees()
                );
            }
            if moved && t > w.begin() + 0.5 {
                assert!((b.pitch - WALK_PITCH).abs() < 1e-6, "{}", b.pitch);
            }
            // The view turns without a jump: at most 360° a second.
            assert!(angle_delta(a.yaw, b.yaw).abs() < 2.0 * PI * DT, "{t}");
        }
        assert!(moved);
        // The feet start once most of the turn is over.
        let early = w.pose_at(w.begin());
        let way_yaw = w.way_yaw(0.0);
        assert!(
            angle_delta(early.yaw, way_yaw).abs() < 0.4 * angle_delta(yaw, way_yaw).abs() + 1e-6
        );
    }
}

#[test]
fn near_the_end_the_view_turns_toward_the_end_direction() {
    let w = Walk::new(start(0.0), &way(4.0), 0.5);
    let end = w.end();
    assert!(angle_delta(end.yaw, 0.5).abs() < 1e-6, "{}", end.yaw);
    // A half turn: the view turns as far as a person looks aside while they walk.
    let w = Walk::new(start(0.0), &way(4.0), PI * 0.9);
    let off = angle_delta(w.end().yaw, w.way_yaw(w.length())).abs();
    assert!((off - END_TURN_MAX).abs() < 1e-6, "{off}");
    // The view comes down to the chair and the table ahead, as far as a person looks
    // down while they walk.
    let w = Walk::new(start(0.0), &way(4.0), 0.0).ending_pitch(-0.4);
    assert!((w.end().pitch + 0.4).abs() < 1e-9);
    let mid = w.pose_at(w.duration() / 2.0);
    assert!((mid.pitch - WALK_PITCH).abs() < 1e-9);
    let w = Walk::new(start(0.0), &way(4.0), 0.0).ending_pitch(-1.2);
    assert!((w.end().pitch + END_PITCH_MAX).abs() < 1e-9);
}

#[test]
fn from_a_crouch_the_eye_rises_to_the_walk() {
    let mut s = start(0.0);
    s.eye.y = 1.0;
    let w = Walk::new(s, &way(3.0), 0.0);
    assert_eq!(w.pose_at(0.0).eye, s.eye);
    let mut prev = s.eye.y;
    for i in 1..=(RISE_TIME / DT) as usize + 2 {
        let y = w.pose_at(i as f64 * DT).eye.y;
        assert!(y >= prev - 1e-12 && y - prev < 0.03, "{y} {prev}");
        prev = y;
    }
    assert!((w.pose_at(RISE_TIME).eye.y - EYE).abs() < 1e-9);
}

#[test]
fn the_sit_goes_forward_then_down_and_the_stand_up_reverses_it() {
    let standing = Pose {
        eye: Vec3::new(0.0, EYE, 0.0),
        yaw: 0.0,
        pitch: WALK_PITCH,
    };
    let seated = Pose::looking_at(Vec3::new(0.0, 1.2, -0.6), Vec3::new(0.0, 0.76, -1.0));
    let sit = Sit::down(standing, seated);
    assert!((0.6..=0.9).contains(&sit.duration()), "{}", sit.duration());
    assert_eq!(sit.pose_at(0.0), standing);
    assert_eq!(sit.pose_at(sit.duration()), seated);
    let n = (sit.duration() / DT).ceil() as usize;
    let mut prev = standing;
    for i in 1..=n {
        let p = sit.pose_at(i as f64 * DT);
        assert!(p.eye.y <= prev.eye.y + 1e-12, "the eye goes down only");
        assert!(p.eye.z <= prev.eye.z + 1e-12, "the eye goes forward only");
        assert!(p.pitch <= prev.pitch + 1e-12, "the view comes down");
        assert!(p.eye.distance(prev.eye) < 0.03);
        prev = p;
    }
    // Forward first: at a quarter of the sit the eye is still near the standing height.
    let q = sit.pose_at(sit.duration() * 0.25);
    assert!(EYE - q.eye.y < 0.1 && q.eye.z < -0.1, "{q:?}");
    let up = Sit::up(seated, standing);
    assert_eq!(up.pose_at(up.duration()), standing);
    // Up first.
    let q = up.pose_at(up.duration() * 0.25);
    assert!(q.eye.y > 1.3 && q.eye.z < -0.5, "{q:?}");
    // A half turn and a long step take longer.
    let far = Pose::looking_at(Vec3::new(0.0, 1.1, 0.9), Vec3::new(0.0, 0.8, 1.3));
    let sit = Sit::down(standing, far);
    assert!(
        sit.duration() > 1.0 && sit.duration() < 1.45,
        "{}",
        sit.duration()
    );
}
