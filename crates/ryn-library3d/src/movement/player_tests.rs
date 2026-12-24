use super::*;
use crate::movement::world::Solid;

fn flat() -> World {
    World::new(vec![Solid::cuboid(
        Vec3::new(-50.0, -0.2, -50.0),
        Vec3::new(50.0, 0.0, 50.0),
    )])
}

#[test]
fn the_player_walks_forward_along_its_view() {
    let world = flat();
    let mut p = Player::new(&world, Vec3::new(0.0, 0.0, 0.0), 0.0);
    let input = Input {
        forward: true,
        ..Input::default()
    };
    for _ in 0..120 {
        p.update(&world, &input, 1.0 / 60.0);
    }
    let feet = p.feet();
    assert!(feet.z < -2.5 && feet.x.abs() < 1e-9, "{feet:?}");
    assert!((p.velocity().flat_length() - WALK_SPEED).abs() < 1e-3);
    assert_eq!(p.pose().eye.y, EYE);
}

#[test]
fn the_mouse_turns_the_view_exactly_and_the_pitch_stops_short_of_vertical() {
    let world = flat();
    let mut p = Player::new(&world, Vec3::ZERO, 0.0);
    p.look(100.0, 0.0, LOOK_SPEED);
    assert!((p.pose().yaw + 100.0 * LOOK_SPEED).abs() < 1e-12);
    p.look(0.0, -10_000.0, LOOK_SPEED);
    assert_eq!(p.pose().pitch, MAX_PITCH);
    p.look(0.0, 20_000.0, LOOK_SPEED);
    assert_eq!(p.pose().pitch, -MAX_PITCH);
}

fn hold(p: &mut Player, world: &World, input: Input, seconds: f64) {
    for _ in 0..(seconds * 120.0).round() as usize {
        p.update(world, &input, 1.0 / 120.0);
    }
}

fn press(p: &mut Player, world: &World, input: Input) {
    hold(p, world, input, 1.0 / 120.0);
}

const C: Input = Input {
    forward: false,
    back: false,
    left: false,
    right: false,
    turn_left: false,
    turn_right: false,
    run: false,
    jump: false,
    crouch: true,
    tiptoe: false,
};
const V: Input = Input {
    crouch: false,
    tiptoe: true,
    ..C
};

#[test]
fn c_crouches_and_c_again_stands_up() {
    let world = flat();
    let mut p = Player::new(&world, Vec3::ZERO, 0.0);
    press(&mut p, &world, C);
    assert_eq!(p.stance(), Stance::Crouch);
    hold(&mut p, &world, Input::default(), 1.5);
    assert!((p.pose().eye.y - CROUCH_EYE).abs() < 1e-3, "{:?}", p.pose());
    hold(&mut p, &world, C, 0.5);
    assert_eq!(p.stance(), Stance::Stand);
    hold(&mut p, &world, Input::default(), 1.5);
    assert!((p.pose().eye.y - EYE).abs() < 1e-3, "{:?}", p.pose());
    assert_eq!(p.feet(), Vec3::ZERO);
}

#[test]
fn v_rises_on_tiptoe_and_a_movement_key_stands() {
    let world = flat();
    let mut p = Player::new(&world, Vec3::ZERO, 0.0);
    press(&mut p, &world, V);
    hold(&mut p, &world, Input::default(), 1.5);
    assert_eq!(p.stance(), Stance::Tiptoe);
    assert!((p.pose().eye.y - TIPTOE_EYE).abs() < 1e-3, "{:?}", p.pose());
    press(&mut p, &world, C);
    assert_eq!(p.stance(), Stance::Crouch);
    for key in [
        Input {
            forward: true,
            ..Input::default()
        },
        Input {
            back: true,
            ..Input::default()
        },
        Input {
            left: true,
            ..Input::default()
        },
        Input {
            right: true,
            ..Input::default()
        },
    ] {
        let mut p = Player::new(&world, Vec3::ZERO, 0.0);
        press(&mut p, &world, V);
        hold(&mut p, &world, Input::default(), 1.0);
        press(&mut p, &world, key);
        assert_eq!(p.stance(), Stance::Stand, "{key:?}");
        hold(&mut p, &world, Input::default(), 1.5);
        assert!((p.pose().eye.y - EYE).abs() < 1e-3);
    }
    let mut p = Player::new(&world, Vec3::ZERO, 0.0);
    press(&mut p, &world, C);
    hold(
        &mut p,
        &world,
        Input {
            turn_left: true,
            ..Input::default()
        },
        0.5,
    );
    assert_eq!(p.stance(), Stance::Crouch);
}

#[test]
fn space_in_a_crouch_stands_up_and_jumps() {
    let world = flat();
    let mut p = Player::new(&world, Vec3::ZERO, 0.0);
    press(&mut p, &world, C);
    hold(&mut p, &world, Input::default(), 1.5);
    press(
        &mut p,
        &world,
        Input {
            jump: true,
            ..Input::default()
        },
    );
    assert_eq!(p.stance(), Stance::Stand);
    assert!(!p.on_ground());
    hold(&mut p, &world, Input::default(), 1.5);
    assert!(p.on_ground());
    assert!((p.pose().eye.y - EYE).abs() < 1e-3);
}

#[test]
fn a_tiptoe_under_a_low_ceiling_is_lower_or_does_not_happen() {
    for (bottom, rises) in [(1.86, true), (1.8, false)] {
        let shelf = Solid::cuboid(Vec3::new(-1.0, bottom, -1.0), Vec3::new(1.0, 2.2, 1.0));
        let mut world = flat();
        world.push(shelf);
        let mut p = Player::new(&world, Vec3::ZERO, 0.0);
        let mut top: f64 = 0.0;
        press(&mut p, &world, V);
        for _ in 0..240 {
            p.update(&world, &Input::default(), 1.0 / 120.0);
            top = top.max(p.pose().eye.y);
        }
        assert!(top <= bottom - (HEIGHT - EYE) + 1e-9, "{bottom}: {top}");
        if rises {
            assert_eq!(p.stance(), Stance::Tiptoe);
            assert!(top > EYE + 0.05, "{top}");
        } else {
            assert_eq!(p.stance(), Stance::Stand);
            assert!((top - EYE).abs() < 1e-9, "{top}");
        }
    }
}

#[test]
fn a_press_shorter_than_a_tick_still_counts() {
    let world = flat();
    let mut p = Player::new(&world, Vec3::ZERO, 0.0);
    p.update(&world, &C, 0.001);
    p.update(&world, &Input::default(), 1.0 / 60.0);
    assert_eq!(p.stance(), Stance::Crouch);
}

#[test]
fn a_take_over_in_a_crouch_or_on_tiptoe_keeps_the_eye_and_the_floor() {
    let world = flat();
    for (eye, stance) in [
        (CROUCH_EYE, Stance::Crouch),
        (1.3, Stance::Crouch),
        (EYE, Stance::Stand),
        (TIPTOE_EYE, Stance::Tiptoe),
    ] {
        let pose = Pose {
            eye: Vec3::new(0.0, eye, 0.0),
            yaw: 0.4,
            pitch: -0.3,
        };
        let mut p = Player::take_over(&world, pose);
        assert_eq!(p.pose(), pose, "{eye}");
        assert_eq!(p.stance(), stance, "{eye}");
        hold(&mut p, &world, Input::default(), 2.0);
        assert!(p.on_ground(), "{eye}");
        assert!(p.feet().y.abs() < 1e-9, "{eye}: {:?}", p.feet());
        let want = match stance {
            Stance::Crouch => CROUCH_EYE,
            Stance::Stand => EYE,
            Stance::Tiptoe => TIPTOE_EYE,
        };
        assert!(
            (p.pose().eye.y - want).abs() < 1e-3,
            "{eye}: {:?}",
            p.pose()
        );
        hold(
            &mut p,
            &world,
            Input {
                forward: true,
                ..Input::default()
            },
            1.5,
        );
        assert_eq!(p.stance(), Stance::Stand);
        assert!((p.pose().eye.y - EYE).abs() < 1e-3, "{eye}: {:?}", p.pose());
    }
}

#[test]
fn a_pose_looks_at_its_target() {
    let pose = Pose::looking_at(Vec3::new(0.0, 1.65, 0.0), Vec3::new(-1.0, 1.65, 0.0));
    let d = pose.direction();
    assert!((d.x + 1.0).abs() < 1e-12 && d.z.abs() < 1e-12, "{d:?}");
    assert!((pose.yaw - PI / 2.0).abs() < 1e-12);
}

#[test]
fn a_press_of_c_or_v_in_a_frame_of_no_time_goes_on_until_the_eye_is_there() {
    let world = flat();
    for (key, height) in [(C, CROUCH_EYE), (V, TIPTOE_EYE)] {
        let mut p = Player::new(&world, Vec3::ZERO, 0.0);
        p.update(&world, &Input::default(), 1.0 / 120.0);
        assert!(!p.changes_stance());
        for target in [height, EYE] {
            p.update(&world, &key, 0.0);
            assert!(p.changes_stance(), "the press waits");
            let mut frames = 0;
            while p.changes_stance() && frames < 1200 {
                p.update(&world, &Input::default(), 1.0 / 120.0);
                frames += 1;
            }
            assert!(frames < 1200, "the frames never end");
            assert!((p.pose().eye.y - target).abs() < 1e-3, "{}", p.pose().eye.y);
        }
    }
}
