//! The reflection probes of the rooms (docs/engine/render3d.md, "Reflection probes"): the grid of
//! the probes, their buffer for the shaders, and the faces of a cube map.

use crate::{
    backend::{self, Buffer, Device, buffer_with},
    gpu::ReflProbeGpu,
    math::{Mat4, Vec3},
};

use super::{PROBE_FAR, REFL_MAX_CELLS, Reflections};

/// The grid of the reflection probes: the cells of the boxes of influence, each with the
/// index + 1 of the smallest box that holds its centre (0: none). The cells are 0.5 m, or
/// larger if the grid would have more than [`REFL_MAX_CELLS`].
pub(crate) fn reflection_grid(
    probes: &[crate::ReflectionProbe],
) -> (Vec3, f32, [u32; 3], Vec<u16>) {
    let mut lo = Vec3::new(f32::MAX, f32::MAX, f32::MAX);
    let mut hi = Vec3::new(f32::MIN, f32::MIN, f32::MIN);
    for p in probes {
        lo = lo.min(Vec3::from(p.influence.0));
        hi = hi.max(Vec3::from(p.influence.1));
    }
    let size = hi - lo;
    let mut cell = 0.5f32;
    let cells = |c: f32| {
        [
            (size.x / c).ceil().max(1.0) as u32,
            (size.y / c).ceil().max(1.0) as u32,
            (size.z / c).ceil().max(1.0) as u32,
        ]
    };
    while cells(cell).iter().map(|&n| n as usize).product::<usize>() > REFL_MAX_CELLS {
        cell *= 1.25;
    }
    let dims = cells(cell);
    let mut values = vec![0u16; dims.iter().map(|&n| n as usize).product()];
    let mut volume = vec![f32::MAX; values.len()];
    for (i, p) in probes.iter().enumerate().take(u16::MAX as usize - 1) {
        let (a, b) = (Vec3::from(p.influence.0), Vec3::from(p.influence.1));
        let v = (b - a).x * (b - a).y * (b - a).z;
        // The cells whose centres lie inside the box, on each axis.
        let range = |a: f32, b: f32, o: f32, n: u32| {
            let first = ((a - o) / cell - 0.5).ceil().max(0.0) as i64;
            let last = (((b - o) / cell - 0.5).floor() as i64).min(n as i64 - 1);
            first..last + 1
        };
        for z in range(a.z, b.z, lo.z, dims[2]) {
            for y in range(a.y, b.y, lo.y, dims[1]) {
                for x in range(a.x, b.x, lo.x, dims[0]) {
                    let k = ((z as usize * dims[1] as usize) + y as usize) * dims[0] as usize
                        + x as usize;
                    if v < volume[k] {
                        volume[k] = v;
                        values[k] = i as u16 + 1;
                    }
                }
            }
        }
    }
    // A cell whose centre lies in no box, but that overlaps a box (at the walls of a room
    // whose size is not a whole number of cells), takes the smallest box that it overlaps:
    // else the floor at the foot of the wall took the one probe of the scene.
    let mut edge = vec![f32::MAX; values.len()];
    for (i, p) in probes.iter().enumerate().take(u16::MAX as usize - 1) {
        let (a, b) = (Vec3::from(p.influence.0), Vec3::from(p.influence.1));
        let v = (b - a).x * (b - a).y * (b - a).z;
        // The cells that overlap the box, on each axis.
        let range = |a: f32, b: f32, o: f32, n: u32| {
            let first = ((a - o) / cell).floor().max(0.0) as i64;
            let last = (((b - o) / cell).ceil() as i64 - 1).min(n as i64 - 1);
            first..last + 1
        };
        for z in range(a.z, b.z, lo.z, dims[2]) {
            for y in range(a.y, b.y, lo.y, dims[1]) {
                for x in range(a.x, b.x, lo.x, dims[0]) {
                    let k = ((z as usize * dims[1] as usize) + y as usize) * dims[0] as usize
                        + x as usize;
                    if volume[k] == f32::MAX && v < edge[k] {
                        edge[k] = v;
                        values[k] = i as u16 + 1;
                    }
                }
            }
        }
    }
    (lo, cell, dims, values)
}

/// The faces of a cube map in Metal's order (+x, -x, +y, -y, +z, -z): the axes whose dot
/// products with a direction give its x, y, and w in clip space. They mirror the scene, so
/// the front faces turn clockwise.
pub(crate) fn cube_faces() -> [(Vec3, Vec3, Vec3); 6] {
    [
        (
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        (
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(-1.0, 0.0, 0.0),
        ),
        (
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 1.0, 0.0),
        ),
        (
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, -1.0, 0.0),
        ),
        (
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ),
        (
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
        ),
    ]
}

pub(crate) fn cube_projection() -> Mat4 {
    let near = 0.05;
    let far = PROBE_FAR;
    let a = -near / (far - near);
    let b = near * far / (far - near);
    Mat4 {
        cols: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, a, 1.0],
            [0.0, 0.0, b, 0.0],
        ],
    }
}

pub(crate) fn new_reflections(
    device: &Device,
    probes: &[crate::ReflectionProbe],
) -> Option<Reflections> {
    if probes.is_empty() {
        return None;
    }
    let probes: Vec<_> = probes.iter().take(u16::MAX as usize - 1).copied().collect();
    let (origin, cell, dims, values) = reflection_grid(&probes);
    let grid = backend::grid_texture(device, dims, &values);
    let (cubes, scratch, scratch_depth) = backend::reflection_textures(device, probes.len());
    let ready = vec![false; probes.len()];
    let buffer = reflection_buffer(device, &probes, &ready);
    Some(Reflections {
        probes,
        cubes,
        grid,
        origin,
        cell,
        dims,
        ready,
        buffer,
        scratch,
        scratch_depth,
        all_pending: false,
    })
}

/// The borders of the probe `i` with the probes before and after it, along the longer side of
/// their room, if they are parts of one room: there the shaders blend the two probes. A side
/// without such a probe has a border far away.
pub(crate) fn blend_borders(probes: &[crate::ReflectionProbe], i: usize) -> [f32; 2] {
    const NONE: f32 = 1.0e6;
    let p = &probes[i];
    let size = |a: usize| p.bounds.1[a] - p.bounds.0[a];
    let axis = if size(0) >= size(2) { 0 } else { 2 };
    let meet = |a: &crate::ReflectionProbe, b: &crate::ReflectionProbe| {
        a.bounds == b.bounds && (a.influence.1[axis] - b.influence.0[axis]).abs() < 0.01
    };
    let before = i.checked_sub(1).filter(|&k| meet(&probes[k], p));
    let after = probes.get(i + 1).filter(|n| meet(p, n));
    [
        before.map_or(-NONE, |_| p.influence.0[axis]),
        after.map_or(NONE, |_| p.influence.1[axis]),
    ]
}

pub(crate) fn reflection_buffer(
    device: &Device,
    probes: &[crate::ReflectionProbe],
    ready: &[bool],
) -> Buffer {
    let data: Vec<ReflProbeGpu> = probes
        .iter()
        .zip(ready)
        .enumerate()
        .map(|(i, (p, &r))| {
            let [before, after] = blend_borders(probes, i);
            ReflProbeGpu {
                capture: [p.capture[0], p.capture[1], p.capture[2], r as u32 as f32],
                min: [p.bounds.0[0], p.bounds.0[1], p.bounds.0[2], before],
                max: [p.bounds.1[0], p.bounds.1[1], p.bounds.1[2], after],
            }
        })
        .collect();
    buffer_with(device, &data)
}

#[cfg(test)]
#[path = "reflections_tests.rs"]
mod tests;
