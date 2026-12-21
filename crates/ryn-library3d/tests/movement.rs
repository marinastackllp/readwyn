//! The movement of the 3D library at the level of the logic (`docs/library/3d.md`,
//! "Camera and movement"): the speed check, the collision sweep, and the play sessions in
//! `tests/traces/`, at 60 Hz and at 120 Hz.

use std::f64::consts::PI;

use ryn_library3d::movement::player::{
    CROUCH_EYE, JUMP_HEIGHT, LOOK_SPEED, RUN_SPEED, TICK, TIPTOE_EYE, TURN_SPEED, WALK_SPEED,
};
use ryn_library3d::movement::{
    EYE, Event, Frame, Input, Key, Player, Rise, Solid, Stance, Trace, Vec3, World,
};
use ryn_library3d::rng::Rng;

mod common;

use common::sweep::check_frames;

const RATES: [f64; 2] = [60.0, 120.0];

fn cuboid(x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64) -> Solid {
    Solid::cuboid(Vec3::new(x0, y0, z0), Vec3::new(x1, y1, z1))
}

/// The world of the tests: a room of 20 × 20 m, split by a wall with a doorway of 0.9 m
/// at z = 0.
///
/// - North half (z < 0): a wall at 30° made of small boxes, a free-standing bay, a ramp
///   up to a platform 0.4 m high, a low beam, and a shelf 6 cm above the head.
/// - South half (z > 0): a stair of 8 steps (0.15 m × 0.3 m) up to a landing at 1.2 m and
///   8 steps down, a table, a bench, and a footstool that the player steps onto.
fn test_room() -> World {
    let mut w = World::default();
    w.push(cuboid(-10.0, -0.2, -10.0, 10.0, 0.0, 10.0));
    w.push(cuboid(-10.2, 0.0, -10.2, 10.2, 3.0, -10.0));
    w.push(cuboid(-10.2, 0.0, 10.0, 10.2, 3.0, 10.2));
    w.push(cuboid(-10.2, 0.0, -10.0, -10.0, 3.0, 10.0));
    w.push(cuboid(10.0, 0.0, -10.0, 10.2, 3.0, 10.0));
    w.push(cuboid(-10.0, 0.0, -0.1, -0.45, 3.0, 0.1));
    w.push(cuboid(0.45, 0.0, -0.1, 10.0, 3.0, 0.1));
    w.push(cuboid(-0.45, 2.1, -0.1, 0.45, 3.0, 0.1));
    // A wall at 30° from (2, -3) toward (8, -6.46), as boxes of 12 cm every 10 cm.
    let (dx, dz) = (30f64.to_radians().cos(), -30f64.to_radians().sin());
    for k in 0..70 {
        let (cx, cz) = (2.0 + dx * 0.1 * k as f64, -3.0 + dz * 0.1 * k as f64);
        w.push(cuboid(cx - 0.06, 0.0, cz - 0.06, cx + 0.06, 2.2, cz + 0.06));
    }
    w.push(cuboid(-3.0, 0.0, -5.0, -2.1, 2.2, -4.68));
    // A ramp that rises toward -z from 0 to 0.4 m, and the platform at its top.
    w.push(Solid::ramp(
        Vec3::new(-9.0, 0.0, -4.0),
        Vec3::new(-7.0, 0.4, -2.0),
        Rise::NegZ,
        0.0,
    ));
    w.push(cuboid(-9.0, 0.0, -6.0, -7.0, 0.4, -4.0));
    // A beam at 1.95 m: a jump under it hits it.
    w.push(cuboid(5.0, 1.95, -9.0, 8.0, 2.15, -8.0));
    // A shelf 6 cm above the head, beside the bay: a tiptoe under it rises 6 cm less.
    w.push(cuboid(-1.6, 1.86, -4.6, -0.4, 2.0, -3.6));
    // The stair: up along +x from x = 2, a landing, and down to x = 9.4.
    for k in 0..8 {
        let x = 2.0 + 0.3 * k as f64;
        w.push(cuboid(x, 0.0, 3.0, x + 0.3, 0.15 * (k + 1) as f64, 5.0));
    }
    w.push(cuboid(4.4, 0.0, 3.0, 7.0, 1.2, 5.0));
    for k in 0..8 {
        let x = 7.0 + 0.3 * k as f64;
        w.push(cuboid(
            x,
            0.0,
            3.0,
            x + 0.3,
            1.2 - 0.15 * (k + 1) as f64,
            5.0,
        ));
    }
    w.push(cuboid(-6.0, 0.0, 3.0, -4.4, 0.75, 4.0));
    w.push(cuboid(-6.0, 0.0, 4.5, -4.4, 0.45, 4.9));
    w.push(cuboid(-8.0, 0.0, 6.0, -7.6, 0.3, 6.4));
    w
}

fn world_named(name: &str) -> World {
    match name {
        "test-room" => test_room(),
        other => panic!("unknown world {other}"),
    }
}

fn hold(world: &World, player: &mut Player, input: Input, seconds: f64, hz: f64) -> Vec<Vec3> {
    let n = (seconds * hz).round() as usize;
    (0..n)
        .map(|_| {
            player.update(world, &input, 1.0 / hz);
            player.pose().eye
        })
        .collect()
}

fn speeds(eyes: &[Vec3], start: Vec3, hz: f64) -> Vec<f64> {
    let mut last = start;
    eyes.iter()
        .map(|e| {
            let v = (*e - last).flat_length() * hz;
            last = *e;
            v
        })
        .collect()
}

/// The time until the speed first reaches `frac` of `target` (rising) or falls below it.
fn time_to(speeds: &[f64], hz: f64, test: impl Fn(f64) -> bool) -> f64 {
    speeds
        .iter()
        .position(|&v| test(v))
        .map_or(f64::INFINITY, |i| (i + 1) as f64 / hz)
}

#[test]
fn speed_check() {
    let world = test_room();
    for hz in RATES {
        for (run, target) in [(false, WALK_SPEED), (true, RUN_SPEED)] {
            for diagonal in [false, true] {
                // Toward +z (yaw π): the north half is 9.9 m long.
                let mut p = Player::new(&world, Vec3::new(-5.0, 0.0, -9.5), PI);
                let start = p.pose().eye;
                let input = Input {
                    forward: true,
                    right: diagonal,
                    run,
                    ..Input::default()
                };
                let go = hold(&world, &mut p, input, 1.0, hz);
                let v = speeds(&go, start, hz);
                let full = time_to(&v, hz, |s| s >= 0.95 * target);
                let steady = v[v.len() - 1];
                let mid = *go.last().unwrap();
                let stop = hold(&world, &mut p, Input::default(), 0.5, hz);
                let w = speeds(&stop, mid, hz);
                let stopped = time_to(&w, hz, |s| s <= 0.05 * target);
                let slide = stop.last().unwrap().distance(mid);
                println!(
                    "{hz} Hz, {} {}: {steady:.3} m/s, 95 % after {full:.3} s, 5 % after {stopped:.3} s, {slide:.3} m to stop",
                    if run { "run" } else { "walk" },
                    if diagonal { "diagonal" } else { "straight" },
                );
                assert!((steady - target).abs() < 0.01 * target, "{steady}");
                assert!((0.17..=0.23).contains(&full), "{full}");
                assert!((0.12..=0.18).contains(&stopped), "{stopped}");
                // No slide: the player stops within a short distance.
                assert!(slide < 0.08 * target, "{slide}");
                // No jerk at the start: the speed rises gently in the first frame.
                assert!(v[0] < 0.15 * target, "{}", v[0]);
                assert_eq!(w.last().copied(), Some(0.0));
            }
        }
        // The turn keys of a play session turn at 120° per second, with the same smooth start.
        let mut p = Player::new(&world, Vec3::new(-5.0, 0.0, 5.0), 0.0);
        let input = Input {
            turn_left: true,
            ..Input::default()
        };
        let mut yaws = vec![p.pose().yaw];
        for _ in 0..(hz as usize) {
            p.update(&world, &input, 1.0 / hz);
            yaws.push(p.pose().yaw);
        }
        let rate = (yaws[yaws.len() - 1] - yaws[yaws.len() - 2]) * hz;
        let rates: Vec<f64> = yaws.windows(2).map(|w| (w[1] - w[0]) * hz).collect();
        let full = time_to(&rates, hz, |r| r >= 0.95 * TURN_SPEED);
        println!(
            "{hz} Hz, turn: {:.1}°/s, 95 % after {full:.3} s",
            rate.to_degrees()
        );
        assert!((rate - TURN_SPEED).abs() < 1e-3 * TURN_SPEED);
        assert!((0.17..=0.23).contains(&full), "{full}");
        let mut p = Player::new(&world, Vec3::new(-5.0, 0.0, 7.0), 0.0);
        let jump = Input {
            jump: true,
            ..Input::default()
        };
        let top = hold(&world, &mut p, jump, 1.2, hz)
            .iter()
            .map(|e| e.y)
            .fold(f64::MIN, f64::max);
        println!("{hz} Hz, jump: {:.3} m", top - EYE);
        assert!((top - EYE - JUMP_HEIGHT).abs() < 0.005, "{}", top - EYE);
        assert!(p.on_ground());
        // C crouches, and C again stands up; V rises on tiptoe, and a key that walks
        // stands. Each change of the eye height is smooth and takes about 0.6 s.
        let c = Input {
            crouch: true,
            ..Input::default()
        };
        let v = Input {
            tiptoe: true,
            ..Input::default()
        };
        let w = Input {
            forward: true,
            ..Input::default()
        };
        for (name, from, key, then, to, stance) in [
            (
                "crouch",
                EYE,
                c,
                Input::default(),
                CROUCH_EYE,
                Stance::Crouch,
            ),
            (
                "stand up",
                CROUCH_EYE,
                c,
                Input::default(),
                EYE,
                Stance::Stand,
            ),
            (
                "tiptoe",
                EYE,
                v,
                Input::default(),
                TIPTOE_EYE,
                Stance::Tiptoe,
            ),
            ("walk from a tiptoe", TIPTOE_EYE, w, w, EYE, Stance::Stand),
        ] {
            let mut p = Player::new(&world, Vec3::new(-5.0, 0.0, -9.5), PI);
            if from == CROUCH_EYE {
                hold(&world, &mut p, c, 1.0 / hz, hz);
            } else if from == TIPTOE_EYE {
                hold(&world, &mut p, v, 1.0 / hz, hz);
            }
            hold(&world, &mut p, Input::default(), 2.0, hz);
            assert!((p.pose().eye.y - from).abs() < 1e-4, "{name}");
            let mut eyes = hold(&world, &mut p, key, 1.0 / hz, hz);
            eyes.extend(hold(&world, &mut p, then, 1.5, hz));
            assert_eq!(p.stance(), stance, "{name}");
            let ys: Vec<f64> = std::iter::once(from)
                .chain(eyes.iter().map(|e| e.y))
                .collect();
            let change = to - from;
            let t95 = ys
                .iter()
                .position(|y| (y - from) / change >= 0.95)
                .map_or(f64::INFINITY, |i| i as f64 / hz);
            let vys: Vec<f64> = ys.windows(2).map(|p| (p[1] - p[0]) * hz).collect();
            let vmax = vys.iter().fold(0.0f64, |m, v| m.max(v.abs()));
            let amax = vys
                .windows(2)
                .fold(0.0f64, |m, p| m.max((p[1] - p[0]).abs() * hz));
            let end = *ys.last().unwrap();
            println!(
                "{hz} Hz, {name}: the eye from {from:.2} m to {end:.3} m, 95 % after {t95:.3} s, at most {vmax:.2} m/s and {amax:.1} m/s²"
            );
            assert!((end - to).abs() < 1e-3, "{name}: {end}");
            assert!((0.5..=0.75).contains(&t95), "{name}: {t95}");
            // No jump of the camera: the speed starts at nearly 0 and stays under the speed
            // of a stair at a run; no overshoot.
            assert!(vys[0].abs() < 0.2, "{name}: {}", vys[0]);
            assert!(vmax < 2.0 && amax < 20.0, "{name}: {vmax} {amax}");
            assert!(
                ys.iter().all(|y| (y - from) / change <= 1.0 + 1e-6),
                "{name}: overshoot"
            );
        }
    }
}

#[test]
fn the_movement_is_the_same_at_every_frame_rate() {
    let world = test_room();
    let trace = Trace::parse(include_str!("traces/walk-turns.trace")).unwrap();
    let end = |hz: f64| {
        trace
            .replay(&world, hz, LOOK_SPEED, |_, dt| dt)
            .last()
            .unwrap()
            .feet
    };
    let base = end(60.0);
    assert!(
        base.distance(end(120.0)) < 1e-9,
        "{base:?} {:?}",
        end(120.0)
    );
    assert!(base.distance(end(240.0)) < 1e-9);
    // Uneven frames from 5 to 30 ms: the keys reach the player up to one frame late, so
    // the path may differ by the length of one frame of running.
    let mut rng = Rng::new(7);
    let times: Vec<f64> = (0..20_000).map(|_| rng.range(0.005, 0.030)).collect();
    let uneven = trace
        .replay(&world, 60.0, LOOK_SPEED, |n, _| times[n])
        .last()
        .unwrap()
        .feet;
    println!(
        "uneven frames: {:.4} m from the 60 Hz end",
        base.distance(uneven)
    );
    assert!(base.distance(uneven) < 0.15, "{base:?} {uneven:?}");
}

#[test]
fn collision_sweep() {
    let world = test_room();
    // The features of the room: a point to walk at, and how far from it the runs start.
    let features: [(&str, Vec3, f64); 10] = [
        ("partition wall", Vec3::new(-5.0, 0.0, 0.0), 2.0),
        ("doorway", Vec3::new(0.0, 0.0, 0.0), 2.0),
        ("door jamb", Vec3::new(0.45, 0.0, 0.1), 1.5),
        ("wall at 30°", Vec3::new(5.0, 0.0, -4.73), 2.0),
        ("bay", Vec3::new(-2.55, 0.0, -4.84), 1.6),
        ("ramp and platform", Vec3::new(-8.0, 0.0, -4.0), 2.4),
        ("stair", Vec3::new(3.0, 0.0, 4.0), 2.2),
        ("landing and stair down", Vec3::new(7.5, 0.0, 4.0), 2.4),
        ("table and bench", Vec3::new(-5.2, 0.0, 4.0), 2.0),
        ("corner", Vec3::new(9.7, 0.0, 9.7), 2.5),
    ];
    let runs: usize = std::thread::scope(|scope| {
        let world = &world;
        let jobs: Vec<_> = RATES
            .iter()
            .flat_map(|&hz| features.iter().map(move |&f| (hz, f)))
            .map(|(hz, (name, target, radius))| {
                scope.spawn(move || {
                    let mut runs = 0;
                    for k in 0..12 {
                        let a = f64::from(k) * PI / 6.0;
                        let start = Vec3::new(
                            target.x + radius * a.cos(),
                            0.0,
                            target.z + radius * a.sin(),
                        );
                        if !world.is_free(start.x, start.z, 0.0)
                            || world.ground(start.x, start.z, 0.36) != Some(0.0)
                        {
                            continue;
                        }
                        let to = target - start;
                        let aim = (-to.x).atan2(-to.z);
                        for offset in [-60.0f64, -30.0, 0.0, 30.0, 60.0] {
                            for (run, strafe) in [(false, false), (true, false), (false, true)] {
                                // A strafe to the right walks along the aim with the view
                                // turned left.
                                let yaw =
                                    aim + offset.to_radians() + if strafe { PI / 2.0 } else { 0.0 };
                                let mut keys = vec![if strafe { Key::D } else { Key::W }];
                                if run {
                                    keys.push(Key::Shift);
                                }
                                let trace = Trace {
                                    world: "test-room".into(),
                                    start,
                                    yaw_deg: yaw.to_degrees(),
                                    events: vec![(0.0, Event::Down(keys))],
                                    end: 2.5,
                                };
                                let frames = trace.replay(world, hz, LOOK_SPEED, |_, dt| dt);
                                let label = format!(
                                    "{name}, start {k}, {offset}°, run {run}, strafe {strafe}"
                                );
                                check_frames(world, &frames, hz, &label);
                                runs += 1;
                            }
                        }
                    }
                    runs
                })
            })
            .collect();
        jobs.into_iter().map(|j| j.join().unwrap()).sum()
    });
    println!("collision sweep: {runs} runs");
    assert!(runs > 1000, "{runs}");
}

#[test]
fn the_player_slides_along_a_wall_at_an_angle() {
    let world = test_room();
    for hz in RATES {
        // Along the wall with the doorway (z = 0.1), from the south, at angles to it.
        for angle in [10.0f64, 20.0, 30.0, 45.0, 60.0, 75.0] {
            // The wall runs along x; the player walks toward -z and +x.
            let yaw = -(90.0 - angle).to_radians();
            let mut p = Player::new(&world, Vec3::new(-9.0, 0.0, 0.5), yaw);
            let input = Input {
                forward: true,
                ..Input::default()
            };
            let eyes = hold(&world, &mut p, input, 3.0, hz);
            let speed = (eyes[eyes.len() - 1].x - eyes[eyes.len() - 1 - hz as usize / 2].x) * 2.0;
            let expected = WALK_SPEED * angle.to_radians().cos();
            println!("{hz} Hz, wall at {angle}°: {speed:.3} m/s along it, {expected:.3} expected");
            assert!(
                (speed - expected).abs() < 0.02 * WALK_SPEED,
                "{angle}°: {speed}"
            );
            assert!((p.feet().z - 0.1 - 0.28).abs() < 0.002, "{:?}", p.feet());
        }
        // Along the wall at 30° made of small boxes: no sticking on its edges.
        let wall = 30f64.to_radians();
        for angle in [15.0f64, 30.0, 60.0] {
            // The wall runs from (2, -3) toward (8, -6.46); walk from its north side.
            // The direction of the wall, and its normal toward the player (-z side).
            let (dx, dz) = (wall.cos(), -wall.sin());
            let (nx, nz) = (dz, -dx);
            let a = angle.to_radians();
            let (hx, hz_) = (dx * a.cos() - nx * a.sin(), dz * a.cos() - nz * a.sin());
            let yaw = (-hx).atan2(-hz_);
            let mut p = Player::new(&world, Vec3::new(2.5, 0.0, -4.2), yaw);
            let input = Input {
                forward: true,
                ..Input::default()
            };
            let eyes = hold(&world, &mut p, input, 3.0, hz);
            let d = eyes[eyes.len() - 1] - eyes[eyes.len() - 1 - hz as usize / 2];
            let speed = (d.x * dx + d.z * dz) * 2.0;
            println!("{hz} Hz, the wall of boxes at {angle}°: {speed:.3} m/s along it");
            assert!(
                speed > 0.85 * WALK_SPEED * angle.to_radians().cos(),
                "{angle}°: {speed}"
            );
        }
    }
}

#[test]
fn the_player_passes_the_doorway_and_never_sticks_on_its_jambs() {
    let world = test_room();
    for hz in RATES {
        for i in -12..=12 {
            let x = f64::from(i) * 0.05;
            let mut p = Player::new(&world, Vec3::new(x, 0.0, 2.0), 0.0);
            let input = Input {
                forward: true,
                ..Input::default()
            };
            hold(&world, &mut p, input, 4.0, hz);
            // A start whose circle meets the edge of a jamb is turned into the doorway; a
            // start in front of the face of a jamb stops there.
            let through = p.feet().z < -1.0;
            if x.abs() < 0.45 {
                assert!(through, "{hz} Hz: x = {x} did not pass: {:?}", p.feet());
            }
        }
    }
}

#[test]
fn a_jump_stops_at_a_low_beam_and_lands_on_the_floor() {
    let world = test_room();
    for hz in RATES {
        let mut p = Player::new(&world, Vec3::new(6.5, 0.0, -8.5), 0.0);
        let jump = Input {
            jump: true,
            ..Input::default()
        };
        let eyes = hold(&world, &mut p, jump, 1.0, hz);
        let top = eyes.iter().map(|e| e.y - EYE).fold(f64::MIN, f64::max);
        assert!(top <= 1.95 - 1.8 + 1e-6, "{top}");
        assert!(top > 0.1);
        assert!(p.on_ground() && p.feet().y == 0.0);
    }
}

#[test]
fn a_tick_is_240_per_second() {
    assert!((1.0 / TICK - 240.0).abs() < 1e-9);
}

#[test]
fn play_sessions() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/traces");
    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    names.sort();
    assert!(names.len() >= 8, "{names:?}");
    for path in names {
        let text = std::fs::read_to_string(&path).unwrap();
        let trace = Trace::parse(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let world = world_named(&trace.world);
        let label = path.file_name().unwrap().to_string_lossy().into_owned();
        for hz in RATES {
            let frames = trace.replay(&world, hz, LOOK_SPEED, |_, dt| dt);
            let accel = check_frames(&world, &frames, hz, &label);
            let end = frames.last().unwrap();
            println!(
                "{label} at {hz} Hz: ends at ({:.2}, {:.2}, {:.2}); camera height acceleration at most {accel:.1} m/s²",
                end.feet.x, end.feet.y, end.feet.z
            );
            // The checks of `# expect` lines: the end of the walk.
            for line in text
                .lines()
                .filter_map(|l| l.trim().strip_prefix("# expect "))
            {
                let w: Vec<&str> = line.split_whitespace().collect();
                let value = |i: usize| w[i].parse::<f64>().unwrap();
                match w[0] {
                    "x>" => assert!(end.feet.x > value(1), "{label}: {line}: {:?}", end.feet),
                    "x<" => assert!(end.feet.x < value(1), "{label}: {line}: {:?}", end.feet),
                    "z>" => assert!(end.feet.z > value(1), "{label}: {line}: {:?}", end.feet),
                    "z<" => assert!(end.feet.z < value(1), "{label}: {line}: {:?}", end.feet),
                    "y=" => assert!(
                        (end.feet.y - value(1)).abs() < 1e-6,
                        "{label}: {line}: {:?}",
                        end.feet
                    ),
                    "max-y=" => {
                        let top = frames.iter().map(|f| f.feet.y).fold(f64::MIN, f64::max);
                        assert!((top - value(1)).abs() < 1e-6, "{label}: {line}: {top}");
                    }
                    "rising" => {
                        // The camera never goes down between the two times: no bounce.
                        let (t0, t1) = (value(1), value(2));
                        let ys: Vec<f64> = frames
                            .iter()
                            .filter(|f| f.time >= t0 && f.time <= t1)
                            .map(|f| f.pose.eye.y)
                            .collect();
                        assert!(
                            ys.windows(2).all(|p| p[1] >= p[0] - 1e-9),
                            "{label}: {line}"
                        );
                    }
                    "falling" => {
                        let (t0, t1) = (value(1), value(2));
                        let ys: Vec<f64> = frames
                            .iter()
                            .filter(|f| f.time >= t0 && f.time <= t1)
                            .map(|f| f.pose.eye.y)
                            .collect();
                        assert!(
                            ys.windows(2).all(|p| p[1] <= p[0] + 1e-9),
                            "{label}: {line}"
                        );
                    }
                    "vy-band" => {
                        // While the walk goes up or down a stair, the vertical speed of the
                        // camera stays in a band: no jolt at each step.
                        let (t0, t1, lo, hi) = (value(1), value(2), value(3), value(4));
                        let inside: Vec<&Frame> = frames
                            .iter()
                            .filter(|f| f.time >= t0 && f.time <= t1)
                            .collect();
                        let vys: Vec<f64> = inside
                            .windows(2)
                            .map(|p| (p[1].pose.eye.y - p[0].pose.eye.y) / (p[1].time - p[0].time))
                            .collect();
                        let (min, max) = vys
                            .iter()
                            .fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
                        println!(
                            "{label} at {hz} Hz: the camera rises at {min:.2} to {max:.2} m/s from {t0} s to {t1} s"
                        );
                        assert!(
                            min >= lo && max <= hi,
                            "{label}: {line}: {min:.3} to {max:.3}"
                        );
                    }
                    "eye-at" => {
                        // The eye height at a time, within 5 mm.
                        let f = frames
                            .iter()
                            .min_by(|a, b| {
                                (a.time - value(1))
                                    .abs()
                                    .total_cmp(&(b.time - value(1)).abs())
                            })
                            .unwrap();
                        assert!(
                            (f.pose.eye.y - value(2)).abs() < 0.005,
                            "{label} at {hz} Hz: {line}: {:.4}",
                            f.pose.eye.y
                        );
                    }
                    "eye-max" => {
                        let top = frames.iter().map(|f| f.pose.eye.y).fold(f64::MIN, f64::max);
                        assert!(top <= value(1) + 1e-6, "{label}: {line}: {top}");
                    }
                    other => panic!("{label}: unknown expectation {other}"),
                }
            }
        }
    }
}
