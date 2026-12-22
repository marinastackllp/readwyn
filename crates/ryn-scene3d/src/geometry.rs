//! The shapes of the scene: boxes with rounded edges and their own placement of the wood
//! texture, turned profiles (legs, pots, lamp shades), and copies of the photo models. The
//! meshes merge by material, by the kind of baked light, by the texels per metre of the light
//! map, and by a cell of 10 m of the floor plan ([`Key`]), so that each draw stays small
//! enough to be culled (`docs/library/3d.md`, "Scene assembly").

use std::collections::HashMap;

use ryn_render3d::math::Vec3;
use ryn_render3d::{Mesh, MeshLighting};

/// The size of a cell of the floor plan: the meshes of one material in one cell are one draw.
pub const CELL: f32 = 10.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    pub material: usize,
    pub lighting: MeshLighting,
    /// The texels per metre of the light map, in hundredths.
    pub density: u32,
    pub hidden: bool,
    pub cell: (i32, i32),
}

#[derive(Default)]
pub struct Meshes {
    map: HashMap<Key, usize>,
    pub list: Vec<Mesh>,
}

impl Meshes {
    pub fn get(
        &mut self,
        material: usize,
        lighting: MeshLighting,
        density: f32,
        hidden: bool,
        at: Vec3,
    ) -> &mut Mesh {
        let key = Key {
            material,
            lighting,
            density: (density * 100.0).round() as u32,
            hidden,
            cell: ((at.x / CELL).floor() as i32, (at.z / CELL).floor() as i32),
        };
        let i = *self.map.entry(key).or_insert_with(|| {
            self.list.push(Mesh {
                material,
                lighting,
                light_map_density: density,
                bake_hidden: hidden,
                tints: Some(Vec::new()),
                edges: Some(Vec::new()),
                ..Mesh::default()
            });
            self.list.len() - 1
        });
        &mut self.list[i]
    }

    /// Leaves out each face in a plane of the axes that lies against one of the boxes `solids`:
    /// the end of a shelf in the side of its bay, the back of a panel on a wall. No eye sees it,
    /// and each such face took a chart of the light map: in the largest halls, they were most of
    /// the map, and the light on the faces that show had a tenth of its texels.
    pub fn drop_covered(&mut self, solids: &Solids) {
        for mesh in &mut self.list {
            if mesh.lighting != MeshLighting::LightMap {
                continue;
            }
            let mut kept = vec![true; mesh.positions.len()];
            let mut rest = &mesh.indices[..];
            while rest.len() >= 6 {
                let Some(corners) = quad_of(mesh, &rest[..6]) else {
                    rest = &rest[3..];
                    continue;
                };
                let first = rest[0] as usize;
                if solids.covers(&corners, mesh.normals[first]) {
                    kept[first..first + 4].fill(false);
                }
                rest = &rest[6..];
            }
            if kept.contains(&false) {
                keep_vertices(mesh, &kept);
            }
        }
    }

    pub fn finish(self) -> Vec<Mesh> {
        self.list
            .into_iter()
            .filter(|m| !m.indices.is_empty())
            .collect()
    }
}

/// The corners of the face that the six indices `t` give, if they are those of a [`quad`].
fn quad_of(mesh: &Mesh, t: &[u32]) -> Option<[[f32; 3]; 4]> {
    let b = *t.first()?;
    if t != [b, b + 1, b + 2, b, b + 2, b + 3] {
        return None;
    }
    Some([0, 1, 2, 3].map(|k| mesh.positions[b as usize + k]))
}

/// Keeps the vertices `kept` of the mesh and the triangles between them.
fn keep_vertices(mesh: &mut Mesh, kept: &[bool]) {
    let mut to = Vec::with_capacity(kept.len());
    let mut next = 0u32;
    for k in kept {
        to.push(next);
        next += *k as u32;
    }
    fn retain<T>(list: &mut Vec<T>, kept: &[bool]) {
        let mut k = kept.iter();
        list.retain(|_| k.next().copied().unwrap_or(true));
    }
    retain(&mut mesh.positions, kept);
    retain(&mut mesh.normals, kept);
    retain(&mut mesh.uvs, kept);
    if let Some(t) = &mut mesh.tints {
        retain(t, kept);
    }
    if let Some(e) = &mut mesh.edges {
        retain(e, kept);
    }
    mesh.indices = mesh
        .indices
        .chunks_exact(3)
        .filter(|t| t.iter().all(|i| kept[*i as usize]))
        .flatten()
        .map(|i| to[*i as usize])
        .collect();
}

/// The solid boxes of a scene (the walls, the slabs, the boards), in cells on the floor.
#[derive(Default)]
pub struct Solids {
    boxes: Vec<([f32; 3], [f32; 3])>,
    cells: HashMap<(i32, i32), Vec<usize>>,
}

impl Solids {
    const CELL: f32 = 2.0;

    fn cell(v: f32) -> i32 {
        (v / Self::CELL).floor() as i32
    }

    pub fn add(&mut self, min: Vec3, max: Vec3) {
        let i = self.boxes.len();
        self.boxes.push((min.to_array(), max.to_array()));
        for x in Self::cell(min.x)..=Self::cell(max.x) {
            for z in Self::cell(min.z)..=Self::cell(max.z) {
                self.cells.entry((x, z)).or_default().push(i);
            }
        }
    }

    /// One of the boxes covers the whole face with the corners `c` and the normal `n`, to half
    /// a millimetre.
    fn covers(&self, c: &[[f32; 3]; 4], n: [f32; 3]) -> bool {
        const IN: f32 = 0.0015;
        const SLACK: f32 = 0.0005;
        let Some(axis) = (0..3).find(|&k| n[k].abs() > 0.9999) else {
            return false;
        };
        let mut lo = [0, 1, 2].map(|k| c.iter().map(|p| p[k]).fold(f32::MAX, f32::min));
        let mut hi = [0, 1, 2].map(|k| c.iter().map(|p| p[k]).fold(f32::MIN, f32::max));
        lo[axis] += n[axis] * IN;
        hi[axis] += n[axis] * IN;
        let at = (Self::cell(lo[0] + SLACK), Self::cell(lo[2] + SLACK));
        self.cells.get(&at).is_some_and(|list| {
            list.iter().any(|&i| {
                let (a, b) = &self.boxes[i];
                (0..3).all(|k| a[k] <= lo[k] + SLACK && b[k] >= hi[k] - SLACK)
            })
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Uv {
    /// Metres on each face, divided by `size`, and moved by `offset` (in texture units).
    Metres { size: f32, offset: [f32; 2] },
    /// Wood: as `Metres`, with the grain (v of the texture) along the box axis `grain`
    /// (0, 1, 2: the axes of the box), on every face that has that axis.
    Wood {
        size: f32,
        grain: usize,
        offset: [f32; 2],
    },
    /// 0 to 1 on each face, (0, 0) at the top left seen from the front, +y of the box up.
    Unit,
}

pub fn hash(seed: u32, salt: u32) -> f32 {
    let mut h = seed.wrapping_mul(0x9e37_79b9) ^ salt.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    (h & 0xff_ffff) as f32 / 16_777_216.0
}

pub fn seed_of(p: Vec3) -> u32 {
    let q = |v: f32| (v * 1000.0).round() as i64 as u64;
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for v in [q(p.x), q(p.y), q(p.z)] {
        h ^= v;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    (h ^ (h >> 32)) as u32
}

/// Adds a quad (corner `c`, edges `u` and `v`, front along u × v) with its own texture
/// coordinates (at the four corners: c, c+u, c+u+v, c+v), tint, and edges.
pub fn quad(
    mesh: &mut Mesh,
    c: Vec3,
    u: Vec3,
    v: Vec3,
    uvs: [[f32; 2]; 4],
    tint: [f32; 3],
    bevel: bool,
) {
    let n = u.cross(v).normalize().to_array();
    let base = mesh.positions.len() as u32;
    let (a, b) = (u.length(), v.length());
    let corners = [c, c + u, c + u + v, c + v];
    let edge = [[0.0, 0.0], [a, 0.0], [a, b], [0.0, b]];
    for k in 0..4 {
        mesh.positions.push(corners[k].to_array());
        mesh.normals.push(n);
        mesh.uvs.push(uvs[k]);
        if let Some(t) = &mut mesh.tints {
            t.push(tint);
        }
        if let Some(e) = &mut mesh.edges {
            e.push(if bevel {
                [edge[k][0], edge[k][1], a, b]
            } else {
                [0.0; 4]
            });
        }
    }
    mesh.indices
        .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// A [`quad`] of one tint with bands of other tints across it, in one piece, so that it is one
/// chart of the light map: the rules and the label on the spine of a book. `bands`: from and to
/// along `v` (0 to 1) and the tint, in order and apart. The texture coordinates are those of
/// [`Uv::Unit`].
pub fn banded(
    mesh: &mut Mesh,
    c: Vec3,
    u: Vec3,
    v: Vec3,
    tint: [f32; 3],
    bands: &[(f32, f32, [f32; 3])],
) {
    // The tint changes over this part of the height.
    const STEP: f32 = 0.0005;
    let n = u.cross(v).normalize().to_array();
    let (a, b) = (u.length(), v.length());
    let mut rows = vec![(0.0, tint)];
    for &(from, to, colour) in bands {
        rows.extend([
            (from - STEP, tint),
            (from, colour),
            (to, colour),
            (to + STEP, tint),
        ]);
    }
    rows.push((1.0, tint));
    let base = mesh.positions.len() as u32;
    for &(t, colour) in &rows {
        for s in [0.0f32, 1.0] {
            mesh.positions.push((c + u * s + v * t).to_array());
            mesh.normals.push(n);
            mesh.uvs.push([s, 1.0 - t]);
            if let Some(t) = &mut mesh.tints {
                t.push(colour);
            }
            if let Some(e) = &mut mesh.edges {
                e.push([a * s, b * t, a, b]);
            }
        }
    }
    for k in 0..rows.len() as u32 - 1 {
        let r = base + 2 * k;
        mesh.indices.extend([r, r + 1, r + 3, r, r + 3, r + 2]);
    }
}

/// A box around `center` with the unit axes `axes` (right-handed) and the half sizes `half`,
/// faces outward. Faces whose normal is in `skip` (±1 on an axis: `skip[axis]`) are left out,
/// for example the back of a board against a wall. 2: both faces of the axis.
#[allow(clippy::too_many_arguments)]
pub fn oriented_box(
    mesh: &mut Mesh,
    center: Vec3,
    axes: [Vec3; 3],
    half: [f32; 3],
    uv: Uv,
    tint: [f32; 3],
    bevel: bool,
    skip: [i8; 3],
) {
    for k in 0..3 {
        for s in [-1.0f32, 1.0] {
            if skip[k] == 2 || skip[k] as f32 == s {
                continue;
            }
            let (i, j) = ((k + 1) % 3, (k + 2) % 3);
            // e_i × e_j = e_k: the face +k uses (i, j), the face -k uses (j, i).
            let (ia, ib) = if s > 0.0 { (i, j) } else { (j, i) };
            let (ua, va) = (axes[ia], axes[ib]);
            let (hu, hv) = (half[ia], half[ib]);
            let c = center + axes[k] * (s * half[k]) - ua * hu - va * hv;
            let u = ua * (2.0 * hu);
            let v = va * (2.0 * hv);
            let uvs = match uv {
                Uv::Unit => {
                    // (0, 0) at the top left seen from the front, with +y of the box up.
                    [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]
                }
                Uv::Metres { size, offset } | Uv::Wood { size, offset, .. } => {
                    let grain = match uv {
                        Uv::Wood { grain, .. } => Some(grain),
                        _ => None,
                    };
                    let (lu, lv, flip) = match grain {
                        Some(g) if g == ia => (2.0 * hv, 2.0 * hu, true),
                        _ => (2.0 * hu, 2.0 * hv, false),
                    };
                    // Each face has its own part of the texture: the offset plus a step for
                    // the face, so that the faces of one board differ too.
                    let fo = [
                        offset[0] + 0.37 * k as f32 + if s > 0.0 { 0.0 } else { 0.21 },
                        offset[1] + 0.53 * k as f32,
                    ];
                    let m = |a: f32, b: f32| [fo[0] + a / size, fo[1] + b / size];
                    if flip {
                        // u of the texture along v of the face, v along u of the face.
                        [m(0.0, 0.0), m(0.0, lv), m(lu, lv), m(lu, 0.0)]
                    } else {
                        [m(0.0, 0.0), m(lu, 0.0), m(lu, lv), m(0.0, lv)]
                    }
                }
            };
            quad(mesh, c, u, v, uvs, tint, bevel);
        }
    }
}

pub fn aabb(mesh: &mut Mesh, min: Vec3, max: Vec3, uv: Uv, tint: [f32; 3], bevel: bool) {
    let c = (min + max) * 0.5;
    let h = (max - min) * 0.5;
    if h.x <= 1e-6 || h.y <= 1e-6 || h.z <= 1e-6 {
        return;
    }
    oriented_box(
        mesh,
        c,
        [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ],
        [h.x, h.y, h.z],
        uv,
        tint,
        bevel,
        [0; 3],
    );
}

pub fn longest(size: [f32; 3]) -> usize {
    if size[0] >= size[1] && size[0] >= size[2] {
        0
    } else if size[1] >= size[2] {
        1
    } else {
        2
    }
}

/// A placement of a shape: its frame and its origin. A point p of the shape goes to
/// origin + x·p.x + y·p.y + z·p.z.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub origin: Vec3,
    pub x: Vec3,
    pub y: Vec3,
    pub z: Vec3,
}

impl Frame {
    /// Turned by `yaw` about +y (a facing of the layout: local +z goes to
    /// (sin yaw, 0, cos yaw)), scaled by `scale`, at `origin`.
    pub fn yaw(origin: Vec3, yaw: f32, scale: f32) -> Frame {
        let (s, c) = yaw.sin_cos();
        Frame {
            origin,
            x: Vec3::new(c, 0.0, -s) * scale,
            y: Vec3::new(0.0, 1.0, 0.0) * scale,
            z: Vec3::new(s, 0.0, c) * scale,
        }
    }

    /// The frame turned back by `tilt` about its own x axis (the top goes back, toward -z).
    pub fn tilted(self, tilt: f32) -> Frame {
        let (s, c) = tilt.sin_cos();
        Frame {
            y: self.y * c - self.z * s,
            z: self.z * c + self.y * s,
            ..self
        }
    }

    pub fn point(&self, p: [f32; 3]) -> Vec3 {
        self.origin + self.x * p[0] + self.y * p[1] + self.z * p[2]
    }

    pub fn dir(&self, d: [f32; 3]) -> Vec3 {
        (self.x * d[0] + self.y * d[1] + self.z * d[2]).normalize()
    }
}

pub fn transformed(
    mesh: &mut Mesh,
    frame: &Frame,
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    uvs: &[[f32; 2]],
    indices: &[u32],
    tint: [f32; 3],
) {
    let base = mesh.positions.len() as u32;
    for (k, p) in positions.iter().enumerate() {
        mesh.positions.push(frame.point(*p).to_array());
        mesh.normals.push(frame.dir(normals[k]).to_array());
        mesh.uvs.push(uvs.get(k).copied().unwrap_or([0.0; 2]));
        if let Some(t) = &mut mesh.tints {
            t.push(tint);
        }
        if let Some(e) = &mut mesh.edges {
            e.push([0.0; 4]);
        }
    }
    // A mirrored frame turns the winding.
    let mirrored = frame.x.cross(frame.y).dot(frame.z) < 0.0;
    for t in indices.chunks_exact(3) {
        if mirrored {
            mesh.indices.extend([base + t[0], base + t[2], base + t[1]]);
        } else {
            mesh.indices.extend(t.iter().map(|i| base + i));
        }
    }
}

/// A surface of revolution about the local y axis through the profile points (radius,
/// height), from the bottom up, with `segments` around. `v` of the texture runs along the
/// profile in metres divided by `tex`, `u` around in metres divided by `tex`. The ends are
/// open: put a point of radius 0 at an end to close it. The normal of a point follows the
/// profile from the point before it to the point after it; a point given twice makes a
/// crease there. The turned pots and the bases of the lamps have a crease at their foot: a
/// face turned down would take the light that the floor reflects, because the irradiance
/// probes beside the foot see the floor below them, and the pot would glow where it stands.
pub fn lathe(
    mesh: &mut Mesh,
    frame: &Frame,
    profile: &[(f32, f32)],
    segments: usize,
    tex: f32,
    tint: [f32; 3],
) {
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();
    let rings = profile.len();
    let mut along = vec![0.0f32; rings];
    for i in 1..rings {
        let (dr, dy) = (
            profile[i].0 - profile[i - 1].0,
            profile[i].1 - profile[i - 1].1,
        );
        along[i] = along[i - 1] + (dr * dr + dy * dy).sqrt();
    }
    let r_max = profile.iter().map(|p| p.0).fold(0.0f32, f32::max);
    for (i, &(r, y)) in profile.iter().enumerate() {
        let prev = profile[i.saturating_sub(1)];
        let next = profile[(i + 1).min(rings - 1)];
        let (tr, ty) = (next.0 - prev.0, next.1 - prev.1);
        let len = (tr * tr + ty * ty).sqrt().max(1e-9);
        let (nr, ny) = (ty / len, -tr / len);
        for s in 0..=segments {
            let a = s as f32 / segments as f32 * std::f32::consts::TAU;
            let (sa, ca) = a.sin_cos();
            positions.push([r * ca, y, r * sa]);
            normals.push([nr * ca, ny, nr * sa]);
            uvs.push([a * r_max / tex, along[i] / tex]);
        }
    }
    let row = segments as u32 + 1;
    for i in 0..rings as u32 - 1 {
        for s in 0..segments as u32 {
            let a = i * row + s;
            let b = a + row;
            // Counter-clockwise seen from outside: the ring goes from +x toward +z.
            indices.extend([a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    transformed(mesh, frame, &positions, &normals, &uvs, &indices, tint);
}

pub fn disc(
    mesh: &mut Mesh,
    frame: &Frame,
    r: f32,
    y: f32,
    segments: usize,
    up: bool,
    tint: [f32; 3],
) {
    let mut positions = vec![[0.0, y, 0.0]];
    let mut normals = vec![[0.0, if up { 1.0 } else { -1.0 }, 0.0]];
    let mut uvs = vec![[0.5, 0.5]];
    let mut indices = Vec::new();
    for s in 0..=segments {
        let a = s as f32 / segments as f32 * std::f32::consts::TAU;
        positions.push([r * a.cos(), y, r * a.sin()]);
        normals.push(normals[0]);
        uvs.push([0.5 + 0.5 * a.cos(), 0.5 + 0.5 * a.sin()]);
        if s > 0 {
            let (p, q) = (s as u32, s as u32 + 1);
            if up {
                indices.extend([0, q, p]);
            } else {
                indices.extend([0, p, q]);
            }
        }
    }
    transformed(mesh, frame, &positions, &normals, &uvs, &indices, tint);
}

/// A board bent along `path` (its middle line), with smooth faces: half its height along `up`
/// and half its thickness `half`, and the grain of the wood along the path. `size` is the
/// length of the texture in metres.
pub fn bent_board(
    mesh: &mut Mesh,
    path: &[Vec3],
    up: Vec3,
    half: [f32; 2],
    size: f32,
    offset: [f32; 2],
    tint: [f32; 3],
) {
    let last = path.len() - 1;
    let mut run = vec![0.0f32];
    for w in path.windows(2) {
        run.push(run[run.len() - 1] + (w[1] - w[0]).length());
    }
    let sides: Vec<Vec3> = (0..=last)
        .map(|i| {
            let along = path[(i + 1).min(last)] - path[i.saturating_sub(1)];
            along.cross(up).normalize()
        })
        .collect();
    let [h, t] = half;
    // The four long faces: the corners of the profile at both edges, in units of the halves, and
    // the normal (along the side, along `up`).
    for (from, to, n) in [
        ([1.0f32, -1.0f32], [1.0f32, 1.0f32], [1.0f32, 0.0f32]),
        ([-1.0, 1.0], [-1.0, -1.0], [-1.0, 0.0]),
        ([1.0, 1.0], [-1.0, 1.0], [0.0, 1.0]),
        ([-1.0, -1.0], [1.0, -1.0], [0.0, -1.0]),
    ] {
        let width = if n[0] == 0.0 { 2.0 * t } else { 2.0 * h };
        let base = mesh.positions.len() as u32;
        for i in 0..=last {
            for (k, c) in [from, to].into_iter().enumerate() {
                let across = k as f32 * width;
                let p = path[i] + sides[i] * (c[0] * t) + up * (c[1] * h);
                mesh.positions.push(p.to_array());
                mesh.normals.push((sides[i] * n[0] + up * n[1]).to_array());
                mesh.uvs
                    .push([across / size + offset[0], run[i] / size + offset[1]]);
                if let Some(t) = &mut mesh.tints {
                    t.push(tint);
                }
                if let Some(e) = &mut mesh.edges {
                    e.push([run[i], across, run[last], width]);
                }
            }
        }
        for i in 0..last as u32 {
            let b = base + 2 * i;
            mesh.indices.extend([b, b + 2, b + 3, b, b + 3, b + 1]);
        }
    }
    for (i, s) in [(0, -1.0f32), (last, 1.0)] {
        let u = sides[i] * (-s * 2.0 * t);
        let c = path[i] - u * 0.5 - up * h;
        let uvs = [[0.0, 0.0], [0.02, 0.0], [0.02, 0.04], [0.0, 0.04]];
        quad(mesh, c, u, up * (2.0 * h), uvs, tint, true);
    }
}

/// An axis-aligned box from `min` to `max` whose faces are cut into pieces along the boxes
/// `solid` that stand in front of them. Each piece is a chart of its own in the light map, so
/// that the light of a part of a face outside the room (the end of a wall that reaches past a
/// corner) does not bleed into the part inside. The texture coordinates and the rounded edges
/// stay those of the whole face. A piece whose front lies inside such a box is left out: no
/// eye sees it, and its edge in the plane of a wall drew a bright line on the wall. A box that
/// meets the wall from behind does not cut the face: the charts of a wall differ a little in
/// tone, and the cut showed as a strip on the wall.
#[allow(clippy::too_many_arguments)]
pub fn aabb_cut(
    mesh: &mut Mesh,
    min: Vec3,
    max: Vec3,
    uv: Uv,
    tint: [f32; 3],
    bevel: bool,
    skip_axis: Option<usize>,
    solid: &[(Vec3, Vec3)],
) {
    let lo = min.to_array();
    let hi = max.to_array();
    if (0..3).any(|k| hi[k] - lo[k] <= 1e-6) {
        return;
    }
    let size = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
    // The ends of the pieces of a face along the axis `k`: those of the boxes before it.
    let stops = |k: usize, before: &[([f32; 3], [f32; 3])]| {
        let mut s = vec![lo[k]];
        s.extend(
            (before.iter())
                .flat_map(|(a, b)| [a[k], b[k]])
                .filter(|&c| c > lo[k] + 1e-4 && c < hi[k] - 1e-4),
        );
        s.push(hi[k]);
        s.sort_by(f32::total_cmp);
        s.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
        s
    };
    let unit = |k: usize| {
        let mut a = [0.0f32; 3];
        a[k] = 1.0;
        Vec3::from(a)
    };
    for k in 0..3 {
        if skip_axis == Some(k) {
            continue;
        }
        for s in [-1.0f32, 1.0] {
            let (i, j) = ((k + 1) % 3, (k + 2) % 3);
            let (ia, ib) = if s > 0.0 { (i, j) } else { (j, i) };
            let plane = if s > 0.0 { hi[k] } else { lo[k] };
            let front = plane + s * 1e-3;
            let before: Vec<([f32; 3], [f32; 3])> = (solid.iter())
                .map(|(a, b)| (a.to_array(), b.to_array()))
                .filter(|(a, b)| {
                    (front > a[k] && front < b[k])
                        && [ia, ib].iter().all(|&q| a[q] < hi[q] && b[q] > lo[q])
                })
                .collect();
            let (sa, sb) = (stops(ia, &before), stops(ib, &before));
            let (fa, fb) = (size[ia], size[ib]);
            let normal = unit(k) * s;
            let tex = |a: f32, b: f32| -> [f32; 2] {
                match uv {
                    Uv::Unit => [a / fa, 1.0 - b / fb],
                    Uv::Metres { size: t, offset }
                    | Uv::Wood {
                        size: t, offset, ..
                    } => {
                        let grain = match uv {
                            Uv::Wood { grain, .. } => Some(grain),
                            _ => None,
                        };
                        let fo = [
                            offset[0] + 0.37 * k as f32 + if s > 0.0 { 0.0 } else { 0.21 },
                            offset[1] + 0.53 * k as f32,
                        ];
                        if grain == Some(ia) {
                            [fo[0] + b / t, fo[1] + a / t]
                        } else {
                            [fo[0] + a / t, fo[1] + b / t]
                        }
                    }
                }
            };
            for wa in sa.windows(2) {
                for wb in sb.windows(2) {
                    let (a0, a1) = (wa[0] - lo[ia], wa[1] - lo[ia]);
                    let (b0, b1) = (wb[0] - lo[ib], wb[1] - lo[ib]);
                    let mut corner = [0.0f32; 3];
                    corner[k] = plane;
                    corner[ia] = wa[0];
                    corner[ib] = wb[0];
                    let c = Vec3::from(corner);
                    let (ma, mb) = ((wa[0] + wa[1]) * 0.5, (wb[0] + wb[1]) * 0.5);
                    let hidden = (before.iter())
                        .any(|(a, b)| ma > a[ia] && ma < b[ia] && mb > a[ib] && mb < b[ib]);
                    if hidden {
                        continue;
                    }
                    let u = unit(ia) * (a1 - a0);
                    let v = unit(ib) * (b1 - b0);
                    debug_assert!(u.cross(v).dot(normal) > 0.0);
                    let base = mesh.positions.len() as u32;
                    let pts = [(a0, b0), (a1, b0), (a1, b1), (a0, b1)];
                    let corners = [c, c + u, c + u + v, c + v];
                    for q in 0..4 {
                        mesh.positions.push(corners[q].to_array());
                        mesh.normals.push(normal.to_array());
                        mesh.uvs.push(tex(pts[q].0, pts[q].1));
                        if let Some(t) = &mut mesh.tints {
                            t.push(tint);
                        }
                        if let Some(e) = &mut mesh.edges {
                            e.push(if bevel {
                                [pts[q].0, pts[q].1, fa, fb]
                            } else {
                                [0.0; 4]
                            });
                        }
                    }
                    mesh.indices
                        .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "geometry_tests.rs"]
mod tests;
