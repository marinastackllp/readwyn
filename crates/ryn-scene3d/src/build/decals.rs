//! The decals of a scene (`docs/library/3d.md`, "Scene assembly"): the soft darkening
//! where the walls meet the floor, the ceiling, and each other, and the contact shadows
//! under the things.

use super::*;

impl Builder<'_> {
    /// The soft darkening where the walls meet the floor, the ceiling, and each other: the
    /// occlusion of the corners, finer than the texels of the light map of the rooms (10 cm).
    /// A strip of the contact decal on each side of each edge, 0.3 m wide, broken at the
    /// doorways (on the floor) and at the openings that reach the ceiling.
    pub(super) fn corner_decals(&mut self) {
        const WIDTH: f32 = 0.3;
        let decal = self.c.decal;
        let arch = &self.l.architecture;
        // (origin, along, across, normal, strength): `across` goes from the edge into the
        // face, `normal` out of it.
        let mut strips: Vec<(Vec3, Vec3, Vec3, Vec3, f32)> = Vec::new();
        for room in &arch.rooms {
            let (rmin, rmax) = (v(room.min), v(room.max));
            let (floor, ceiling) = (rmin.y, rmax.y);
            for wall in &arch.walls {
                let ax = wall.along_x();
                let inward = v(wall.inward);
                let (wmin, wmax) = (v(wall.min), v(wall.max));
                if wmin.y > floor + 0.1 || wmax.y < ceiling - 0.1 {
                    continue;
                }
                let (face, side) = if ax {
                    (
                        if inward.z > 0.0 { wmax.z } else { wmin.z },
                        if inward.z > 0.0 { rmin.z } else { rmax.z },
                    )
                } else {
                    (
                        if inward.x > 0.0 { wmax.x } else { wmin.x },
                        if inward.x > 0.0 { rmin.x } else { rmax.x },
                    )
                };
                if (face - side).abs() > 0.08 {
                    continue;
                }
                let (lo, hi) = if ax {
                    (wmin.x.max(rmin.x), wmax.x.min(rmax.x))
                } else {
                    (wmin.z.max(rmin.z), wmax.z.min(rmax.z))
                };
                if hi - lo < 0.2 {
                    continue;
                }
                let along = if ax {
                    Vec3::new(1.0, 0.0, 0.0)
                } else {
                    Vec3::new(0.0, 0.0, 1.0)
                };
                let at = |t: f32, y: f32| {
                    if ax {
                        Vec3::new(t, y, face)
                    } else {
                        Vec3::new(face, y, t)
                    }
                };
                let cut = |keep: &dyn Fn(&layout::Opening) -> bool| {
                    let mut gaps: Vec<(f32, f32)> = wall
                        .openings
                        .iter()
                        .filter(|o| !keep(o))
                        .map(|o| (o.from as f32, o.to as f32))
                        .collect();
                    gaps.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let mut out = Vec::new();
                    let mut t = lo;
                    for (a, b) in gaps {
                        if a > t {
                            out.push((t, a.min(hi)));
                        }
                        t = t.max(b);
                    }
                    if hi > t {
                        out.push((t, hi));
                    }
                    out.retain(|(a, b)| b - a > 0.05);
                    out
                };
                let lift = 0.0015;
                for (a, b) in cut(&|o| o.bottom as f32 > floor + 0.05) {
                    let o = at(a, floor + lift);
                    strips.push((o, along * (b - a), inward, Vec3::Y, 0.32));
                    let o = at(a, floor) + inward * lift;
                    strips.push((o, along * (b - a), Vec3::Y, inward, 0.32));
                }
                for (a, b) in cut(&|o| (o.top as f32) < ceiling - 0.05) {
                    let o = at(a, ceiling - lift);
                    strips.push((o, along * (b - a), inward, -Vec3::Y, 0.26));
                    let o = at(a, ceiling) + inward * lift;
                    strips.push((o, along * (b - a), -Vec3::Y, inward, 0.26));
                }
                let (rlo, rhi) = if ax {
                    (rmin.x, rmax.x)
                } else {
                    (rmin.z, rmax.z)
                };
                for (end, dir) in [(lo, 1.0f32), (hi, -1.0)] {
                    let corner = (end - rlo).abs() < 0.08 || (end - rhi).abs() < 0.08;
                    let solid = wall
                        .openings
                        .iter()
                        .all(|o| (o.from as f32) > end + 0.3 || (o.to as f32) < end - 0.3);
                    if corner && solid {
                        let o = at(end, floor) + inward * lift;
                        strips.push((o, Vec3::Y * (ceiling - floor), along * dir, inward, 0.26));
                    }
                }
            }
        }
        for (o, along, across, normal, strength) in strips {
            let mesh = self.meshes.get(decal, MeshLighting::Probes, 0.0, true, o);
            // The texture of the contact decal from the edge of its dark middle (u 0.725) to
            // its clear edge (u 1): a soft fall from the corner. The quad faces away from the
            // face that it lies on: `along × across` must point out of that face.
            let first = along.cross(across).dot(normal) > 0.0;
            let (u, w) = if first {
                (along, across * WIDTH)
            } else {
                (across * WIDTH, along)
            };
            let uvs = if first {
                [[0.725, 0.5], [0.725, 0.5], [1.0, 0.5], [1.0, 0.5]]
            } else {
                [[0.725, 0.5], [1.0, 0.5], [1.0, 0.5], [0.725, 0.5]]
            };
            quad(mesh, o, u, w, uvs, [strength * 1.6; 3], false);
        }
    }

    pub(super) fn contact_decals(&mut self) {
        let decal = self.c.decal;
        let contacts = std::mem::take(&mut self.contacts);
        for c in contacts {
            let on_rug = self.rugs.iter().any(|(f, half)| {
                let d = c.centre - f.origin;
                (c.centre.y - f.origin.y).abs() < 0.05
                    && d.dot(f.x).abs() < half[0]
                    && d.dot(f.z).abs() < half[1]
            });
            let lift = if on_rug { RUG + 0.0015 } else { 0.0015 };
            let f = Frame::yaw(c.centre + Vec3::new(0.0, lift, 0.0), c.yaw, 1.0);
            let (hx, hz) = (c.half[0] + c.margin, c.half[1] + c.margin);
            let corner = f.point([-hx, 0.0, hz]);
            let mesh = self
                .meshes
                .get(decal, MeshLighting::Probes, 0.0, true, c.centre);
            // The darkness of each patch: its strength, as a tint of the darkness (the red
            // channel of the texture times the tint: the decal mixes toward the material).
            quad(
                mesh,
                corner,
                f.x * (2.0 * hx),
                f.z * (-2.0 * hz),
                [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
                [(c.strength * CONTACT).clamp(0.0, 1.0) * 1.6; 3],
                false,
            );
            // A wide, faint halo around a larger thing: the light of the room that it hides
            // from the floor around it (the occlusion that the light map is too coarse for).
            if c.half[0].max(c.half[1]) > 0.06 {
                let m = (c.margin * 2.5).max(0.12);
                let (hx, hz) = (c.half[0] + m, c.half[1] + m);
                quad(
                    mesh,
                    f.point([-hx, 0.0, hz]),
                    f.x * (2.0 * hx),
                    f.z * (-2.0 * hz),
                    [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
                    [(c.strength * HALO).clamp(0.0, 1.0) * 1.6; 3],
                    false,
                );
            }
        }
        for c in std::mem::take(&mut self.wall_contacts) {
            let f = Frame::yaw(c.centre, c.yaw, 1.0);
            let f = Frame {
                origin: f.point([0.0, 0.0, 0.0015]),
                ..f
            };
            let (hx, hy) = (c.half[0] + c.margin, c.half[1] + c.margin);
            let mesh = self
                .meshes
                .get(decal, MeshLighting::Probes, 0.0, true, c.centre);
            quad(
                mesh,
                f.point([-hx, -hy, 0.0]),
                f.x * (2.0 * hx),
                f.y * (2.0 * hy),
                [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
                [(c.strength * WALL_CONTACT).clamp(0.0, 1.0) * 1.6; 3],
                false,
            );
        }
    }
}
