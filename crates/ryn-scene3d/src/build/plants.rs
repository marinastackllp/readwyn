//! The plants and the vessels of a scene (`docs/library/3d.md`, "Materials and models"):
//! plants in their pots, and vases and bowls.

use super::*;

impl Builder<'_> {
    pub(super) fn plant(
        &mut self,
        p: Vec3,
        facing: f32,
        size: Vec3,
        lighting: MeshLighting,
        spot: Spot,
    ) {
        self.thing("plant", Some(Rest::Stands), |b| {
            b.plant_parts(p, facing, size, lighting, spot)
        });
    }

    fn plant_parts(
        &mut self,
        p: Vec3,
        facing: f32,
        size: Vec3,
        lighting: MeshLighting,
        spot: Spot,
    ) {
        let floor = matches!(spot, Spot::Floor);
        let height = size.y;
        if self.photo {
            const FLOOR: [&str; 5] = ["monstera", "pachira a", "pachira c", "fig", "pachira d"];
            // The fig and the monstera have 70,000 to 160,000 triangles: a large library with
            // many plants takes the lighter trees.
            const FLOOR_LIGHT: [&str; 4] = ["pachira a", "pachira c", "fern stand", "pachira d"];
            const SMALL: [&str; 6] = [
                "aloe",
                "pachira b",
                "monstera",
                "fern",
                "calathea",
                "anthurium",
            ];
            const FLOOR_LOW: [&str; 4] = ["fern stand", "anthurium", "calathea", "aloe"];
            let list: &[&str] = if !floor {
                &SMALL
            } else if height < 1.6 {
                &FLOOR_LOW
            } else if self.floor_plants > 8 {
                &FLOOR_LIGHT
            } else {
                &FLOOR
            };
            let low = floor && height < 1.6;
            let kind = if low {
                "plant low"
            } else if floor {
                "plant floor"
            } else {
                "plant small"
            };
            let k = self.picker.next(kind, list.len());
            let (turn, scale) = self.picker.variation(kind);
            let h = height * scale;
            let h = if low && list[k] != "fern stand" {
                h.min(0.9)
            } else {
                h
            };
            let done = match list[k] {
                "monstera" => self.model("potted_plant_02", p, turn, h, 1.0, lighting, &|n| {
                    !n.contains("dirt") && !n.contains("pebbles")
                }),
                "fig" => self.model("potted_plant_01", p, turn, h, 1.0, lighting, &|n| {
                    !n.contains("dirt") && !n.contains("pebbles")
                }),
                "aloe" => self.model("potted_plant_04", p, turn, h, 1.0, lighting, &|_| true),
                // A fern in a pot on a tall plant stand, for a place of a smaller tree.
                "fern stand" if h < 1.9 => {
                    let stand =
                        self.model("side_table_tall_01", p, turn, 0.72, 1.0, lighting, &|_| {
                            true
                        });
                    let top = p + Vec3::new(0.0, 0.72, 0.0);
                    let part = ["fern_02_a", "fern_02_c", "fern_02_d"][(seed_of(p) % 3) as usize];
                    self.potted_part(top, turn + 0.7, 0.62, "fern_02", part, lighting);
                    stand
                }
                "fern stand" => self.potted(p, turn, h, 'c', lighting),
                "fern" => {
                    let part = ["fern_02_a", "fern_02_b", "fern_02_c"][(seed_of(p) % 3) as usize];
                    self.potted_part(p, turn, h, "fern_02", part, lighting)
                }
                "calathea" => {
                    let part = ["01_a", "01_b", "01_c"][(seed_of(p) % 3) as usize];
                    self.potted_part(p, turn, h, "calathea_orbifolia_01", part, lighting)
                }
                "anthurium" => {
                    let part = ["01_a", "01_b", "01_c"][(seed_of(p) % 3) as usize];
                    self.potted_part(p, turn, h, "anthurium_botany_01", part, lighting)
                }
                pachira => {
                    let letter = pachira
                        .chars()
                        .last()
                        .expect("the name of a pachira ends in the letter of its model");
                    self.potted(p, turn, h, letter, lighting)
                }
            };
            if let Some(half) = done {
                let r = half[0].min(half[1]).min(0.4 * h);
                self.contacts.push(Contact {
                    centre: p,
                    half: [r * 0.6, r * 0.6],
                    yaw: 0.0,
                    margin: (r * 0.5).clamp(0.02, 0.12),
                    strength: 0.5,
                });
                return;
            }
        }
        let f = Frame::yaw(p, facing, 1.0);
        let r = size.x * 0.32;
        let ceramic = self.c.ceramic;
        let mesh = self.mesh(ceramic, lighting, self.object_density, p);
        lathe(
            mesh,
            &f,
            &[
                (0.0, 0.0),
                (r * 0.8, 0.0),
                (r, height * 0.3),
                (0.0, height * 0.3),
            ],
            24,
            0.5,
            [1.0; 3],
        );
        let leaf = self.c.leaf;
        let mesh = self.mesh(leaf, MeshLighting::Probes, 0.0, p);
        let prof: Vec<(f32, f32)> = (0..=8)
            .map(|i| {
                let a = i as f32 / 8.0 * PI;
                (
                    a.sin() * size.x / 2.0,
                    height * 0.3 + (1.0 - a.cos()) / 2.0 * height * 0.7,
                )
            })
            .collect();
        lathe(mesh, &f, &prof, 16, 0.5, [1.0; 3]);
    }

    fn potted(
        &mut self,
        p: Vec3,
        turn: f32,
        height: f32,
        letter: char,
        lighting: MeshLighting,
    ) -> Option<[f32; 2]> {
        self.thing("potted plant", Some(Rest::Stands), |b| {
            b.potted_parts(p, turn, height, letter, lighting)
        })
    }

    fn potted_parts(
        &mut self,
        p: Vec3,
        turn: f32,
        height: f32,
        letter: char,
        lighting: MeshLighting,
    ) -> Option<[f32; 2]> {
        let suffix = format!("_{letter}");
        let model = assets::model("pachira_aquatica_01")?;
        let tree: Vec<&gltf::Part> = model
            .parts
            .iter()
            .filter(|q| q.name.ends_with(&suffix))
            .collect();
        if tree.is_empty() {
            return None;
        }
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for q in &tree {
            for v in &q.positions {
                for i in 0..3 {
                    lo[i] = lo[i].min(v[i]);
                    hi[i] = hi[i].max(v[i]);
                }
            }
        }
        self.mark(&format!("pachira {letter}"), p, turn, height);
        let pot_h = height * 0.28;
        let r = pot_h * 0.62;
        let tree_h = height - pot_h * 0.8;
        let tree_lighting = lighting;

        if letter == 'd' {
            self.model("planter_pot_clay", p, turn, pot_h, 1.0, lighting, &|_| true);
        } else {
            let pot = if letter == 'b' {
                self.mats.add(
                    "pot grey",
                    Material {
                        base_color: [0.36, 0.35, 0.33],
                        roughness: 0.6,
                        ..Material::default()
                    },
                )
            } else {
                self.c.ceramic
            };
            let f = Frame::yaw(p, turn, 1.0);
            let mesh = self.mesh(pot, lighting, self.object_density, p);
            lathe(
                mesh,
                &f,
                // The foot rises straight from the floor: a face turned down would take the
                // light that the floor reflects, and the pot would glow where it stands.
                &[
                    (0.0, 0.0),
                    (r * 0.8, 0.0),
                    (r * 0.8, 0.0),
                    (r * 0.8, pot_h * 0.02),
                    (r * 0.82, pot_h * 0.05),
                    (r, pot_h * 0.92),
                    (r * 1.04, pot_h),
                    (r * 0.95, pot_h),
                    (r * 0.9, pot_h * 0.8),
                ],
                36,
                0.5,
                [1.0; 3],
            );
        }
        let soil = self.c.soil;
        let mesh = self.mesh(soil, lighting, self.object_density, p);
        disc(
            mesh,
            &Frame::yaw(p, turn, 1.0),
            r * 0.88,
            pot_h * 0.8,
            20,
            true,
            [1.0; 3],
        );
        let k = tree_h / (hi[1] - lo[1]).max(1e-4);
        let f = Frame::yaw(p + Vec3::new(0.0, pot_h * 0.8, 0.0), turn, k);
        let f = Frame {
            origin: f.point([-(lo[0] + hi[0]) / 2.0, -lo[1], -(lo[2] + hi[2]) / 2.0]),
            ..f
        };
        for q in tree {
            let mat = self.model_material("pachira_aquatica_01", model, q.material, 1024);
            let density = if tree_lighting == MeshLighting::LightMap {
                self.object_density
            } else {
                0.0
            };
            let mesh = self.meshes.get(mat, tree_lighting, density, false, p);
            transformed(
                mesh,
                &f,
                &q.positions,
                &q.normals,
                &q.uvs,
                &q.indices,
                [1.0; 3],
            );
        }
        Some([r, r])
    }

    /// A vase, a bowl, or another vessel in a slot. A model never takes more room than its
    /// slot: a basket and a bowl scale down to the width and the depth of their slot, so
    /// that nothing overhangs a shelf.
    pub(super) fn vessel(&mut self, p: Vec3, size: Vec3, glazed: bool, lighting: MeshLighting) {
        self.thing("vessel", Some(Rest::Stands), |b| {
            b.vessel_parts(p, size, glazed, lighting)
        });
    }

    fn vessel_parts(&mut self, p: Vec3, size: Vec3, glazed: bool, lighting: MeshLighting) {
        if self.photo {
            const PLAIN: [&str; 10] = [
                "ceramic_vase_01",
                "antique_ceramic_vase_01",
                "jug_01",
                "wooden_bowl_01",
                "brass_pot_01",
                "ceramic_vase_04",
                "ceramic_pot",
                "wooden_bowl_02",
                "marble_bust_01",
                "horse_statue_01",
            ];
            const GLAZED: [&str; 6] = [
                "ceramic_vase_02",
                "ceramic_vase_03",
                "brass_vase_03",
                "ceramic_vase_04",
                "brass_vase_01",
                "brass_vase_04",
            ];
            let (list, kind): (&[&str], &'static str) = if glazed {
                (&GLAZED, "glazed")
            } else {
                (&PLAIN, "vessel")
            };
            let k = self.picker.next(kind, list.len());
            let (turn, scale) = self.picker.variation(kind);
            let name = list[k];
            let flat = matches!(
                name,
                "wooden_bowl_01" | "brass_pot_01" | "jug_01" | "ceramic_pot" | "wooden_bowl_02"
            );
            let h = size.y * scale * if flat { 0.6 } else { 1.0 };
            // Never wider or deeper than the slot: a wide bowl scaled to the height of a
            // vase would overhang its shelf.
            let h = model_size(name).map_or(h, |m| {
                let w = size.x.max(0.05) * 1.1;
                let d = size.z.max(0.05) * 1.1;
                m[1] * (h / m[1]).min(w / m[0].max(m[2])).min(d / m[0].max(m[2]))
            });
            if let Some(half) = self.model(name, p, turn, h, 1.0, lighting, &|_| true) {
                let r = half[0].min(half[1]);
                self.contacts.push(Contact {
                    centre: p,
                    half: [r * 0.55, r * 0.55],
                    yaw: 0.0,
                    margin: (r * 0.6).clamp(0.012, 0.05),
                    strength: 0.55,
                });
                return;
            }
        }
        let f = Frame::yaw(p, 0.0, size.y / 0.22);
        let m = if glazed {
            self.mats.add(
                "glaze",
                Material {
                    base_color: [0.20, 0.34, 0.40],
                    roughness: 0.22,
                    ..Material::default()
                },
            )
        } else {
            self.c.ceramic
        };
        let mesh = self.mesh(m, lighting, self.object_density, p);
        lathe(
            mesh,
            &f,
            &[
                (0.0, 0.0),
                (0.04, 0.0),
                (0.055, 0.02),
                (0.06, 0.06),
                (0.05, 0.13),
                (0.028, 0.18),
                (0.024, 0.21),
                (0.03, 0.22),
            ],
            32,
            0.3,
            [1.0; 3],
        );
    }
}
