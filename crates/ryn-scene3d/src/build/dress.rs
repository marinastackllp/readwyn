//! The dressing of the rooms (`docs/library/3d.md`, "Materials and models"): chairs of
//! several designs, left as people leave them; table lamps of several designs; benches; and
//! the things on the reading tables. Each thing goes into the record of the builder
//! (`Placed`), so that the tests can check that one view never shows the same thing twice
//! with the same turn and size.

use super::*;

const CHAIRS: [&str; 5] = [
    "chair rail",
    "chair spindle",
    "chair ladder",
    "painted_wooden_chair_01",
    "chair stick",
];

/// The height of the model of a chair design, in metres, or `None` for a design that the
/// builder draws.
fn model_chair_height(design: &str) -> Option<f32> {
    match design {
        "painted_wooden_chair_01" => Some(0.95),
        "dining_chair_02" => Some(0.96),
        _ => None,
    }
}

const TABLE_LAMPS: [&str; 5] = [
    "table lamp cone",
    "table lamp banker",
    "table lamp globe",
    "table lamp drum",
    "table lamp dome",
];

const BENCHES: [&str; 3] = ["bench panel", "bench turned", "bench slatted"];

/// The height of the model of the stove, and the places of its round body and of its flue
/// from the middle of its box (x, z), in metres.
const STOVE_HEIGHT: f32 = 2.36;
/// The height of the stone under the stove.
const HEARTH: f32 = 0.012;
const STOVE_BODY: [f32; 2] = [0.129, -0.191];
const STOVE_FLUE: [f32; 2] = [0.104, -0.483];

/// A frame at `foot` whose +y runs to `top` (a leg that splays), with +x as close to `x` as
/// the leg allows.
pub(super) fn leg_frame(foot: Vec3, top: Vec3, x: Vec3) -> Frame {
    let y = (top - foot).normalize();
    let z = x.cross(y).normalize();
    let x = y.cross(z).normalize();
    Frame {
        origin: foot,
        x,
        y,
        z,
    }
}

impl Builder<'_> {
    pub(super) fn mark(&mut self, name: &str, at: Vec3, yaw: f32, scale: f32) {
        self.placed.push(Placed {
            name: name.to_string(),
            at: at.to_array(),
            yaw,
            scale,
        });
    }

    pub(super) fn turned(&mut self, foot: Vec3, top: Vec3, r0: f32, r1: f32, x: Vec3) {
        let oak = self.c.oak_turned;
        let f = leg_frame(foot, top, x);
        let len = (top - foot).length();
        // Thin turned parts take the probes: a light map has too few texels across them.
        let mesh = self.mesh(oak, MeshLighting::Probes, 0.0, (foot + top) * 0.5);
        lathe(mesh, &f, &[(r0, 0.0), (r1, len)], 10, 0.6, [1.0; 3]);
    }

    /// True if a thing of radius `r` at `at` stands where the open book of a place to read
    /// lies (`ReadingPlace::covers`).
    pub(super) fn on_reading_spot(&self, at: Vec3, r: f32) -> bool {
        let p = V64::new(f64::from(at.x), f64::from(at.y), f64::from(at.z));
        self.l
            .reading_places
            .iter()
            .any(|place| place.covers(p, f64::from(r)))
    }

    /// The design that a chair of `design` is drawn as. Without the models (plain
    /// materials), a chair of a model is a spindle chair: it takes its turn and size from the
    /// count of the spindle chairs, so that no room shows two spindle chairs with the same
    /// turn and size.
    fn drawn_chair(&self, design: &'static str) -> &'static str {
        if !self.photo && model_chair_height(design).is_some() {
            "chair spindle"
        } else {
            design
        }
    }

    pub(super) fn table_chairs(
        &mut self,
        f: &Frame,
        p: Vec3,
        length: f32,
        n: usize,
        sides: &[f32],
    ) {
        let picked = CHAIRS[self.picker.next("chair design", CHAIRS.len())];
        let design = self.drawn_chair(picked);
        let seed = seed_of(p);
        let facing = f.z.x.atan2(f.z.z);
        let l = length / 2.0;
        let mut k = 0;
        for &side in sides {
            for c in 0..n {
                k += 1;
                let h = |salt: u32| hash(seed ^ (k as u32 * 0x9e37), salt);
                if n >= 3 && h(1) < 0.11 {
                    continue;
                }
                let (step, size) = self.picker.variant(design);
                let z = -l + length * (c as f32 + 0.5) / n as f32 + (h(2) - 0.5) * 0.14;
                let mut pull = h(3) * 0.16;
                let mut turn = step * 0.07;
                if h(4) < 0.17 {
                    turn += if h(5) < 0.5 { -0.55 } else { 0.55 };
                    pull = pull.max(0.1);
                }
                let x = side * (0.68 + pull);
                let yaw = facing + if side < 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 } + turn;
                self.chair(design, f.point([x, 0.0, z]), yaw, size);
            }
        }
    }

    pub(super) fn chair(&mut self, design: &str, at: Vec3, yaw: f32, scale: f32) {
        self.thing(design, Some(Rest::Stands), |b| {
            b.chair_parts(design, at, yaw, scale)
        });
    }

    fn chair_parts(&mut self, design: &str, at: Vec3, yaw: f32, scale: f32) {
        let model_height = model_chair_height(design);
        if let Some(height) = model_height
            && self.photo
            && let Some(half) = self.model(
                design,
                at,
                yaw,
                height * scale,
                1.0,
                MeshLighting::Probes,
                &|_| true,
            )
        {
            self.chair_contacts(at, yaw, [half[0] * 0.85, half[1] * 0.85]);
            return;
        }
        let design = if model_height.is_some() {
            "chair spindle"
        } else {
            design
        };
        self.mark(design, at, yaw, scale);
        let f = Frame::yaw(at, yaw, scale);
        let oak = self.c.oak;
        let up = f.y.normalize();
        let x = f.x.normalize();
        match design {
            "chair spindle" => {
                self.wood_part(&f, oak, [0.0, 0.43, 0.0], [0.215, 0.02, 0.2]);
                for (lx, lz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                    let foot = f.point([lx * 0.2, 0.0, lz * 0.19]);
                    let top = f.point([lx * 0.15, 0.41, lz * 0.14]);
                    self.turned(foot, top, 0.013, 0.017, x);
                    self.chair_foot(foot, yaw);
                }
                for lz in [-1.0f32, 1.0] {
                    self.wood_part(&f, oak, [0.0, 0.16, lz * 0.165], [0.17, 0.008, 0.008]);
                }
                let back = |t: f32, y: f32| {
                    let a = (t - 0.5) * 1.6;
                    [
                        a.sin() * 0.24,
                        y,
                        -0.19 + (1.0 - a.cos()) * 0.16 - (y - 0.45) * 0.12,
                    ]
                };
                // The bow is one bent board: its pieces take the wood one after the other
                // along it (with an offset of their own, two pieces in a row showed the
                // same part of the wood).
                let bow = seed_of(f.point(back(0.5, 0.86)));
                let mut run = 0.0;
                for i in 0..6 {
                    let (t0, t1) = (i as f32 / 6.0, (i + 1) as f32 / 6.0);
                    let (a, b) = (f.point(back(t0, 0.86)), f.point(back(t1, 0.86)));
                    let mid = (a + b) * 0.5;
                    let along = (b - a).normalize();
                    let side = along.cross(up).normalize();
                    let s = seed_of(mid);
                    let tint = self.board_tint(oak, s);
                    let mesh = self.mesh(oak, MeshLighting::LightMap, DENSITY_FURNITURE, mid);
                    oriented_box(
                        mesh,
                        mid,
                        [along, up, side],
                        [(b - a).length() / 2.0 + 0.004, 0.022, 0.014],
                        Uv::Wood {
                            size: 1.2,
                            grain: 0,
                            offset: [hash(bow, 1) * 5.0, hash(bow, 2) * 5.0 + run / 1.2],
                        },
                        tint,
                        true,
                        [0; 3],
                    );
                    run += (b - a).length();
                }
                for i in 0..7 {
                    let t = (i as f32 + 0.5) / 7.0;
                    let r = if i == 0 || i == 6 { 0.012 } else { 0.007 };
                    self.turned(
                        f.point(back(t, 0.44)),
                        f.point(back(t, 0.86)),
                        r,
                        r * 0.8,
                        x,
                    );
                }
            }
            "chair ladder" => {
                self.wood_part(&f, oak, [0.0, 0.445, 0.0], [0.205, 0.016, 0.195]);
                for lx in [-0.18f32, 0.18] {
                    for lz in [-0.17f32, 0.17] {
                        let foot = f.point([lx, 0.0, lz]);
                        let h = if lz < 0.0 { 0.98 } else { 0.43 };
                        let top = f.point([lx, h, lz - if lz < 0.0 { 0.06 } else { 0.0 }]);
                        self.turned(foot, top, 0.015, 0.015, x);
                        self.chair_foot(foot, yaw);
                    }
                    self.wood_part(&f, oak, [lx, 0.2, 0.0], [0.009, 0.009, 0.16]);
                }
                self.wood_part(&f, oak, [0.0, 0.12, 0.17], [0.17, 0.009, 0.009]);
                for (i, y) in [0.6f32, 0.74, 0.88].iter().enumerate() {
                    let z = -0.17 - (y - 0.43) / 0.55 * 0.06;
                    self.wood_part(
                        &f,
                        oak,
                        [0.0, *y, z - 0.004 * i as f32],
                        [0.17, 0.028, 0.008],
                    );
                }
            }
            "chair stick" => {
                self.wood_part(&f, oak, [0.0, 0.44, 0.0], [0.22, 0.018, 0.205]);
                for (lx, lz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                    let foot = f.point([lx * 0.19, 0.0, lz * 0.18]);
                    let top = f.point([lx * 0.16, 0.42, lz * 0.15]);
                    self.turned(foot, top, 0.011, 0.018, x);
                    self.chair_foot(foot, yaw);
                }
                for sx in [-0.14f32, 0.0, 0.14] {
                    self.turned(
                        f.point([sx, 0.45, -0.17]),
                        f.point([sx * 1.1, 0.7, -0.21]),
                        0.009,
                        0.008,
                        x,
                    );
                }
                self.wood_part(&f, oak, [0.0, 0.72, -0.215], [0.2, 0.035, 0.014]);
            }
            _ => {
                self.wood_part(&f, oak, [0.0, 0.445, 0.0], [0.21, 0.016, 0.2]);
                for lx in [-0.18f32, 0.18] {
                    for lz in [-0.17f32, 0.17] {
                        let foot = f.point([lx, 0.0, lz]);
                        self.turned(foot, f.point([lx, 0.43, lz]), 0.012, 0.016, x);
                        self.chair_foot(foot, yaw);
                    }
                }
                for lx in [-0.18f32, 0.18] {
                    self.wood_part(&f, oak, [lx, 0.64, -0.18], [0.015, 0.2, 0.015]);
                }
                self.wood_part(&f, oak, [0.0, 0.78, -0.19], [0.21, 0.04, 0.012]);
                self.wood_part(&f, oak, [0.0, 0.22, 0.0], [0.17, 0.012, 0.008]);
            }
        }
        self.chair_contacts(at, yaw, [0.18, 0.18]);
    }

    fn chair_foot(&mut self, foot: Vec3, yaw: f32) {
        self.contacts.push(Contact {
            centre: Vec3::new(foot.x, self.floor_under(foot), foot.z),
            half: [0.012, 0.012],
            yaw,
            margin: 0.03,
            strength: 0.55,
        });
    }

    fn chair_contacts(&mut self, at: Vec3, yaw: f32, half: [f32; 2]) {
        self.contacts.push(Contact {
            centre: at,
            half,
            yaw,
            margin: 0.16,
            strength: 0.5,
        });
    }

    fn table_lamp_design(&mut self, p: Vec3) -> &'static str {
        let tables: Vec<(Vec3, f32, Vec3)> = self
            .l
            .architecture
            .furniture
            .iter()
            .filter(|f| matches!(f.kind, FurnitureKind::ReadingTable { .. }))
            .map(|f| (v(f.position), f.facing as f32, v(f.size)))
            .collect();
        let found = tables.iter().position(|(c, facing, s)| {
            let d = p - *c;
            let (sn, cs) = facing.sin_cos();
            let along = d.x * sn + d.z * cs;
            let across = d.x * cs - d.z * sn;
            across.abs() < s.x / 2.0 && along.abs() < s.z / 2.0 + 0.1 && d.y.abs() < 1.5
        });
        let key = found.map_or(u32::MAX, |i| i as u32);
        let n = self.lamp_designs.entry(key).or_insert(0);
        let k = (key.wrapping_mul(2) as usize + *n as usize) % TABLE_LAMPS.len();
        *n += 1;
        TABLE_LAMPS[k]
    }

    /// A table lamp whose light is at `p` (0.33 m over its foot).
    pub(super) fn table_lamp(&mut self, p: Vec3) {
        self.thing("table lamp", Some(Rest::Stands), |b| b.table_lamp_parts(p));
    }

    fn table_lamp_parts(&mut self, p: Vec3) {
        let design = self.table_lamp_design(p);
        let base = p - Vec3::new(0.0, 0.33, 0.0);
        let count = self.picker.counts.entry("table lamp").or_insert(0);
        *count += 1;
        let c = *count;
        let yaw = ((c * 7) % 24) as f32 / 24.0 * TAU;
        self.mark(design, base, yaw, 1.0);
        let f = Frame::yaw(base, yaw, 1.0);
        let (brass, satin, glow) = (self.c.brass, self.c.brass_satin, self.c.glow);
        let shade_brass = {
            let m = Material {
                double_sided: true,
                ..self.mats.list[brass].clone()
            };
            self.mats.add("brass shade", m)
        };
        let foot = |b: &mut Self, r: f32| {
            let mesh = b.mesh(satin, MeshLighting::Probes, 0.0, p);
            lathe(
                mesh,
                &f,
                &[
                    (0.0, 0.0),
                    (r, 0.0),
                    (r, 0.0),
                    (r * 0.93, 0.02),
                    (r * 0.93, 0.02),
                    (0.0, 0.022),
                ],
                24,
                0.3,
                [1.0; 3],
            );
        };
        let mut contact = 0.07;
        match design {
            "table lamp banker" => {
                let mesh = self.mesh(satin, MeshLighting::Probes, 0.0, p);
                oriented_box(
                    mesh,
                    f.point([0.0, 0.011, 0.0]),
                    [f.x, f.y, f.z],
                    [0.11, 0.011, 0.065],
                    Uv::Unit,
                    [1.0; 3],
                    true,
                    [0; 3],
                );
                let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, p);
                lathe(mesh, &f, &[(0.007, 0.02), (0.007, 0.25)], 8, 0.3, [1.0; 3]);
                // The yoke: a bar on the stem, and an arm at each end that holds the shade.
                for (at, half) in [
                    ([0.0, 0.25, 0.0], [0.146, 0.004, 0.004]),
                    ([-0.146, 0.275, 0.0], [0.003, 0.028, 0.006]),
                    ([0.146, 0.275, 0.0], [0.003, 0.028, 0.006]),
                ] {
                    oriented_box(
                        mesh,
                        f.point(at),
                        [f.x, f.y, f.z],
                        half,
                        Uv::Unit,
                        [1.0; 3],
                        true,
                        [0; 3],
                    );
                }
                let green = self.mats.add(
                    "green glass",
                    Material {
                        base_color: if self.light == Light::Dusk {
                            [0.003, 0.014, 0.007]
                        } else {
                            [0.012, 0.075, 0.035]
                        },
                        roughness: 0.12,
                        glow_pull: Some(0.16),
                        emissive: if self.light == Light::Dusk {
                            [0.018, 0.07, 0.034]
                        } else {
                            [0.0; 3]
                        },
                        bake_emission: 0.0,
                        double_sided: true,
                        ..Material::default()
                    },
                );
                let mesh = self.mesh(green, MeshLighting::Probes, 0.0, p);
                let (r, half) = (0.075f32, 0.14f32);
                let n = 14;
                let base_i = mesh.positions.len() as u32;
                for i in 0..=n {
                    let a = PI * i as f32 / n as f32;
                    let (s, cs) = a.sin_cos();
                    for x in [-half, half] {
                        let q = f.point([x, 0.29 + s * r * 0.8, cs * r]);
                        mesh.positions.push(q.to_array());
                        mesh.normals
                            .push((f.y * s + f.z * cs).normalize().to_array());
                        mesh.uvs
                            .push([i as f32 / n as f32, (x + half) / (2.0 * half)]);
                        if let Some(t) = &mut mesh.tints {
                            t.push([1.0; 3]);
                        }
                        if let Some(e) = &mut mesh.edges {
                            e.push([0.0; 4]);
                        }
                    }
                }
                for i in 0..n as u32 {
                    let a = base_i + i * 2;
                    mesh.indices.extend([a, a + 2, a + 1, a + 1, a + 2, a + 3]);
                }
                // The closed ends of the shade: a fan from the middle of each end.
                for x in [-half, half] {
                    let first = mesh.positions.len() as u32;
                    let rim = (0..=n).map(|i| {
                        let (s, cs) = (PI * i as f32 / n as f32).sin_cos();
                        [x, 0.29 + s * r * 0.8, cs * r]
                    });
                    for q in std::iter::once([x, 0.29, 0.0]).chain(rim) {
                        mesh.positions.push(f.point(q).to_array());
                        mesh.normals.push((f.x * x.signum()).to_array());
                        mesh.uvs.push([0.5, 0.5]);
                        if let Some(t) = &mut mesh.tints {
                            t.push([1.0; 3]);
                        }
                        if let Some(e) = &mut mesh.edges {
                            e.push([0.0; 4]);
                        }
                    }
                    for i in 1..=n as u32 {
                        let (a, b) = if x > 0.0 { (i + 1, i) } else { (i, i + 1) };
                        mesh.indices.extend([first, first + a, first + b]);
                    }
                }
                let mesh = self.mesh(glow, MeshLighting::Probes, 0.0, p);
                quad(
                    mesh,
                    f.point([-half * 0.9, 0.292, -r * 0.8]),
                    f.z * (1.6 * r),
                    f.x * (1.8 * half),
                    [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
                    [1.0; 3],
                    false,
                );
                contact = 0.1;
            }
            "table lamp globe" => {
                foot(self, 0.07);
                let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, p);
                lathe(mesh, &f, &[(0.008, 0.02), (0.008, 0.24)], 8, 0.3, [1.0; 3]);
                let opal = self.mats.add(
                    "opal",
                    Material {
                        base_color: if self.light == Light::Dusk {
                            [0.1, 0.1, 0.09]
                        } else {
                            [0.86, 0.85, 0.82]
                        },
                        roughness: 0.35,
                        glow_pull: Some(OPAL_PULL),
                        emissive: if self.light == Light::Dusk {
                            [3.2, 2.4, 1.5]
                        } else {
                            [0.0; 3]
                        },
                        bake_emission: 0.0,
                        ..Material::default()
                    },
                );
                let mesh = self.mesh(opal, MeshLighting::Probes, 0.0, p);
                let prof: Vec<(f32, f32)> = (0..=12)
                    .map(|i| {
                        let a = PI * i as f32 / 12.0;
                        (a.sin() * 0.085, 0.31 - a.cos() * 0.085)
                    })
                    .collect();
                lathe(mesh, &f, &prof, 24, 0.3, [1.0; 3]);
            }
            "table lamp drum" => {
                let oak = self.c.oak_turned;
                let mesh = self.mesh(oak, MeshLighting::Probes, 0.0, p);
                lathe(
                    mesh,
                    &f,
                    &[
                        (0.0, 0.0),
                        (0.06, 0.0),
                        (0.06, 0.0),
                        (0.06, 0.03),
                        (0.035, 0.06),
                        (0.03, 0.16),
                        (0.018, 0.2),
                        (0.0, 0.2),
                    ],
                    20,
                    0.4,
                    [1.0; 3],
                );
                let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, p);
                lathe(mesh, &f, &[(0.006, 0.2), (0.006, 0.26)], 8, 0.3, [1.0; 3]);
                let shade = self.c.shade;
                let mesh = self.mesh(shade, MeshLighting::Probes, 0.0, p);
                lathe(mesh, &f, &[(0.12, 0.25), (0.12, 0.4)], 32, 0.15, [1.0; 3]);
                let mesh = self.mesh(glow, MeshLighting::Probes, 0.0, p);
                disc(mesh, &f, 0.1, 0.27, 24, false, [1.0; 3]);
            }
            "table lamp dome" => {
                foot(self, 0.08);
                let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, p);
                // The stem ends under the light of the lamp, which it would block in the bake.
                lathe(mesh, &f, &[(0.007, 0.02), (0.007, 0.27)], 8, 0.3, [1.0; 3]);
                let mesh = self.mesh(shade_brass, MeshLighting::Probes, 0.0, p);
                let prof: Vec<(f32, f32)> = (0..=10)
                    .map(|i| {
                        let a = FRAC_PI_2 * i as f32 / 10.0;
                        (a.cos() * 0.13, 0.27 + a.sin() * 0.09)
                    })
                    .collect();
                lathe(mesh, &f, &prof, 32, 0.4, [1.0; 3]);
                let mesh = self.mesh(glow, MeshLighting::Probes, 0.0, p);
                disc(mesh, &f, 0.11, 0.28, 24, false, [1.0; 3]);
            }
            _ => {
                foot(self, 0.075);
                let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, p);
                // The stem ends under the light of the lamp, which it would block in the bake.
                lathe(mesh, &f, &[(0.008, 0.02), (0.008, 0.27)], 8, 0.3, [1.0; 3]);
                let mesh = self.mesh(shade_brass, MeshLighting::Probes, 0.0, p);
                lathe(
                    mesh,
                    &f,
                    &[(0.085, 0.28), (0.035, 0.37), (0.0, 0.375)],
                    32,
                    0.3,
                    [1.0; 3],
                );
                let mesh = self.mesh(glow, MeshLighting::Probes, 0.0, p);
                disc(mesh, &f, 0.075, 0.29, 24, false, [1.0; 3]);
            }
        }
        self.contacts.push(Contact {
            centre: base,
            half: [contact, contact],
            yaw,
            margin: 0.03,
            strength: 0.5,
        });
    }

    pub(super) fn bench_of(&mut self, p: Vec3, facing: f32, s: Vec3) {
        self.thing("bench", Some(Rest::Stands), |b| {
            b.bench_of_parts(p, facing, s)
        });
    }

    fn bench_of_parts(&mut self, p: Vec3, facing: f32, s: Vec3) {
        let design = BENCHES[self.picker.next("bench design", BENCHES.len())];
        // A bench is never quite square to the wall or the table, and the benches differ
        // in length.
        let (step, size) = self.picker.variant(design);
        let yaw = facing + step * 0.035;
        // Never longer than the place of the layout (its solid).
        let s = Vec3::new(s.x * (1.0 - (size - 1.0).abs() * 4.0), s.y, s.z);
        let p = p + Vec3::new(yaw.sin(), 0.0, yaw.cos()) * ((hash(seed_of(p), 3) - 0.5) * 0.06);
        self.mark(design, p, yaw, s.x);
        let f = Frame::yaw(p, yaw, 1.0);
        let oak = self.c.oak;
        let h = s.y.min(0.45);
        let (hx, hz) = (s.x / 2.0, s.z / 2.0);
        match design {
            "bench turned" => {
                self.wood_part(&f, oak, [0.0, h - 0.03, 0.0], [hx, 0.03, hz]);
                let x = f.x.normalize();
                for lx in [-1.0f32, 1.0] {
                    for lz in [-1.0f32, 1.0] {
                        let foot = f.point([lx * (hx - 0.1), 0.0, lz * (hz - 0.06)]);
                        let top = f.point([lx * (hx - 0.13), h - 0.06, lz * (hz - 0.08)]);
                        self.turned(foot, top, 0.02, 0.024, x);
                        self.chair_foot(foot, yaw);
                    }
                    self.wood_part(
                        &f,
                        oak,
                        [lx * (hx - 0.115), 0.15, 0.0],
                        [0.012, 0.012, hz - 0.08],
                    );
                }
                self.wood_part(&f, oak, [0.0, 0.15, 0.0], [hx - 0.12, 0.012, 0.012]);
            }
            "bench slatted" => {
                for k in 0..4 {
                    let z = -hz + (k as f32 + 0.5) * s.z / 4.0;
                    self.wood_part(&f, oak, [0.0, h - 0.02, z], [hx, 0.02, s.z / 8.0 - 0.006]);
                }
                for x in [-(hx - 0.15), hx - 0.15] {
                    self.wood_part(&f, oak, [x, h - 0.06, 0.0], [0.03, 0.02, hz - 0.01]);
                    for lz in [-1.0f32, 1.0] {
                        self.wood_part(
                            &f,
                            oak,
                            [x, (h - 0.07) / 2.0, lz * (hz - 0.05)],
                            [0.025, (h - 0.07) / 2.0, 0.025],
                        );
                        self.chair_foot(f.point([x, 0.0, lz * (hz - 0.05)]), yaw);
                    }
                }
                self.wood_part(&f, oak, [0.0, 0.1, 0.0], [hx - 0.15, 0.015, 0.02]);
            }
            _ => {
                self.wood_part(&f, oak, [0.0, h - 0.025, 0.0], [hx, 0.025, hz]);
                for x in [-(hx - 0.12), hx - 0.12] {
                    self.wood_part(
                        &f,
                        oak,
                        [x, (h - 0.05) / 2.0, 0.0],
                        [0.03, (h - 0.05) / 2.0, hz - 0.03],
                    );
                    self.contacts.push(Contact {
                        centre: f.point([x, 0.0, 0.0]),
                        half: [0.03, hz - 0.03],
                        yaw,
                        margin: 0.04,
                        strength: 0.5,
                    });
                }
                self.wood_part(&f, oak, [0.0, 0.12, 0.0], [hx - 0.15, 0.02, 0.02]);
            }
        }
        self.contacts.push(Contact {
            centre: p,
            half: [hx * 0.9, hz * 0.8],
            yaw,
            margin: 0.14,
            strength: 0.3,
        });
    }

    pub(super) fn table_things(&mut self, f: &Frame, p: Vec3, length: f32) {
        let l = length / 2.0;
        let per_side = (length / 0.6).round().max(2.0) as usize;
        let seed = seed_of(p);
        let facing = f.z.x.atan2(f.z.z);
        for side in [-1.0f32, 1.0] {
            for k in 0..per_side {
                let h = |i: u32| {
                    hash(
                        seed ^ ((k as u32 + 1) * 131) ^ ((side > 0.0) as u32 * 977),
                        i,
                    )
                };
                if h(1) < 0.4 {
                    continue;
                }
                let z = -l + length * (k as f32 + 0.2 + h(2) * 0.6) / per_side as f32;
                let x = side * (0.24 + h(3) * 0.12);
                let at = f.point([x, 0.76, z]);
                // The places to read stay free for the book that the user reads.
                if self.on_reading_spot(at, 0.08) {
                    continue;
                }
                let (step, size) = self.picker.variant("on table");
                let yaw = facing + if side > 0.0 { -FRAC_PI_2 } else { FRAC_PI_2 } + step * 0.07;
                let r = h(4);
                let kind = if r < 0.27 {
                    "open book"
                } else if r < 0.45 {
                    "stack"
                } else {
                    const SMALL: [&str; 8] = [
                        "notebook",
                        "papers",
                        "pencils",
                        "tea",
                        "spectacles",
                        "watch",
                        "compass",
                        "plant",
                    ];
                    SMALL[self.picker.next("on table small", SMALL.len())]
                };
                self.mark(&format!("on table {kind}"), at, yaw, size);
                self.table_thing_of(kind, at, yaw, size);
            }
        }
    }

    /// One thing of `kind` on a table at `at`, turned by `yaw` (local +z toward the reader).
    pub(super) fn table_thing_of(&mut self, kind: &str, at: Vec3, yaw: f32, size: f32) {
        self.thing(kind, Some(Rest::Stands), |b| {
            b.table_thing_of_parts(kind, at, yaw, size)
        });
    }

    fn table_thing_of_parts(&mut self, kind: &str, at: Vec3, yaw: f32, size: f32) {
        let probes = MeshLighting::Probes;
        let done = match kind {
            "open book" => {
                self.open_book_sized(at, yaw, seed_of(at), size);
                return;
            }
            "stack" => {
                self.book_stack_lit(at, yaw, seed_of(at), MeshLighting::Probes, size);
                return;
            }
            "notebook" if self.photo => {
                let open = hash(seed_of(at), 7) < 0.5;
                self.model("binder_notebook", at, yaw, 0.0, size, probes, &|n| {
                    (n == "binder_notebook") == open
                })
            }
            "papers" if self.photo => {
                let part = ["a4_stack", "note_stack", "yellow_pad"][(seed_of(at) % 3) as usize];
                self.model("office_notepads", at, yaw, 0.0, size, probes, &|n| {
                    n.ends_with(part)
                })
            }
            "pencils" if self.photo => {
                self.model("stationery_supplies", at, yaw, 0.0, size, probes, &|n| {
                    n.contains("pencilcup") || n.contains("pencil_used") || n.contains("pen_red")
                })
            }
            "tea" if self.photo => {
                let saucer = self.model("tea_set_01", at, yaw, 0.0, size, probes, &|n| {
                    n.ends_with("saucer_circular_03")
                });
                if saucer.is_some() {
                    // The cup stands in the well of the saucer, 7 mm over its foot.
                    let top = at + Vec3::new(0.0, 0.007 * size, 0.0);
                    self.model("tea_set_01", top, yaw + 1.1, 0.0, size, probes, &|n| {
                        n.ends_with("cup_small_01")
                    });
                }
                saucer
            }
            "spectacles" if self.photo => {
                self.model("round_spectacles", at, yaw, 0.0, size, probes, &|_| true)
            }
            "watch" if self.photo => {
                let f = Frame::yaw(at, yaw, 1.0).tilted(FRAC_PI_2);
                let f = Frame {
                    origin: at + Vec3::new(0.0, 0.008, 0.0),
                    ..f
                };
                self.model_framed("pocket_watch", &f, size, probes, &|_| true)
            }
            "compass" if self.photo => {
                self.model("seadogs_compass", at, yaw, 0.0, size, probes, &|_| true)
            }
            "plant" if self.photo => self.model(
                "potted_plant_04",
                at,
                yaw,
                0.22 * size,
                1.0,
                probes,
                &|_| true,
            ),
            _ => {
                self.cup(at, yaw);
                return;
            }
        };
        match done {
            Some(half) => self.contacts.push(Contact {
                centre: at,
                half,
                yaw,
                margin: 0.02,
                strength: 0.4,
            }),
            None => self.book_stack_lit(at, yaw, seed_of(at), MeshLighting::Probes, size),
        }
    }

    /// An armchair of the next model, as its reader left it: a little turned, sometimes
    /// with a cushion. Gives false without the models.
    pub(super) fn armchair_of(&mut self, p: Vec3, facing: f32) -> bool {
        self.thing("armchair", Some(Rest::Stands), |b| {
            b.armchair_of_parts(p, facing)
        })
    }

    fn armchair_of_parts(&mut self, p: Vec3, facing: f32) -> bool {
        // (model, height, seat height and back of a cushion as shares of the height and the
        // depth, or none)
        type Armchair = (&'static str, f32, Option<(f32, f32)>);
        const ARMCHAIRS: [Armchair; 5] = [
            ("modern_arm_chair_01", 0.86, Some((0.44, -0.2))),
            ("mid_century_lounge_chair", 0.98, None),
            ("ArmChair_01", 0.98, Some((0.44, -0.22))),
            ("GreenChair_01", 1.02, Some((0.45, -0.2))),
            ("Rockingchair_01", 1.0, None),
        ];
        if !self.photo {
            return false;
        }
        let k = self.picker.next("armchair", ARMCHAIRS.len());
        let (name, height, cushion) = ARMCHAIRS[k];
        let (step, size) = self.picker.variant(name);
        let yaw = facing + step * 0.045;
        let Some(half) = self.model(
            name,
            p,
            yaw,
            height * size,
            1.0,
            MeshLighting::Probes,
            &|_| true,
        ) else {
            return false;
        };
        self.contacts.push(Contact {
            centre: p,
            half: [half[0] * 0.8, half[1] * 0.8],
            yaw,
            margin: 0.18,
            strength: 0.75,
        });
        if let Some((seat, back)) = cushion
            && hash(seed_of(p), 31) < 0.6
        {
            let part = if hash(seed_of(p), 32) < 0.5 {
                "pillow01"
            } else {
                "pillow02"
            };
            let f = Frame::yaw(p, yaw, 1.0);
            let side = (hash(seed_of(p), 33) - 0.5) * half[0] * 0.5;
            let at = f.point([side, seat * height * size, back * half[1] * 0.6]);
            let cf = Frame::yaw(at, yaw + (hash(seed_of(p), 34) - 0.5) * 0.5, 1.0).tilted(0.22);
            self.model_framed("throw_pillows_01", &cf, 0.82, MeshLighting::Probes, &|n| {
                n.ends_with(part)
            });
        }
        true
    }

    pub(super) fn side_table_of(&mut self, p: Vec3, facing: f32, height: f32) {
        self.thing("side table", Some(Rest::Stands), |b| {
            b.side_table_of_parts(p, facing, height)
        });
    }

    fn side_table_of_parts(&mut self, p: Vec3, facing: f32, height: f32) {
        const DESIGNS: [&str; 4] = [
            "side_table_01",
            "side pedestal",
            "side shelf",
            "side tripod",
        ];
        let picked = DESIGNS[self.picker.next("side table", DESIGNS.len())];
        // Without the models (plain materials), the table of a model is a tripod table: it
        // takes its turn and size from the count of the tripod tables.
        let design = if picked == "side_table_01" && !self.photo {
            "side tripod"
        } else {
            picked
        };
        let (step, size) = self.picker.variant(design);
        let yaw = facing + step * 0.09;
        let oak = self.c.oak;
        let mut top_r = 0.2;
        let mut done = false;
        if design == "side_table_01"
            && self.photo
            && let Some(half) =
                self.model(design, p, yaw, height, size, MeshLighting::Probes, &|_| {
                    true
                })
        {
            top_r = half[0].min(half[1]);
            self.contacts.push(Contact {
                centre: p,
                half,
                yaw,
                margin: 0.12,
                strength: 0.5,
            });
            done = true;
        }
        if !done {
            let design = if design == "side_table_01" {
                "side tripod"
            } else {
                design
            };
            self.mark(design, p, yaw, size);
            // The size scales the table across, not up: its top stays at `height`, where
            // the layout puts the things on it.
            let f = Frame {
                y: Vec3::new(0.0, 1.0, 0.0),
                ..Frame::yaw(p, yaw, size)
            };
            let x = f.x.normalize();
            match design {
                "side pedestal" => {
                    let mesh = self.mesh(oak, MeshLighting::LightMap, DENSITY_FURNITURE, p);
                    lathe(
                        mesh,
                        &f,
                        &[
                            (0.0, 0.0),
                            (0.17, 0.0),
                            (0.17, 0.0),
                            (0.165, 0.025),
                            (0.165, 0.025),
                            (0.05, 0.04),
                            (0.035, 0.1),
                            (0.03, height - 0.06),
                            (0.05, height - 0.03),
                            (0.0, height - 0.03),
                        ],
                        28,
                        0.6,
                        [1.0; 3],
                    );
                    let mesh = self.mesh(oak, MeshLighting::LightMap, DENSITY_FURNITURE, p);
                    lathe(
                        mesh,
                        &Frame {
                            origin: f.point([0.0, height - 0.03, 0.0]),
                            ..f
                        },
                        &[
                            (0.0, 0.0),
                            (0.23, 0.0),
                            (0.235, 0.015),
                            (0.23, 0.03),
                            (0.0, 0.03),
                        ],
                        40,
                        1.2,
                        [1.0; 3],
                    );
                    top_r = 0.23;
                }
                "side shelf" => {
                    self.wood_part(&f, oak, [0.0, height - 0.012, 0.0], [0.22, 0.012, 0.22]);
                    self.wood_part(&f, oak, [0.0, 0.16, 0.0], [0.19, 0.01, 0.19]);
                    for lx in [-0.19f32, 0.19] {
                        for lz in [-0.19f32, 0.19] {
                            self.wood_part(
                                &f,
                                oak,
                                [lx, (height - 0.024) / 2.0, lz],
                                [0.016, (height - 0.024) / 2.0, 0.016],
                            );
                        }
                    }
                    top_r = 0.2;
                }
                _ => {
                    let mesh = self.mesh(oak, MeshLighting::LightMap, DENSITY_FURNITURE, p);
                    lathe(
                        mesh,
                        &Frame {
                            origin: f.point([0.0, height - 0.024, 0.0]),
                            ..f
                        },
                        &[(0.0, 0.0), (0.24, 0.0), (0.24, 0.024), (0.0, 0.024)],
                        40,
                        1.2,
                        [1.0; 3],
                    );
                    for i in 0..3 {
                        let a = i as f32 / 3.0 * TAU + 0.4;
                        let foot = f.point([a.cos() * 0.2, 0.0, a.sin() * 0.2]);
                        let top = f.point([a.cos() * 0.13, height - 0.024, a.sin() * 0.13]);
                        self.turned(foot, top, 0.012, 0.017, x);
                        self.chair_foot(foot, yaw);
                    }
                    top_r = 0.24;
                }
            }
            self.contacts.push(Contact {
                centre: p,
                half: [top_r * 0.8, top_r * 0.8],
                yaw,
                margin: 0.12,
                strength: 0.45,
            });
        }
        // What a reader leaves on it; nothing on a place to read: the book that the user
        // reads takes the top (docs/library/3d.md, "Reading at a table").
        let top = p + Vec3::new(0.0, height + 0.002, 0.0);
        if self.on_reading_spot(top, 0.0) {
            return;
        }
        let f = Frame::yaw(top, yaw, 1.0);
        let r = top_r * size;
        let seed = seed_of(p);
        match (hash(seed, 35) * 4.0) as u32 {
            0 => {
                self.book_stack(f.point([-r * 0.2, 0.0, 0.0]), yaw + 0.4, seed);
                self.cup(f.point([r * 0.6, 0.0, r * 0.3]), yaw + 2.2);
            }
            1 if self.photo => {
                self.open_book_sized(f.point([0.0, 0.0, -r * 0.1]), yaw + 0.3, seed, 0.85);
                self.model(
                    "round_spectacles",
                    f.point([r * 0.45, 0.0, r * 0.4]),
                    yaw + 1.3,
                    0.0,
                    1.0,
                    MeshLighting::Probes,
                    &|_| true,
                );
            }
            2 if self.photo => {
                self.model(
                    "desk_lamp_arm_01",
                    f.point([-r * 0.4, 0.0, -r * 0.3]),
                    yaw + 2.6,
                    0.62,
                    1.0,
                    MeshLighting::Probes,
                    &|_| true,
                );
                self.book_stack(f.point([r * 0.35, 0.0, r * 0.2]), yaw - 0.3, seed);
            }
            _ => {
                self.book_stack(f.point([r * 0.1, 0.0, -r * 0.15]), yaw - 0.2, seed);
                self.table_thing_of("tea", f.point([-r * 0.45, 0.0, r * 0.45]), yaw + 0.9, 1.0);
            }
        }
    }

    /// A small plant of `model` (the part whose name ends with `part`) in a pot of its own:
    /// `height` from the foot of the pot to the top of the leaves.
    pub(super) fn potted_part(
        &mut self,
        p: Vec3,
        turn: f32,
        height: f32,
        model: &str,
        part: &str,
        lighting: MeshLighting,
    ) -> Option<[f32; 2]> {
        self.thing(model, Some(Rest::Stands), |b| {
            b.potted_part_parts(p, turn, height, model, part, lighting)
        })
    }

    fn potted_part_parts(
        &mut self,
        p: Vec3,
        turn: f32,
        height: f32,
        model: &str,
        part: &str,
        lighting: MeshLighting,
    ) -> Option<[f32; 2]> {
        let (lo, hi) = model_bounds(model, &|n| n.ends_with(part))?;
        let pot_h = height * 0.36;
        let r = pot_h * 0.55;
        let style = (seed_of(p) % 3) as usize;
        let (name, color, roughness) = [
            ("pot white", [0.74, 0.72, 0.68], 0.4),
            ("pot terracotta", [0.42, 0.2, 0.11], 0.85),
            ("pot stone", [0.33, 0.32, 0.3], 0.7),
        ][style];
        let pot = self.mats.add(
            name,
            Material {
                base_color: color,
                roughness,
                ..Material::default()
            },
        );
        let f = Frame::yaw(p, turn, 1.0);
        let density = if lighting == MeshLighting::LightMap {
            self.object_density
        } else {
            0.0
        };
        let mesh = self.mesh(pot, lighting, density, p);
        let profile: &[(f32, f32)] = match style {
            1 => &[
                (0.0, 0.0),
                (0.72, 0.0),
                (0.72, 0.0),
                (0.74, 0.04),
                (0.95, 0.82),
                (1.04, 0.84),
                (1.04, 1.0),
                (0.96, 1.0),
                (0.9, 0.85),
            ],
            2 => &[
                (0.0, 0.0),
                (0.7, 0.0),
                (0.7, 0.0),
                (0.86, 0.12),
                (1.0, 0.45),
                (0.98, 0.8),
                (0.9, 1.0),
                (0.84, 1.0),
                (0.82, 0.86),
            ],
            _ => &[
                (0.0, 0.0),
                (0.86, 0.0),
                (0.86, 0.0),
                (0.88, 0.03),
                (0.93, 0.97),
                (0.95, 1.0),
                (0.89, 1.0),
                (0.86, 0.88),
            ],
        };
        let scaled: Vec<(f32, f32)> = profile.iter().map(|&(a, b)| (a * r, b * pot_h)).collect();
        lathe(mesh, &f, &scaled, 32, 0.5, [1.0; 3]);
        let soil = self.c.soil;
        let mesh = self.mesh(soil, lighting, density, p);
        disc(mesh, &f, r * 0.86, pot_h * 0.88, 20, true, [1.0; 3]);
        let k = (height - pot_h * 0.85) / (hi[1] - lo[1]).max(1e-4);
        let at = f.point([0.0, pot_h * 0.85, 0.0]);
        // The plant and its pot are one thing: its fronds hang over the rim of the pot.
        self.model_framed_parts(model, &Frame::yaw(at, turn, 1.0), k, lighting, &|n| {
            n.ends_with(part)
        });
        Some([r, r])
    }

    /// True if a thing of half width `hw` and half height `hh` at `along` and `y` on the face
    /// of a room (the plane `plane` of the axis `axis`, 0 for x or 2 for z, facing `inward`)
    /// is clear of the openings, the doors, the bays, the windows, and the things on the
    /// walls.
    #[allow(clippy::too_many_arguments)]
    fn wall_clear(
        &self,
        axis: usize,
        plane: f32,
        inward: f32,
        along: f32,
        y: f32,
        hw: f32,
        hh: f32,
    ) -> bool {
        let arch = &self.l.architecture;
        let (a0, a1, y0, y1) = (
            along - hw - 0.25,
            along + hw + 0.25,
            y - hh - 0.15,
            y + hh + 0.15,
        );
        let perp = |p: Vec3| if axis == 0 { p.x } else { p.z };
        let par = |p: Vec3| if axis == 0 { p.z } else { p.x };
        for w in &arch.walls {
            let (lo, hi) = (v(w.min), v(w.max));
            let along_x = w.along_x();
            if along_x == (axis == 0) {
                continue;
            }
            if plane < perp(lo) - 0.3 || plane > perp(hi) + 0.3 {
                continue;
            }
            for o in &w.openings {
                let (f, t) = (o.from as f32, o.to as f32);
                if f < a1 && t > a0 && (o.bottom as f32) < y1 && (o.top as f32) > y0 {
                    return false;
                }
            }
        }
        for d in &arch.doors {
            let c = v(d.position);
            if (perp(c) - plane).abs() > 0.3 {
                continue;
            }
            let hw2 = d.width as f32 / 2.0 + 0.12;
            if par(c) - hw2 < a1 && par(c) + hw2 > a0 && c.y + d.height as f32 + 0.1 > y0 {
                return false;
            }
        }
        for b in &self.l.bays {
            let o = v(b.origin);
            let e = v(b.point(BAY_WIDTH, 0.0, 0.0));
            let n = v(b.normal);
            let nk = if axis == 0 { n.x } else { n.z };
            if nk * inward < 0.5 || (perp(o) - plane).abs() > 0.6 {
                continue;
            }
            let (b0, b1) = (par(o).min(par(e)), par(o).max(par(e)));
            if b0 < a1 && b1 > a0 && o.y < y1 && o.y + b.height() as f32 > y0 {
                return false;
            }
        }
        for o in &self.l.objects {
            if !matches!(o.spot, Spot::Wall) {
                continue;
            }
            let c = v(o.position);
            if (perp(c) - plane).abs() > 0.3 {
                continue;
            }
            let (w, h) = (o.size.x as f32 / 2.0 + 0.2, o.size.y as f32 / 2.0 + 0.35);
            if par(c) - w < a1 && par(c) + w > a0 && c.y - h < y1 && c.y + h > y0 {
                return false;
            }
        }
        for f in &arch.furniture {
            let c = v(f.position);
            if (perp(c) - plane).abs() > 0.6 {
                continue;
            }
            let w = f.size.x.max(f.size.z) as f32 / 2.0 + 0.1;
            let (b, t) = if f.kind == FurnitureKind::NoticeBoard {
                (c.y - f.size.y as f32 / 2.0, c.y + f.size.y as f32 / 2.0)
            } else {
                (c.y, c.y + f.size.y as f32)
            };
            if par(c) - w < a1 && par(c) + w > a0 && b < y1 && t > y0 {
                return false;
            }
        }
        true
    }

    pub(super) fn wall_dressing(&mut self) {
        let rooms = self.l.architecture.rooms.clone();
        let mut clocks = 0u32;
        for (i, room) in rooms.iter().enumerate() {
            let (lo, hi) = (v(room.min), v(room.max));
            let floor = lo.y;
            let (want_clock, want_painting) = match room.kind {
                layout::RoomKind::Nook | layout::RoomKind::Home => (true, true),
                layout::RoomKind::Gallery => (true, false),
                layout::RoomKind::BookRoom(_) => (i % 2 == 0, false),
                layout::RoomKind::ReadingRoom(_) => (true, true),
                layout::RoomKind::Hall => (false, false),
            };
            // The faces of the room: (axis, plane, inward, from, to).
            let faces = [
                (0usize, lo.x, 1.0f32, lo.z, hi.z),
                (0, hi.x, -1.0, lo.z, hi.z),
                (2, lo.z, 1.0, lo.x, hi.x),
                (2, hi.z, -1.0, lo.x, hi.x),
            ];
            let seed = seed_of(lo + hi);
            let start = (seed % 4) as usize;
            let place = |b: &mut Self, hw: f32, hh: f32, y: f32| -> Option<(Vec3, f32)> {
                for k in 0..4 {
                    let (axis, plane, inward, f, t) = faces[(start + k) % 4];
                    for share in [0.3f32, 0.7, 0.5, 0.2, 0.8] {
                        let along = f + (t - f) * share;
                        if b.wall_clear(axis, plane, inward, along, y, hw, hh) {
                            let at = if axis == 0 {
                                Vec3::new(plane, y, along)
                            } else {
                                Vec3::new(along, y, plane)
                            };
                            let facing = if axis == 0 {
                                if inward > 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 }
                            } else if inward > 0.0 {
                                0.0
                            } else {
                                PI
                            };
                            return Some((at, facing));
                        }
                    }
                }
                None
            };
            if want_clock && self.photo {
                let y = floor + ((hi.y - floor) * 0.62).clamp(1.9, 2.4);
                if let Some((at, facing)) = place(self, 0.2, 0.2, y) {
                    let k = 0.95 + (clocks % 5) as f32 * 0.03;
                    clocks += 1;
                    let n = Vec3::new(facing.sin(), 0.0, facing.cos());
                    let f = Frame::yaw(
                        at - Vec3::new(0.0, 0.16 * k, 0.0) + n * 0.024 * k,
                        facing,
                        1.0,
                    );
                    if self
                        .model_framed("wall_clock", &f, k, MeshLighting::Probes, &|_| true)
                        .is_some()
                    {
                        self.wall_contacts.push(Contact {
                            centre: at - Vec3::new(0.0, 0.008, 0.0),
                            half: [0.13 * k, 0.13 * k],
                            yaw: facing,
                            margin: 0.03,
                            strength: 0.4,
                        });
                    }
                }
            }
            if want_painting && self.photo {
                let (name, w, h) = if (seed / 7).is_multiple_of(2) {
                    ("fancy_picture_frame_01", 0.603f32, 0.464f32)
                } else {
                    ("hanging_picture_frame_02", 0.752, 0.5)
                };
                let k = 1.15;
                if let Some((at, facing)) = place(self, w * k / 2.0, h * k / 2.0, floor + 1.55) {
                    let f = Frame::yaw(at - Vec3::new(0.0, h * k / 2.0, 0.0), facing, 1.0);
                    if self
                        .model_framed(name, &f, k, MeshLighting::Probes, &|_| true)
                        .is_some()
                    {
                        self.wall_contacts.push(Contact {
                            centre: at - Vec3::new(0.0, 0.012, 0.0),
                            half: [w * k / 2.0, h * k / 2.0],
                            yaw: facing,
                            margin: 0.025,
                            strength: 0.45,
                        });
                    }
                }
            }
        }
        let doors = self.l.architecture.doors.clone();
        let paint = self.c.paint_small;
        for d in &doors {
            let f = Frame::yaw(v(d.position), d.facing as f32, 1.0);
            let x = -(d.width as f32 / 2.0 + 0.16);
            let at = f.point([x, 1.05, 0.006]);
            let mesh = self.mesh(paint, MeshLighting::Probes, 0.0, at);
            oriented_box(
                mesh,
                at,
                [f.x, f.y, f.z],
                [0.042, 0.042, 0.006],
                Uv::Unit,
                [1.0; 3],
                true,
                [0; 3],
            );
            let rocker = f.point([x, 1.05, 0.0135]);
            oriented_box(
                mesh,
                rocker,
                [f.x, f.y, f.z],
                [0.016, 0.024, 0.0025],
                Uv::Unit,
                [0.93; 3],
                true,
                [0; 3],
            );
            self.wall_contacts.push(Contact {
                centre: f.point([x, 1.045, 0.0]),
                half: [0.042, 0.042],
                yaw: d.facing as f32,
                margin: 0.012,
                strength: 0.3,
            });
        }
    }

    pub(super) fn wall_marks(&mut self) {
        let texture = self.tex.made(marks_texture());
        let marks = self.mats.add(
            "marks",
            Material {
                base_color: [0.5, 0.48, 0.45],
                base_color_texture: Some(texture),
                decal: true,
                ..Material::default()
            },
        );
        let rooms = self.l.architecture.rooms.clone();
        for room in &rooms {
            let (lo, hi) = (v(room.min), v(room.max));
            let faces = [
                (0usize, lo.x, 1.0f32, lo.z, hi.z),
                (0, hi.x, -1.0, lo.z, hi.z),
                (2, lo.z, 1.0, lo.x, hi.x),
                (2, hi.z, -1.0, lo.x, hi.x),
            ];
            for (axis, plane, inward, f, t) in faces {
                let n = ((t - f) / 1.7).floor() as usize;
                for k in 0..n {
                    let seed = seed_of(Vec3::new(plane, lo.y + k as f32, f + inward));
                    let h = |i: u32| hash(seed, 70 + i);
                    if h(0) < 0.35 {
                        continue;
                    }
                    let along = f + (t - f) * (k as f32 + 0.2 + 0.6 * h(1)) / n as f32;
                    let high = h(2) < 0.25;
                    let (hw, hh, y, strength) = if high {
                        (
                            0.15 + 0.2 * h(3),
                            0.1 + 0.15 * h(4),
                            lo.y + 1.1 + 0.5 * h(5),
                            0.12,
                        )
                    } else {
                        (
                            0.2 + 0.3 * h(3),
                            0.06 + 0.12 * h(4),
                            lo.y + 0.12 + 0.6 * h(5),
                            0.22,
                        )
                    };
                    if !self.wall_clear(axis, plane, inward, along, y, hw - 0.2, hh - 0.1) {
                        continue;
                    }
                    let (o, u, w) = if axis == 0 {
                        let x = plane + inward * 0.0015;
                        // The quad faces along u × w: out of the wall.
                        (
                            Vec3::new(x, y - hh, along + inward * hw),
                            Vec3::new(0.0, 0.0, -inward * 2.0 * hw),
                            Vec3::new(0.0, 2.0 * hh, 0.0),
                        )
                    } else {
                        let z = plane + inward * 0.0015;
                        (
                            Vec3::new(along - inward * hw, y - hh, z),
                            Vec3::new(inward * 2.0 * hw, 0.0, 0.0),
                            Vec3::new(0.0, 2.0 * hh, 0.0),
                        )
                    };
                    let (a, b) = ((h(6) * 2.0).floor() * 0.5, (h(7) * 2.0).floor() * 0.5);
                    let mut uvs = [[a, b + 0.5], [a + 0.5, b + 0.5], [a + 0.5, b], [a, b]];
                    if h(8) < 0.5 {
                        uvs.swap(0, 1);
                        uvs.swap(2, 3);
                    }
                    let mesh = self.meshes.get(marks, MeshLighting::Probes, 0.0, true, o);
                    quad(
                        mesh,
                        o,
                        u,
                        w,
                        uvs,
                        [strength * (0.7 + 0.6 * h(9)); 3],
                        false,
                    );
                }
            }
        }
    }

    pub(super) fn desk(&mut self, p: Vec3, facing: f32, s: Vec3) {
        let (step, size) = self.picker.variant("desk");
        self.mark("desk", p, facing, size);
        let f = Frame::yaw(p, facing, 1.0);
        let oak = self.c.oak;
        let (hw, h, hd) = (s.x / 2.0, s.y, s.z / 2.0);
        self.wood_part(&f, oak, [0.0, h - 0.014, 0.0], [hw, 0.014, hd]);
        self.wood_part(
            &f,
            oak,
            [0.0, h - 0.09, -hd + 0.03],
            [hw - 0.05, 0.06, 0.012],
        );
        for x in [-1.0f32, 1.0] {
            self.wood_part(
                &f,
                oak,
                [x * (hw - 0.05), h - 0.09, 0.0],
                [0.012, 0.06, hd - 0.05],
            );
        }
        self.wood_part(
            &f,
            oak,
            [hw * 0.35, h - 0.09, hd - 0.035],
            [hw * 0.45, 0.055, 0.012],
        );
        let brass = self.c.brass;
        let pull = f.point([hw * 0.35, h - 0.09, hd - 0.018]);
        let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, pull);
        oriented_box(
            mesh,
            pull,
            [f.x, f.y, f.z],
            [0.04, 0.006, 0.008],
            Uv::Unit,
            [1.0; 3],
            true,
            [0; 3],
        );
        let x = f.x.normalize();
        for (lx, lz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let foot = f.point([lx * (hw - 0.05), 0.0, lz * (hd - 0.05)]);
            let top = f.point([lx * (hw - 0.05), h - 0.03, lz * (hd - 0.05)]);
            self.turned(foot, top, 0.014, 0.022, x);
            self.chair_foot(foot, facing);
        }
        self.contacts.push(Contact {
            centre: p,
            half: [hw * 0.9, hd * 0.8],
            yaw: facing,
            margin: 0.25,
            strength: 0.3,
        });
        let design = CHAIRS[self.picker.next("chair design", CHAIRS.len())];
        let chair = f.point([-hw * 0.15 + step * 0.02, 0.0, hd + 0.2 + size * 0.05]);
        self.chair(design, chair, facing + PI + step * 0.06, size);
        let top = h + 0.001;
        let at = |fx: f32, fz: f32| f.point([fx * hw, top, fz * hd]);
        if self.photo {
            self.model(
                "desk_lamp_arm_01",
                at(-0.72, -0.55),
                // The elbow over the end of the table, not in the wall behind it.
                facing - 1.9,
                0.0,
                0.95,
                MeshLighting::Probes,
                &|_| true,
            );
        }
        // The place to read in front of the chair stays free for the book that the user
        // reads.
        for (kind, x, z, yaw, scale) in [
            ("papers", 0.1, 0.15, facing + 0.15, size),
            ("open book", -0.25, 0.3, facing + PI + 0.1, size),
            ("pencils", 0.7, -0.5, facing, 1.0),
            ("notebook", 0.55, 0.25, facing - 0.3, 1.0),
        ] {
            if !self.on_reading_spot(at(x, z), 0.06) {
                self.table_thing_of(kind, at(x, z), yaw, scale);
            }
        }
    }

    pub(super) fn card_catalogue(&mut self, p: Vec3, facing: f32, s: Vec3) {
        const DESIGNS: [&str; 3] = ["card catalogue", "card catalogue narrow", "cabinet doors"];
        let design = DESIGNS[self.picker.next("cabinet design", DESIGNS.len())];
        let (_, size) = self.picker.variant(design);
        self.mark(design, p, facing, size);
        let f = Frame::yaw(p, facing, 1.0);
        let oak = self.c.oak;
        let (hw, h, hd) = (s.x / 2.0, s.y, s.z / 2.0);
        let back = -hd + 0.012;
        let front = hd - PLINTH_RECESS;
        self.wood_part(
            &f,
            oak,
            [0.0, 0.04, (back + front) / 2.0],
            [hw - 0.02, 0.04, (front - back) / 2.0],
        );
        for x in [-1.0f32, 1.0] {
            self.wood_part(
                &f,
                oak,
                [x * (hw - 0.01), h / 2.0, 0.0],
                [0.01, h / 2.0, hd],
            );
        }
        self.wood_part(
            &f,
            oak,
            [0.0, h - 0.012, 0.005],
            [hw + 0.012, 0.012, hd + 0.012],
        );
        self.wood_part(
            &f,
            oak,
            [0.0, h / 2.0, -hd + 0.006],
            [hw - 0.02, h / 2.0, 0.006],
        );
        let (cols, rows) = match design {
            "card catalogue narrow" => (2usize, 8usize),
            "cabinet doors" => (3, 1),
            _ => (3, 6),
        };
        let y0 = if design == "cabinet doors" {
            let dy = h * 0.66;
            for k in [-1.0f32, 1.0] {
                let cx = k * (hw - 0.025) / 2.0;
                let dw = (hw - 0.025) / 2.0 - 0.004;
                self.wood_part(
                    &f,
                    oak,
                    [cx, 0.08 + (dy - 0.08) / 2.0, hd - 0.012],
                    [dw, (dy - 0.08) / 2.0 - 0.004, 0.012],
                );
                self.wood_part(
                    &f,
                    oak,
                    [cx, 0.08 + (dy - 0.08) / 2.0, hd + 0.004],
                    [dw - 0.05, (dy - 0.08) / 2.0 - 0.06, 0.005],
                );
                let knob = f.point([cx - k * (dw - 0.04), dy - 0.12, hd + 0.012]);
                let brass = self.c.brass;
                let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, knob);
                oriented_box(
                    mesh,
                    knob,
                    [f.x, f.y, f.z],
                    [0.008, 0.008, 0.012],
                    Uv::Unit,
                    [1.0; 3],
                    true,
                    [0; 3],
                );
            }
            dy
        } else {
            0.09
        };
        let (x0, y1) = (-hw + 0.025, h - 0.03);
        let (cw, rh) = ((2.0 * hw - 0.05) / cols as f32, (y1 - y0) / rows as f32);
        let brass = self.c.brass;
        let paper = self.c.paper;
        for c in 0..cols {
            for r in 0..rows {
                let cx = x0 + (c as f32 + 0.5) * cw;
                let cy = y0 + (r as f32 + 0.5) * rh;
                let open = hash(seed_of(p) ^ (c * 7 + r) as u32, 3) < 0.09;
                let z = hd - 0.012 + if open { 0.05 } else { 0.0 };
                self.wood_part(
                    &f,
                    oak,
                    [cx, cy, z - (hd - 0.012)],
                    [cw / 2.0 - 0.004, rh / 2.0 - 0.004, hd - 0.012],
                );
                let card = f.point([cx, cy + rh * 0.18, z + 0.0125]);
                let mesh = self.mesh(paper, MeshLighting::Probes, 0.0, card);
                oriented_box(
                    mesh,
                    card,
                    [f.x, f.y, f.z],
                    [0.028, 0.012, 0.001],
                    Uv::Unit,
                    [1.0; 3],
                    false,
                    [0; 3],
                );
                let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, card);
                let frame = f.point([cx, cy + rh * 0.18, z + 0.012]);
                oriented_box(
                    mesh,
                    frame,
                    [f.x, f.y, f.z],
                    [0.032, 0.016, 0.001],
                    Uv::Unit,
                    [1.0; 3],
                    true,
                    [0; 3],
                );
                let pull = f.point([cx, cy - rh * 0.15, z + 0.016]);
                oriented_box(
                    mesh,
                    pull,
                    [f.x, f.y, f.z],
                    [0.012, 0.007, 0.006],
                    Uv::Unit,
                    [1.0; 3],
                    true,
                    [0; 3],
                );
            }
        }
        self.contacts.push(Contact {
            centre: p,
            half: [hw, hd],
            yaw: facing,
            margin: 0.08,
            strength: 0.55,
        });
        let top = f.point([hw * 0.45, h, 0.0]);
        if hash(seed_of(p), 5) < 0.5 {
            self.plant(
                top,
                facing,
                Vec3::new(0.15, 0.32, 0.15),
                MeshLighting::Probes,
                Spot::Table,
            );
        } else {
            self.book_stack(top, facing + 1.4, seed_of(p));
        }
        self.table_thing_of(
            "stack",
            f.point([-hw * 0.4, h, 0.02]),
            facing + FRAC_PI_2 + 0.1,
            size,
        );
    }

    pub(super) fn low_table(&mut self, p: Vec3, facing: f32, s: Vec3) {
        let (step, _) = self.picker.variant("low table");
        let facing = facing + step * 0.11;
        let mut top = s.y;
        let mut r = s.x / 2.0;
        let done = self.photo
            && model_size("coffee_table_round_01").is_some_and(|m| {
                let k = s.x / m[0];
                top = m[1] * k;
                r = s.x / 2.0;
                self.model(
                    "coffee_table_round_01",
                    p,
                    facing,
                    0.0,
                    k,
                    MeshLighting::Probes,
                    &|_| true,
                )
                .is_some()
            });
        if !done {
            self.mark("low table", p, facing, 1.0);
            let f = Frame::yaw(p, facing, 1.0);
            let oak = self.c.oak;
            let mesh = self.mesh(oak, MeshLighting::LightMap, DENSITY_FURNITURE, p);
            lathe(
                mesh,
                &Frame {
                    origin: f.point([0.0, top - 0.03, 0.0]),
                    ..f
                },
                &[(0.0, 0.0), (r, 0.0), (r, 0.03), (0.0, 0.03)],
                48,
                1.2,
                [1.0; 3],
            );
            for i in 0..3 {
                let a = i as f32 / 3.0 * TAU;
                let foot = f.point([a.cos() * r * 0.75, 0.0, a.sin() * r * 0.75]);
                let t = f.point([a.cos() * r * 0.55, top - 0.03, a.sin() * r * 0.55]);
                self.turned(foot, t, 0.015, 0.02, f.x);
            }
        }
        self.contacts.push(Contact {
            centre: p,
            half: [r * 0.75, r * 0.75],
            yaw: facing,
            margin: 0.2,
            strength: 0.45,
        });
        let f = Frame::yaw(p + Vec3::new(0.0, top + 0.002, 0.0), facing, 1.0);
        self.book_stack(f.point([-r * 0.3, 0.0, r * 0.15]), facing + 0.5, seed_of(p));
        self.table_thing_of("tea", f.point([r * 0.35, 0.0, -r * 0.1]), facing + 2.0, 1.0);
        self.table_thing_of(
            "open book",
            f.point([r * 0.05, 0.0, -r * 0.45]),
            facing - 0.3,
            0.95,
        );
    }

    pub(super) fn bookcase(&mut self, p: Vec3, facing: f32, s: Vec3) {
        if s.y > 1.4 {
            self.tall_bookcase(p, facing, s);
            return;
        }
        let (_, size) = self.picker.variant("bookcase");
        self.mark("bookcase", p, facing, size);
        let f = Frame::yaw(p, facing, 1.0);
        let oak = self.c.oak;
        let (hw, h, hd) = (s.x / 2.0, s.y, s.z / 2.0);
        for x in [-1.0f32, 1.0] {
            self.wood_part(
                &f,
                oak,
                [x * (hw - 0.011), h / 2.0, 0.0],
                [0.011, h / 2.0, hd],
            );
        }
        self.wood_part(&f, oak, [0.0, h - 0.011, 0.0], [hw, 0.011, hd]);
        self.wood_part(&f, oak, [0.0, 0.04, 0.0], [hw - 0.022, 0.04, hd - 0.01]);
        self.wood_part(
            &f,
            oak,
            [0.0, h / 2.0, -hd + 0.005],
            [hw - 0.022, h / 2.0 - 0.011, 0.005],
        );
        let mid = 0.08 + (h - 0.1) / 2.0;
        self.wood_part(&f, oak, [0.0, mid, 0.0], [hw - 0.022, 0.009, hd - 0.012]);
        let seed = seed_of(p);
        for (k, (y0, y1)) in [(0.08f32, mid - 0.009), (mid + 0.009, h - 0.022)]
            .into_iter()
            .enumerate()
        {
            let end = hw
                - 0.03
                - if k == 0 {
                    0.0
                } else {
                    0.18 + 0.2 * hash(seed, 9)
                };
            self.book_row(
                &f,
                -hw + 0.03,
                end,
                y0,
                y1 - y0,
                hd * 2.0 - 0.06,
                -hd + 0.02,
                seed ^ (k as u32 * 977),
            );
            if k == 1 {
                self.book_stack_lit(
                    f.point([hw - 0.14, y0, 0.0]),
                    facing + FRAC_PI_2 + 0.1,
                    seed ^ 0x77,
                    MeshLighting::LightMap,
                    0.9,
                );
            }
        }
        self.contacts.push(Contact {
            centre: p,
            half: [hw, hd],
            yaw: facing,
            margin: 0.08,
            strength: 0.6,
        });
        let top = |fx: f32| f.point([fx * hw, h, 0.0]);
        if hash(seed, 11) < 0.5 {
            self.plant(
                top(0.7),
                facing,
                Vec3::new(0.16, 0.36, 0.16),
                MeshLighting::Probes,
                Spot::Table,
            );
        } else {
            // No desk lamp: the small tables of the same rooms have one.
            self.book_stack(top(0.68), facing + 0.2, seed ^ 0x51);
        }
        self.vessel(
            top(-0.55),
            Vec3::new(0.12, 0.22, 0.12),
            hash(seed, 12) < 0.5,
            MeshLighting::Probes,
        );
        self.book_stack(top(0.0), facing + FRAC_PI_2 - 0.2, seed ^ 0x3c);
    }

    /// A row of upright books (the owner's other books, drawn as things) in the frame `f`
    /// (+x along the shelf, +z out of it), from `x0` to at most `x1`, on the shelf at `y0`
    /// with `clear` metres above it; each book `depth` deep or less, its back at `back`.
    /// Gives the end of the row.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn book_row(
        &mut self,
        f: &Frame,
        x0: f32,
        x1: f32,
        y0: f32,
        clear: f32,
        depth: f32,
        back: f32,
        seed: u32,
    ) -> f32 {
        self.thing("book row", Some(Rest::Stands), |b| {
            b.book_row_parts(f, x0, x1, y0, clear, depth, back, seed)
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn book_row_parts(
        &mut self,
        f: &Frame,
        x0: f32,
        x1: f32,
        y0: f32,
        clear: f32,
        depth: f32,
        back: f32,
        seed: u32,
    ) -> f32 {
        let facing = f.z.x.atan2(f.z.z);
        let mut x = x0;
        let mut i = 0u32;
        while x < x1 {
            let hh = |n: u32| hash(seed ^ (i * 131), n);
            let t = 0.018 + hh(1) * 0.035;
            let bh = (clear * (0.62 + 0.33 * hh(2))).min(clear - 0.01).min(0.3);
            let d = (depth * (0.75 + 0.2 * hh(3))).min(0.24);
            if x + t > x1 {
                break;
            }
            let lean: f32 = if hh(4) < 0.06 { 0.25 } else { 0.0 };
            let bf = Frame::yaw(f.point([x + t / 2.0, y0, back + d / 2.0]), facing, 1.0);
            let bf = Frame {
                origin: bf.origin,
                x: bf.x * lean.cos() + bf.y * -lean.sin(),
                y: bf.y * lean.cos() + bf.x * lean.sin(),
                z: bf.z,
            };
            let c = bf.point([0.0, bh / 2.0, 0.0]);
            let size = [d, t, bh];
            self.plain_book(
                c,
                bf.z,
                bf.y,
                size,
                seed ^ (i * 131),
                MeshLighting::LightMap,
            );
            x += t + 0.0015 + if lean > 0.0 { bh * 0.25 } else { 0.0 };
            i += 1;
        }
        x
    }

    pub(super) fn cupboard_doors(&mut self, min: Vec3, max: Vec3) {
        let size = max - min;
        if min.y < 1.5 || size.y < 0.3 || size.x.max(size.z) < 0.6 {
            return;
        }
        let eye = v(self.l.spawn.eye);
        let along_x = size.x >= size.z;
        let (centre, n, a) = if along_x {
            let z = if eye.z > (min.z + max.z) / 2.0 {
                max.z
            } else {
                min.z
            };
            let n = Vec3::new(0.0, 0.0, if z == max.z { 1.0 } else { -1.0 });
            (
                Vec3::new((min.x + max.x) / 2.0, (min.y + max.y) / 2.0, z),
                n,
                Vec3::new(1.0, 0.0, 0.0),
            )
        } else {
            let x = if eye.x > (min.x + max.x) / 2.0 {
                max.x
            } else {
                min.x
            };
            let n = Vec3::new(if x == max.x { 1.0 } else { -1.0 }, 0.0, 0.0);
            (
                Vec3::new(x, (min.y + max.y) / 2.0, (min.z + max.z) / 2.0),
                n,
                Vec3::new(0.0, 0.0, 1.0),
            )
        };
        let width = size.x.max(size.z);
        let (hw, hh) = (width / 4.0 - 0.012, size.y / 2.0 - 0.03);
        let up = Vec3::new(0.0, 1.0, 0.0);
        let birch = self.c.birch;
        let brass = self.c.brass;
        let x = up.cross(n);
        let axes = [x, up, n];
        let _ = a;
        for side in [-1.0f32, 1.0] {
            let c = centre + x * (side * width / 4.0) + n * 0.009;
            let s = seed_of(c);
            let tint = self.board_tint(birch, s);
            let uv = Uv::Wood {
                size: 1.2,
                grain: 1,
                offset: [hash(s, 1) * 5.0, 0.0],
            };
            let mesh = self.mesh(birch, MeshLighting::LightMap, DENSITY_BAYS, c);
            oriented_box(mesh, c, axes, [hw, hh, 0.009], uv, tint, true, [0, 0, -1]);
            let pc = c + n * 0.012;
            let mesh = self.mesh(birch, MeshLighting::LightMap, DENSITY_BAYS, pc);
            oriented_box(
                mesh,
                pc,
                axes,
                [hw - 0.06, hh - 0.06, 0.004],
                uv,
                tint,
                true,
                [0, 0, -1],
            );
            let knob = c + x * (-side * (hw - 0.05)) - up * (hh - 0.06) + n * 0.02;
            let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, knob);
            oriented_box(
                mesh,
                knob,
                axes,
                [0.008, 0.008, 0.012],
                Uv::Unit,
                [1.0; 3],
                true,
                [0; 3],
            );
        }
    }

    pub(super) fn stove(&mut self, p: Vec3, facing: f32, s: Vec3) {
        if self.photo
            && let Some(half) = self.model(
                "scandinavian_masonry_heater",
                p,
                facing,
                s.y,
                1.0,
                MeshLighting::Probes,
                &|_| true,
            )
        {
            let k = s.y / STOVE_HEIGHT;
            let f = Frame::yaw(p, facing, 1.0);
            // The stone under the stove and its hearth plate: on the bare floor, the black
            // plate read as a stain beside the stove.
            let stone = self.mats.add(
                "hearth stone",
                Material {
                    base_color: [0.36, 0.345, 0.32],
                    roughness: 0.7,
                    bevel: 0.004,
                    ..Material::default()
                },
            );
            let mesh = self.mesh(stone, MeshLighting::LightMap, DENSITY_FURNITURE, p);
            oriented_box(
                mesh,
                f.point([0.0, HEARTH / 2.0, 0.0]),
                [f.x, f.y, f.z],
                [half[0], HEARTH / 2.0, half[1]],
                Uv::Unit,
                [1.0; 3],
                true,
                [0; 3],
            );
            // The round body stands beside the middle of the model, which has a hearth plate
            // and an iron arm: a patch as large as the model stood out from under it as a
            // black corner.
            self.contacts.push(Contact {
                centre: f.point([STOVE_BODY[0] * k, HEARTH, STOVE_BODY[1] * k]),
                half: [0.3 * k, 0.3 * k],
                yaw: facing,
                margin: 0.24,
                strength: 0.55,
            });
            // The flue of the model ends 10 cm over the stove: a pipe takes it to the ceiling.
            let ceiling = (self.l.architecture.rooms.iter())
                .filter(|r| {
                    let (lo, hi) = (v(r.min), v(r.max));
                    (lo.x..hi.x).contains(&p.x)
                        && (lo.z..hi.z).contains(&p.z)
                        && (lo.y - 0.1..hi.y).contains(&p.y)
                })
                .map(|r| r.max.y as f32)
                .fold(f32::MAX, f32::min);
            if ceiling < f32::MAX && half[0] > 0.0 {
                let foot = f.point([STOVE_FLUE[0] * k, s.y - 0.04, STOVE_FLUE[1] * k]);
                let black = self.c.black;
                self.thing("stove pipe", Some(Rest::Hangs), |b| {
                    let r = 0.104 * k;
                    let top = ceiling - foot.y;
                    let mesh = b.mesh(black, MeshLighting::LightMap, DENSITY_FURNITURE, foot);
                    lathe(
                        mesh,
                        &Frame::yaw(foot, facing, 1.0),
                        &[
                            (r, 0.0),
                            (r, top - 0.012),
                            (r, top - 0.012),
                            (r + 0.025, top - 0.008),
                            (r + 0.025, top - 0.008),
                            (r + 0.025, top),
                        ],
                        28,
                        0.5,
                        [1.0; 3],
                    );
                });
            }
            return;
        }
        let f = Frame::yaw(p, facing, 1.0);
        let paint = self.c.paint;
        let mesh = self.mesh(paint, MeshLighting::LightMap, DENSITY_FURNITURE, p);
        oriented_box(
            mesh,
            f.point([0.0, s.y / 2.0, 0.0]),
            [f.x, f.y, f.z],
            [s.x / 2.0, s.y / 2.0, s.z / 2.0],
            Uv::Unit,
            [1.0; 3],
            true,
            [0; 3],
        );
    }

    /// The wear of the floors: fine scratches along the planks, small dents, and specks of
    /// dust, at the scale of millimetres to centimetres. Decals of tiles of 1.4 m, each tile
    /// one of four parts of the texture, flipped at random, so that no two tiles side by side
    /// are the same. The wear has no soft patches: the edges of the tiles do not show.
    pub(super) fn floor_wear(&mut self) {
        let texture = self.tex.made(wear_texture());
        let wear = self.mats.add(
            "wear",
            Material {
                base_color: [0.42, 0.38, 0.33],
                base_color_texture: Some(texture),
                decal: true,
                ..Material::default()
            },
        );
        const TILE: f32 = 1.4;
        let slabs: Vec<(Vec3, Vec3)> = self
            .l
            .architecture
            .slabs
            .iter()
            .filter(|s| {
                s.material == layout::Material::Floor
                    && matches!(
                        s.part,
                        Arch::Floor | Arch::Gallery | Arch::Landing | Arch::Bridge
                    )
            })
            .map(|s| (v(s.min), v(s.max)))
            .collect();
        for (lo, hi) in slabs {
            let y = hi.y + 0.0012;
            // The planks run along the longer side: so do the scratches.
            let along_x = hi.x - lo.x >= hi.z - lo.z;
            let (nx, nz) = (
                ((hi.x - lo.x) / TILE).ceil() as usize,
                ((hi.z - lo.z) / TILE).ceil() as usize,
            );
            for i in 0..nx {
                for k in 0..nz {
                    let x0 = lo.x + i as f32 * TILE;
                    let z0 = lo.z + k as f32 * TILE;
                    let (x1, z1) = ((x0 + TILE).min(hi.x), (z0 + TILE).min(hi.z));
                    let under_rug = self.rugs.iter().any(|(f, half)| {
                        [(x0, z0), (x1, z0), (x0, z1), (x1, z1)]
                            .iter()
                            .any(|&(x, z)| {
                                let d = Vec3::new(x, f.origin.y, z) - f.origin;
                                (f.origin.y - y).abs() < 0.05
                                    && d.dot(f.x).abs() < half[0]
                                    && d.dot(f.z).abs() < half[1]
                            })
                    });
                    if under_rug {
                        continue;
                    }
                    let seed = seed_of(Vec3::new(x0, y, z0));
                    let h = |n: u32| hash(seed, 90 + n);
                    let (a, b) = ((h(0) * 2.0).floor() * 0.5, (h(1) * 2.0).floor() * 0.5);
                    // The share of the tile that the part covers (a tile cut at the edge of
                    // the floor takes the same share of its part).
                    let (fu, fv) = ((x1 - x0) / TILE * 0.5, (z1 - z0) / TILE * 0.5);
                    // Corners: (x0, z1), (x1, z1), (x1, z0), (x0, z0); the quad faces up.
                    let mut uvs = if along_x {
                        [[a, b + fv], [a + fu, b + fv], [a + fu, b], [a, b]]
                    } else {
                        [[a + fv, b], [a + fv, b + fu], [a, b + fu], [a, b]]
                    };
                    if h(2) < 0.5 {
                        uvs = [uvs[1], uvs[0], uvs[3], uvs[2]];
                    }
                    let mesh = self.meshes.get(
                        wear,
                        MeshLighting::Probes,
                        0.0,
                        true,
                        Vec3::new(x0, y, z0),
                    );
                    quad(
                        mesh,
                        Vec3::new(x0, y, z1),
                        Vec3::new(x1 - x0, 0.0, 0.0),
                        Vec3::new(0.0, 0.0, z0 - z1),
                        uvs,
                        [0.75 + 0.5 * h(3); 3],
                        false,
                    );
                }
            }
        }
    }
}

/// The texture of the wear of a floor (1,024 pixels for 2.8 m: about 2.7 mm a pixel), in
/// four parts of 1.4 m: fine scratches mostly along u (the planks), small dents, and specks.
/// The red channel is the darkness.
fn wear_texture() -> Texture {
    let n = 1024u32;
    let mut dark = vec![0f32; (n * n) as usize];
    let mut add = |x: i32, y: i32, v: f32| {
        let (x, y) = (x.rem_euclid(n as i32) as u32, y.rem_euclid(n as i32) as u32);
        let i = (y * n + x) as usize;
        dark[i] = (dark[i] + v).min(1.0);
    };
    for s in 0..2600u32 {
        let h = |k: u32| hash(s * 13 + 7, k);
        let (x0, y0) = (h(1) * n as f32, h(2) * n as f32);
        let len = 10.0 + h(3).powi(2) * 140.0;
        let a = (h(4) - 0.5) * if h(5) < 0.8 { 0.25 } else { 3.0 };
        let v = 0.15 + 0.35 * h(6);
        let steps = len as i32;
        for t in 0..steps {
            let f = t as f32;
            let w = (f / len * std::f32::consts::PI).sin();
            add((x0 + a.cos() * f) as i32, (y0 + a.sin() * f) as i32, v * w);
        }
    }
    for s in 0..9000u32 {
        let h = |k: u32| hash(s * 31 + 3, k);
        let (x, y) = ((h(1) * n as f32) as i32, (h(2) * n as f32) as i32);
        let v = 0.2 + 0.5 * h(3);
        add(x, y, v);
        if h(4) < 0.3 {
            add(x + 1, y, v * 0.6);
            add(x, y + 1, v * 0.6);
        }
    }
    let mut rgba = Vec::with_capacity((n * n * 4) as usize);
    for (i, d) in dark.iter().enumerate() {
        let speck = hash(i as u32, 77);
        let k = (d + if speck > 0.985 { 0.25 } else { 0.0 }).min(1.0);
        let b = (k * 255.0).round() as u8;
        rgba.extend([b, b, b, 255]);
    }
    Texture {
        compressed: None,
        width: n,
        height: n,
        rgba,
        color_space: ryn_render3d::ColorSpace::Linear,
    }
}

/// The texture of the marks on the walls: four soft, irregular smudges (one in each quarter),
/// each fading out before the edge of its quarter. The red channel is the darkness.
fn marks_texture() -> Texture {
    let n = 256u32;
    let half = n / 2;
    let mut rgba = Vec::with_capacity((n * n * 4) as usize);
    let noise = |q: u32, x: f32, y: f32, cells: f32| {
        let (fx, fy) = (x * cells, y * cells);
        let (ix, iy) = (fx.floor() as u32, fy.floor() as u32);
        let (tx, ty) = (fx - fx.floor(), fy - fy.floor());
        let h = |a: u32, b: u32| hash(q * 7919 + a * 131 + b * 17, 91);
        let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
        let top = h(ix, iy) + (h(ix + 1, iy) - h(ix, iy)) * sx;
        let bottom = h(ix, iy + 1) + (h(ix + 1, iy + 1) - h(ix, iy + 1)) * sx;
        top + (bottom - top) * sy
    };
    for y in 0..n {
        for x in 0..n {
            let q = (y / half) * 2 + x / half;
            let (u, v) = (
                (x % half) as f32 / half as f32,
                (y % half) as f32 / half as f32,
            );
            let (du, dv) = (u * 2.0 - 1.0, v * 2.0 - 1.0);
            let r = (du * du + dv * dv).sqrt();
            let fall = (1.0 - r).clamp(0.0, 1.0).powf(1.3);
            let cloud = 0.55 * noise(q, u, v, 3.0)
                + 0.3 * noise(q + 4, u, v, 8.0)
                + 0.15 * noise(q + 8, u, v, 24.0);
            let streak = noise(q + 12, u * 0.25, v * 6.0, 4.0);
            let k = (fall * (cloud * 1.6 - 0.35 + 0.3 * streak)).clamp(0.0, 1.0);
            let b = (k * 255.0).round() as u8;
            rgba.extend([b, b, b, 255]);
        }
    }
    Texture {
        compressed: None,
        width: n,
        height: n,
        rgba,
        color_space: ryn_render3d::ColorSpace::Linear,
    }
}
