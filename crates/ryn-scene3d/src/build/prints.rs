//! The prints on the walls of a scene (`docs/library/3d.md`, "Materials and models"): the
//! art in its frame, and the picture lights over it.

use super::*;

impl Builder<'_> {
    pub(super) fn print(&mut self, o: &layout::ObjectSlot) {
        let p = v(o.position);
        let (w, h) = (o.size.x as f32, o.size.y as f32);
        let k = self.art_next as usize;
        self.art_next += 1;
        let slot = self.art_slots.get(k).copied().unwrap_or(0);
        let art = self.arts.get(slot).copied().unwrap_or(art::Artwork {
            kind: art::ArtKind::Field,
            seed: 1,
            landscape: w > h,
        });
        let style = print_frame(art.kind, hash(o.seed, 5));
        self.mark(
            &format!("print {:?} {}", art.kind, art.seed),
            p,
            o.facing as f32,
            1.0,
        );
        let base = match o.spot {
            Spot::Wall => Frame::yaw(p - Vec3::new(0.0, h / 2.0, 0.0), o.facing as f32, 1.0),
            _ => Frame::yaw(p, o.facing as f32, 1.0),
        };
        let f = base.tilted(-(o.tilt as f32));
        let lighting = MeshLighting::LightMap;
        let depth = style.depth;
        let tone = if style.wood == FrameWood::Walnut {
            WALNUT
        } else {
            [1.0; 3]
        };
        let material = match style.wood {
            FrameWood::Oak | FrameWood::Walnut => self.c.oak,
            FrameWood::Black => self.c.black,
            FrameWood::White => self.c.paint,
            FrameWood::Gilt => self.c.brass_satin,
            FrameWood::Steel => self.c.steel,
            FrameWood::Canvas => self.c.paper,
        };
        let t = if style.wood == FrameWood::Canvas {
            0.0
        } else {
            (w * style.width).clamp(0.012, 0.09)
        };
        let bar = |b: &mut Self, m: usize, c: [f32; 3], half: [f32; 3]| {
            if m == b.c.oak {
                b.wood_part_tinted(&f, m, c, half, tone);
            } else {
                let at = f.point(c);
                // A metal takes the probes: its light is a reflection.
                let metal = m == b.c.steel || m == b.c.brass_satin;
                let lit = if metal {
                    MeshLighting::Probes
                } else {
                    lighting
                };
                let mesh = b.mesh(m, lit, DENSITY_FURNITURE, at);
                oriented_box(
                    mesh,
                    at,
                    [f.x, f.y, f.z],
                    half,
                    Uv::Unit,
                    [1.0; 3],
                    true,
                    [0; 3],
                );
            }
        };
        let zc = depth / 2.0 - 0.01;
        if t > 0.0 {
            bar(
                self,
                material,
                [0.0, h - t / 2.0, zc],
                [w / 2.0, t / 2.0, depth / 2.0],
            );
            bar(
                self,
                material,
                [0.0, t / 2.0, zc],
                [w / 2.0, t / 2.0, depth / 2.0],
            );
            bar(
                self,
                material,
                [-w / 2.0 + t / 2.0, h / 2.0, zc],
                [t / 2.0, h / 2.0 - t, depth / 2.0],
            );
            bar(
                self,
                material,
                [w / 2.0 - t / 2.0, h / 2.0, zc],
                [t / 2.0, h / 2.0 - t, depth / 2.0],
            );
            if t >= 0.035 {
                let slip = self.c.brass_satin;
                let s = 0.008;
                let (iw, ih) = (w / 2.0 - t, h / 2.0 - t);
                let sd = depth * 0.35;
                let szc = sd / 2.0 - 0.006;
                bar(
                    self,
                    slip,
                    [0.0, h - t - s / 2.0, szc],
                    [iw, s / 2.0, sd / 2.0],
                );
                bar(self, slip, [0.0, t + s / 2.0, szc], [iw, s / 2.0, sd / 2.0]);
                bar(
                    self,
                    slip,
                    [-iw + s / 2.0, h / 2.0, szc],
                    [s / 2.0, ih - s, sd / 2.0],
                );
                bar(
                    self,
                    slip,
                    [iw - s / 2.0, h / 2.0, szc],
                    [s / 2.0, ih - s, sd / 2.0],
                );
            }
        }
        let paper = self.c.paper;
        let back = f.point([0.0, h / 2.0, if t > 0.0 { -0.002 } else { zc }]);
        let half_z = if t > 0.0 { 0.006 } else { depth / 2.0 };
        let mesh = self.mesh(paper, lighting, DENSITY_FURNITURE, back);
        oriented_box(
            mesh,
            back,
            [f.x, f.y, f.z],
            [w / 2.0 - t, h / 2.0 - t, half_z],
            Uv::Unit,
            [1.0; 3],
            false,
            [0; 3],
        );
        if matches!(o.spot, Spot::Wall) {
            // The frame stands off the wall by its depth: a soft shadow around it, a little
            // lower than the frame (the light comes from above).
            let wall = base.point([0.0, h / 2.0 - 0.012, -o.size.z as f32 / 2.0 - 0.002]);
            self.wall_contacts.push(Contact {
                centre: wall,
                half: [w / 2.0, h / 2.0],
                yaw: o.facing as f32,
                margin: 0.025,
                strength: 0.45,
            });
        }
        if matches!(o.spot, Spot::Wall) && w >= 0.3 {
            self.picture_light(&base, w, h, o.size.z as f32);
        }
        let (iw, ih) = (w - 2.0 * t, h - 2.0 * t);
        let mw = iw.min(ih) * style.mat;
        let (aw, ah) = (
            iw - 2.0 * mw,
            ih - 2.0 * mw * if style.mat > 0.0 { 1.15 } else { 1.0 },
        );
        let lift = if style.mat > 0.0 { 0.0 } else { mw };
        let front = if t > 0.0 { 0.0045 } else { depth - 0.0095 };
        let r = art::slot(slot, self.arts.len().max(1));
        let print = self.c.print;
        // A mat is a little wider at the foot, as a framer cuts it.
        let c = f.point([
            -aw / 2.0,
            h / 2.0 - ah / 2.0 + lift + mw * 0.15 * (style.mat > 0.0) as u8 as f32,
            front,
        ]);
        let mesh = self.mesh(print, lighting, DENSITY_FURNITURE, c);
        quad(
            mesh,
            c,
            f.x * aw,
            f.y * ah,
            art::corners(r, art.landscape),
            [1.0; 3],
            false,
        );
    }

    /// A brass picture light over a print on a wall: a bar on two short arms from the wall,
    /// with a glowing slot under it. At dusk it lights the print and the wall under it.
    /// `base` is the frame of the print (the foot of the print, local z out of the wall).
    fn picture_light(&mut self, base: &Frame, w: f32, h: f32, depth: f32) {
        let bar = (w * 0.6).clamp(0.25, 0.9) / 2.0;
        // Down, and back toward the wall: the cone covers the print.
        self.bar_light(
            base,
            BarLight {
                half: bar,
                up: h + 0.09,
                wall: -depth / 2.0,
                out: 0.14,
                back: 0.5,
                intensity: 0.32 * (w / 0.6).clamp(0.7, 1.6),
                cone: (0.45, 0.95),
                spots: 1,
            },
        );
    }

    /// A brass bar light on two short arms from a surface (`base`: local z out of the
    /// surface, y up), with a glowing slot under it, and its lamp: a spot down and back
    /// toward the surface.
    pub(super) fn bar_light(&mut self, base: &Frame, b: BarLight) {
        let (brass, glow) = (self.c.brass_satin, self.c.glow);
        let (wall, out, up, bar) = (b.wall, b.out, b.up, b.half);
        let axes = [base.x, base.y, base.z];
        let centre = base.point([0.0, up, wall + out]);
        let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, centre);
        oriented_box(
            mesh,
            centre,
            axes,
            [bar, 0.016, 0.022],
            Uv::Unit,
            [1.0; 3],
            false,
            [0; 3],
        );
        for side in [-1.0, 1.0] {
            let arm = base.point([side * bar * 0.6, up + 0.01, wall + out / 2.0]);
            oriented_box(
                mesh,
                arm,
                axes,
                [0.006, 0.006, out / 2.0],
                Uv::Unit,
                [1.0; 3],
                false,
                [0; 3],
            );
            let plate = base.point([side * bar * 0.6, up + 0.01, wall + 0.004]);
            oriented_box(
                mesh,
                plate,
                axes,
                [0.02, 0.03, 0.004],
                Uv::Unit,
                [1.0; 3],
                false,
                [0; 3],
            );
        }
        let slot = base.point([0.0, up - 0.0165, wall + out]);
        let mesh = self.mesh(glow, MeshLighting::Probes, 0.0, slot);
        quad(
            mesh,
            base.point([-bar * 0.95, up - 0.0165, wall + out - 0.012]),
            base.x * (2.0 * bar * 0.95),
            base.z * 0.024,
            [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            [1.0; 3],
            false,
        );
        let dir = (base.z * -b.back - base.y).normalize();
        // A bar of light, not a point: its light comes from along the bar.
        let spots: &[f32] = if b.spots >= 3 {
            &[-0.62, 0.0, 0.62]
        } else {
            &[0.0]
        };
        for &k in spots {
            self.extra_lamps.push(Lamp {
                position: (slot - base.y * 0.02 + base.x * (bar * k)).to_array(),
                color: LAMP_COLOR,
                intensity: b.intensity / spots.len() as f32,
                range: 3.0,
                kind: RenderLampKind::Spot {
                    direction: [dir.x, dir.y, dir.z],
                    inner_angle: b.cone.0,
                    outer_angle: b.cone.1,
                },
            });
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum FrameWood {
    Oak,
    Walnut,
    Black,
    White,
    Gilt,
    Steel,
    /// No frame: the canvas on its stretcher.
    Canvas,
}

/// The frame of a print: its material, the width of its moulding as a share of the width of
/// the print, its depth, and the width of the mat as a share of the picture (0: no mat).
#[derive(Clone, Copy, Debug)]
struct PrintFrame {
    wood: FrameWood,
    width: f32,
    depth: f32,
    mat: f32,
}

fn print_frame(kind: art::ArtKind, pick: f32) -> PrintFrame {
    use FrameWood::*;
    use art::ArtKind as K;
    let f = |wood, width, depth, mat| PrintFrame {
        wood,
        width,
        depth,
        mat,
    };
    let options: &[PrintFrame] = match kind {
        K::Oil => &[
            f(Walnut, 0.075, 0.05, 0.0),
            f(Gilt, 0.06, 0.045, 0.0),
            f(Canvas, 0.0, 0.035, 0.0),
        ],
        K::Etching => &[
            f(Black, 0.018, 0.025, 0.16),
            f(Oak, 0.024, 0.028, 0.18),
            f(Gilt, 0.02, 0.025, 0.14),
        ],
        K::Botanical => &[
            f(White, 0.024, 0.025, 0.13),
            f(Oak, 0.026, 0.028, 0.15),
            f(Black, 0.016, 0.022, 0.11),
        ],
        K::Photo => &[f(Black, 0.014, 0.022, 0.2), f(Steel, 0.012, 0.02, 0.17)],
        K::Map => &[
            f(Walnut, 0.04, 0.035, 0.05),
            f(Gilt, 0.035, 0.03, 0.0),
            f(Oak, 0.03, 0.03, 0.07),
        ],
        K::Field => &[
            f(Canvas, 0.0, 0.035, 0.0),
            f(Oak, 0.016, 0.04, 0.0),
            f(White, 0.02, 0.03, 0.0),
        ],
        K::Linocut => &[
            f(Oak, 0.02, 0.025, 0.15),
            f(Black, 0.018, 0.025, 0.15),
            f(White, 0.02, 0.025, 0.12),
        ],
    };
    options[((pick * options.len() as f32) as usize).min(options.len() - 1)]
}
