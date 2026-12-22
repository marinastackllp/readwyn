//! The light-map coordinates of the static meshes: charts, packing, and the texels to bake
//! (docs/engine/render3d.md, "The unwrap").
//!
//! A chart is a group of triangles that share edges and face about the same way. The
//! renderer projects each chart onto its plane, scales it to the texel density, and packs
//! the rectangles of all charts into one atlas. Each chart has a border of `PAD` texels
//! that the bake fills from the chart (dilation), so that bilinear filtering never mixes
//! two charts. Each face of a box is one chart.
//!
//! - The texel centres lie on the edges of the chart, so that a bilinear sample inside the
//!   chart never reads another chart. A thin face (a shelf edge) still has texels on both
//!   edges.
//! - If a chart is so small that no texel centre falls inside its triangles (a facet of a
//!   small vase), it bakes at the centres of its triangles instead, so that it does not stay
//!   black.

use crate::math::Vec3;

pub const PAD: u32 = 2;
/// The longest side of the light-map atlas, in texels. A side of a chart, with its border
/// of [`PAD`] texels, is cut to fit in it. If the packed charts are higher than this, all
/// densities scale down, as for `max_texels`.
pub const MAX_SIDE: u32 = 8192;
/// Two triangles are in one chart if their normals differ by less than about 37°.
const CHART_COS: f32 = 0.8;
/// The sample point of a texel moves this far toward the inside of its triangle, so that
/// its rays never start exactly on the edge of another surface.
const INSET: f32 = 0.001;

/// The mark in [`Unwrapped::chart_ids`] of a chart that is not flat (the side of a pot, a
/// vase). The filter of the bake takes only its first step in such a chart: the wider steps
/// took the light around the pot to one tone for each chart, and the pot showed as a
/// patchwork of flat facets.
pub const CURVED: u32 = 1 << 31;
/// A chart is flat if the normal of each of its triangles lies within about 2° of its own.
const FLAT_COS: f32 = 0.9994;

pub struct UnwrapMesh<'a> {
    pub positions: &'a [[f32; 3]],
    pub indices: &'a [u32],
    /// Texels per metre.
    pub density: f32,
}

/// The light-map coordinates of one mesh. The unwrap splits the vertices on the seams of
/// the charts: `remap` gives the original vertex of each new vertex.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshUnwrap {
    pub remap: Vec<u32>,
    /// The light-map coordinates of each new vertex, normalised to the atlas (0 to 1).
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TexelPoint {
    pub x: u32,
    pub y: u32,
    pub position: [f32; 3],
    pub normal: [f32; 3],
    /// The area of the surface of the texel in square metres.
    pub area: f32,
    pub mesh: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Unwrapped {
    pub width: u32,
    pub height: u32,
    /// The density scale after the texel budget: 1 if the budget held.
    pub scale: f32,
    /// One entry for each input mesh.
    pub meshes: Vec<MeshUnwrap>,
    pub texels: Vec<TexelPoint>,
    /// The chart of each atlas texel (1-based; 0: no chart), with its border, and the mark
    /// [`CURVED`].
    pub chart_ids: Vec<u32>,
    /// The charts that face up (a top of a table, a shelf, a floor): a book that lies on
    /// one takes its light (docs/engine/render3d.md, "The open book").
    pub tops: Vec<TopChart>,
}

/// A chart that faces up, flat: where it lies, and its light-map coordinates as a function
/// of the point on it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TopChart {
    /// The smallest and the largest x and z of its triangles.
    pub min: [f32; 2],
    pub max: [f32; 2],
    /// The height of its plane.
    pub y: f32,
    /// The light-map coordinates (normalised to the atlas) of the point (x, y, z) on it:
    /// `u = uv[0] · (x, z, 1)`, `v = uv[1] · (x, z, 1)`.
    pub uv: [[f32; 3]; 2],
}

impl TopChart {
    pub fn holds(&self, x: f32, z: f32) -> bool {
        x >= self.min[0] && x <= self.max[0] && z >= self.min[1] && z <= self.max[1]
    }
}

/// The highest top in `tops` under the point `p`, within `reach` metres below it.
pub fn top_under(tops: &[TopChart], p: [f32; 3], reach: f32) -> Option<&TopChart> {
    tops.iter()
        .filter(|t| t.holds(p[0], p[2]) && t.y <= p[1] + 1e-3 && p[1] - t.y <= reach)
        .max_by(|a, b| a.y.total_cmp(&b.y))
}

/// A chart in the plane of its triangles, before the density.
struct Chart {
    mesh: usize,
    tris: Vec<u32>,
    n: Vec3,
    u: Vec3,
    v: Vec3,
    /// The smallest projected coordinates, and the size in metres.
    min: (f32, f32),
    size: (f32, f32),
}

#[derive(Clone, Copy)]
struct Layout {
    /// Texels per metre along u and v.
    scale: (f32, f32),
    /// The size of the rectangle with the border.
    w: u32,
    h: u32,
    x: u32,
    y: u32,
}

fn tri(m: &UnwrapMesh, t: u32) -> [Vec3; 3] {
    let i = t as usize * 3;
    [
        m.positions[m.indices[i] as usize].into(),
        m.positions[m.indices[i + 1] as usize].into(),
        m.positions[m.indices[i + 2] as usize].into(),
    ]
}

fn face_normal(p: &[Vec3; 3]) -> Vec3 {
    (p[1] - p[0]).cross(p[2] - p[0])
}

fn charts_of(mesh_index: usize, m: &UnwrapMesh) -> Vec<Chart> {
    let count = m.indices.len() / 3;
    let normals: Vec<Vec3> = (0..count as u32)
        .map(|t| face_normal(&tri(m, t)).normalize())
        .collect();
    // The triangles of each edge, by vertex index.
    let mut edges: std::collections::HashMap<(u32, u32), Vec<u32>> =
        std::collections::HashMap::new();
    for t in 0..count {
        for k in 0..3 {
            let a = m.indices[t * 3 + k];
            let b = m.indices[t * 3 + (k + 1) % 3];
            edges
                .entry((a.min(b), a.max(b)))
                .or_default()
                .push(t as u32);
        }
    }
    let mut chart_of = vec![u32::MAX; count];
    let mut charts = Vec::new();
    for seed in 0..count {
        if chart_of[seed] != u32::MAX {
            continue;
        }
        let id = charts.len() as u32;
        let n0 = normals[seed];
        let mut tris = vec![seed as u32];
        chart_of[seed] = id;
        let mut k = 0;
        while k < tris.len() {
            let t = tris[k] as usize;
            k += 1;
            for e in 0..3 {
                let a = m.indices[t * 3 + e];
                let b = m.indices[t * 3 + (e + 1) % 3];
                for &o in &edges[&(a.min(b), a.max(b))] {
                    let o = o as usize;
                    if chart_of[o] == u32::MAX && normals[o].dot(n0) >= CHART_COS {
                        chart_of[o] = id;
                        tris.push(o as u32);
                    }
                }
            }
        }
        // The plane: the area-weighted normal. The axes: of the edge directions of the
        // first triangles, the one that gives the smallest rectangle.
        let mut n = Vec3::ZERO;
        for &t in &tris {
            n = n + face_normal(&tri(m, t));
        }
        let n = if n.length() > 1e-12 {
            n.normalize()
        } else {
            n0
        };
        // (area, u, v, the smallest coordinates, the size)
        type Axes = (f32, Vec3, Vec3, (f32, f32), (f32, f32));
        let mut best: Option<Axes> = None;
        for &t in tris.iter().take(4) {
            let p = tri(m, t);
            for e in 0..3 {
                let d = p[(e + 1) % 3] - p[e];
                let d = d - n * d.dot(n);
                if d.length() < 1e-9 {
                    continue;
                }
                let u = d.normalize();
                let v = n.cross(u);
                let (lo, hi) = bounds(m, &tris, u, v);
                let size = (hi.0 - lo.0, hi.1 - lo.1);
                let area = (size.0 + 1e-4) * (size.1 + 1e-4);
                if best.is_none_or(|b| area < b.0 - 1e-9) {
                    best = Some((area, u, v, lo, size));
                }
            }
        }
        let (u, v, min, size) = match best {
            Some((_, u, v, lo, size)) => (u, v, lo, size),
            None => (
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                (0.0, 0.0),
                (0.0, 0.0),
            ),
        };
        charts.push(Chart {
            mesh: mesh_index,
            tris,
            n,
            u,
            v,
            min,
            size,
        });
    }
    charts
}

fn bounds(m: &UnwrapMesh, tris: &[u32], u: Vec3, v: Vec3) -> ((f32, f32), (f32, f32)) {
    let mut lo = (f32::INFINITY, f32::INFINITY);
    let mut hi = (f32::NEG_INFINITY, f32::NEG_INFINITY);
    for &t in tris {
        for p in tri(m, t) {
            let (a, b) = (p.dot(u), p.dot(v));
            lo = (lo.0.min(a), lo.1.min(b));
            hi = (hi.0.max(a), hi.1.max(b));
        }
    }
    (lo, hi)
}

/// The texel intervals along one side of `metres` at `density`: at least one, so that a
/// thin face still has a texel at each edge.
fn intervals(metres: f32, density: f32) -> u32 {
    ((metres * density).ceil() as u32).max(1)
}

fn layout(c: &Chart, density: f32) -> Layout {
    let max_inner = MAX_SIDE - 2 * PAD - 1;
    let along = |m: f32| -> (u32, f32) {
        let n = intervals(m, density).min(max_inner);
        let scale = if m > 1e-6 { n as f32 / m } else { 0.0 };
        (n, scale)
    };
    let (nx, sx) = along(c.size.0);
    let (ny, sy) = along(c.size.1);
    Layout {
        scale: (sx, sy),
        w: nx + 1 + 2 * PAD,
        h: ny + 1 + 2 * PAD,
        x: 0,
        y: 0,
    }
}

/// Packs the rectangles into shelves of an atlas `width` wide; gives the height.
fn pack(layouts: &mut [Layout], width: u32) -> u32 {
    let mut order: Vec<usize> = (0..layouts.len()).collect();
    order.sort_by(|&a, &b| (layouts[b].h, layouts[b].w, a).cmp(&(layouts[a].h, layouts[a].w, b)));
    let (mut x, mut y, mut shelf) = (0u32, 0u32, 0u32);
    for i in order {
        let l = &mut layouts[i];
        if x + l.w > width {
            y += shelf;
            x = 0;
            shelf = 0;
        }
        l.x = x;
        l.y = y;
        x += l.w;
        shelf = shelf.max(l.h);
    }
    y + shelf
}

/// Unwraps the meshes into one atlas of at most `max_texels` texels. If the charts need
/// more, all densities scale down.
pub fn unwrap(meshes: &[UnwrapMesh], max_texels: u64) -> Unwrapped {
    let charts: Vec<Chart> = meshes
        .iter()
        .enumerate()
        .flat_map(|(i, m)| charts_of(i, m))
        .collect();
    if charts.is_empty() {
        return Unwrapped {
            scale: 1.0,
            meshes: meshes.iter().map(|_| MeshUnwrap::default()).collect(),
            ..Unwrapped::default()
        };
    }
    let mut scale = 1.0f32;
    let (layouts, width, height) = loop {
        let mut layouts: Vec<Layout> = charts
            .iter()
            .map(|c| layout(c, meshes[c.mesh].density * scale))
            .collect();
        let area: u64 = layouts.iter().map(|l| l.w as u64 * l.h as u64).sum();
        let widest = layouts.iter().map(|l| l.w).max().unwrap_or(1);
        let width = (((area as f64 * 1.08).sqrt().ceil() as u32).max(widest))
            .next_multiple_of(64)
            .min(MAX_SIDE);
        let height = pack(&mut layouts, width).next_multiple_of(4);
        let total = width as u64 * height as u64;
        if (total <= max_texels && height <= MAX_SIDE) || scale < 0.02 {
            break (layouts, width, height.min(MAX_SIDE));
        }
        scale *= ((max_texels as f64 / total as f64).sqrt() as f32 * 0.97).min(0.95);
    };

    let (fw, fh) = (width as f32, height as f32);
    let mut out_meshes: Vec<MeshUnwrap> = meshes.iter().map(|_| MeshUnwrap::default()).collect();
    let mut texels = Vec::new();
    let mut chart_ids = vec![0u32; width as usize * height as usize];
    let mut claimed = vec![false; width as usize * height as usize];
    let mut tops = Vec::new();
    for (ci, (c, l)) in charts.iter().zip(&layouts).enumerate() {
        // A chart beyond the largest atlas keeps its triangles but gets no texels.
        let fits = l.y + l.h <= height;
        if fits && c.n.y > TOP_COS {
            tops.push(top_chart(&meshes[c.mesh], c, l, (fw, fh)));
        }
        if fits {
            let m = &meshes[c.mesh];
            let curved = c.tris.iter().any(|&t| {
                let n = face_normal(&tri(m, t));
                n.length() > 1e-12 && n.normalize().dot(c.n) < FLAT_COS
            });
            let id = (ci as u32 + 1) | if curved { CURVED } else { 0 };
            for y in l.y..l.y + l.h {
                for x in l.x..l.x + l.w {
                    chart_ids[(y * width + x) as usize] = id;
                }
            }
        }
        let m = &meshes[c.mesh];
        let out = &mut out_meshes[c.mesh];
        // New vertices of this chart, by original vertex.
        let mut local: std::collections::HashMap<u32, u32> = std::collections::HashMap::new();
        let pixel = |p: Vec3| -> (f32, f32) {
            if !fits {
                return (0.5, 0.5);
            }
            (
                (l.x + PAD) as f32 + 0.5 + (p.dot(c.u) - c.min.0) * l.scale.0,
                (l.y + PAD) as f32 + 0.5 + (p.dot(c.v) - c.min.1) * l.scale.1,
            )
        };
        let chart_first = texels.len();
        let mut centres: Vec<((f32, f32), Vec3, Vec3, f32)> = Vec::new();
        for &t in &c.tris {
            let i = t as usize * 3;
            let mut corners = [(0.0f32, 0.0f32); 3];
            for (k, corner) in corners.iter_mut().enumerate() {
                let orig = m.indices[i + k];
                let p = Vec3::from(m.positions[orig as usize]);
                let px = pixel(p);
                *corner = px;
                let new = *local.entry(orig).or_insert_with(|| {
                    out.remap.push(orig);
                    out.uvs.push([px.0 / fw, px.1 / fh]);
                    (out.remap.len() - 1) as u32
                });
                out.indices.push(new);
            }
            if fits {
                let area = 1.0 / (l.scale.0.max(1e-3) * l.scale.1.max(1e-3));
                let first = texels.len();
                rasterize(&tri(m, t), corners, width, area, &mut claimed, &mut texels);
                for texel in &mut texels[first..] {
                    texel.mesh = c.mesh as u32;
                }
                let p = tri(m, t);
                let n = face_normal(&p);
                if n.length() > 1e-12 {
                    let centroid = (p[0] + p[1] + p[2]) * (1.0 / 3.0);
                    let q = (
                        (corners[0].0 + corners[1].0 + corners[2].0) / 3.0,
                        (corners[0].1 + corners[1].1 + corners[2].1) / 3.0,
                    );
                    centres.push((q, centroid, n.normalize(), area));
                }
            }
        }
        // A chart smaller than a texel (a rim, a foot, a fold of a model) may hold no texel
        // centre: its triangles then take the texels under their centroids, so that the
        // dilation has light to fill the chart with.
        if fits && texels.len() == chart_first {
            for (q, centroid, normal, area) in centres {
                let (x, y) = (q.0.floor().max(0.0) as u32, q.1.floor().max(0.0) as u32);
                let k = (y * width + x) as usize;
                if k >= claimed.len() || claimed[k] {
                    continue;
                }
                claimed[k] = true;
                texels.push(TexelPoint {
                    x,
                    y,
                    position: (centroid + normal * 0.0).to_array(),
                    normal: normal.to_array(),
                    area,
                    mesh: c.mesh as u32,
                });
            }
        }
    }
    Unwrapped {
        width,
        height,
        scale,
        meshes: out_meshes,
        texels,
        chart_ids,
        tops,
    }
}

/// The normal of a chart that faces up: within about 5° of straight up.
const TOP_COS: f32 = 0.996;

/// The bounds and the light-map coordinates of a chart that faces up, as `pixel` in
/// [`unwrap`] gives them: (l.x + PAD + 0.5 + (p·u − min) × scale) / width, with y the
/// height of the plane.
fn top_chart(m: &UnwrapMesh, c: &Chart, l: &Layout, (fw, fh): (f32, f32)) -> TopChart {
    let (mut lo, mut hi) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
    let (mut y, mut n) = (0.0, 0.0);
    for &t in &c.tris {
        for p in tri(m, t) {
            lo = [lo[0].min(p.x), lo[1].min(p.z)];
            hi = [hi[0].max(p.x), hi[1].max(p.z)];
            y += p.y;
            n += 1.0;
        }
    }
    let y = y / n;
    let axis = |a: Vec3, min: f32, scale: f32, origin: u32, size: f32| {
        [
            a.x * scale / size,
            a.z * scale / size,
            ((origin + PAD) as f32 + 0.5 + (a.y * y - min) * scale) / size,
        ]
    };
    TopChart {
        min: lo,
        max: hi,
        y,
        uv: [
            axis(c.u, c.min.0, l.scale.0, l.x, fw),
            axis(c.v, c.min.1, l.scale.1, l.y, fh),
        ],
    }
}

/// Adds the texels whose centres lie in the triangle (with a small tolerance, so that the
/// centres on the edges of a chart count).
fn rasterize(
    p: &[Vec3; 3],
    c: [(f32, f32); 3],
    width: u32,
    area_of_texel: f32,
    claimed: &mut [bool],
    texels: &mut Vec<TexelPoint>,
) {
    let area = (c[1].0 - c[0].0) * (c[2].1 - c[0].1) - (c[2].0 - c[0].0) * (c[1].1 - c[0].1);
    let n = face_normal(p);
    if area.abs() < 1e-8 || n.length() < 1e-12 {
        return;
    }
    let normal = n.normalize();
    let centroid = (p[0] + p[1] + p[2]) * (1.0 / 3.0);
    let x0 = c
        .iter()
        .map(|q| q.0)
        .fold(f32::INFINITY, f32::min)
        .floor()
        .max(0.0) as u32;
    let x1 = c
        .iter()
        .map(|q| q.0)
        .fold(f32::NEG_INFINITY, f32::max)
        .ceil() as u32;
    let y0 = c
        .iter()
        .map(|q| q.1)
        .fold(f32::INFINITY, f32::min)
        .floor()
        .max(0.0) as u32;
    let y1 = c
        .iter()
        .map(|q| q.1)
        .fold(f32::NEG_INFINITY, f32::max)
        .ceil() as u32;
    let height = claimed.len() as u32 / width;
    // The tolerance in barycentric units: about 1/100 texel.
    let eps = -0.01 / area.abs().sqrt().max(1.0);
    for y in y0..=y1.min(height - 1) {
        for x in x0..=x1.min(width - 1) {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let w0 = ((c[1].0 - px) * (c[2].1 - py) - (c[2].0 - px) * (c[1].1 - py)) / area;
            let w1 = ((c[2].0 - px) * (c[0].1 - py) - (c[0].0 - px) * (c[2].1 - py)) / area;
            let w2 = 1.0 - w0 - w1;
            if w0 < eps || w1 < eps || w2 < eps {
                continue;
            }
            let k = (y * width + x) as usize;
            if claimed[k] {
                continue;
            }
            claimed[k] = true;
            let (w0, w1) = (w0.clamp(0.0, 1.0), w1.clamp(0.0, 1.0));
            let w2 = (1.0 - w0 - w1).max(0.0);
            let mut q = p[0] * w0 + p[1] * w1 + p[2] * w2;
            let d = centroid - q;
            let len = d.length();
            if len > 1e-9 {
                q = q + d * (INSET / len).min(1.0);
            }
            texels.push(TexelPoint {
                x,
                y,
                position: q.to_array(),
                normal: normal.to_array(),
                area: area_of_texel,
                mesh: 0,
            });
        }
    }
}

#[cfg(test)]
#[path = "unwrap_tests.rs"]
mod tests;
