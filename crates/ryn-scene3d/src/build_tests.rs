use super::*;

/// The light up through the open top of a floor lamp is a faint wide wash on the
/// ceiling: a bright pool there showed in the window glass at dusk as a glare ring.
#[test]
fn a_floor_lamp_washes_the_ceiling_faintly() {
    let lamp = layout::Lamp {
        kind: LampKind::Floor,
        position: V64::new(0.0, 1.5, 0.0),
        ceiling: None,
    };
    let lamps = render_lamps(&lamp);
    let (mut down, mut up) = (0.0f32, 0.0f32);
    for l in &lamps {
        if let RenderLampKind::Spot {
            direction,
            outer_angle,
            ..
        } = l.kind
        {
            if direction[1] > 0.0 {
                up += l.intensity;
                assert!(
                    outer_angle >= 1.1,
                    "the up light is a narrow cone: {outer_angle}"
                );
            } else {
                down += l.intensity;
            }
        }
    }
    assert!(up > 0.0 && up <= 0.12 * down, "up {up}, down {down}");
}

#[test]
fn the_contact_texture_is_dark_in_the_middle_and_clear_at_the_edge() {
    let t = contact_texture();
    let at = |x: u32, y: u32| t.rgba[((y * t.width + x) * 4) as usize];
    assert!(at(32, 32) > 240);
    assert!(at(0, 32) < 10 && at(32, 0) < 10 && at(0, 0) < 10);
}

/// A cornice, a skirting, and a radiator take only the parts of a wall that nothing covers.
#[test]
fn the_open_runs_of_a_wall_leave_out_what_covers_it() {
    let runs = |covered: &[(f32, f32)]| architecture::open_runs(0.0, 10.0, covered);
    assert_eq!(runs(&[]), [(0.0, 10.0)]);
    assert_eq!(
        runs(&[(6.0, 7.0), (2.0, 4.0), (3.0, 5.0)]),
        [(0.0, 2.0), (5.0, 6.0), (7.0, 10.0)]
    );
    assert_eq!(runs(&[(-1.0, 3.0), (8.0, 12.0)]), [(3.0, 8.0)]);
    assert_eq!(runs(&[(-1.0, 12.0)]), []);
}
