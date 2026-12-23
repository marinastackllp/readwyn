use super::*;

#[test]
fn every_cell_that_overlaps_a_room_takes_its_probe() {
    let room = ([-4.5, 0.0, 0.0], [4.5, 5.8, 25.6]);
    let probe = crate::ReflectionProbe {
        capture: [0.0, 1.6, 12.8],
        bounds: room,
        influence: room,
    };
    let (origin, cell, dims, values) = reflection_grid(&[probe]);
    let at = |p: [f32; 3]| {
        let c = [0, 1, 2].map(|i| ((p[i] - origin.to_array()[i]) / cell).floor() as usize);
        values[(c[2] * dims[1] as usize + c[1]) * dims[0] as usize + c[0]]
    };
    for p in [
        [0.0, 0.2, 25.59],
        [4.49, 0.2, 25.59],
        [0.0, 5.79, 0.01],
        [0.0, 0.2, 12.0],
    ] {
        assert_eq!(at(p), 1, "the cell of {p:?}");
    }
}

#[test]
fn the_probes_of_one_room_know_their_borders() {
    let room = ([0.0, 0.0, 0.0], [4.0, 3.0, 20.0]);
    let part = |a: f32, b: f32| crate::ReflectionProbe {
        capture: [2.0, 1.6, (a + b) / 2.0],
        bounds: room,
        influence: ([0.0, 0.0, a], [4.0, 3.0, b]),
    };
    let other = ([0.0, 0.0, 20.0], [4.0, 3.0, 24.0]);
    let probes = [
        part(0.0, 10.0),
        part(10.0, 20.0),
        crate::ReflectionProbe {
            capture: [2.0, 1.6, 22.0],
            bounds: other,
            influence: other,
        },
    ];
    let far = |b: f32| b.abs() > 1.0e5;
    let [before, after] = blend_borders(&probes, 0);
    assert!(far(before) && after == 10.0, "{before} {after}");
    let [before, after] = blend_borders(&probes, 1);
    assert!(before == 10.0 && far(after), "{before} {after}");
    let [before, after] = blend_borders(&probes, 2);
    assert!(far(before) && far(after), "{before} {after}");
}
