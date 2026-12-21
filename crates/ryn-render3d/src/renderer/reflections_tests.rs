use super::*;

/// A room whose length is not a whole number of cells: the last cells stand out over its
/// wall, and their centres lie outside the room. The floor at the foot of that wall takes
/// its probe from such a cell; without a probe it took the one probe of the scene, and
/// a bright strip of a far room ran along the foot of the wall.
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
