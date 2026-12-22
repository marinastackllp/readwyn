//! The bays of a scene (`docs/library/3d.md`, "Materials and models"): the shelves, the
//! objects on them (stacks, storage boxes, bookends, open books, cups), the lights of the
//! bays, and the brass plates.

use super::*;

impl Builder<'_> {
    pub(super) fn bay(&mut self, bay: &Bay) {
        let w = BAY_WIDTH as f32;
        let top = bay.height() as f32;
        let depth = BAY_DEPTH as f32;
        let (side, board, plinth) = (SIDE as f32, BOARD as f32, PLINTH as f32);
        let mut boards: Vec<([f32; 2], [f32; 2], [f32; 2])> = vec![
            ([0.0, side], [0.0, top], [-depth, 0.0]),
            ([w - side, w], [0.0, top], [-depth, 0.0]),
            ([side, w - side], [top - board, top], [-depth, 0.0]),
            ([side, w - side], [0.0, top], [-depth, -depth + 0.012]),
        ];
        for shelf in &bay.shelves {
            let y = shelf.y as f32;
            boards.push(([side, w - side], [y - board, y], [-depth + 0.012, -0.004]));
        }
        // The plinth closes the base from the floor to the lowest shelf, its face 1.5 cm
        // behind the front of the sides: a deeper recess shows the floor between the sides
        // from a crouch, and the bay reads as raised on two legs.
        if bay.shelves.first().is_some_and(|s| s.y >= PLINTH) {
            boards.push((
                [side, w - side],
                [0.0, plinth - board],
                [-depth + 0.012, -PLINTH_RECESS],
            ));
        }
        if bay.origin.y < self.floor_under(v(bay.origin)) as f64 + 0.05 {
            self.contacts.push(Contact {
                centre: v(bay.point(BAY_WIDTH / 2.0, 0.0, -0.12)),
                half: [w / 2.0, 0.15],
                yaw: bay.facing() as f32,
                margin: 0.12,
                strength: 0.65,
            });
        }
        self.bay_light(bay);
        let birch = self.c.birch;
        for (x, y, z) in boards {
            let a = bay.point(x[0] as f64, y[0] as f64, z[0] as f64);
            let b = bay.point(x[1] as f64, y[1] as f64, z[1] as f64);
            let centre = (v(a) + v(b)) * 0.5;
            let half = [
                (x[1] - x[0]) / 2.0,
                (y[1] - y[0]) / 2.0,
                (z[1] - z[0]) / 2.0,
            ];
            let s = seed_of(centre);
            let tint = self.board_tint(birch, s);
            let (lo, hi) = (v(a).min(v(b)), v(a).max(v(b)));
            self.solids.add(lo, hi);
            let offset = self.board_offset(birch, lo, hi, [hash(s, 1) * 7.0, hash(s, 2) * 7.0]);
            let uv = Uv::Wood {
                size: 1.2,
                grain: geometry::longest(half),
                offset,
            };
            let mesh = self.mesh(birch, MeshLighting::LightMap, DENSITY_BAYS, centre);
            oriented_box(
                mesh,
                centre,
                [v(bay.right), v(bay.up()), v(bay.normal)],
                half,
                uv,
                tint,
                true,
                [0; 3],
            );
        }
    }

    pub(super) fn object(&mut self, o: &layout::ObjectSlot) {
        let p = v(o.position);
        let facing = o.facing as f32;
        let size = v(o.size);
        let on_shelf = matches!(o.spot, Spot::Shelf { .. });
        // In a bay the probes are wider than a shelf and leak the light of the room onto it:
        // the objects there take a light map (docs/library/3d.md, "The light").
        let lighting = if on_shelf {
            MeshLighting::LightMap
        } else {
            MeshLighting::Probes
        };
        match o.kind {
            ObjectKind::Plant => self.plant(p, facing, size, lighting, o.spot),
            ObjectKind::Vase | ObjectKind::GlazedVase => {
                self.vessel(p, size, o.kind == ObjectKind::GlazedVase, lighting)
            }
            ObjectKind::Print => self.print(o),
            ObjectKind::StorageBox => self.storage_box(p, facing, size, o.seed),
            ObjectKind::Bookend => self.bookend(p, facing, size.y),
        }
        if let Spot::Shelf { bay, shelf } = o.spot
            && matches!(
                o.kind,
                ObjectKind::Vase | ObjectKind::GlazedVase | ObjectKind::Plant | ObjectKind::Print
            )
        {
            self.shelf_stack(bay, shelf, p, o.seed);
        }
    }

    fn shelf_stack(&mut self, bay: usize, shelf: usize, object: Vec3, seed: u32) {
        if hash(seed, 51) > 0.75 {
            return;
        }
        let b = &self.l.bays[bay];
        let Some(sh) = b.shelves.get(shelf) else {
            return;
        };
        if sh.clear < 0.2 {
            return;
        }
        let width = BAY_WIDTH as f32;
        let x = (object - v(b.origin)).dot(v(b.right));
        let room = 0.17;
        let xs = if x < width / 2.0 { x + 0.26 } else { x - 0.26 };
        if xs < room || xs > width - room {
            return;
        }
        if hash(seed, 52) < 0.5 {
            let f = Frame {
                origin: v(b.point(0.0, 0.0, 0.0)),
                x: v(b.right),
                y: Vec3::new(0.0, 1.0, 0.0),
                z: v(b.normal),
            };
            let (x0, x1) = if x < width / 2.0 {
                (x + 0.13, width - SIDE as f32 - 0.03 - 0.12 * hash(seed, 53))
            } else {
                (SIDE as f32 + 0.03 + 0.12 * hash(seed, 53), x - 0.13)
            };
            if x1 - x0 > 0.15 {
                let clear = sh.clear as f32;
                self.book_row(
                    &f,
                    x0,
                    x1,
                    sh.y as f32,
                    clear,
                    0.22,
                    -BAY_DEPTH as f32 + 0.03,
                    seed ^ 0x6b,
                );
                return;
            }
        }
        let at = v(b.point(xs as f64, sh.y, -0.16));
        // Most stacks show their spines, some the edges of their pages.
        let turn = if hash(seed, 54) < 0.75 { -1.0 } else { 1.0 };
        let yaw = b.facing() as f32 + turn * std::f32::consts::FRAC_PI_2;
        self.book_stack_lit(at, yaw, seed ^ 0x5ac4, MeshLighting::LightMap, 1.0);
    }

    fn bay_light(&mut self, bay: &Bay) {
        let top = bay.height() as f32;
        let base = Frame {
            origin: v(bay.point(BAY_WIDTH / 2.0, 0.0, 0.0)),
            x: v(bay.right),
            y: Vec3::new(0.0, 1.0, 0.0),
            z: v(bay.normal),
        };
        self.bar_light(
            &base,
            BarLight {
                half: 0.24,
                up: top - BOARD as f32 * 0.5 + 0.005,
                wall: 0.0,
                out: 0.1,
                back: 0.22,
                intensity: 0.2,
                cone: (0.2, 1.25),
                spots: 3,
            },
        );
    }

    fn storage_box(&mut self, p: Vec3, facing: f32, size: Vec3, seed: u32) {
        self.thing("storage box", Some(Rest::Stands), |b| {
            b.storage_box_parts(p, facing, size, seed)
        });
    }

    fn storage_box_parts(&mut self, p: Vec3, facing: f32, size: Vec3, seed: u32) {
        let f = Frame::yaw(p, facing, 1.0);
        if self.photo && seed.is_multiple_of(3) {
            let k = self.picker.next("basket", 2);
            let (turn, scale) = self.picker.variation("basket");
            let name = ["wicker_basket_01", "wicker_basket_02"][k];
            let yaw = facing + (turn / TAU - 0.5) * 0.3;
            // As tall as the slot allows, and never wider or deeper than the slot: a basket
            // stays on its shelf.
            let height = model_size(name).map_or(size.y * 0.95 * scale, |m| {
                let k = (size.y * 0.95 * scale / m[1])
                    .min(size.x * 0.92 / m[0])
                    .min(size.z * 0.92 / m[2]);
                m[1] * k
            });
            if let Some(half) =
                self.model(name, p, yaw, height, 1.0, MeshLighting::LightMap, &|_| true)
            {
                self.contacts.push(Contact {
                    centre: p,
                    half,
                    yaw,
                    margin: 0.03,
                    strength: 0.5,
                });
                return;
            }
        }
        // The cloths of the boxes: natural linen, a warm grey, olive, and rust.
        const BOXES: [[f32; 3]; 4] = [
            [1.0; 3],
            [0.62, 0.64, 0.68],
            [0.50, 0.56, 0.48],
            [0.80, 0.52, 0.38],
        ];
        let linen = self.c.linen;
        let centre = f.point([0.0, size.y / 2.0, 0.0]);
        let yaw = facing + (hash(seed, 3) - 0.5) * 0.06;
        let ff = Frame::yaw(p, yaw, 1.0);
        let mesh = self.mesh(linen, MeshLighting::LightMap, self.object_density, centre);
        oriented_box(
            mesh,
            ff.point([0.0, size.y / 2.0, 0.0]),
            [ff.x, ff.y, ff.z],
            [size.x / 2.0 - 0.005, size.y / 2.0, size.z / 2.0],
            Uv::Metres {
                size: 0.5,
                offset: [hash(seed, 1), hash(seed, 2)],
            },
            BOXES[(hash(seed, 61) * 4.0) as usize % 4],
            true,
            [0; 3],
        );
        let oak = self.c.oak;
        self.wood_part(
            &ff,
            oak,
            [0.0, size.y * 0.72, size.z / 2.0 + 0.003],
            [0.04, 0.009, 0.003],
        );
        self.contacts.push(Contact {
            centre: p,
            half: [size.x / 2.0, size.z / 2.0],
            yaw,
            margin: 0.02,
            strength: 0.5,
        });
    }

    pub(super) fn bookend(&mut self, p: Vec3, facing: f32, height: f32) {
        let f = Frame::yaw(p, facing, 1.0);
        let steel = self.c.steel;
        let mesh = self.mesh(steel, MeshLighting::Probes, 0.0, p);
        oriented_box(
            mesh,
            f.point([0.0, height / 2.0, 0.0]),
            [f.x, f.y, f.z],
            [0.002, height / 2.0, 0.06],
            Uv::Unit,
            [1.0; 3],
            true,
            [0; 3],
        );
    }

    pub(super) fn plates(&mut self) {
        let l = self.l;
        let mut list: Vec<(Vec3, f32, crate::plates::Plate)> = Vec::new();
        for label in &l.labels {
            list.push((
                v(label.position),
                label.facing as f32,
                crate::plates::label(label),
            ));
        }
        for sign in &l.signs {
            list.push((
                v(sign.position),
                sign.facing as f32,
                crate::plates::sign(sign),
            ));
        }
        for board in &l.boards {
            list.push((
                v(board.position),
                board.facing as f32,
                crate::plates::board(board),
            ));
        }
        if list.is_empty() {
            return;
        }
        let plates: Vec<crate::plates::Plate> = list
            .iter_mut()
            .map(|(_, _, p)| {
                std::mem::replace(
                    p,
                    crate::plates::Plate {
                        width: 0.0,
                        height: 0.0,
                        runs: Vec::new(),
                    },
                )
            })
            .collect();
        let atlas = crate::plates::atlas(&plates);
        let texture = self.tex.made(atlas.texture);
        let face = self.mats.add(
            "plate",
            Material {
                base_color_texture: Some(texture),
                ..self.mats.list[self.c.brass].clone()
            },
        );
        let brass = self.c.brass;
        let edge = self.mats.add("plate edge", self.mats.list[brass].clone());
        for (((centre, facing, _), plate), r) in list.iter().zip(&plates).zip(&atlas.rects) {
            let (w, h) = (plate.width, plate.height);
            let f = Frame::yaw(*centre, *facing, 1.0);
            let t = 0.004;
            // The plate is hidden from the bake: it is 8 mm thin, and in the light map of the
            // wall behind it, it showed as a warm glow around its edges. Its own light comes
            // from the probes.
            let mesh = self
                .meshes
                .get(edge, MeshLighting::Probes, 0.0, true, *centre);
            oriented_box(
                mesh,
                f.point([0.0, 0.0, t]),
                [f.x, f.y, f.z],
                [w / 2.0, h / 2.0, t],
                Uv::Unit,
                [1.0; 3],
                true,
                [0, 0, 1],
            );
            let floor = self.floor_under(*centre);
            let bottom = centre.y - h / 2.0;
            if h > 0.4 && bottom - floor < 1.2 && bottom > floor + 0.01 {
                let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, *centre);
                let mut feet = Vec::new();
                for side in [-1.0f32, 1.0] {
                    let x = side * w * 0.36;
                    let top = h * 0.25;
                    let len = (top - (floor - centre.y)) / 2.0;
                    oriented_box(
                        mesh,
                        f.point([x, top - len, -0.012]),
                        [f.x, f.y, f.z],
                        [0.009, len, 0.009],
                        Uv::Unit,
                        [1.0; 3],
                        false,
                        [0; 3],
                    );
                    let foot = f.point([x, floor - centre.y + 0.006, -0.012]);
                    oriented_box(
                        mesh,
                        foot,
                        [f.x, f.y, f.z],
                        [0.05, 0.006, 0.11],
                        Uv::Unit,
                        [1.0; 3],
                        false,
                        [0; 3],
                    );
                    feet.push(Vec3::new(foot.x, floor, foot.z));
                }
                for foot in feet {
                    self.contacts.push(Contact {
                        centre: foot,
                        half: [0.05, 0.11],
                        yaw: *facing,
                        margin: 0.04,
                        strength: 0.5,
                    });
                }
            }
            let mesh = self
                .meshes
                .get(face, MeshLighting::Probes, 0.0, true, *centre);
            quad(
                mesh,
                f.point([-w / 2.0, -h / 2.0, 2.0 * t]),
                f.x * w,
                f.y * h,
                [[r[0], r[3]], [r[2], r[3]], [r[2], r[1]], [r[0], r[1]]],
                [1.0; 3],
                true,
            );
        }
    }

    pub(super) fn open_book_sized(&mut self, at: Vec3, yaw: f32, seed: u32, size: f32) {
        self.thing("open book", Some(Rest::Stands), |b| {
            b.open_book_sized_parts(at, yaw, seed, size)
        });
    }

    fn open_book_sized_parts(&mut self, at: Vec3, yaw: f32, seed: u32, size: f32) {
        let f = Frame::yaw(at, yaw, 1.0);
        let (cover, tint) = self.cover((seed % 6) as usize);
        let (w, d) = (
            (0.15 + hash(seed, 1) * 0.03) * size,
            (0.22 + hash(seed, 2) * 0.03) * size,
        );
        let mesh = self.mesh(cover, MeshLighting::Probes, 0.0, at);
        oriented_box(
            mesh,
            f.point([0.0, 0.002, 0.0]),
            [f.x, f.y, f.z],
            [w + 0.005, 0.002, d / 2.0 + 0.004],
            Uv::Unit,
            tint,
            true,
            [0; 3],
        );
        let paper = self.c.paper;
        let mesh = self.mesh(paper, MeshLighting::Probes, 0.0, at);
        for side in [-1.0f32, 1.0] {
            let n = 6;
            for k in 0..n {
                let (x0, x1) = (k as f32 / n as f32 * w, (k + 1) as f32 / n as f32 * w);
                let y = |x: f32| {
                    0.004 + 0.012 * (1.0 - (1.0 - x / w).powi(2)) - 0.006 * (x / w).powi(3)
                };
                let a = f.point([side * x0, y(x0), -d / 2.0]);
                let b = f.point([side * x1, y(x1), -d / 2.0]);
                let len = Vec3::new(0.0, 0.0, 0.0) + f.z * d;
                if side > 0.0 {
                    quad(mesh, a, b - a, len, [[0.0; 2]; 4], [1.0; 3], false);
                } else {
                    quad(mesh, b, a - b, len, [[0.0; 2]; 4], [1.0; 3], false);
                }
            }
        }
        self.contacts.push(Contact {
            centre: at,
            half: [w, d / 2.0],
            yaw,
            margin: 0.03,
            strength: 0.4,
        });
    }

    pub(super) fn book_stack(&mut self, at: Vec3, yaw: f32, seed: u32) {
        self.book_stack_lit(at, yaw, seed, MeshLighting::Probes, 1.0);
    }

    /// A stack of 2 to 4 books lying flat at `at`, with the baked light `lighting` (a light
    /// map in a bay, whose probes leak the light of the room onto the shelf).
    pub(super) fn book_stack_lit(
        &mut self,
        at: Vec3,
        yaw: f32,
        seed: u32,
        lighting: MeshLighting,
        size: f32,
    ) {
        self.thing("book stack", Some(Rest::Stands), |b| {
            b.book_stack_lit_parts(at, yaw, seed, lighting, size)
        });
    }

    fn book_stack_lit_parts(
        &mut self,
        at: Vec3,
        yaw: f32,
        seed: u32,
        lighting: MeshLighting,
        size: f32,
    ) {
        let n = 2 + (hash(seed, 9) * 3.0) as usize;
        let mut y = 0.0;
        let mut hw = 0.0f32;
        let mut hd = 0.0f32;
        for k in 0..n {
            let s = seed.wrapping_add(k as u32 * 7);
            let (w, d, t) = (
                (0.14 + hash(s, 1) * 0.06) * size,
                (0.2 + hash(s, 2) * 0.06) * size,
                0.018 + hash(s, 3) * 0.02,
            );
            let f = Frame::yaw(at, yaw + (hash(s, 4) - 0.5) * 0.25, 1.0);
            let c = f.point([0.0, y + t / 2.0, 0.0]);
            self.plain_book(c, f.x, f.z, [w, t, d], s, lighting);
            y += t;
            hw = hw.max(w / 2.0);
            hd = hd.max(d / 2.0);
        }
        self.contacts.push(Contact {
            centre: at,
            half: [hw, hd],
            yaw,
            margin: 0.025,
            strength: 0.5,
        });
    }

    /// A bound book without a title, a thing of the room: two boards and a spine of cloth
    /// around its pages, which stand 3 mm behind the boards, with the rules and the label of an
    /// old binding on some spines. `spine`: the direction that the spine faces; `up`: the
    /// direction from the tail to the head; `size`: from the fore-edge to the spine, through
    /// the pages, and from the tail to the head.
    pub(super) fn plain_book(
        &mut self,
        centre: Vec3,
        spine: Vec3,
        up: Vec3,
        [w, t, h]: [f32; 3],
        seed: u32,
        lighting: MeshLighting,
    ) {
        const BOARD: f32 = 0.0013;
        const GOLD: [f32; 3] = [0.95, 0.66, 0.28];
        const LABELS: [[f32; 3]; 3] = [[0.10, 0.09, 0.09], [0.42, 0.10, 0.08], [0.95, 0.88, 0.72]];
        // A texel of 5 cm shows the fall of the light over a book. With more, the plain books
        // took a quarter of the light map of a hall, and its walls had less.
        let density = self.object_density.min(20.0);
        let axes = [spine, up, spine.cross(up)];
        let (cover, colour) = self.cover((hash(seed, 5) * COVERS as f32) as usize);
        let tint = 0.8 + 0.4 * hash(seed, 6);
        let colour = colour.map(|c| c * tint);
        let mesh = self.mesh(cover, lighting, density, centre);
        for side in [-1.0f32, 1.0] {
            let at = centre + axes[2] * (side * (t / 2.0 - BOARD));
            let half = [w / 2.0, h / 2.0, BOARD];
            oriented_box(mesh, at, axes, half, Uv::Unit, colour, true, [1, 0, 0]);
        }
        let inner = t / 2.0 - 2.0 * BOARD;
        let at = centre + spine * (w / 2.0 - BOARD);
        let half = [BOARD, h / 2.0, inner];
        oriented_box(mesh, at, axes, half, Uv::Unit, colour, true, [2, 0, 2]);
        // The rules and the label, from the tail up, as parts of the height.
        let gold = GOLD.map(|c| c * (0.7 + 0.3 * hash(seed, 7)));
        let rule = |y: f32| (y - 0.0006 / h, y + 0.0006 / h, gold);
        let kind = hash(seed, 8);
        let mut bands = Vec::new();
        if kind < 0.75 {
            bands.push(rule(0.10));
        }
        if kind < 0.45 {
            let label = LABELS[(hash(seed, 9) * 3.0) as usize % 3];
            bands.extend([rule(0.677), (0.685, 0.795, label), rule(0.803)]);
        }
        if kind < 0.75 {
            bands.extend([rule(0.885), rule(0.91)]);
        }
        // The cloth of the spine lies 0.5 mm in front of the edges of the boards.
        let corner = centre + spine * (w / 2.0 + 0.0005) + axes[2] * (t / 2.0) - up * (h / 2.0);
        geometry::banded(mesh, corner, axes[2] * -t, up * h, colour, &bands);
        let paper = self.c.paper;
        let mesh = self.mesh(paper, lighting, density, centre);
        oriented_box(
            mesh,
            centre + spine * 0.0005,
            axes,
            [w / 2.0 - 0.0035, h / 2.0 - 0.003, inner],
            Uv::Unit,
            [1.0; 3],
            false,
            [1, 0, 2],
        );
    }

    pub(super) fn cup(&mut self, at: Vec3, yaw: f32) {
        self.thing("cup", Some(Rest::Stands), |b| b.cup_parts(at, yaw));
    }

    fn cup_parts(&mut self, at: Vec3, yaw: f32) {
        let ceramic = self.mats.add(
            "cup",
            Material {
                base_color: [0.80, 0.78, 0.72],
                roughness: 0.18,
                ..Material::default()
            },
        );
        let f = Frame::yaw(at, yaw, 1.0);
        let mesh = self.mesh(ceramic, MeshLighting::Probes, 0.0, at);
        lathe(
            mesh,
            &f,
            &[
                (0.0, 0.0),
                (0.03, 0.0),
                (0.034, 0.004),
                (0.04, 0.085),
                (0.037, 0.088),
                (0.035, 0.082),
                (0.029, 0.012),
                (0.0, 0.012),
            ],
            32,
            0.6,
            [1.0; 3],
        );
        let n = 8;
        for k in 0..n {
            let a = -0.5 * PI + PI * (k as f32 + 0.5) / n as f32;
            let c = f.point([0.042 + 0.018 * a.cos(), 0.045 + 0.022 * a.sin(), 0.0]);
            let t = (f.x * -a.sin() + f.y * a.cos()).normalize();
            let side = f.z;
            let out = t.cross(side).normalize();
            oriented_box(
                mesh,
                c,
                [t, out, side],
                [0.0085, 0.004, 0.005],
                Uv::Unit,
                [1.0; 3],
                false,
                [0; 3],
            );
        }
        let tea = self.mats.add(
            "tea",
            Material {
                base_color: [0.05, 0.025, 0.01],
                roughness: 0.05,
                ..Material::default()
            },
        );
        let mesh = self.mesh(tea, MeshLighting::Probes, 0.0, at);
        disc(mesh, &f, 0.034, 0.07, 24, true, [1.0; 3]);
        self.contacts.push(Contact {
            centre: at,
            half: [0.035, 0.035],
            yaw: 0.0,
            margin: 0.015,
            strength: 0.55,
        });
    }
}
