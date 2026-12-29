use super::*;
use crate::{ToneMap, tone_map::display_value};

#[test]
fn the_levels_of_a_prefiltered_cube_map_rise_from_smooth_to_rough() {
    assert_eq!(roughness_of(0, 5), 0.0);
    assert_eq!(roughness_of(2, 5), 0.5);
    assert_eq!(roughness_of(4, 5), 1.0);
    assert_eq!(roughness_of(0, 1), 0.0);
}

#[test]
fn the_exposure_does_not_burn_out_a_sun_patch() {
    let sun = [30.0, 27.0, 22.0, 0.0];
    let on_white_paper = |[r, g, b, _]: [f32; 4], exposure: f32| {
        let light = [r, g, b].map(|v| v / std::f32::consts::PI);
        display_value(ToneMap::Neutral, exposure, light)
    };
    for exposure in [2.0, 4.0, 8.0] {
        let c = pull_sun(sun, exposure);
        let [r, g, b] = on_white_paper(c, exposure);
        assert!(r < 255 && r > 245, "× {exposure}: {r} {g} {b}");
        assert!(r > g && g > b, "a warm patch at × {exposure}: {r} {g} {b}");
        assert!((c[0] / c[2] - sun[0] / sun[2]).abs() < 1e-4, "{c:?}");
    }
    assert_eq!(pull_sun(sun, 0.05), sun);

    let luminance = |[r, g, b, _]: [f32; 4]| 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let warm = luminance(pull_sun(sun, 4.0));
    for other in [
        [60.0, 10.0, 2.0, 0.0],
        [10.0, 40.0, 10.0, 0.0],
        [20.0, 20.0, 90.0, 0.0],
    ] {
        let pulled = luminance(pull_sun(other, 4.0));
        assert!(
            (pulled / warm - 1.0).abs() < 1e-3,
            "{other:?}: {pulled}, warm {warm}"
        );
    }
}
