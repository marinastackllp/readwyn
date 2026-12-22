//! The furniture of a scene (`docs/library/3d.md`, "Materials and models"): the reading
//! tables, the benches, the armchairs, the side tables, the floor lamps, the rugs, the
//! ladders, the lamps of the layout, and the models of the assets that they use.

use super::*;

impl Builder<'_> {
    pub(super) fn furniture(&mut self, f: &layout::Furniture) {
        let (p, facing, s) = (v(f.position), f.facing as f32, v(f.size));
        match f.kind {
            FurnitureKind::ReadingTable {
                seats,
                chairs_per_side,
            } => self.reading_table(p, facing, s, seats, chairs_per_side),
            FurnitureKind::Bench => self.bench(p, facing, s),
            FurnitureKind::Armchair => self.armchair(p, facing, s),
            FurnitureKind::FloorLamp => self.floor_lamp(p, facing),
            FurnitureKind::SideTable => self.side_table(p, facing, s),
            FurnitureKind::Rug => self.rug(p, facing, s),
            FurnitureKind::Ladder => self.ladder(p, facing, s),
            FurnitureKind::Desk => self.desk(p, facing, s),
            FurnitureKind::Cabinet => self.card_catalogue(p, facing, s),
            FurnitureKind::Stove => self.stove(p, facing, s),
            FurnitureKind::LowTable => self.low_table(p, facing, s),
            FurnitureKind::Bookcase => self.bookcase(p, facing, s),
            FurnitureKind::Sofa => self.sofa(p, facing, s),
            FurnitureKind::CoatStand => self.coat_stand(p, facing, s),
            FurnitureKind::UmbrellaStand => self.umbrella_stand(p, facing, s),
            FurnitureKind::NoticeBoard => self.notice_board(p, facing, s),
            FurnitureKind::Trolley => self.trolley(p, facing, s),
            FurnitureKind::MagazineRack => self.magazine_rack(p, facing, s),
            FurnitureKind::Stool => self.stool(p, facing, s),
            FurnitureKind::Rail => {
                let fr = Frame::yaw(p, facing, 1.0);
                let brass = self.c.brass;
                let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, p);
                let rail = Frame {
                    origin: fr.point([-s.x / 2.0, 0.0, 0.0]),
                    x: fr.y,
                    y: fr.x,
                    z: fr.z * -1.0,
                };
                lathe(
                    mesh,
                    &rail,
                    &[(0.0, 0.0), (0.014, 0.0), (0.014, s.x), (0.0, s.x)],
                    12,
                    0.2,
                    [1.0; 3],
                );
                let n = (s.x / 1.0).ceil() as usize;
                for k in 0..=n {
                    let q = fr.point([-s.x / 2.0 + s.x * k as f32 / n as f32, 0.0, -0.04]);
                    let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, q);
                    oriented_box(
                        mesh,
                        q,
                        [fr.x, fr.y, fr.z],
                        [0.008, 0.008, 0.045],
                        Uv::Unit,
                        [1.0; 3],
                        true,
                        [0; 3],
                    );
                }
            }
        }
    }

    /// An oak box in the frame of a piece of furniture: `centre` and `half` in its local
    /// coordinates, the grain along its longest side.
    pub(super) fn wood_part(
        &mut self,
        f: &Frame,
        material: usize,
        centre: [f32; 3],
        half: [f32; 3],
    ) {
        self.wood_part_tinted(f, material, centre, half, [1.0; 3]);
    }

    /// A box of wood as [`Self::wood_part`], its tone times `k`: [`WALNUT`] darkens the oak to
    /// a walnut, in the same draw as the oak.
    pub(super) fn wood_part_tinted(
        &mut self,
        f: &Frame,
        material: usize,
        centre: [f32; 3],
        half: [f32; 3],
        k: [f32; 3],
    ) {
        let p = f.point(centre);
        let s = seed_of(p);
        let tint = self.board_tint(material, s);
        let tint = [tint[0] * k[0], tint[1] * k[1], tint[2] * k[2]];
        let n = |a: Vec3| a.normalize();
        let reach = [0, 1, 2].map(|i| {
            let [x, y, z] = [n(f.x), n(f.y), n(f.z)];
            x.to_array()[i].abs() * half[0]
                + y.to_array()[i].abs() * half[1]
                + z.to_array()[i].abs() * half[2]
        });
        let reach = Vec3::from(reach);
        let offset = self.board_offset(
            material,
            p - reach,
            p + reach,
            [hash(s, 1) * 6.0, hash(s, 2) * 6.0],
        );
        let uv = Uv::Wood {
            size: 1.2,
            grain: geometry::longest(half),
            offset,
        };
        let mesh = self.mesh(material, MeshLighting::LightMap, DENSITY_FURNITURE, p);
        oriented_box(
            mesh,
            p,
            [n(f.x), n(f.y), n(f.z)],
            half,
            uv,
            tint,
            true,
            [0; 3],
        );
    }

    fn reading_table(&mut self, p: Vec3, facing: f32, s: Vec3, seats: Seats, chairs: usize) {
        let f = Frame::yaw(p, facing, 1.0);
        let length = s.z;
        let l = length / 2.0;
        let oak = self.c.oak;
        self.wood_part(&f, oak, [0.0, 0.74, 0.0], [0.5, 0.02, l]);
        for x in [-0.42f32, 0.42] {
            self.wood_part(&f, oak, [x, 0.66, 0.0], [0.02, 0.05, l - 0.12]);
        }
        for z in [-(l - 0.12), l - 0.12] {
            self.wood_part(&f, oak, [0.0, 0.66, z], [0.42, 0.05, 0.02]);
            for x in [-0.42f32, 0.42] {
                self.wood_part(&f, oak, [x, 0.36, z], [0.025, 0.36, 0.025]);
                self.contacts.push(Contact {
                    centre: f.point([x, 0.0, z]),
                    half: [0.025, 0.025],
                    yaw: facing,
                    margin: 0.035,
                    strength: 0.55,
                });
            }
        }
        // No contact shadow under the top: the light map holds its shade (16 texels a
        // metre on the floor under a table of 1 m), and a dark patch on top of it took the
        // floor under the table to black (docs/library/3d.md, "Reading at a table"). The
        // legs have their own.
        match seats {
            Seats::Benches => {
                let mixed = hash(seed_of(p), 21) < 0.7;
                let chair_side = if hash(seed_of(p), 22) < 0.5 {
                    -1.0
                } else {
                    1.0
                };
                for u in [-0.85f32, 0.85] {
                    if mixed && u.signum() == chair_side {
                        let n = (length / 0.75).floor().max(2.0) as usize;
                        self.table_chairs(&f, p, length, n, &[chair_side]);
                        continue;
                    }
                    let at = f.point([u, 0.0, 0.0]);
                    self.bench_of(
                        at,
                        facing + FRAC_PI_2,
                        Vec3::new(2.0 * (l - 0.2), 0.46, 0.34),
                    );
                }
            }
            Seats::Chairs => {
                if hash(seed_of(p), 23) < 0.33 {
                    let bench_side = if hash(seed_of(p), 24) < 0.5 {
                        -1.0f32
                    } else {
                        1.0
                    };
                    self.table_chairs(&f, p, length, chairs.max(2), &[-bench_side]);
                    self.bench_of(
                        f.point([bench_side * 0.85, 0.0, 0.0]),
                        facing + FRAC_PI_2,
                        Vec3::new(2.0 * (l - 0.2), 0.46, 0.34),
                    );
                } else {
                    self.table_chairs(&f, p, length, chairs.max(2), &[-1.0, 1.0]);
                }
            }
        }
        self.table_things(&f, p, length);
    }

    fn bench(&mut self, p: Vec3, facing: f32, s: Vec3) {
        self.bench_of(p, facing, s);
    }

    /// A model of the assets at `at`, turned by `yaw`, `height` tall (or scaled by
    /// `scale` if `height` is 0), standing on its lowest point. `parts` keeps only the parts
    /// whose name passes. Gives the half size of its footprint, or None without the model.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn model(
        &mut self,
        name: &str,
        at: Vec3,
        yaw: f32,
        height: f32,
        scale: f32,
        lighting: MeshLighting,
        parts: &dyn Fn(&str) -> bool,
    ) -> Option<[f32; 2]> {
        let (lo, hi) = model_bounds(name, parts)?;
        let k = if height > 0.0 {
            height / (hi[1] - lo[1]).max(1e-4)
        } else {
            scale
        };
        self.model_framed(name, &Frame::yaw(at, yaw, 1.0), k, lighting, parts)
    }

    /// A model of the assets in the frame `f` (its origin is where the middle of the foot of
    /// the model goes; its axes are not scaled), scaled by `k`. Leaves out the parts of a
    /// transparent material (the glass of a clock or a frame, the lenses of spectacles): the
    /// renderer draws no transparency, and an opaque pane would hide what is behind it. The
    /// textures of a model smaller than 35 cm are at most 512 pixels wide. Gives the half
    /// size of its footprint, or None without the model.
    pub(super) fn model_framed(
        &mut self,
        name: &str,
        f: &Frame,
        k: f32,
        lighting: MeshLighting,
        parts: &dyn Fn(&str) -> bool,
    ) -> Option<[f32; 2]> {
        self.thing(name, None, |b| {
            b.model_framed_parts(name, f, k, lighting, parts)
        })
    }

    pub(super) fn model_framed_parts(
        &mut self,
        name: &str,
        f: &Frame,
        k: f32,
        lighting: MeshLighting,
        parts: &dyn Fn(&str) -> bool,
    ) -> Option<[f32; 2]> {
        let model = assets::model(name)?;
        let (lo, hi) = model_bounds(name, parts)?;
        let centre = [(lo[0] + hi[0]) / 2.0, lo[1], (lo[2] + hi[2]) / 2.0];
        let at = f.origin;
        // One view never shows the same model twice with the same turn and size: a turn that
        // a thing of this model already has (within 2°, at the same size) turns a little on.
        let mut f = Frame { ..*f };
        for _ in 0..40 {
            let yaw = (-f.x.z).atan2(f.x.x);
            let taken = self.placed.iter().any(|p| {
                let turn = (p.yaw - yaw).rem_euclid(TAU);
                p.name == name && turn.min(TAU - turn) < 0.035 && (p.scale / k - 1.0).abs() < 0.009
            });
            if !taken {
                break;
            }
            let (s, c) = (0.06f32).sin_cos();
            let turn = |v: Vec3| Vec3::new(v.x * c + v.z * s, v.y, -v.x * s + v.z * c);
            f = Frame {
                origin: f.origin,
                x: turn(f.x),
                y: turn(f.y),
                z: turn(f.z),
            };
        }
        let f = &f;
        let scaled = Frame {
            origin: at,
            x: f.x * k,
            y: f.y * k,
            z: f.z * k,
        };
        let scaled = Frame {
            origin: scaled.point([-centre[0], -centre[1], -centre[2]]),
            ..scaled
        };
        // The textures of a small thing need fewer pixels.
        let extent = (0..3).map(|i| hi[i] - lo[i]).fold(0.0f32, f32::max) * k;
        let max = if extent < 0.35 { 512 } else { 1024 };
        for p in model.parts.iter().filter(|p| parts(&p.name)) {
            if model.materials.get(p.material).is_some_and(|m| m.blend) {
                continue;
            }
            let mat = self.model_material(name, model, p.material, max);
            let density = if lighting == MeshLighting::LightMap {
                self.object_density
            } else {
                0.0
            };
            let mesh = self.meshes.get(mat, lighting, density, false, at);
            transformed(
                mesh,
                &scaled,
                &p.positions,
                &p.normals,
                &p.uvs,
                &p.indices,
                [1.0; 3],
            );
        }
        self.placed.push(Placed {
            name: name.to_string(),
            at: at.to_array(),
            yaw: (-f.x.z).atan2(f.x.x),
            scale: k,
        });
        Some([(hi[0] - lo[0]) * k / 2.0, (hi[2] - lo[2]) * k / 2.0])
    }

    pub(super) fn model_material(
        &mut self,
        name: &str,
        model: &gltf::Model,
        i: usize,
        max: u32,
    ) -> usize {
        if let Some(&m) = self.models.get(&(name.to_string(), i)) {
            return m;
        }
        let mm = model.materials.get(i).cloned().unwrap_or_default();
        let base_kind = if mm.alpha_cutoff.is_some() {
            Kind::ColorMasked
        } else {
            Kind::Color
        };
        let orm = mm.metallic_roughness_texture.clone().map(|path| {
            // Poly Haven's "arm" images hold the occlusion in red as well.
            let occlusion = mm.occlusion_texture.clone().or_else(|| {
                path.file_name()
                    .and_then(|n| n.to_str())
                    .filter(|n| n.contains("_arm_"))
                    .map(|_| path.clone())
            });
            self.tex.file(&path, Kind::Orm { occlusion }, max)
        });
        let material = Material {
            base_color: [mm.base_color[0], mm.base_color[1], mm.base_color[2]],
            base_color_texture: mm
                .base_texture
                .as_ref()
                .map(|t| self.tex.file(t, base_kind, max)),
            normal_texture: mm
                .normal_texture
                .as_ref()
                .map(|t| self.tex.file(t, Kind::Linear, max)),
            normal_scale: mm.normal_scale,
            orm_texture: orm,
            roughness: if mm.blend { 0.05 } else { mm.roughness },
            metalness: mm.metalness,
            alpha_cutoff: mm.alpha_cutoff,
            double_sided: mm.double_sided,
            ..Material::default()
        };
        let m = self.mats.add(&format!("model {name} {i}"), material);
        self.models.insert((name.to_string(), i), m);
        m
    }

    fn armchair(&mut self, p: Vec3, facing: f32, s: Vec3) {
        if self.armchair_of(p, facing) {
            return;
        }
        let f = Frame::yaw(p, facing, 1.0);
        let wool = self.c.fabric;
        let mesh = self.mesh(wool, MeshLighting::LightMap, DENSITY_FURNITURE, p);
        oriented_box(
            mesh,
            f.point([0.0, 0.22, 0.0]),
            [f.x, f.y, f.z],
            [s.x / 2.0, 0.22, s.z / 2.0],
            Uv::Metres {
                size: 1.0,
                offset: [0.0; 2],
            },
            [1.0; 3],
            true,
            [0; 3],
        );
        oriented_box(
            mesh,
            f.point([0.0, s.y / 2.0, -s.z * 0.4]),
            [f.x, f.y, f.z],
            [s.x / 2.0, s.y / 2.0, s.z * 0.1],
            Uv::Metres {
                size: 1.0,
                offset: [0.0; 2],
            },
            [1.0; 3],
            true,
            [0; 3],
        );
    }

    fn side_table(&mut self, p: Vec3, facing: f32, s: Vec3) {
        self.side_table_of(p, facing, s.y.max(0.45));
    }

    fn floor_lamp(&mut self, p: Vec3, facing: f32) {
        const DESIGNS: [&str; 4] = [
            "floor lamp cone",
            "floor lamp drum",
            "floor lamp dome",
            "floor lamp tripod",
        ];
        let design = DESIGNS[self.picker.next("floor lamp", DESIGNS.len())];
        let (_, size) = self.picker.variant(design);
        self.mark(design, p, facing, size);
        let f = Frame::yaw(p, facing, 1.0);
        let (brass, satin, shade, glow) =
            (self.c.brass, self.c.brass_satin, self.c.shade, self.c.glow);
        let stem_foot = if design == "floor lamp tripod" {
            let x = f.x.normalize();
            for i in 0..3 {
                let a = i as f32 / 3.0 * TAU + facing;
                let foot = f.point([a.cos() * 0.24, 0.0, a.sin() * 0.24]);
                let top = f.point([0.0, 0.62, 0.0]);
                let oak = self.c.oak_turned;
                let lf = dress_leg_frame(foot, top, x);
                let len = (top - foot).length();
                let mesh = self.mesh(oak, MeshLighting::Probes, 0.0, p);
                lathe(mesh, &lf, &[(0.014, 0.0), (0.017, len)], 10, 0.6, [1.0; 3]);
                self.contacts.push(Contact {
                    centre: Vec3::new(foot.x, p.y, foot.z),
                    half: [0.015, 0.015],
                    yaw: facing,
                    margin: 0.03,
                    strength: 0.55,
                });
            }
            let mesh = self.mesh(satin, MeshLighting::Probes, 0.0, p);
            lathe(mesh, &f, &[(0.03, 0.58), (0.03, 0.66)], 16, 0.3, [1.0; 3]);
            0.62
        } else {
            let mesh = self.mesh(satin, MeshLighting::Probes, 0.0, p);
            lathe(
                mesh,
                &f,
                // A repeated point makes a crease (`lathe`): the rim of the base does not take
                // the normal of its underside and the light of the floor below it.
                &[
                    (0.0, 0.0),
                    (0.16, 0.0),
                    (0.16, 0.0),
                    (0.15, 0.025),
                    (0.15, 0.025),
                    (0.0, 0.025),
                ],
                32,
                0.3,
                [1.0; 3],
            );
            0.02
        };
        let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, p);
        lathe(
            mesh,
            &f,
            &[(0.009, stem_foot), (0.009, 1.5)],
            10,
            0.3,
            [1.0; 3],
        );
        let arm = Frame {
            origin: f.point([0.0, 1.5, 0.0]),
            x: f.y,
            y: f.x,
            z: f.z * -1.0,
        };
        lathe(mesh, &arm, &[(0.008, 0.0), (0.008, 0.42)], 8, 0.3, [1.0; 3]);
        let sf = Frame {
            origin: f.point([0.42, 1.30, 0.0]),
            ..f
        };
        match design {
            "floor lamp drum" => {
                let mesh = self.mesh(shade, MeshLighting::Probes, 0.0, p);
                lathe(
                    mesh,
                    &sf,
                    &[(0.2 * size, -0.04), (0.2 * size, 0.22)],
                    40,
                    // The texture once from hem to hem (`shade_texture`).
                    0.26,
                    [1.0; 3],
                );
                let mesh = self.mesh(glow, MeshLighting::Probes, 0.0, p);
                disc(mesh, &sf, 0.18 * size, -0.01, 24, false, [1.0; 3]);
            }
            "floor lamp dome" => {
                let shade_brass = {
                    let m = Material {
                        double_sided: true,
                        ..self.mats.list[brass].clone()
                    };
                    self.mats.add("brass shade", m)
                };
                let mesh = self.mesh(shade_brass, MeshLighting::Probes, 0.0, p);
                let prof: Vec<(f32, f32)> = (0..=10)
                    .map(|i| {
                        let a = FRAC_PI_2 * i as f32 / 10.0;
                        (a.cos() * 0.19 * size, a.sin() * 0.2)
                    })
                    .collect();
                lathe(mesh, &sf, &prof, 40, 0.4, [1.0; 3]);
                let mesh = self.mesh(glow, MeshLighting::Probes, 0.0, p);
                disc(mesh, &sf, 0.17 * size, 0.02, 24, false, [1.0; 3]);
            }
            _ => {
                let mesh = self.mesh(shade, MeshLighting::Probes, 0.0, p);
                lathe(
                    mesh,
                    &sf,
                    &[(0.19 * size, 0.0), (0.11 * size, 0.22)],
                    40,
                    (0.08 * size).hypot(0.22),
                    [1.0; 3],
                );
                let mesh = self.mesh(glow, MeshLighting::Probes, 0.0, p);
                disc(mesh, &sf, 0.17 * size, 0.03, 24, false, [1.0; 3]);
            }
        }
        if design != "floor lamp tripod" {
            // The dark middle of the patch reaches the rim of the base: with the patch of the
            // base itself (0.16 m, 0.45), the floor at the foot of the lamp was as light as
            // the floor around it, and the lamp read as set on the floor, not standing on it.
            self.contacts.push(Contact {
                centre: p,
                half: [0.19, 0.19],
                yaw: facing,
                margin: 0.06,
                strength: 0.6,
            });
        }
    }

    fn rug(&mut self, p: Vec3, facing: f32, s: Vec3) {
        let k = (seed_of(p) % 3) as usize;
        let wool = self.rug_material(k);
        let f = Frame::yaw(p, facing, 1.0);
        let centre = f.point([0.0, RUG / 2.0, 0.0]);
        self.rugs.push((f, [s.x / 2.0, s.z / 2.0]));
        let mesh = self.mesh(wool, MeshLighting::LightMap, DENSITY_RUG, centre);
        oriented_box(
            mesh,
            centre,
            [f.x, f.y, f.z],
            [s.x / 2.0, RUG / 2.0, s.z / 2.0],
            Uv::Unit,
            [1.0; 3],
            true,
            [0, -1, 0],
        );
    }

    fn rug_material(&mut self, k: usize) -> usize {
        let name = format!("rug {k}");
        if let Some(&m) = self.mats.by_name.get(&name) {
            return m;
        }
        let texture = self.tex.made(rug_texture(k));
        let wool = self.mats.list[self.c.wool[k]].clone();
        self.mats.add(
            &name,
            Material {
                base_color: [1.0; 3],
                base_color_texture: Some(texture),
                // The weave of the photo is finer than the rug: no relief over the whole rug.
                normal_texture: None,
                roughness: 0.97,
                ..wool
            },
        )
    }

    fn ladder(&mut self, p: Vec3, facing: f32, s: Vec3) {
        let base = Frame::yaw(p, facing, 1.0);
        let lean = (0.32f32 / s.y).atan();
        let f = base.tilted(lean);
        let oak = self.c.oak;
        let length = s.y / lean.cos();
        for x in [-(s.x / 2.0 - 0.025), s.x / 2.0 - 0.025] {
            self.wood_part(
                &f,
                oak,
                [x, length / 2.0, 0.0],
                [0.022, length / 2.0, 0.035],
            );
            self.contacts.push(Contact {
                centre: base.point([x, 0.0, 0.0]),
                half: [0.022, 0.035],
                yaw: facing,
                margin: 0.035,
                strength: 0.5,
            });
        }
        let mut y = 0.3;
        while y < length - 0.15 {
            self.wood_part(&f, oak, [0.0, y, 0.0], [s.x / 2.0 - 0.04, 0.014, 0.025]);
            y += 0.3;
        }
        let brass = self.c.brass;
        for x in [-(s.x / 2.0 - 0.025), s.x / 2.0 - 0.025] {
            let q = f.point([x, length - 0.02, -0.03]);
            let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, q);
            oriented_box(
                mesh,
                q,
                [f.x, f.y, f.z],
                [0.01, 0.04, 0.03],
                Uv::Unit,
                [1.0; 3],
                true,
                [0; 3],
            );
        }
    }

    pub(super) fn lamp(&mut self, lamp: &layout::Lamp) {
        let p = v(lamp.position);
        let (brass, black, glow, bulb) = (self.c.brass, self.c.black, self.c.glow, self.c.bulb);
        let shade_brass = {
            let m = Material {
                double_sided: true,
                ..self.mats.list[brass].clone()
            };
            self.mats.add("brass shade", m)
        };
        match lamp.kind {
            LampKind::Pendant => {
                let f = Frame::yaw(p, 0.0, 1.0);
                let mesh = self.mesh(shade_brass, MeshLighting::Probes, 0.0, p);
                let shade = [
                    (0.2, -0.08),
                    (0.17, -0.03),
                    (0.09, 0.05),
                    (0.05, 0.09),
                    (0.0, 0.1),
                ];
                lathe(mesh, &f, &shade, 40, 0.4, [1.0; 3]);
                let mesh = self.mesh(glow, MeshLighting::Probes, 0.0, p);
                disc(mesh, &f, 0.18, -0.06, 32, false, [1.0; 3]);
                if let Some(ceiling) = lamp.ceiling {
                    let mesh = self.mesh(black, MeshLighting::Probes, 0.0, p);
                    lathe(
                        mesh,
                        &f,
                        &[(0.003, 0.1), (0.003, ceiling as f32 - p.y)],
                        6,
                        0.3,
                        [1.0; 3],
                    );
                    let rose = Frame::yaw(Vec3::new(p.x, ceiling as f32, p.z), 0.0, 1.0);
                    let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, p);
                    lathe(
                        mesh,
                        &rose,
                        &[(0.0, -0.025), (0.05, -0.025), (0.05, 0.0)],
                        24,
                        0.3,
                        [1.0; 3],
                    );
                }
            }
            LampKind::Table => self.table_lamp(p),
            LampKind::Floor => {
                // The floor lamp is a piece of furniture; its bulb glows under the shade.
                let mesh = self.mesh(bulb, MeshLighting::Probes, 0.0, p);
                let f = Frame::yaw(p, 0.0, 1.0);
                lathe(
                    mesh,
                    &f,
                    &[
                        (0.0, -0.03),
                        (0.03, -0.02),
                        (0.035, 0.0),
                        (0.03, 0.02),
                        (0.0, 0.03),
                    ],
                    12,
                    0.3,
                    [1.0; 3],
                );
            }
        }
    }
}
