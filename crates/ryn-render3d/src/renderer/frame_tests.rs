use super::*;

#[test]
fn the_levels_of_a_prefiltered_cube_map_rise_from_smooth_to_rough() {
    assert_eq!(roughness_of(0, 5), 0.0);
    assert_eq!(roughness_of(2, 5), 0.5);
    assert_eq!(roughness_of(4, 5), 1.0);
    assert_eq!(roughness_of(0, 1), 0.0);
}
