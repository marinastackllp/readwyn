//! The far level of detail of a dense mesh (docs/engine/render3d.md, "The far detail of the
//! models"): vertex clustering. The vertices of a mesh fall into the cells of a grid; each
//! cell keeps one of its vertices, and a triangle with two corners in one cell goes. The far
//! detail is only a list of indices into the vertices of the mesh: it needs no new vertices.
//!
//! A model lit by the irradiance probes (a plant, a chair, a cup) has many small triangles.
//! Far away, a pixel covers several of them. The vertex stage pays for all of them, and the
//! fragment stage shades whole 2 × 2 quads for tiny triangles.

use std::collections::HashMap;

/// The triangles of `indices` over `positions` and `normals`, with the vertices of each cell
/// of `cell` metres merged into one of them: the vertex nearest to the mean of the cell.
/// The vertices of a cell merge only if their normals point to the same side (the largest
/// component of the normal and its sign), so that the two faces of a thin leaf or a
/// board stay apart. A triangle whose corners fall into fewer than three cells goes.
pub fn cluster(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    indices: &[u32],
    cell: f32,
) -> Vec<u32> {
    let key = |v: usize| -> u64 {
        let p = positions[v];
        let n = normals.get(v).copied().unwrap_or([0.0, 1.0, 0.0]);
        let axis = (0..3)
            .max_by(|&a, &b| n[a].abs().total_cmp(&n[b].abs()))
            .unwrap_or(1);
        let side = axis as u64 * 2 + (n[axis] < 0.0) as u64;
        // 20 bits for each axis: a cell of 1 cm covers 10 km.
        let q = |x: f32| ((x / cell).floor() as i64 & 0xf_ffff) as u64;
        q(p[0]) | q(p[1]) << 20 | q(p[2]) << 40 | side << 60
    };
    const NONE: u32 = u32::MAX;
    let mut cells: HashMap<u64, u32, Fx> = HashMap::default();
    let mut cell_of = vec![NONE; positions.len()];
    let mut sums: Vec<([f64; 3], u32)> = Vec::new();
    for &ix in indices {
        let v = ix as usize;
        if cell_of[v] != NONE {
            continue;
        }
        let next = sums.len() as u32;
        let c = *cells.entry(key(v)).or_insert(next);
        if c == next {
            sums.push(([0.0; 3], 0));
        }
        let s = &mut sums[c as usize];
        for (sum, &p) in s.0.iter_mut().zip(&positions[v]) {
            *sum += p as f64;
        }
        s.1 += 1;
        cell_of[v] = c;
    }
    let mut best: Vec<(f64, u32)> = vec![(f64::INFINITY, 0); sums.len()];
    for (v, &c) in cell_of.iter().enumerate() {
        if c == NONE {
            continue;
        }
        let (s, n) = sums[c as usize];
        let d: f64 = (0..3)
            .map(|k| (positions[v][k] as f64 - s[k] / n as f64).powi(2))
            .sum();
        let b = &mut best[c as usize];
        if d < b.0 {
            *b = (d, v as u32);
        }
    }
    let mut out = Vec::new();
    for t in indices.chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|ix| best[cell_of[ix as usize] as usize].1);
        if a != b && b != c && a != c {
            out.extend_from_slice(&[a, b, c]);
        }
    }
    out
}

/// A fast hash of small keys (the multiply of FxHash): the cells of a mesh, not input
/// from outside.
#[derive(Clone, Copy, Default)]
struct Fx;

impl std::hash::BuildHasher for Fx {
    type Hasher = FxHasher;
    fn build_hasher(&self) -> FxHasher {
        FxHasher(0)
    }
}

struct FxHasher(u64);

impl std::hash::Hasher for FxHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u64(b as u64);
        }
    }
    fn write_u32(&mut self, i: u32) {
        self.write_u64(i as u64);
    }
    fn write_u64(&mut self, i: u64) {
        self.0 = (self.0.rotate_left(5) ^ i).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }
}

#[cfg(test)]
#[path = "lod_tests.rs"]
mod tests;
