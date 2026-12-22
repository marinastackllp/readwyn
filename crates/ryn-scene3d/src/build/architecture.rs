//! The architecture of a scene (`docs/library/3d.md`, "Scene assembly"): the walls, the
//! cornices, the skirtings, the slabs, the windows with their glass and casings, the
//! radiators, the doors, the flights of the stairs, and the railings.

use super::*;

/// The width of the casing of a window, and the height of its sill (the layout).
const CASING: f32 = 0.08;
const SILL: f32 = 0.035;

/// The parts of the run from `a0` to `a1` that no interval of `covered` takes.
pub(super) fn open_runs(a0: f32, a1: f32, covered: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut covered = covered.to_vec();
    covered.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = Vec::new();
    let mut at = a0;
    for (lo, hi) in covered {
        if lo > at + 0.01 {
            out.push((at, lo.min(a1)));
        }
        at = at.max(hi);
    }
    if a1 > at + 0.01 {
        out.push((at, a1));
    }
    out.retain(|(lo, hi)| hi - lo > 0.01);
    out
}

impl Builder<'_> {
    pub(super) fn architecture(&mut self) {
        let arch = &self.l.architecture;
        let boxes: Vec<(Vec3, Vec3)> = arch
            .walls
            .iter()
            .flat_map(|w| w.pieces())
            .map(|(a, b)| (v(a), v(b)))
            .collect();
        for &(min, max) in &boxes {
            self.solids.add(min, max);
            let s = seed_of(min);
            let uv = self.uv_of(self.c.plaster, [0.0; 3], s);
            let plaster = self.c.plaster;
            let density = self.room_density;
            let mesh = self.mesh(plaster, MeshLighting::LightMap, density, (min + max) * 0.5);
            let along_x = max.x - min.x >= max.z - min.z;
            let skip = Some(if along_x { 2 } else { 0 });
            geometry::aabb_cut(mesh, min, max, uv, [1.0; 3], true, skip, &boxes);
        }
        let walls = arch.walls.clone();
        for wall in &walls {
            self.wall_faces(wall, &boxes);
        }
        self.cornices();
        self.skirtings();
        for slab in &arch.slabs {
            let (mut min, mut max) = (v(slab.min), v(slab.max));
            if slab.part == Arch::Sill {
                // The sill reaches past the casing on both sides.
                let past = CASING + 0.03;
                if max.x - min.x > max.z - min.z {
                    min.x -= past;
                    max.x += past;
                } else {
                    min.z -= past;
                    max.z += past;
                }
            }
            if slab.part == Arch::Skirting {
                max.y = min.y + 0.1;
                if max.x - min.x < max.z - min.z {
                    let c = (min.x + max.x) / 2.0;
                    min.x = c - 0.009;
                    max.x = c + 0.009;
                } else {
                    let c = (min.z + max.z) / 2.0;
                    min.z = c - 0.009;
                    max.z = c + 0.009;
                }
            }
            let material = match (slab.part, slab.material) {
                (Arch::Skirting, _) => self.c.paint,
                (
                    Arch::Floor | Arch::Gallery | Arch::Landing | Arch::Bridge,
                    layout::Material::Floor,
                ) => self.c.floor,
                (_, layout::Material::Plaster) => self.c.plaster,
                (_, layout::Material::Birch) => self.c.birch,
                (_, layout::Material::Oak) => self.c.oak,
                (_, layout::Material::Floor) => self.c.floor,
            };
            let density = match slab.part {
                Arch::Surround | Arch::UpperTier | Arch::Cornice => DENSITY_BAYS,
                Arch::Skirting | Arch::Sill | Arch::WindowFrame | Arch::DoorFrame | Arch::Step => {
                    DENSITY_FURNITURE
                }
                _ => self.room_density,
            };
            if slab.part == Arch::Surround {
                self.cupboard_doors(min, max);
            }
            if material == self.c.floor && slab.part == Arch::Floor {
                let k = (hash(seed_of(min), 61) * 3.0) as usize;
                self.solids.add(min, max);
                self.floor_slab(min, max, self.c.floors[k.min(2)]);
            } else {
                self.arch_box(material, min, max, density);
            }
        }
    }

    fn cornices(&mut self) {
        let arch = &self.l.architecture;
        let mut runs: Vec<(Vec3, Vec3)> = Vec::new();
        for room in &arch.rooms {
            let (rlo, rhi) = (v(room.min), v(room.max));
            for wall in &arch.walls {
                let (lo, hi) = (v(wall.min), v(wall.max));
                if hi.y < rhi.y - 0.05 || lo.y > rhi.y {
                    continue;
                }
                let inward = v(wall.inward);
                let along_x = wall.along_x();
                let (face, a0, a1, r0, r1) = if along_x {
                    let face = if inward.z > 0.0 { hi.z } else { lo.z };
                    (face, lo.x.max(rlo.x), hi.x.min(rhi.x), rlo.z, rhi.z)
                } else {
                    let face = if inward.x > 0.0 { hi.x } else { lo.x };
                    (face, lo.z.max(rlo.z), hi.z.min(rhi.z), rlo.x, rhi.x)
                };
                if a1 - a0 < 0.3 || face < r0 - 0.02 || face > r1 + 0.02 {
                    continue;
                }
                let sign = if along_x {
                    inward.z.signum()
                } else {
                    inward.x.signum()
                };
                // Not behind a bay that reaches the ceiling: the cornice would come through its
                // back, over the things on its top shelf.
                let covered = self.bays_on(along_x, face, |b| {
                    b.origin.y + b.height() > (rhi.y - 0.07) as f64
                });
                for ((depth, height), (a0, a1)) in [(0.028f32, 0.07f32), (0.05, 0.028)]
                    .into_iter()
                    .flat_map(|s| open_runs(a0, a1, &covered).into_iter().map(move |r| (s, r)))
                {
                    let (d0, d1) = if sign > 0.0 {
                        (face, face + depth)
                    } else {
                        (face - depth, face)
                    };
                    let (y0, y1) = (rhi.y - height, rhi.y);
                    let (min, max) = if along_x {
                        (Vec3::new(a0, y0, d0), Vec3::new(a1, y1, d1))
                    } else {
                        (Vec3::new(d0, y0, a0), Vec3::new(d1, y1, a1))
                    };
                    runs.push((min, max));
                }
            }
        }
        for (min, max) in runs {
            self.arch_box(self.c.paint, min, max, DENSITY_FURNITURE);
        }
    }

    /// The parts of the wall with the face `face` that the bays which `of` takes stand
    /// against, along the wall.
    fn bays_on(
        &self,
        along_x: bool,
        face: f32,
        of: impl Fn(&layout::Bay) -> bool,
    ) -> Vec<(f32, f32)> {
        (self.l.bays.iter())
            .filter(|b| of(b))
            .filter_map(|b| {
                let (p, q) = (
                    v(b.point(0.0, 0.0, -BAY_DEPTH)),
                    v(b.point(BAY_WIDTH, 0.0, -BAY_DEPTH)),
                );
                let (pf, qf, pa, qa) = if along_x {
                    (p.z, q.z, p.x, q.x)
                } else {
                    (p.x, q.x, p.z, q.z)
                };
                let at_wall = (pf - face).abs() < 0.06 && (qf - face).abs() < 0.06;
                at_wall.then(|| (pa.min(qa), pa.max(qa)))
            })
            .collect()
    }

    /// A painted skirting of 10 cm along the foot of each wall of a room, broken at the
    /// openings and behind the bays, where the layout gives the wall no skirting.
    fn skirtings(&mut self) {
        let arch = &self.l.architecture;
        let mut runs: Vec<(Vec3, Vec3)> = Vec::new();
        for room in &arch.rooms {
            let (rlo, rhi) = (v(room.min), v(room.max));
            for wall in &arch.walls {
                let inward = v(wall.inward);
                let along_x = wall.along_x();
                let sign = if along_x {
                    inward.z.signum()
                } else {
                    inward.x.signum()
                };
                for (a, b) in wall.pieces() {
                    let (lo, hi) = (v(a), v(b));
                    if (lo.y - rlo.y).abs() > 0.03 || hi.y < rlo.y + 0.2 {
                        continue;
                    }
                    let (face, a0, a1, r0, r1) = if along_x {
                        let face = if sign > 0.0 { hi.z } else { lo.z };
                        (face, lo.x.max(rlo.x), hi.x.min(rhi.x), rlo.z, rhi.z)
                    } else {
                        let face = if sign > 0.0 { hi.x } else { lo.x };
                        (face, lo.z.max(rlo.z), hi.z.min(rhi.z), rlo.x, rhi.x)
                    };
                    if a1 - a0 < 0.1 || face < r0 - 0.02 || face > r1 + 0.02 {
                        continue;
                    }
                    let (d0, d1) = if sign > 0.0 {
                        (face, face + 0.018)
                    } else {
                        (face - 0.018, face)
                    };
                    let (y0, y1) = (rlo.y, rlo.y + 0.1);
                    let mut covered = self.bays_on(along_x, face, |b| {
                        (b.origin.y - f64::from(rlo.y)).abs() < 0.05
                    });
                    covered.extend(
                        (arch.slabs.iter())
                            .filter(|s| s.part == Arch::Skirting)
                            .map(|s| (v(s.min), v(s.max)))
                            .filter(|(lo, _)| (lo.y - rlo.y).abs() < 0.05)
                            .filter_map(|(lo, hi)| {
                                let (f0, f1, s0, s1) = if along_x {
                                    (lo.z, hi.z, lo.x, hi.x)
                                } else {
                                    (lo.x, hi.x, lo.z, hi.z)
                                };
                                (f0 - 0.03 < face && f1 + 0.03 > face && s1 - s0 > f1 - f0)
                                    .then_some((s0, s1))
                            }),
                    );
                    for (a0, a1) in open_runs(a0, a1, &covered) {
                        runs.push(if along_x {
                            (Vec3::new(a0, y0, d0), Vec3::new(a1, y1, d1))
                        } else {
                            (Vec3::new(d0, y0, a0), Vec3::new(d1, y1, a1))
                        });
                    }
                }
            }
        }
        for (min, max) in runs {
            self.arch_box(self.c.paint, min, max, DENSITY_FURNITURE);
        }
    }

    /// The two large faces of a wall, each one mesh of shared vertices around the openings,
    /// so that the light map has one chart for the whole face and no seams at the openings.
    /// A face is cut only where another wall stands in front of it: the part of a wall that
    /// reaches past a corner, outside, has its own chart, and the part behind the other wall
    /// is left out. A wall that meets it from behind does not cut it: the charts of a wall
    /// differ a little in tone, and the cut showed as a strip on the wall.
    fn wall_faces(&mut self, wall: &layout::Wall, pieces: &[(Vec3, Vec3)]) {
        let along_x = wall.along_x();
        let (lo, hi) = (v(wall.min), v(wall.max));
        let a_of = |p: Vec3| if along_x { p.x } else { p.z };
        let perp = |p: Vec3| if along_x { p.z } else { p.x };
        let mut a_stops = vec![a_of(lo), a_of(hi)];
        let mut b_stops = vec![lo.y, hi.y];
        for o in &wall.openings {
            a_stops.extend([o.from as f32, o.to as f32]);
            b_stops.extend([o.bottom as f32, o.top as f32]);
        }
        let clean = |s: &mut Vec<f32>, lo: f32, hi: f32| {
            s.retain(|&x| x >= lo - 1e-4 && x <= hi + 1e-4);
            s.sort_by(f32::total_cmp);
            s.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
        };
        clean(&mut b_stops, lo.y, hi.y);
        let solid = |a0: f32, a1: f32, b0: f32, b1: f32| {
            let (am, bm) = ((a0 + a1) / 2.0, (b0 + b1) / 2.0);
            !wall.openings.iter().any(|o| {
                am > o.from as f32 && am < o.to as f32 && bm > o.bottom as f32 && bm < o.top as f32
            })
        };
        let plaster = self.c.plaster;
        let density = self.room_density;
        let centre = (lo + hi) * 0.5;
        let s = seed_of(lo);
        let offset = [hash(s, 1) * 7.0, hash(s, 2) * 7.0];
        for front in [perp(hi), perp(lo)] {
            let normal_sign = if front == perp(hi) { 1.0f32 } else { -1.0 };
            // The walls in front of this face, as ranges along it and up.
            let before: Vec<[f32; 4]> = (pieces.iter())
                .filter(|(pa, pb)| {
                    let at = front + normal_sign * 1e-3;
                    let across = (pb.x - pa.x >= pb.z - pa.z) != along_x;
                    (across && at > perp(*pa) && at < perp(*pb))
                        && (a_of(*pb) > a_of(lo) && a_of(*pa) < a_of(hi))
                        && (pb.y > lo.y && pa.y < hi.y)
                })
                .map(|(pa, pb)| [a_of(*pa), a_of(*pb), pa.y, pb.y])
                .collect();
            let cut_stops: Vec<f32> = (before.iter())
                .flat_map(|p| [p[0], p[1]])
                .filter(|&c| c > a_of(lo) + 1e-3 && c < a_of(hi) - 1e-3)
                .collect();
            let mut a_stops = a_stops.clone();
            a_stops.extend(&cut_stops);
            clean(&mut a_stops, a_of(lo), a_of(hi));
            let is_cut = |x: f32| cut_stops.iter().any(|c| (c - x).abs() < 1e-4);
            let hidden = |a0: f32, a1: f32, b0: f32, b1: f32| {
                let am = (a0 + a1) / 2.0;
                (before.iter())
                    .any(|p| am > p[0] && am < p[1] && b0 > p[2] - 1e-3 && b1 < p[3] + 1e-3)
            };
            let mesh = self.mesh(plaster, MeshLighting::LightMap, density, centre);
            let mut ids: HashMap<(usize, usize, usize), u32> = HashMap::new();
            let n = if along_x {
                [0.0, 0.0, normal_sign]
            } else {
                [normal_sign, 0.0, 0.0]
            };
            let point = |a: f32, b: f32| {
                if along_x {
                    Vec3::new(a, b, front)
                } else {
                    Vec3::new(front, b, a)
                }
            };
            for i in 0..a_stops.len() - 1 {
                // The region of the cell: it changes at each cut, so that the vertices on a
                // cut are not shared.
                let region = a_stops[..=i].iter().filter(|&&x| is_cut(x)).count();
                for j in 0..b_stops.len() - 1 {
                    let (a0, a1, b0, b1) = (a_stops[i], a_stops[i + 1], b_stops[j], b_stops[j + 1]);
                    if !solid(a0, a1, b0, b1) || hidden(a0, a1, b0, b1) {
                        continue;
                    }
                    let mut corner = |ai: usize, bj: usize| -> u32 {
                        *ids.entry((ai, bj, region)).or_insert_with(|| {
                            let p = point(a_stops[ai], b_stops[bj]);
                            mesh.positions.push(p.to_array());
                            mesh.normals.push(n);
                            mesh.uvs.push([
                                offset[0] + a_stops[ai] / 1.6,
                                offset[1] - b_stops[bj] / 1.6,
                            ]);
                            if let Some(t) = &mut mesh.tints {
                                t.push([1.0; 3]);
                            }
                            if let Some(e) = &mut mesh.edges {
                                e.push([0.0; 4]);
                            }
                            (mesh.positions.len() - 1) as u32
                        })
                    };
                    let q = [
                        corner(i, j),
                        corner(i + 1, j),
                        corner(i + 1, j + 1),
                        corner(i, j + 1),
                    ];
                    // Counter-clockwise seen from the side of the normal.
                    let a_dir = if along_x {
                        Vec3::new(1.0, 0.0, 0.0)
                    } else {
                        Vec3::new(0.0, 0.0, 1.0)
                    };
                    let ccw = a_dir.cross(Vec3::new(0.0, 1.0, 0.0)).dot(Vec3::from(n)) > 0.0;
                    if ccw {
                        mesh.indices.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
                    } else {
                        mesh.indices.extend([q[0], q[2], q[1], q[0], q[3], q[2]]);
                    }
                }
            }
        }
    }

    fn floor_slab(&mut self, min: Vec3, max: Vec3, material: usize) {
        let size = max - min;
        let along_x = size.x >= size.z;
        let m = material;
        let density = self.room_density;
        let mesh = self.mesh(m, MeshLighting::LightMap, density, (min + max) * 0.5);
        let c = Vec3::new(min.x, max.y, max.z);
        let u = Vec3::new(size.x, 0.0, 0.0);
        let w = Vec3::new(0.0, 0.0, -size.z);
        let uv = |p: Vec3| {
            if along_x { [p.x, p.z] } else { [p.z, p.x] }
        };
        let corners = [c, c + u, c + u + w, c + w];
        quad(mesh, c, u, w, corners.map(uv), [1.0; 3], false);
        geometry::oriented_box(
            mesh,
            (min + max) * 0.5,
            [
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
            ],
            [size.x / 2.0, size.y / 2.0, size.z / 2.0],
            Uv::Metres {
                size: 1.0,
                offset: [0.0; 2],
            },
            [1.0; 3],
            false,
            [0, 1, 0],
        );
    }

    fn glass(&mut self, out: Vec3) -> usize {
        let az = out.z.atan2(out.x);
        let key = (az * 4.0 / PI).round() as i32;
        if let Some(&m) = self.glass.get(&key) {
            return m;
        }
        let dusk = self.light == Light::Dusk;
        // The part of the panorama (u from 0 to 1) that each direction shows: the trees
        // and the fields of the day, not its sun.
        // By day: the edge of a wood, with trees from a few metres to far away, heather, and
        // the sky: a view with depth. At dusk: a park in the last light.
        let targets = if dusk {
            [0.2, 0.36, 0.82, 0.95, 0.28, 0.12, 0.9, 0.42]
        } else {
            [0.33, 0.62, 0.8, 0.88, 0.3, 0.7, 0.92, 0.4]
        };
        let target_u = targets[key.rem_euclid(8) as usize];
        let turn = (target_u - 0.5) * TAU - az;
        let name = if dusk {
            "pond_bridge_night"
        } else {
            "epping_forest_02"
        };
        let texture = self
            .photo
            .then(|| self.tex.file(format!("hdri/{name}.jpg"), Kind::Color, 8192));
        let material = Material {
            base_color: [0.0; 3],
            // Old glass is not quite flat: the reflections of the lamps spread a little. At 0.1
            // the reflection of the room was a milky haze over the view.
            roughness: 0.06,
            emissive: if texture.is_none() {
                if dusk {
                    [0.02, 0.04, 0.12]
                } else {
                    [0.9, 1.1, 1.4]
                }
            } else if dusk {
                // The deep blue of the sky after sunset, as a photograph balanced for the lamps
                // shows it: the panorama of the last light, bluer.
                [0.045, 0.05, 0.05]
            } else {
                // Bright, but not so bright that the sky burns out to white.
                [1.55, 1.55, 1.55]
            },
            emissive_texture: texture,
            // At dusk the view looks over the trees to the last light of the sky: the trees stand
            // dark against it.
            view_panorama: texture.map(|_| ViewPanorama {
                turn,
                lift: if dusk { DUSK_VIEW_LIFT } else { 0.0 },
            }),
            // At dusk the view is a deep blue, a little brighter than the walls beside the
            // window, whatever the exposure; the pull of the day burnt it out to a pale blue.
            view_pull: if dusk { DUSK_VIEW_PULL } else { DAY_VIEW_PULL },
            ..Material::default()
        };
        let m = self.mats.add(&format!("glass {key}"), material);
        self.glass.insert(key, m);
        m
    }

    pub(super) fn windows(&mut self) {
        let windows = self.l.architecture.windows.clone();
        for w in &windows {
            let inward = v(w.inward).normalize();
            let up = Vec3::new(0.0, 1.0, 0.0);
            let across = up.cross(inward).normalize();
            let c = v(w.centre);
            let (hw, hh) = (w.width as f32 / 2.0, w.height as f32 / 2.0);
            let frame = 0.055;
            let depth = 0.07;
            let oak = self.c.oak;
            let axes = [across, up, inward];
            let bar = |b: &mut Self, centre: Vec3, half: [f32; 3]| {
                let s = seed_of(centre);
                let tint = b.board_tint(oak, s);
                let uv = Uv::Wood {
                    size: 1.2,
                    grain: geometry::longest(half),
                    offset: [hash(s, 1) * 5.0, hash(s, 2) * 5.0],
                };
                let mesh = b.mesh(oak, MeshLighting::LightMap, DENSITY_FURNITURE, centre);
                oriented_box(mesh, centre, axes, half, uv, tint, true, [0; 3]);
            };
            for side in [-1.0f32, 1.0] {
                bar(
                    self,
                    c + across * (side * (hw - frame / 2.0)),
                    [frame / 2.0, hh, depth / 2.0],
                );
                bar(
                    self,
                    c + up * (side * (hh - frame / 2.0)),
                    [hw - frame, frame / 2.0, depth / 2.0],
                );
            }
            let bars = w.mullions as f32;
            for k in 1..=w.mullions {
                let x = -hw + 2.0 * hw * k as f32 / (bars + 1.0);
                bar(
                    self,
                    c + across * x,
                    [0.022, hh - frame, depth / 2.0 - 0.005],
                );
            }
            for &t in &w.transoms {
                let y = -hh + t as f32;
                bar(self, c + up * y, [hw - frame, 0.022, depth / 2.0 - 0.005]);
            }
            // The glass, a little behind the middle of the frame: the bake does not see it.
            let glass = self.glass(-inward);
            let g = c - inward * 0.01;
            let corner = g - across * hw - up * hh;
            let mesh = self.meshes.get(glass, MeshLighting::Probes, 0.0, true, g);
            quad(
                mesh,
                corner,
                across * (2.0 * hw),
                up * (2.0 * hh),
                [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
                [1.0; 3],
                false,
            );
            self.window_casing(w, across, inward);
            let bottom = c.y - hh;
            let floor = self.floor_under(c);
            if bottom - floor > 0.75 && w.width > 1.0 {
                let width = (w.width as f32 * 0.7).min(1.6);
                let height = (bottom - floor - 0.25).min(0.55);
                let p = Vec3::new(c.x, floor + 0.12 + height / 2.0, c.z)
                    + inward * (w.depth as f32 / 2.0 + 0.06);
                // On the longest part of the wall under the window that no bookcase covers.
                let covered: Vec<(f32, f32)> = (self.l.architecture.furniture.iter())
                    .filter(|f| {
                        matches!(
                            f.kind,
                            FurnitureKind::Bookcase
                                | FurnitureKind::Cabinet
                                | FurnitureKind::MagazineRack
                                | FurnitureKind::Stove
                        )
                    })
                    .filter_map(|f| {
                        let d = v(f.position) - p;
                        let (sin, cos) = (f.facing as f32).sin_cos();
                        let half = |axis: Vec3| {
                            (axis.x * cos - axis.z * sin).abs() * f.size.x as f32 / 2.0
                                + (axis.x * sin + axis.z * cos).abs() * f.size.z as f32 / 2.0
                        };
                        let near = d.dot(inward).abs() < half(inward) + 0.1 && d.y.abs() < 1.5;
                        let (at, reach) = (d.dot(across), half(across) + 0.09);
                        near.then_some((at - reach, at + reach))
                    })
                    .collect();
                let free = open_runs(-width / 2.0, width / 2.0, &covered)
                    .into_iter()
                    .max_by(|a, b| (a.1 - a.0).total_cmp(&(b.1 - b.0)));
                // Not in a door opening under a high window: the plaster must stand behind it.
                if let Some((a, b)) = free.filter(|(a, b)| b - a > 0.45) {
                    let p = p + across * ((a + b) / 2.0);
                    if self.plaster_at(p - inward * 0.12) {
                        self.radiator(p, across, inward, b - a, height);
                    }
                }
            }
        }
    }

    fn plaster_at(&self, p: Vec3) -> bool {
        let p = p.to_array().map(f64::from);
        self.l
            .architecture
            .walls
            .iter()
            .flat_map(|w| w.pieces())
            .any(|(lo, hi)| {
                p[0] >= lo.x - 0.01
                    && p[0] <= hi.x + 0.01
                    && p[1] >= lo.y
                    && p[1] <= hi.y
                    && p[2] >= lo.z - 0.01
                    && p[2] <= hi.z + 0.01
            })
    }

    pub(super) fn floor_under(&self, p: Vec3) -> f32 {
        self.l
            .architecture
            .rooms
            .iter()
            .filter(|r| {
                (p.x as f64) >= r.min.x - 0.5
                    && (p.x as f64) <= r.max.x + 0.5
                    && (p.z as f64) >= r.min.z - 0.5
                    && (p.z as f64) <= r.max.z + 0.5
                    && (p.y as f64) >= r.min.y
            })
            .map(|r| r.min.y as f32)
            .fold(0.0f32, f32::max)
    }

    fn radiator(&mut self, centre: Vec3, across: Vec3, inward: Vec3, width: f32, height: f32) {
        self.mark("radiator", centre, inward.x.atan2(inward.z), width);
        let paint = self.c.paint;
        let up = Vec3::new(0.0, 1.0, 0.0);
        let seed = seed_of(centre);
        let pitch = 0.045 + 0.02 * hash(seed, 1);
        let deep = 0.035 + 0.03 * hash(seed, 2);
        let ribs = (width / pitch) as usize;
        let mesh = self.mesh(paint, MeshLighting::LightMap, DENSITY_FURNITURE, centre);
        for k in 0..ribs {
            let x = -width / 2.0 + (k as f32 + 0.5) * width / ribs as f32;
            oriented_box(
                mesh,
                centre + across * x,
                [across, up, inward],
                [pitch * 0.36, height / 2.0, deep],
                Uv::Unit,
                [1.0; 3],
                true,
                [0; 3],
            );
        }
        for y in [-1.0f32, 1.0] {
            oriented_box(
                mesh,
                centre + up * (y * (height / 2.0 - 0.02)),
                [across, up, inward],
                [width / 2.0, 0.016, deep * 0.5],
                Uv::Unit,
                [1.0; 3],
                true,
                [0; 3],
            );
        }
        let floor = self.floor_under(centre);
        let bottom = centre.y - height / 2.0;
        let small = self.c.paint_small;
        let brass = self.c.brass_satin;
        for (k, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let at = centre + across * (side * (width / 2.0 + 0.035));
            let f = Frame::yaw(Vec3::new(at.x, floor, at.z), 0.0, 1.0);
            let mesh = self.mesh(small, MeshLighting::LightMap, DENSITY_FURNITURE, at);
            lathe(
                mesh,
                &f,
                &[(0.011, 0.0), (0.011, bottom - floor + 0.04)],
                10,
                0.3,
                [1.0; 3],
            );
            oriented_box(
                mesh,
                at - across * (side * 0.02) + up * (bottom - at.y + 0.04),
                [across, up, inward],
                [0.025, 0.011, 0.011],
                Uv::Unit,
                [1.0; 3],
                false,
                [0; 3],
            );
            let mesh = self.mesh(brass, MeshLighting::LightMap, DENSITY_FURNITURE, at);
            lathe(
                mesh,
                &f,
                &[(0.02, 0.0), (0.02, 0.008), (0.012, 0.012)],
                12,
                0.3,
                [1.0; 3],
            );
            if k == (seed % 2) as usize {
                let vf = Frame::yaw(Vec3::new(at.x, bottom - 0.09, at.z), 0.0, 1.0);
                let mesh = self.mesh(brass, MeshLighting::LightMap, DENSITY_FURNITURE, at);
                lathe(
                    mesh,
                    &vf,
                    &[(0.018, 0.0), (0.018, 0.035)],
                    12,
                    0.3,
                    [1.0; 3],
                );
                let mesh = self.mesh(small, MeshLighting::LightMap, DENSITY_FURNITURE, at);
                lathe(
                    mesh,
                    &vf,
                    &[(0.024, 0.035), (0.024, 0.075), (0.016, 0.085), (0.0, 0.086)],
                    16,
                    0.3,
                    [1.0; 3],
                );
            }
            self.contacts.push(Contact {
                centre: Vec3::new(at.x, floor, at.z),
                half: [0.015, 0.015],
                yaw: 0.0,
                margin: 0.025,
                strength: 0.5,
            });
        }
        self.contacts.push(Contact {
            centre: Vec3::new(centre.x, floor, centre.z),
            half: [width / 2.0, 0.06],
            yaw: -across.z.atan2(across.x),
            margin: 0.08,
            strength: 0.35,
        });
    }

    /// A painted casing around the opening of a window on the face of its wall, as the
    /// architrave of a door: the opening reads as deep, with an edge that catches the light.
    /// Its sides stand on the sill, and a board under the sill ends it.
    fn window_casing(&mut self, w: &layout::Window, across: Vec3, inward: Vec3) {
        let c = v(w.centre);
        let wall = self.l.architecture.walls.iter().find(|wall| {
            let (lo, hi) = (v(wall.min), v(wall.max));
            c.x >= lo.x - 0.01 && c.x <= hi.x + 0.01 && c.z >= lo.z - 0.01 && c.z <= hi.z + 0.01
        });
        let Some(wall) = wall else {
            return;
        };
        let (lo, hi) = (v(wall.min), v(wall.max));
        let face = if inward.x.abs() > 0.5 {
            let x = if inward.x > 0.0 { hi.x } else { lo.x };
            Vec3::new(x, c.y, c.z)
        } else {
            let z = if inward.z > 0.0 { hi.z } else { lo.z };
            Vec3::new(c.x, c.y, z)
        };
        let (hw, hh) = (w.width as f32 / 2.0, w.height as f32 / 2.0);
        let (b, t) = (CASING, 0.022f32);
        let up = Vec3::new(0.0, 1.0, 0.0);
        let small = self.c.paint;
        let mesh = self.mesh(small, MeshLighting::LightMap, DENSITY_FURNITURE, face);
        let axes = [across, up, inward];
        for side in [-1.0f32, 1.0] {
            oriented_box(
                mesh,
                face + across * (side * (hw + b / 2.0)) + up * (b / 2.0) + inward * (t / 2.0),
                axes,
                [b / 2.0, hh + b / 2.0, t / 2.0],
                Uv::Unit,
                [1.0; 3],
                true,
                [0, 0, -1],
            );
        }
        for (y, half) in [(hh + b / 2.0, hw), (-hh - SILL - b / 2.0, hw + b)] {
            oriented_box(
                mesh,
                face + up * y + inward * (t / 2.0),
                axes,
                [half, b / 2.0, t / 2.0],
                Uv::Unit,
                [1.0; 3],
                true,
                [0, 0, -1],
            );
        }
    }

    pub(super) fn doors(&mut self) {
        let doors = self.l.architecture.doors.clone();
        for d in &doors {
            let f = Frame::yaw(v(d.position), d.facing as f32, 1.0);
            let (w, h) = (d.width as f32, d.height as f32);
            let oak = self.c.oak;
            let paint = self.c.paint;
            let leaves = if d.double { 2 } else { 1 };
            let lw = w / leaves as f32;
            for k in 0..leaves {
                let x0 = -w / 2.0 + lw * k as f32;
                let centre = f.point([x0 + lw / 2.0, h / 2.0, 0.02]);
                let s = seed_of(centre);
                let tint = self.board_tint(oak, s);
                let mesh = self.mesh(oak, MeshLighting::LightMap, DENSITY_FURNITURE, centre);
                oriented_box(
                    mesh,
                    centre,
                    [f.x, f.y, f.z],
                    [lw / 2.0 - 0.004, h / 2.0, 0.02],
                    Uv::Wood {
                        size: 1.2,
                        grain: 1,
                        offset: [hash(s, 1) * 5.0, 0.0],
                    },
                    tint,
                    true,
                    [0; 3],
                );
                for (y0, y1) in [(0.12, h * 0.45), (h * 0.52, h - 0.12)] {
                    let pc = f.point([x0 + lw / 2.0, (y0 + y1) / 2.0, 0.045]);
                    let mesh = self.mesh(oak, MeshLighting::LightMap, DENSITY_FURNITURE, pc);
                    oriented_box(
                        mesh,
                        pc,
                        [f.x, f.y, f.z],
                        [lw / 2.0 - 0.1, (y1 - y0) / 2.0, 0.006],
                        Uv::Wood {
                            size: 1.2,
                            grain: 1,
                            offset: [hash(s, 5) * 5.0, 0.3],
                        },
                        tint,
                        true,
                        [0; 3],
                    );
                }
                let hx = if k == 0 && leaves == 2 {
                    x0 + lw - 0.08
                } else {
                    x0 + 0.08
                };
                let hp = f.point([hx, 1.02, 0.07]);
                let brass = self.c.brass;
                let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, hp);
                oriented_box(
                    mesh,
                    hp,
                    [f.x, f.y, f.z],
                    [0.012, 0.07, 0.012],
                    Uv::Unit,
                    [1.0; 3],
                    true,
                    [0; 3],
                );
            }
            let mesh_at = f.point([0.0, h / 2.0, 0.0]);
            let mesh = self.mesh(paint, MeshLighting::LightMap, DENSITY_FURNITURE, mesh_at);
            for side in [-1.0f32, 1.0] {
                let p = f.point([side * (w / 2.0 + 0.035), h / 2.0 + 0.035, 0.012]);
                oriented_box(
                    mesh,
                    p,
                    [f.x, f.y, f.z],
                    [0.035, h / 2.0 + 0.035, 0.012],
                    Uv::Unit,
                    [1.0; 3],
                    true,
                    [0; 3],
                );
            }
            let p = f.point([0.0, h + 0.035, 0.012]);
            oriented_box(
                mesh,
                p,
                [f.x, f.y, f.z],
                [w / 2.0, 0.035, 0.012],
                Uv::Unit,
                [1.0; 3],
                true,
                [0; 3],
            );
        }
    }

    pub(super) fn flights(&mut self) {
        let flights = self.l.architecture.flights.clone();
        for flight in &flights {
            for k in 0..flight.steps {
                let z0 = if flight.climbs > 0.0 {
                    flight.min.z + k as f64 * flight.going
                } else {
                    flight.max.z - (k + 1) as f64 * flight.going
                };
                let top = (flight.foot + (k + 1) as f64 * flight.rise) as f32;
                let (x0, x1) = (flight.min.x as f32, flight.max.x as f32);
                let (z0, z1) = (z0 as f32, (z0 + flight.going) as f32);
                self.arch_box(
                    self.c.plaster,
                    Vec3::new(x0 + 0.01, flight.foot as f32, z0 + 0.01),
                    Vec3::new(x1 - 0.01, top - 0.03, z1 - 0.01),
                    DENSITY_FURNITURE,
                );
                let nose = 0.02 * flight.climbs as f32;
                let (t0, t1) = if nose > 0.0 {
                    (z0 - nose, z1)
                } else {
                    (z0, z1 - nose)
                };
                self.arch_box(
                    self.c.oak,
                    Vec3::new(x0, top - 0.03, t0),
                    Vec3::new(x1, top, t1),
                    DENSITY_FURNITURE,
                );
            }
        }
    }

    pub(super) fn railings(&mut self) {
        let railings = self.l.architecture.railings.clone();
        for r in &railings {
            let (a, b) = (v(r.from), v(r.to));
            let h = r.height as f32;
            let d = b - a;
            let len = d.length();
            if len < 1e-3 {
                continue;
            }
            let dir = d * (1.0 / len);
            let up = Vec3::new(0.0, 1.0, 0.0);
            let side = dir.cross(up).normalize();
            let mid = (a + b) * 0.5 + up * (h - 0.025);
            let s = seed_of(mid);
            let tint = self.board_tint(self.c.oak, s);
            let oak = self.c.oak;
            let mesh = self.mesh(oak, MeshLighting::LightMap, DENSITY_FURNITURE, mid);
            oriented_box(
                mesh,
                mid,
                [dir, up, dir.cross(up).normalize()],
                [len / 2.0, 0.025, 0.03],
                Uv::Wood {
                    size: 1.2,
                    grain: 0,
                    offset: [hash(s, 1) * 5.0, 0.0],
                },
                tint,
                true,
                [0; 3],
            );
            let _ = side;
            let n = (len / 0.12).ceil().max(1.0) as usize;
            let brass = self.c.brass;
            for k in 0..=n {
                let p = a + dir * (len * k as f32 / n as f32);
                let f = Frame::yaw(p, 0.0, 1.0);
                let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, p);
                lathe(
                    mesh,
                    &f,
                    &[(0.008, 0.0), (0.008, h - 0.05)],
                    6,
                    0.2,
                    [1.0; 3],
                );
            }
        }
    }
}
