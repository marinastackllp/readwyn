//! The checks of a play session, for the test world of `tests/movement.rs` and for the
//! worlds of the tiers (`tests/layout.rs`).

#![allow(dead_code)]

use ryn_library3d::movement::player::{EYE_CLEARANCE, GRAVITY, RUN_SPEED, TURN_SPEED};
use ryn_library3d::movement::{Frame, Input, Vec3, World};

/// True if the player could move: a place 3 cm away in a direction within 40° of
/// `wish` is free.
pub fn way_open(world: &World, feet: Vec3, wish: f64) -> bool {
    (-4..=4).any(|k| {
        let a = wish + f64::from(k) * 10f64.to_radians();
        world.is_free(feet.x - a.sin() * 0.03, feet.z - a.cos() * 0.03, feet.y)
    })
}

/// The direction of the keys on the floor, as a yaw: `None` without a movement key.
pub fn wish_yaw(input: &Input, yaw: f64) -> Option<f64> {
    let side = f64::from(u8::from(input.right)) - f64::from(u8::from(input.left));
    let ahead = f64::from(u8::from(input.forward)) - f64::from(u8::from(input.back));
    if side == 0.0 && ahead == 0.0 {
        return None;
    }
    // Forward is the yaw itself; right is the yaw minus 90°.
    Some(yaw + (-side).atan2(ahead))
}

/// The checks of a play session: the player and the eye are never inside a solid; the
/// player never stops while a key is held and the way is open; the camera has no sudden
/// jump in position or direction; on the ground, the camera height changes smoothly.
pub fn check_frames(world: &World, frames: &[Frame], hz: f64, label: &str) -> f64 {
    let dt = 1.0 / hz;
    let mut worst_accel: f64 = 0.0;
    let mut held_since: Option<usize> = None;
    let mut last_vy = 0.0;
    for i in 1..frames.len() {
        let (a, b) = (&frames[i - 1], &frames[i]);
        let at = format!("{label} at {hz} Hz, {:.3} s", b.time);
        let fdt = b.time - a.time;
        assert!(
            !world.is_inside(b.feet),
            "{at}: inside a solid at {:?}",
            b.feet
        );
        assert!(b.feet.y > -1e-9, "{at}: through the floor");
        // The camera never sees through a solid: its near plane is 5 cm.
        assert!(
            !world.is_near(b.pose.eye, EYE_CLEARANCE - 0.01),
            "{at}: the eye at {:?} is in a solid",
            b.pose.eye
        );
        let flat = (b.pose.eye - a.pose.eye).flat_length();
        assert!(
            flat <= RUN_SPEED * 1.02 * fdt + 1e-6,
            "{at}: the camera jumps {flat:.4} m"
        );
        let vy = (b.pose.eye.y - a.pose.eye.y) / fdt;
        // On the ground: a stair at a run is 1.5 m/s. In the air: the speed of a fall from
        // the highest place of the test world (3 m).
        let limit = if a.on_ground && b.on_ground {
            2.5
        } else {
            (2.0 * GRAVITY * 3.0).sqrt() + GRAVITY * fdt
        };
        assert!(
            vy.abs() <= limit,
            "{at}: the camera height changes at {vy:.2} m/s"
        );
        if i > 2 && frames[i - 3..=i].iter().all(|f| f.on_ground) {
            let accel = (vy - last_vy).abs() / fdt;
            worst_accel = worst_accel.max(accel);
            assert!(
                accel <= MAX_CAMERA_ACCEL,
                "{at}: the camera height jolts ({accel:.1} m/s²)"
            );
        }
        last_vy = vy;
        let turn = b.turn_since(a);
        assert!(
            turn <= TURN_SPEED * fdt * 1.001 + b.look + 1e-9,
            "{at}: the view jumps {turn:.4} rad"
        );
        // Stuck: a movement key held for 0.25 s, almost no movement, and an open way.
        let wish = wish_yaw(&b.input, b.pose.yaw);
        match (wish, held_since) {
            (None, _) => held_since = None,
            (Some(_), None) => held_since = Some(i),
            (Some(w), Some(since)) => {
                let back = ((0.25 / dt).round() as usize).max(1);
                if i >= since + back && b.on_ground {
                    let moved = (b.feet - frames[i - back].feet).flat_length();
                    if moved < 0.01 {
                        assert!(
                            !way_open(world, b.feet, w),
                            "{at}: stuck at {:?} with the way open",
                            b.feet
                        );
                    }
                }
            }
        }
    }
    worst_accel
}

/// The largest vertical acceleration of the camera on the ground, over steps and ramps.
/// A stair of 0.15 m steps gives about 9 m/s²; a step of 0.3 m onto the side of a stair
/// at a run, followed by the next step, about 23 m/s². Without the smoothing, one step
/// of 0.15 m in one frame at 60 Hz is a change of speed of 9 m/s in one frame
/// (540 m/s²).
pub const MAX_CAMERA_ACCEL: f64 = 30.0;
