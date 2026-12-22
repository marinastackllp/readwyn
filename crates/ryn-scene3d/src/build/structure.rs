//! The built details of the grand hall (`docs/library/3d.md`, "Materials and models"): the
//! strings, the balustrades, and the handrails of the stair, the wall under it; the joists,
//! and the downlights under the galleries; the treatments of
//! the doorways of the rooms; the oak wainscot and the picture rail of the hall walls; and
//! the sockets and vents
//! of the walls.

use super::*;

/// A box with the axes `along` (any direction), up (+y, so that its ends are plumb), and
/// `across` (horizontal): a sloped board of a stair.
fn sloped(
    mesh: &mut Mesh,
    centre: Vec3,
    along: Vec3,
    across: Vec3,
    half: [f32; 3],
    tint: [f32; 3],
) {
    let up = Vec3::new(0.0, 1.0, 0.0);
    // The box axes must be right-handed for the faces to point out.
    let axes = if across.cross(up).dot(along) > 0.0 {
        [across, up, along]
    } else {
        [across * -1.0, up, along]
    };
    oriented_box(
        mesh,
        centre,
        axes,
        half,
        Uv::Wood {
            size: 1.2,
            grain: 2,
            offset: [0.0; 2],
        },
        tint,
        false,
        [0; 3],
    );
}

impl Builder<'_> {
    pub(super) fn stair_details(&mut self) {
        let flights = self.l.architecture.flights.clone();
        let oak = self.c.oak;
        let brass = self.c.brass;
        for fl in &flights {
            let c = fl.climbs as f32;
            let (x0, x1) = (fl.min.x as f32, fl.max.x as f32);
            let (foot, rise, going) = (fl.foot as f32, fl.rise as f32, fl.going as f32);
            let steps = fl.steps as f32;
            let z_foot = if c > 0.0 {
                fl.min.z as f32
            } else {
                fl.max.z as f32
            };
            let n0 = Vec3::new(0.0, foot + rise, z_foot);
            let n1 = Vec3::new(0.0, foot + steps * rise, z_foot + c * (steps - 1.0) * going);
            let along = (n1 - n0).normalize();
            let s0 = n0 - along * (going * 1.2 / along.z.abs().max(0.1));
            let s1 = n1 + along * (going / along.z.abs().max(0.1));
            let len = (s1 - s0).length();
            // The side toward the middle of the hall (x = 0) is the wall between the flights.
            let (inner, outer, out_dir) = if x0.abs() < x1.abs() {
                (x0, x1, 1.0)
            } else {
                (x1, x0, -1.0)
            };
            let across = Vec3::new(1.0, 0.0, 0.0);
            let tint = self.board_tint(oak, seed_of(Vec3::new(x0, foot, z_foot)));
            for (x, w) in [
                (outer + out_dir * 0.02, 0.02),
                // On the flight, not in the wall beside it: only its foot showed there.
                (inner + out_dir * 0.018, 0.018),
            ] {
                let mid = (s0 + s1) * 0.5 + Vec3::new(x, -0.1, 0.0);
                let mesh = self.mesh(oak, MeshLighting::LightMap, DENSITY_FURNITURE, mid);
                sloped(mesh, mid, along, across, [w, 0.16, len / 2.0], tint);
            }
            let xr = outer + out_dir * 0.02;
            let rail0 = n0 + Vec3::new(xr, 0.9, 0.0);
            let rail1 = n1 + Vec3::new(xr, 0.9, 0.0);
            let rmid = (rail0 + rail1) * 0.5;
            let rlen = (rail1 - rail0).length() + 0.25;
            let mesh = self.mesh(oak, MeshLighting::LightMap, DENSITY_FURNITURE, rmid);
            sloped(mesh, rmid, along, across, [0.03, 0.028, rlen / 2.0], tint);
            let count = (steps * 2.0) as usize;
            for k in 0..count {
                let t = (k as f32 + 0.5) / count as f32;
                let at = n0 + (n1 - n0) * t + Vec3::new(xr, 0.06, 0.0);
                let top = at.y + 0.84 - 0.06;
                let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, at);
                lathe(
                    mesh,
                    &Frame::yaw(at, 0.0, 1.0),
                    &[(0.009, 0.0), (0.009, top - at.y)],
                    6,
                    0.2,
                    [1.0; 3],
                );
            }
            let post = Vec3::new(xr, foot, z_foot - c * 0.12);
            self.wood_part(
                &Frame::yaw(post, 0.0, 1.0),
                oak,
                [0.0, 0.55, 0.0],
                [0.045, 0.55, 0.045],
            );
            let xw = inner + out_dir * 0.075;
            let h0 = n0 + Vec3::new(xw, 0.88, 0.0) - along * 0.25;
            let h1 = n1 + Vec3::new(xw, 0.88, 0.0) + along * 0.25;
            let hf = Frame {
                origin: h0,
                x: across,
                y: (h1 - h0).normalize(),
                z: across.cross((h1 - h0).normalize()),
            };
            let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, (h0 + h1) * 0.5);
            lathe(
                mesh,
                &hf,
                &[
                    (0.0, -0.02),
                    (0.02, 0.0),
                    (0.02, (h1 - h0).length()),
                    (0.0, (h1 - h0).length() + 0.02),
                ],
                10,
                0.2,
                [1.0; 3],
            );
            let brackets = ((h1 - h0).length() / 1.3).ceil() as usize;
            for k in 0..=brackets {
                let p = h0 + (h1 - h0) * (0.08 + 0.84 * k as f32 / brackets as f32);
                let wall = Vec3::new(inner + out_dir * 0.002, p.y - 0.05, p.z);
                let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, p);
                oriented_box(
                    mesh,
                    (p + wall) * 0.5 - Vec3::new(0.0, 0.02, 0.0),
                    [across, Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0)],
                    [((p.x - wall.x).abs() / 2.0).max(0.01), 0.008, 0.008],
                    Uv::Unit,
                    [1.0; 3],
                    false,
                    [0; 3],
                );
            }
            // Under a flight that starts from the landing over the ground floor: a plaster
            // wall on its open side and across its end, so that the space under the stair is a
            // closed cupboard, not a gap under floating steps. The wall across the end reaches
            // up to the last step in one piece: with a joint at the landing, its two parts
            // had two tones.
            if fl.foot > 0.5 && fl.foot < 3.0 {
                let plaster = self.c.plaster;
                let (z_lo, z_hi) = (fl.min.z as f32, fl.max.z as f32);
                let (xa, xb) = if out_dir > 0.0 {
                    (outer, outer + 0.12)
                } else {
                    (outer - 0.12, outer)
                };
                self.arch_box(
                    plaster,
                    Vec3::new(xa, 0.0, z_lo),
                    Vec3::new(xb, foot, z_hi),
                    self.room_density,
                );
                let (za, zb) = if c < 0.0 {
                    (z_lo, z_lo + 0.12)
                } else {
                    (z_hi - 0.12, z_hi)
                };
                let (ia, ib) = if out_dir > 0.0 {
                    (inner, xa)
                } else {
                    (xb, inner)
                };
                self.arch_box(
                    plaster,
                    Vec3::new(ia, 0.0, za),
                    Vec3::new(ib, foot + steps * rise - 0.03, zb),
                    self.room_density,
                );
            }
        }
    }

    /// Under the galleries: oak joists every 1.2 m between the beams at the partitions, and a
    /// recessed downlight between every second pair. The oak fascia has no moulding: a
    /// moulding that touched its face made that face black in the bake, whatever its
    /// light-map density.
    pub(super) fn gallery_details(&mut self) {
        let slabs = self.l.architecture.slabs.clone();
        let oak = self.c.oak;
        // The joists end behind an edge beam under the fascia: without it, their cut ends
        // stood free in the air at the open edge of a gallery.
        let has_joists = slabs.iter().any(|s| s.part == Arch::Joist);
        let mut beams: Vec<(Vec3, Vec3)> = Vec::new();
        for s in slabs.iter().filter(|_| has_joists) {
            let (lo, hi) = (v(s.min), v(s.max));
            if s.part == Arch::Fascia {
                beams.push((
                    Vec3::new(lo.x, lo.y - 0.24, lo.z),
                    Vec3::new(hi.x, lo.y, hi.z),
                ));
            } else if s.part == Arch::Bridge && s.material == layout::Material::Plaster {
                beams.push((
                    Vec3::new(lo.x, lo.y - 0.18, hi.z),
                    Vec3::new(hi.x, lo.y, hi.z + 0.035),
                ));
                // The galleries have no fascia where the bridge meets them.
                for (a, b) in [(lo.x - 0.035, lo.x), (hi.x, hi.x + 0.035)] {
                    beams.push((Vec3::new(a, lo.y - 0.24, lo.z), Vec3::new(b, lo.y, hi.z)));
                }
            }
        }
        for (lo, hi) in beams {
            self.arch_box(oak, lo, hi, DENSITY_FURNITURE);
        }
        let joists: Vec<f32> = slabs
            .iter()
            .filter(|s| s.part == Arch::Joist)
            .map(|s| ((s.min.z + s.max.z) / 2.0) as f32)
            .collect();
        for s in slabs
            .iter()
            .filter(|s| s.part == Arch::Gallery && s.material == layout::Material::Plaster)
        {
            let (lo, hi) = (v(s.min), v(s.max));
            if hi.z - lo.z < hi.x - lo.x {
                continue;
            }
            let mut z = lo.z + 0.6;
            let mut k = 0;
            while z < hi.z - 0.3 {
                if joists.iter().all(|j| (j - z).abs() > 0.35) {
                    self.arch_box(
                        oak,
                        Vec3::new(lo.x, lo.y - 0.16, z - 0.05),
                        Vec3::new(hi.x, lo.y, z + 0.05),
                        DENSITY_FURNITURE,
                    );
                    if k % 2 == 1 {
                        let c = Vec3::new((lo.x + hi.x) / 2.0, lo.y, z - 0.6);
                        let f = Frame::yaw(c, 0.0, 1.0);
                        let brass = self.c.brass;
                        let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, c);
                        lathe(
                            mesh,
                            &f,
                            &[(0.07, 0.0), (0.07, -0.006), (0.05, -0.006), (0.05, 0.0)],
                            16,
                            0.2,
                            [1.0; 3],
                        );
                        let paint = self.c.paint_small;
                        let mesh = self.mesh(paint, MeshLighting::Probes, 0.0, c);
                        disc(mesh, &f, 0.05, -0.002, 16, false, [1.1; 3]);
                    }
                }
                z += 1.2;
                k += 1;
            }
        }
        for s in slabs
            .iter()
            .filter(|s| s.part == Arch::Bridge && s.material == layout::Material::Plaster)
        {
            let (lo, hi) = (v(s.min), v(s.max));
            let mut x = lo.x + 0.6;
            while x < hi.x - 0.3 {
                self.arch_box(
                    oak,
                    Vec3::new(x - 0.05, lo.y - 0.16, lo.z),
                    Vec3::new(x + 0.05, lo.y, hi.z),
                    DENSITY_FURNITURE,
                );
                x += 1.2;
            }
        }
    }

    pub(super) fn doorways(&mut self) {
        let walls = self.l.architecture.walls.clone();
        let Some(hall) = self
            .l
            .architecture
            .rooms
            .iter()
            .find(|r| r.kind == layout::RoomKind::Hall)
        else {
            return;
        };
        let (hx0, hx1) = (hall.min.x as f32, hall.max.x as f32);
        let oak = self.c.oak;
        for wall in walls.iter().filter(|w| !w.along_x()) {
            let inward = v(wall.inward);
            let (lo, hi) = (v(wall.min), v(wall.max));
            let (face, out) = if inward.x < 0.0 {
                (lo.x, -1.0f32)
            } else {
                (hi.x, 1.0)
            };
            if !((face - hx0).abs() < 0.05 || (face - hx1).abs() < 0.05) {
                continue;
            }
            let mut openings: Vec<_> = wall
                .openings
                .iter()
                .filter(|o| o.kind == layout::OpeningKind::Doorway)
                .collect();
            if openings.is_empty() {
                continue;
            }
            openings.sort_by(|a, b| a.from.total_cmp(&b.from));
            let mut last = usize::MAX;
            for (i, o) in openings.iter().enumerate() {
                let (z0, z1, top, bottom) =
                    (o.from as f32, o.to as f32, o.top as f32, o.bottom as f32);
                let seed = seed_of(Vec3::new(face, bottom, z0));
                let mut kind = ((hash(seed, 1) * 4.0) as usize + i) % 4;
                if kind == last {
                    kind = (kind + 1) % 4;
                }
                last = kind;
                // A threshold over the top of the wall under an upper doorway: the plaster
                // showed as a white strip across the floor.
                if bottom > 0.5 {
                    self.arch_box(
                        oak,
                        Vec3::new(lo.x, bottom, z0),
                        Vec3::new(hi.x, bottom + 0.012, z1),
                        DENSITY_FURNITURE,
                    );
                }
                let (wood, tone) = [(oak, [1.0; 3]), (self.c.paint, [1.0; 3]), (oak, WALNUT)]
                    [(hash(seed, 6) * 3.0) as usize % 3];
                let board = |b: &mut Self, za: f32, zb: f32, ya: f32, yb: f32, d0: f32, d1: f32| {
                    let (xa, xb) = (face + out * d0, face + out * d1);
                    b.arch_box_tinted(
                        wood,
                        Vec3::new(xa.min(xb), ya, za),
                        Vec3::new(xa.max(xb), yb, zb),
                        DENSITY_FURNITURE,
                        tone,
                    );
                };
                match kind {
                    1 => {
                        let k = 0.18 + 0.06 * hash(seed, 2);
                        board(self, z0 - 0.1, z1 + 0.1, top, top + k, 0.0, 0.03);
                        board(
                            self,
                            z0 - 0.16,
                            z1 + 0.16,
                            top + k,
                            top + k + 0.04,
                            0.0,
                            0.075,
                        );
                        board(
                            self,
                            z0 - 0.12,
                            z1 + 0.12,
                            top + k - 0.02,
                            top + k,
                            0.0,
                            0.05,
                        );
                    }
                    2 => {
                        let t = top - 0.55 - 0.1 * hash(seed, 3);
                        let depth = (hi.x - lo.x).abs();
                        let (xa, xb) = (lo.x.min(hi.x) + 0.02, lo.x.max(hi.x) - 0.02);
                        let _ = depth;
                        self.arch_box(
                            oak,
                            Vec3::new(xa, t, z0),
                            Vec3::new(xb, t + 0.09, z1),
                            DENSITY_FURNITURE,
                        );
                        let bars = 3 + (hash(seed, 4) * 2.0) as usize;
                        for k in 1..=bars {
                            let z = z0 + (z1 - z0) * k as f32 / (bars + 1) as f32;
                            let (xc, half) = ((xa + xb) / 2.0, 0.025);
                            self.arch_box(
                                oak,
                                Vec3::new(xc - half, t + 0.09, z - 0.02),
                                Vec3::new(xc + half, top, z + 0.02),
                                DENSITY_FURNITURE,
                            );
                        }
                    }
                    3 => {
                        let w = 0.12 + 0.04 * hash(seed, 5);
                        board(self, z0 - w, z0, bottom + 0.1, top + w, 0.0, 0.025);
                        board(self, z1, z1 + w, bottom + 0.1, top + w, 0.0, 0.025);
                        board(self, z0, z1, top, top + w, 0.0, 0.025);
                        board(self, z0 - w - 0.01, z0, bottom, bottom + 0.16, 0.0, 0.035);
                        board(self, z1, z1 + w + 0.01, bottom, bottom + 0.16, 0.0, 0.035);
                    }
                    _ => {}
                }
            }
        }
    }

    /// An oak wainscot along the walls of the hall and of the galleries, between the openings:
    /// a panel to 0.95 m with stiles every 0.6 m and a rail on top, over a painted skirting on
    /// the galleries (the ground floor has one already).
    pub(super) fn wainscot(&mut self) {
        let arch = &self.l.architecture;
        let Some(hall) = arch.rooms.iter().find(|r| r.kind == layout::RoomKind::Hall) else {
            return;
        };
        let (hx0, hx1) = (hall.min.x as f32, hall.max.x as f32);
        let mut levels = vec![hall.min.y as f32];
        for s in arch
            .slabs
            .iter()
            .filter(|s| s.part == Arch::Gallery && s.material == layout::Material::Floor)
        {
            levels.push(s.max.y as f32);
        }
        let mut runs: Vec<(f32, f32, f32, f32, f32)> = Vec::new(); // face, out, z0, z1, floor
        for wall in arch.walls.iter().filter(|w| !w.along_x()) {
            let inward = v(wall.inward);
            let (lo, hi) = (v(wall.min), v(wall.max));
            let (face, out) = if inward.x < 0.0 {
                (lo.x, -1.0f32)
            } else {
                (hi.x, 1.0)
            };
            if !((face - hx0).abs() < 0.05 || (face - hx1).abs() < 0.05) {
                continue;
            }
            for (a, b) in wall.pieces() {
                let (pa, pb) = (v(a), v(b));
                if pb.y - pa.y < 2.0
                    || pb.z - pa.z < 0.6
                    || levels.iter().all(|l| (l - pa.y).abs() > 0.05)
                {
                    continue;
                }
                runs.push((face, out, pa.z, pb.z, pa.y));
            }
        }
        let oak = self.c.oak;
        let paint = self.c.paint;
        for (face, out, z0, z1, y) in runs {
            let skirting = y > 0.5;
            let x = |d: f32| face + out * d;
            let bx = |d0: f32, d1: f32| (x(d0).min(x(d1)), x(d0).max(x(d1)));
            if skirting {
                let (a, b) = bx(0.0, 0.018);
                self.arch_box(
                    paint,
                    Vec3::new(a, y, z0),
                    Vec3::new(b, y + 0.1, z1),
                    DENSITY_FURNITURE,
                );
            }
            let (a, b) = bx(0.0, 0.012);
            self.arch_box(
                oak,
                Vec3::new(a, y + 0.1, z0 + 0.02),
                Vec3::new(b, y + 0.95, z1 - 0.02),
                DENSITY_FURNITURE,
            );
            let (a, b) = bx(0.0, 0.032);
            self.arch_box(
                oak,
                Vec3::new(a, y + 0.95, z0),
                Vec3::new(b, y + 0.99, z1),
                DENSITY_FURNITURE,
            );
            let count = ((z1 - z0) / 0.6).round().max(1.0) as usize;
            let (a, b) = bx(0.012, 0.022);
            for k in 0..=count {
                let z = z0 + 0.04 + (z1 - z0 - 0.08) * k as f32 / count as f32;
                self.arch_box(
                    oak,
                    Vec3::new(a, y + 0.1, z - 0.03),
                    Vec3::new(b, y + 0.95, z + 0.03),
                    DENSITY_FURNITURE,
                );
            }
            let (a, b) = bx(0.012, 0.02);
            self.arch_box(
                oak,
                Vec3::new(a, y + 0.1, z0 + 0.02),
                Vec3::new(b, y + 0.16, z1 - 0.02),
                DENSITY_FURNITURE,
            );
            let (a, b) = bx(0.0, 0.025);
            self.arch_box(
                oak,
                Vec3::new(a, y + 2.93, z0),
                Vec3::new(b, y + 2.97, z1),
                DENSITY_FURNITURE,
            );
            if z1 - z0 > 1.5 {
                let seed = seed_of(Vec3::new(face, y, z0));
                let z = if hash(seed, 1) < 0.5 {
                    z0 + 0.35
                } else {
                    z1 - 0.35
                };
                self.socket(Vec3::new(x(0.012), y + 0.3, z), out, true);
            }
        }
        for room in arch.rooms.iter().filter(|r| {
            matches!(
                r.kind,
                layout::RoomKind::BookRoom(_) | layout::RoomKind::ReadingRoom(_)
            )
        }) {
            let (lo, hi) = (v(room.min), v(room.max));
            let front_left = lo.x.abs() < hi.x.abs();
            let (face, out) = if front_left {
                (lo.x, 1.0f32)
            } else {
                (hi.x, -1.0)
            };
            let zc = (lo.z + hi.z) / 2.0;
            let seed = seed_of(lo);
            let side = if hash(seed, 2) < 0.5 { 1.0 } else { -1.0 };
            self.socket(
                Vec3::new(face + out * 0.002, lo.y + 0.3, zc + side * 2.25),
                out,
                true,
            );
            self.vent(
                Vec3::new(face + out * 0.002, hi.y - 0.45, zc - side * 2.6),
                out,
            );
        }
    }

    pub(super) fn traffic_wear(&mut self) {
        let arch = &self.l.architecture;
        let Some(hall) = arch.rooms.iter().find(|r| r.kind == layout::RoomKind::Hall) else {
            return;
        };
        let (n, z0, z1) = (hall.max.x as f32, hall.min.z as f32, hall.max.z as f32);
        let floors = 1 + arch
            .slabs
            .iter()
            .filter(|s| s.part == Arch::Gallery && s.material == layout::Material::Floor)
            .map(|s| (s.max.y * 10.0).round() as i64)
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        let aisle = if floors > 1 { n - 1.7 } else { n - 1.0 };
        let run_end = arch
            .walls
            .iter()
            .flat_map(|w| w.openings.iter())
            .filter(|o| o.kind == layout::OpeningKind::Doorway)
            .map(|o| o.to as f32)
            .fold(0.0f32, f32::max);
        // (centre x, y, centre z, half width across, half length along z)
        let mut patches: Vec<(f32, f32, f32, f32, f32)> = Vec::new();
        let mut lane = |x: f32, y: f32, za: f32, zb: f32, width: f32| {
            let mut z = za;
            let mut k = 0u32;
            while z < zb {
                let seed = seed_of(Vec3::new(x, y, z));
                let len = 2.2 + 1.6 * hash(seed, 1);
                let w = width * (0.75 + 0.5 * hash(seed, 2));
                let dx = (hash(seed, 3) - 0.5) * 0.35;
                patches.push((x + dx, y, z + len / 2.0, w / 2.0, len / 2.0));
                z += len * (0.6 + 0.2 * hash(seed, 4));
                k += 1;
            }
            let _ = k;
        };
        for s in [-1.0f32, 1.0] {
            lane(s * aisle, 0.0, z0 + 1.5, run_end, 1.1);
            for f in 1..floors {
                lane(s * (n - 1.7), f as f32 * 4.8, z0 + 0.6, z1 - 0.6, 1.2);
            }
        }
        lane(0.0, 0.0, z0 + 0.2, z0 + 3.0, 1.4);
        let mouths: Vec<(f32, f32, f32)> = arch
            .walls
            .iter()
            .filter(|w| !w.along_x())
            .flat_map(|w| {
                let x = if w.inward.x < 0.0 { w.min.x } else { w.max.x } as f32;
                w.openings
                    .iter()
                    .filter(|o| o.kind == layout::OpeningKind::Doorway)
                    .map(move |o| (x, o.bottom as f32, ((o.from + o.to) / 2.0) as f32))
                    .collect::<Vec<_>>()
            })
            .collect();
        for (x, y, z) in mouths {
            if (x.abs() - n).abs() > 0.05 {
                continue;
            }
            let reach = if floors > 1 { 1.9 } else { 1.2 };
            let seed = seed_of(Vec3::new(x, y, z));
            patches.push((
                x - x.signum() * reach / 2.0,
                y,
                z,
                reach / 2.0 + 0.2,
                0.7 + 0.3 * hash(seed, 5),
            ));
        }
        let decal = self.c.decal;
        for (x, y, z, hw, hl) in patches {
            let c = Vec3::new(x, y + 0.0013, z);
            let on_rug = self.rugs.iter().any(|(f, half)| {
                let d = c - f.origin;
                (c.y - f.origin.y).abs() < 0.05
                    && d.dot(f.x).abs() < half[0] + hw
                    && d.dot(f.z).abs() < half[1] + hl
            });
            if on_rug {
                continue;
            }
            let seed = seed_of(c);
            let strength = 0.07 + 0.06 * hash(seed, 6);
            let mesh = self.meshes.get(decal, MeshLighting::Probes, 0.0, true, c);
            quad(
                mesh,
                Vec3::new(x - hw, c.y, z + hl),
                Vec3::new(2.0 * hw, 0.0, 0.0),
                Vec3::new(0.0, 0.0, -2.0 * hl),
                [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
                [strength; 3],
                false,
            );
        }
    }

    /// A white socket on a wall at `p` (`out` along x: the direction out of the wall).
    fn socket(&mut self, p: Vec3, out: f32, along_z: bool) {
        let paint = self.c.paint_small;
        let n = Vec3::new(out, 0.0, 0.0);
        let side = if along_z {
            Vec3::new(0.0, 0.0, 1.0)
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        };
        let mesh = self.mesh(paint, MeshLighting::Probes, 0.0, p);
        let axes = if side.cross(Vec3::new(0.0, 1.0, 0.0)).dot(n) > 0.0 {
            [side, Vec3::new(0.0, 1.0, 0.0), n]
        } else {
            [side * -1.0, Vec3::new(0.0, 1.0, 0.0), n]
        };
        oriented_box(
            mesh,
            p + n * 0.005,
            axes,
            [0.04, 0.04, 0.005],
            Uv::Unit,
            [1.0; 3],
            true,
            [0; 3],
        );
        let black = self.c.black;
        let mesh = self.mesh(black, MeshLighting::Probes, 0.0, p);
        for dz in [-0.01f32, 0.01] {
            oriented_box(
                mesh,
                p + n * 0.0105 + axes[0] * dz,
                axes,
                [0.0025, 0.006, 0.0006],
                Uv::Unit,
                [1.0; 3],
                false,
                [0; 3],
            );
        }
    }

    fn vent(&mut self, p: Vec3, out: f32) {
        let paint = self.c.paint_small;
        let n = Vec3::new(out, 0.0, 0.0);
        let side = Vec3::new(0.0, 0.0, 1.0);
        let axes = if side.cross(Vec3::new(0.0, 1.0, 0.0)).dot(n) > 0.0 {
            [side, Vec3::new(0.0, 1.0, 0.0), n]
        } else {
            [side * -1.0, Vec3::new(0.0, 1.0, 0.0), n]
        };
        let mesh = self.mesh(paint, MeshLighting::Probes, 0.0, p);
        oriented_box(
            mesh,
            p + n * 0.006,
            axes,
            [0.22, 0.08, 0.006],
            Uv::Unit,
            [1.0; 3],
            true,
            [0; 3],
        );
        let black = self.c.black;
        let mesh = self.mesh(black, MeshLighting::Probes, 0.0, p);
        for k in 0..6 {
            let y = -0.055 + k as f32 * 0.022;
            oriented_box(
                mesh,
                p + n * 0.0125 + Vec3::new(0.0, y, 0.0),
                axes,
                [0.2, 0.004, 0.0008],
                Uv::Unit,
                [1.0; 3],
                false,
                [0; 3],
            );
        }
    }
}
