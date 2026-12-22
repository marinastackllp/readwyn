use super::*;

#[test]
fn the_levels_of_a_prefiltered_cube_map_rise_from_smooth_to_rough() {
    assert_eq!(roughness_of(0, 5), 0.0);
    assert_eq!(roughness_of(2, 5), 0.5);
    assert_eq!(roughness_of(4, 5), 1.0);
    assert_eq!(roughness_of(0, 1), 0.0);
}

/// A sun patch keeps the colour of the sun and burns out no more than the pull, however far
/// the metering lifts the exposure of a dark room; a sun below the pull stays as it is.
#[test]
fn the_exposure_does_not_burn_out_a_sun_patch() {
    let sun = [30.0, 27.0, 22.0, 0.0];
    let white = |c: [f32; 4], exposure: f32| {
        (0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]) * exposure / std::f32::consts::PI
    };
    for exposure in [2.0, 4.0, 8.0] {
        let c = pull_sun(sun, exposure);
        assert!((white(c, exposure) - SUN_PULL).abs() < 1e-3, "{c:?}");
        assert!((c[0] / c[2] - sun[0] / sun[2]).abs() < 1e-4, "{c:?}");
    }
    assert_eq!(pull_sun(sun, 0.05), sun);
}
