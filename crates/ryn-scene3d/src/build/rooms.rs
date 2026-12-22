//! The furniture of the lived-in rooms (`docs/library/3d.md`, "Materials and models"): sofas,
//! coat stands with coats, umbrella stands, notice boards with their notices, trolleys of
//! returned books, racks of magazines, and step stools. Each goes into the record of the
//! builder (`Placed`).

use super::*;

/// The image of the paper things: four notice boards (cork with pinned notices) in the top
/// three quarters, and eight magazine covers below them (sRGB, 1,024 × 1,024).
pub(super) const GOODS: u32 = 1024;

fn board_rect(k: u32) -> [f32; 4] {
    let (x, y) = ((k % 2) as f32 * 0.5, (k / 2) as f32 * 0.375);
    [x, y, x + 0.5, y + 0.375]
}

fn cover_rect(k: u32) -> [f32; 4] {
    let x = (k % 8) as f32 / 8.0;
    [x + 0.002, 0.752, x + 0.123, 0.752 + 0.166]
}

fn put(img: &mut [u8], x: u32, y: u32, c: [f32; 3]) {
    if x >= GOODS || y >= GOODS {
        return;
    }
    let i = ((y * GOODS + x) * 4) as usize;
    for k in 0..3 {
        img[i + k] = (c[k].clamp(0.0, 1.0) * 255.0).round() as u8;
    }
    img[i + 3] = 255;
}

#[allow(clippy::too_many_arguments)]
fn text_marks(
    img: &mut [u8],
    seed: u32,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    pitch: f32,
    ink: [f32; 3],
    under: impl Fn(f32, f32) -> Option<(f32, f32)>,
) {
    let rows = ((y1 - y0) / pitch).floor() as u32;
    for r in 0..rows {
        let len = (x1 - x0) * (0.55 + 0.45 * hash(seed + r, 3));
        let y = y0 + r as f32 * pitch;
        let mut x = x0;
        while x < x0 + len {
            let word = 4.0 + 10.0 * hash(seed + r * 31 + x as u32, 5);
            for px in x as u32..(x + word).min(x0 + len) as u32 {
                for py in y as u32..(y + pitch * 0.45).max(y + 1.0) as u32 {
                    if let Some((ix, iy)) = under(px as f32, py as f32) {
                        put(img, ix as u32, iy as u32, ink);
                    }
                }
            }
            x += word + 3.0;
        }
    }
}

/// The image of the paper things (see [`GOODS`]), drawn once for the process.
pub(super) fn goods_texture() -> Texture {
    static IMAGE: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    Texture {
        compressed: None,
        width: GOODS,
        height: GOODS,
        rgba: IMAGE.get_or_init(draw_goods).clone(),
        color_space: ryn_render3d::ColorSpace::Srgb,
    }
}

fn draw_goods() -> Vec<u8> {
    let n = GOODS;
    let mut img = vec![255u8; (n * n * 4) as usize];
    for k in 0..4u32 {
        let r = board_rect(k);
        let (bx0, by0) = ((r[0] * n as f32) as u32, (r[1] * n as f32) as u32);
        let (bw, bh) = (n / 2, (0.375 * n as f32) as u32);
        for y in by0..by0 + bh {
            for x in bx0..bx0 + bw {
                let g = hash(x * 7919 + y, 41) * 0.3 + hash(x / 3 * 31 + y / 3, 42) * 0.25;
                let c = [0.55 + 0.25 * g, 0.40 + 0.2 * g, 0.26 + 0.12 * g];
                put(&mut img, x, y, c);
            }
        }
        let sheets = 6 + (hash(k, 43) * 4.0) as u32;
        for s in 0..sheets {
            let h = |i: u32| hash(k * 101 + s * 13, i);
            let (w, hh) = (60.0 + 90.0 * h(1), 80.0 + 90.0 * h(2));
            let (cx, cy) = (
                bx0 as f32 + 40.0 + (bw as f32 - 80.0) * h(3),
                by0 as f32 + 40.0 + (bh as f32 - 80.0) * h(4),
            );
            let a = (h(5) - 0.5) * 0.25;
            const PAPERS: [[f32; 3]; 6] = [
                [0.95, 0.94, 0.9],
                [0.93, 0.9, 0.8],
                [0.96, 0.9, 0.55],
                [0.75, 0.86, 0.93],
                [0.95, 0.8, 0.8],
                [0.82, 0.92, 0.78],
            ];
            let paper = PAPERS[(h(6) * 6.0) as usize % 6];
            let (sa, ca) = a.sin_cos();
            let local = |px: f32, py: f32| {
                let (dx, dy) = (px - cx, py - cy);
                (dx * ca + dy * sa, -dx * sa + dy * ca)
            };
            let reach = (w.max(hh)) as i32;
            for y in (cy as i32 - reach)..(cy as i32 + reach) {
                for x in (cx as i32 - reach)..(cx as i32 + reach) {
                    if x < bx0 as i32
                        || y < by0 as i32
                        || x >= (bx0 + bw) as i32
                        || y >= (by0 + bh) as i32
                    {
                        continue;
                    }
                    let (lx, ly) = local(x as f32, y as f32);
                    if lx.abs() < w / 2.0 && ly.abs() < hh / 2.0 {
                        let shade = if lx > w / 2.0 - 2.0 || ly > hh / 2.0 - 2.0 {
                            0.88
                        } else {
                            1.0
                        };
                        put(&mut img, x as u32, y as u32, paper.map(|c| c * shade));
                    }
                }
            }
            let to_img = |lx: f32, ly: f32| {
                let (x, y) = (cx + lx * ca - ly * sa, cy + lx * sa + ly * ca);
                (x >= bx0 as f32
                    && y >= by0 as f32
                    && x < (bx0 + bw) as f32
                    && y < (by0 + bh) as f32)
                    .then_some((x, y))
            };
            let ink = if h(7) < 0.7 {
                [0.2, 0.2, 0.22]
            } else {
                [0.55, 0.15, 0.12]
            };
            text_marks(
                &mut img,
                k * 97 + s,
                -w / 2.0 + 8.0,
                -hh / 2.0 + 8.0,
                w / 2.0 - 8.0,
                -hh / 2.0 + 22.0,
                14.0,
                ink,
                to_img,
            );
            let mut top = -hh / 2.0 + 26.0;
            if h(8) < 0.4 {
                let ph = hh * 0.35;
                let pc = [0.3 + 0.4 * h(9), 0.35 + 0.3 * h(10), 0.4 + 0.3 * h(11)];
                for y in 0..ph as i32 {
                    for x in 0..(w - 16.0) as i32 {
                        if let Some((ix, iy)) = to_img(-w / 2.0 + 8.0 + x as f32, top + y as f32) {
                            let g = 0.85 + 0.3 * hash(x as u32 / 6 + y as u32 / 6 * 7, s);
                            put(&mut img, ix as u32, iy as u32, pc.map(|c| c * g));
                        }
                    }
                }
                top += ph + 6.0;
            }
            text_marks(
                &mut img,
                k * 89 + s * 7 + 1,
                -w / 2.0 + 8.0,
                top,
                w / 2.0 - 8.0,
                hh / 2.0 - 6.0,
                7.0,
                [0.45, 0.45, 0.47],
                to_img,
            );
            const PINS: [[f32; 3]; 4] = [
                [0.8, 0.1, 0.1],
                [0.1, 0.3, 0.8],
                [0.9, 0.75, 0.1],
                [0.15, 0.6, 0.25],
            ];
            let pin = PINS[(h(12) * 4.0) as usize % 4];
            for dy in -3i32..=3 {
                for dx in -3i32..=3 {
                    if dx * dx + dy * dy <= 9
                        && let Some((ix, iy)) = to_img(dx as f32, -hh / 2.0 + 5.0 + dy as f32)
                    {
                        put(&mut img, ix as u32, iy as u32, pin);
                    }
                }
            }
        }
    }
    for k in 0..8u32 {
        let r = cover_rect(k);
        let (x0, y0) = ((r[0] * n as f32) as u32, (r[1] * n as f32) as u32);
        let (w, h) = (
            ((r[2] - r[0]) * n as f32) as u32,
            ((r[3] - r[1]) * n as f32) as u32,
        );
        let hh = |i: u32| hash(k * 7 + 500, i);
        const BACKS: [[f32; 3]; 8] = [
            [0.93, 0.91, 0.86],
            [0.82, 0.25, 0.2],
            [0.15, 0.2, 0.32],
            [0.9, 0.78, 0.35],
            [0.3, 0.45, 0.4],
            [0.95, 0.95, 0.95],
            [0.6, 0.7, 0.78],
            [0.2, 0.18, 0.17],
        ];
        let back = BACKS[k as usize];
        let light = back.iter().sum::<f32>() > 1.6;
        let ink = if light {
            [0.1, 0.1, 0.12]
        } else {
            [0.96, 0.95, 0.92]
        };
        let pic = [0.2 + 0.6 * hh(1), 0.2 + 0.5 * hh(2), 0.2 + 0.5 * hh(3)];
        for y in 0..h {
            for x in 0..w {
                let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
                let mut c = back;
                let in_pic = if hh(4) < 0.5 {
                    v > 0.32 && v < 0.82 && u > 0.08 && u < 0.92
                } else {
                    ((u - 0.5).powi(2) + ((v - 0.58) * 1.3).powi(2)).sqrt() < 0.3
                };
                if in_pic {
                    let g = 0.8 + 0.4 * hash(x / 4 + y / 4 * 31, k);
                    c = pic.map(|p| p * g);
                }
                if v > 0.05 && v < 0.2 && u > 0.08 && u < 0.92 && (((u - 0.08) * 9.0).fract() < 0.8)
                {
                    c = ink;
                }
                put(&mut img, x0 + x, y0 + y, c);
            }
        }
        text_marks(
            &mut img,
            k + 900,
            x0 as f32 + 6.0,
            y0 as f32 + h as f32 * 0.85,
            x0 as f32 + w as f32 - 10.0,
            y0 as f32 + h as f32 - 4.0,
            6.0,
            ink,
            |x, y| Some((x, y)),
        );
    }
    img
}

impl Builder<'_> {
    pub(super) fn sofa(&mut self, p: Vec3, facing: f32, s: Vec3) {
        const SOFAS: [&str; 3] = ["Sofa_01", "painted_wooden_sofa", "sofa_02"];
        let k = self.picker.next("sofa", SOFAS.len());
        // At most two of the dark leather sofa in a scene: more of them read as a row.
        let dark = self.picker.counts.get("sofa_02").copied().unwrap_or(0);
        let name = if SOFAS[k] == "sofa_02" && dark >= 2 {
            SOFAS[(k + 1 + (seed_of(p) % 2) as usize) % SOFAS.len()]
        } else {
            SOFAS[k]
        };
        let (step, size) = self.picker.variant(name);
        let yaw = facing + step * 0.02;
        if self.photo
            && let Some(m) = model_size(name)
        {
            let scale = s.x / m[0].max(0.1) * size;
            if let Some(half) =
                self.model(name, p, yaw, 0.0, scale, MeshLighting::Probes, &|_| true)
            {
                self.contacts.push(Contact {
                    centre: p,
                    half: [half[0] * 0.9, half[1] * 0.85],
                    yaw,
                    margin: 0.2,
                    strength: 0.75,
                });
                // A cushion or two in a corner of the seat, beside the arm: the leather sofa
                // has thick arms (its seat ends at 0.7 of its half width), and a cushion at
                // 0.62 went into the arm and through the back.
                let corner = if name == "sofa_02" { 0.42 } else { 0.62 };
                let seed = seed_of(p);
                let f = Frame::yaw(p, yaw, 1.0);
                for c in 0..1 + (hash(seed, 3) < 0.5) as u32 {
                    let side = if c == 0 { 1.0 } else { -1.0 }
                        * if hash(seed, 4) < 0.5 { 1.0 } else { -1.0 };
                    let at = f.point([side * half[0] * corner, s.y * 0.5, -half[1] * 0.25]);
                    let part = if hash(seed, 5 + c) < 0.5 {
                        "pillow01"
                    } else {
                        "pillow02"
                    };
                    let cf =
                        Frame::yaw(at, yaw + (hash(seed, 7 + c) - 0.5) * 0.6 - side * 0.3, 1.0)
                            .tilted(0.3);
                    self.model_framed("throw_pillows_01", &cf, 0.85, MeshLighting::Probes, &|n| {
                        n.ends_with(part)
                    });
                }
                return;
            }
        }
        self.mark(name, p, yaw, size);
        let f = Frame::yaw(p, yaw, 1.0);
        let wool = self.c.fabric;
        let (hw, hd) = (s.x / 2.0, s.z / 2.0);
        let mesh = self.mesh(wool, MeshLighting::Probes, 0.0, p);
        let uv = Uv::Metres {
            size: 0.6,
            offset: [0.0; 2],
        };
        oriented_box(
            mesh,
            f.point([0.0, 0.3, 0.05]),
            [f.x, f.y, f.z],
            [hw - 0.1, 0.12, hd - 0.05],
            uv,
            [1.0; 3],
            true,
            [0; 3],
        );
        oriented_box(
            mesh,
            f.point([0.0, 0.55, -hd + 0.1]),
            [f.x, f.y, f.z],
            [hw, 0.3, 0.1],
            uv,
            [1.0; 3],
            true,
            [0; 3],
        );
        for x in [-1.0f32, 1.0] {
            oriented_box(
                mesh,
                f.point([x * (hw - 0.08), 0.42, 0.0]),
                [f.x, f.y, f.z],
                [0.08, 0.2, hd],
                uv,
                [1.0; 3],
                true,
                [0; 3],
            );
        }
        let oak = self.c.oak;
        for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            self.wood_part_tinted(
                &f,
                oak,
                [x * (hw - 0.1), 0.09, z * (hd - 0.1)],
                [0.025, 0.09, 0.025],
                WALNUT,
            );
        }
        self.contacts.push(Contact {
            centre: p,
            half: [hw, hd],
            yaw,
            margin: 0.2,
            strength: 0.7,
        });
    }

    pub(super) fn coat_stand(&mut self, p: Vec3, facing: f32, s: Vec3) {
        let (step, size) = self.picker.variant("coat stand");
        let yaw = facing + step * 0.11;
        self.mark("coat stand", p, yaw, size);
        let f = Frame::yaw(p, yaw, 1.0);
        let h = s.y * size;
        let oak = self.c.oak_turned;
        let mesh = self.mesh(oak, MeshLighting::Probes, 0.0, p);
        lathe(
            mesh,
            &f,
            &[
                (0.0, 0.0),
                (0.03, 0.0),
                (0.03, 0.08),
                (0.02, 0.12),
                (0.018, h - 0.12),
                (0.024, h - 0.06),
                (0.012, h),
                (0.0, h),
            ],
            10,
            0.6,
            [1.0; 3],
        );
        for k in 0..3 {
            let a = k as f32 * TAU / 3.0 + 0.3;
            let foot = f.point([a.cos() * 0.26, 0.0, a.sin() * 0.26]);
            let top = f.point([a.cos() * 0.025, 0.32, a.sin() * 0.025]);
            self.turned(foot, top, 0.014, 0.018, f.y);
        }
        let brass = self.c.brass;
        for k in 0..6 {
            let a = k as f32 * TAU / 6.0 + if k % 2 == 0 { 0.0 } else { 0.5 };
            let y = h - 0.1 - if k % 2 == 0 { 0.0 } else { 0.12 };
            let base = f.point([a.cos() * 0.02, y, a.sin() * 0.02]);
            let tip = f.point([a.cos() * 0.13, y + 0.07, a.sin() * 0.13]);
            let lf = dress_leg_frame(base, tip, f.x);
            let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, base);
            lathe(
                mesh,
                &lf,
                &[
                    (0.006, 0.0),
                    (0.005, (tip - base).length()),
                    (0.0, (tip - base).length() + 0.004),
                ],
                6,
                0.2,
                [1.0; 3],
            );
        }
        let seed = seed_of(p);
        const COATS: [[f32; 3]; 5] = [
            [0.32, 0.32, 0.35],
            [1.15, 0.92, 0.66],
            [0.26, 0.32, 0.55],
            [0.62, 0.64, 0.44],
            [0.55, 0.4, 0.32],
        ];
        let coats = 1 + (hash(seed, 1) * 3.0) as usize;
        for c in 0..coats {
            let a = c as f32 * 2.1 + hash(seed, 2) * 1.0;
            let tint = COATS[(hash(seed, 10 + c as u32) * 5.0) as usize % 5];
            let length = 0.85 + 0.25 * hash(seed, 20 + c as u32);
            let hook = f.point([a.cos() * 0.11, h - 0.06, a.sin() * 0.11]);
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            let cf = Frame {
                origin: hook + out * 0.06 - Vec3::new(0.0, length, 0.0),
                x: Vec3::new(-out.z, 0.0, out.x),
                y: Vec3::new(0.0, 1.0, 0.0),
                z: out,
            };
            let wool = self.c.wool[0];
            let mesh = self.mesh(wool, MeshLighting::Probes, 0.0, hook);
            let flat = Frame {
                z: cf.z * 0.5,
                ..cf
            };
            lathe(
                mesh,
                &flat,
                &[
                    (0.0, 0.0),
                    (0.2, 0.0),
                    (0.21, 0.03),
                    (0.19, length * 0.45),
                    (0.17, length * 0.8),
                    (0.15, length * 0.9),
                    (0.08, length * 0.98),
                    (0.03, length),
                    (0.0, length),
                ],
                12,
                0.5,
                tint,
            );
        }
        if hash(seed, 3) < 0.6 {
            let a = 4.0 + hash(seed, 4);
            let hook = f.point([a.cos() * 0.12, h - 0.18, a.sin() * 0.12]);
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            let rust = self.c.wool[0];
            let mesh = self.mesh(rust, MeshLighting::Probes, 0.0, hook);
            for side in [-1.0f32, 1.0] {
                let c = hook + out * (0.03 + 0.03 * side) - Vec3::new(0.0, 0.3, 0.0);
                oriented_box(
                    mesh,
                    c,
                    [Vec3::new(-out.z, 0.0, out.x), Vec3::new(0.0, 1.0, 0.0), out],
                    [0.08, 0.3, 0.008],
                    Uv::Unit,
                    [1.25, 0.55, 0.4],
                    true,
                    [0; 3],
                );
            }
        }
        if hash(seed, 5) < 0.5 {
            let black = self.c.wool[0];
            let top = f.point([0.0, h - 0.02, 0.0]);
            let mesh = self.mesh(black, MeshLighting::Probes, 0.0, top);
            let hf = Frame::yaw(top, yaw, 1.0).tilted(0.15);
            lathe(
                mesh,
                &hf,
                &[
                    (0.0, 0.0),
                    (0.16, 0.0),
                    (0.16, 0.012),
                    (0.085, 0.02),
                    (0.08, 0.1),
                    (0.06, 0.12),
                    (0.0, 0.125),
                ],
                16,
                0.3,
                [0.3, 0.3, 0.32],
            );
        }
        self.contacts.push(Contact {
            centre: p,
            half: [0.28, 0.28],
            yaw,
            margin: 0.12,
            strength: 0.5,
        });
    }

    pub(super) fn umbrella_stand(&mut self, p: Vec3, facing: f32, s: Vec3) {
        let (step, size) = self.picker.variant("umbrella stand");
        let yaw = facing + step * 0.13;
        self.mark("umbrella stand", p, yaw, size);
        let f = Frame::yaw(p, yaw, 1.0);
        let seed = seed_of(p);
        let r = s.x / 2.0 * size;
        let hgt = s.y * 0.85;
        let pot = if hash(seed, 1) < 0.5 {
            self.c.ceramic
        } else {
            self.c.steel
        };
        let mesh = self.mesh(pot, MeshLighting::Probes, 0.0, p);
        lathe(
            mesh,
            &f,
            &[
                (0.0, 0.0),
                (r * 0.9, 0.0),
                (r * 0.9, 0.0),
                (r, 0.03),
                (r, hgt),
                (r * 0.92, hgt),
                (r * 0.9, 0.08),
            ],
            18,
            0.4,
            [1.0; 3],
        );
        let n = 2 + (hash(seed, 2) < 0.5) as usize;
        for k in 0..n {
            let a = k as f32 * 2.3 + hash(seed, 3);
            let lean = 0.12 + 0.1 * hash(seed, 4 + k as u32);
            let foot = f.point([a.cos() * r * 0.4, 0.02, a.sin() * r * 0.4]);
            let dir = (Vec3::new(a.cos() * lean, 1.0, a.sin() * lean)).normalize();
            let top = foot + dir * 0.86;
            let lf = dress_leg_frame(foot, top, f.x);
            let (canopy, colour) = self.cover((hash(seed, 8 + k as u32) * 6.0) as usize % 6);
            let mesh = self.mesh(canopy, MeshLighting::Probes, 0.0, foot);
            lathe(
                mesh,
                &lf,
                &[
                    (0.0, 0.0),
                    (0.008, 0.0),
                    (0.035, 0.2),
                    (0.032, 0.55),
                    (0.012, 0.74),
                    (0.006, 0.86),
                    (0.0, 0.86),
                ],
                8,
                0.3,
                colour.map(|c| c * 0.8),
            );
            let handle = top + dir * 0.02;
            let oak = self.c.oak_turned;
            let mesh = self.mesh(oak, MeshLighting::Probes, 0.0, handle);
            let hf = dress_leg_frame(handle, handle + dir * 0.12, f.x);
            lathe(
                mesh,
                &hf,
                &[(0.0, 0.0), (0.012, 0.0), (0.012, 0.12), (0.0, 0.12)],
                6,
                0.2,
                [1.0; 3],
            );
        }
        self.contacts.push(Contact {
            centre: p,
            half: [r, r],
            yaw,
            margin: 0.05,
            strength: 0.5,
        });
    }

    /// A notice board on a wall: an oak frame round cork with its notices (`p` is the middle
    /// of the board on the face of the wall).
    pub(super) fn notice_board(&mut self, p: Vec3, facing: f32, s: Vec3) {
        let k = self.picker.next("notice", 4) as u32;
        let (_, size) = self.picker.variant("notice board");
        self.mark(&format!("notice board {k}"), p, facing, size);
        let f = Frame::yaw(p, facing, 1.0);
        let (hw, hh) = (s.x / 2.0 * size, s.y / 2.0 * size);
        let t = 0.03;
        let oak = self.c.oak;
        self.wood_part(&f, oak, [0.0, hh - t / 2.0, 0.015], [hw, t / 2.0, 0.015]);
        self.wood_part(&f, oak, [0.0, -hh + t / 2.0, 0.015], [hw, t / 2.0, 0.015]);
        self.wood_part(
            &f,
            oak,
            [-hw + t / 2.0, 0.0, 0.015],
            [t / 2.0, hh - t, 0.015],
        );
        self.wood_part(
            &f,
            oak,
            [hw - t / 2.0, 0.0, 0.015],
            [t / 2.0, hh - t, 0.015],
        );
        let r = board_rect(k);
        let goods = self.c.goods;
        let c = f.point([-hw + t, -hh + t, 0.02]);
        let mesh = self.mesh(goods, MeshLighting::LightMap, DENSITY_FURNITURE, c);
        quad(
            mesh,
            c,
            f.x * (2.0 * (hw - t)),
            f.y * (2.0 * (hh - t)),
            [[r[0], r[3]], [r[2], r[3]], [r[2], r[1]], [r[0], r[1]]],
            [1.0; 3],
            false,
        );
        self.wall_contacts.push(Contact {
            centre: f.point([0.0, -0.01, -0.002]),
            half: [hw, hh],
            yaw: facing,
            margin: 0.02,
            strength: 0.4,
        });
    }

    pub(super) fn trolley(&mut self, p: Vec3, facing: f32, s: Vec3) {
        let (step, size) = self.picker.variant("trolley");
        let yaw = facing + step * 0.03;
        self.mark("trolley", p, yaw, size);
        let f = Frame::yaw(p, yaw, 1.0);
        let (hw, h, hd) = (s.x / 2.0 * size, s.y, s.z / 2.0);
        let oak = self.c.oak;
        let foot = 0.09;
        for x in [-1.0f32, 1.0] {
            self.wood_part(
                &f,
                oak,
                [x * (hw - 0.012), foot + (h - foot) / 2.0, 0.0],
                [0.012, (h - foot) / 2.0, hd],
            );
        }
        let shelves = [foot + 0.04, foot + 0.42];
        for y in shelves {
            self.wood_part(&f, oak, [0.0, y, 0.0], [hw - 0.024, 0.01, hd - 0.01]);
        }
        self.wood_part(
            &f,
            oak,
            [0.0, h - 0.04, hd - 0.01],
            [hw - 0.024, 0.012, 0.008],
        );
        let black = self.c.black;
        for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let c = f.point([x * (hw - 0.05), 0.0, z * (hd - 0.05)]);
            let mesh = self.mesh(black, MeshLighting::Probes, 0.0, c);
            lathe(
                mesh,
                &Frame::yaw(c, yaw, 1.0),
                &[
                    (0.0, 0.0),
                    (0.03, 0.0),
                    (0.035, 0.03),
                    (0.03, 0.06),
                    (0.012, 0.07),
                    (0.012, foot),
                    (0.0, foot),
                ],
                8,
                0.2,
                [1.0; 3],
            );
        }
        let brass = self.c.brass;
        let bar = f.point([hw + 0.04, h - 0.05, 0.0]);
        let mesh = self.mesh(brass, MeshLighting::Probes, 0.0, bar);
        let bf = Frame {
            origin: f.point([hw + 0.04, h - 0.05, -hd + 0.03]),
            x: f.x,
            y: f.z,
            z: f.y * -1.0,
        };
        lathe(
            mesh,
            &bf,
            &[(0.012, 0.0), (0.012, 2.0 * hd - 0.06)],
            8,
            0.2,
            [1.0; 3],
        );
        let seed = seed_of(p);
        for (k, y) in shelves.iter().enumerate() {
            let end = hw
                - 0.03
                - if k == 1 {
                    0.1 + 0.25 * hash(seed, 2)
                } else {
                    0.05
                };
            self.book_row(
                &f,
                -hw + 0.03,
                end,
                y + 0.01,
                0.34,
                2.0 * hd - 0.04,
                -hd + 0.02,
                seed ^ (k as u32 * 313),
            );
        }
        self.book_stack_lit(
            f.point([hw - 0.16, shelves[1] + 0.01, 0.0]),
            yaw + 0.2,
            seed ^ 0x55,
            MeshLighting::LightMap,
            0.8,
        );
        self.contacts.push(Contact {
            centre: p,
            half: [hw, hd],
            yaw,
            margin: 0.08,
            strength: 0.5,
        });
    }

    pub(super) fn magazine_rack(&mut self, p: Vec3, facing: f32, s: Vec3) {
        let (_, size) = self.picker.variant("magazine rack");
        self.mark("magazine rack", p, facing, size);
        let f = Frame::yaw(p, facing, 1.0);
        let (hw, h, hd) = (s.x / 2.0, s.y, s.z / 2.0);
        let oak = self.c.oak;
        for x in [-1.0f32, 1.0] {
            self.wood_part(
                &f,
                oak,
                [x * (hw - 0.011), h / 2.0, 0.0],
                [0.011, h / 2.0, hd],
            );
        }
        self.wood_part(
            &f,
            oak,
            [0.0, h / 2.0, -hd + 0.006],
            [hw - 0.022, h / 2.0, 0.006],
        );
        self.wood_part(&f, oak, [0.0, h - 0.011, 0.0], [hw, 0.011, hd]);
        self.wood_part(&f, oak, [0.0, 0.05, 0.0], [hw - 0.022, 0.05, hd - 0.01]);
        let goods = self.c.goods;
        let seed = seed_of(p);
        let rows = [0.42f32, 0.72, 1.02];
        for (r, y) in rows.iter().enumerate() {
            let tilt = 0.35f32;
            let sf = Frame::yaw(f.point([0.0, *y, 0.02]), facing, 1.0).tilted(tilt);
            self.wood_part(&sf, oak, [0.0, 0.0, 0.0], [hw - 0.022, 0.008, 0.11]);
            self.wood_part(&sf, oak, [0.0, 0.025, 0.11], [hw - 0.022, 0.025, 0.006]);
            let n = 4;
            for m in 0..n {
                if hash(seed, 20 + r as u32 * 7 + m) < 0.12 {
                    continue;
                }
                let x = -hw
                    + 0.05
                    + (2.0 * hw - 0.1) * (m as f32 + 0.5) / n as f32
                    + (hash(seed, 40 + m) - 0.5) * 0.04;
                let (mw, mh) = (0.21, 0.28);
                let mf = Frame::yaw(sf.point([x, 0.008, 0.095]), facing, 1.0).tilted(tilt + 0.25);
                let k = (hash(seed, 60 + r as u32 * 5 + m) * 8.0) as u32 % 8;
                let rect = cover_rect(k);
                let c = mf.point([-mw / 2.0, 0.0, 0.003]);
                let mesh = self.mesh(goods, MeshLighting::LightMap, self.object_density, c);
                quad(
                    mesh,
                    c,
                    mf.x * mw,
                    mf.y * mh,
                    [
                        [rect[0], rect[3]],
                        [rect[2], rect[3]],
                        [rect[2], rect[1]],
                        [rect[0], rect[1]],
                    ],
                    [1.0; 3],
                    false,
                );
                let paper = self.c.paper;
                let back = mf.point([0.0, mh / 2.0, 0.0]);
                let mesh = self.mesh(paper, MeshLighting::LightMap, self.object_density, back);
                oriented_box(
                    mesh,
                    back,
                    [mf.x, mf.y, mf.z],
                    [mw / 2.0, mh / 2.0, 0.003],
                    Uv::Unit,
                    [1.0; 3],
                    false,
                    [0, 0, 1],
                );
            }
        }
        for k in 0..2 {
            let at = f.point([(k as f32 - 0.5) * hw, 0.1, 0.0]);
            self.book_stack_lit(
                at,
                facing + 0.1 * k as f32,
                seed ^ (k * 77),
                MeshLighting::LightMap,
                0.7,
            );
        }
        self.contacts.push(Contact {
            centre: p,
            half: [hw, hd],
            yaw: facing,
            margin: 0.06,
            strength: 0.55,
        });
    }

    pub(super) fn tall_bookcase(&mut self, p: Vec3, facing: f32, s: Vec3) {
        let (_, size) = self.picker.variant("tall bookcase");
        self.mark("tall bookcase", p, facing, size);
        let f = Frame::yaw(p, facing, 1.0);
        let oak = self.c.oak;
        let (hw, h, hd) = (s.x / 2.0, s.y, s.z / 2.0);
        for x in [-1.0f32, 1.0] {
            self.wood_part(
                &f,
                oak,
                [x * (hw - 0.012), h / 2.0, 0.0],
                [0.012, h / 2.0, hd],
            );
        }
        self.wood_part(&f, oak, [0.0, h - 0.012, 0.0], [hw, 0.012, hd]);
        self.wood_part(&f, oak, [0.0, 0.045, 0.0], [hw - 0.024, 0.045, hd - 0.01]);
        self.wood_part(
            &f,
            oak,
            [0.0, h / 2.0, -hd + 0.005],
            [hw - 0.024, h / 2.0 - 0.012, 0.005],
        );
        let seed = seed_of(p);
        let rows = ((h - 0.12) / 0.34).floor().max(1.0) as usize;
        let pitch = (h - 0.12) / rows as f32;
        for k in 0..rows {
            let y0 = 0.09 + k as f32 * pitch;
            if k > 0 {
                self.wood_part(
                    &f,
                    oak,
                    [0.0, y0 - 0.009, 0.0],
                    [hw - 0.024, 0.009, hd - 0.012],
                );
            }
            let fill = 0.55 + 0.42 * hash(seed, 20 + k as u32);
            let end = -hw + 0.03 + (2.0 * hw - 0.06) * fill;
            let x = self.book_row(
                &f,
                -hw + 0.03,
                end,
                y0,
                pitch - 0.03,
                2.0 * hd - 0.05,
                -hd + 0.02,
                seed ^ (k as u32 * 7919),
            );
            let room = hw - 0.03 - x;
            if room > 0.2 {
                if hash(seed, 40 + k as u32) < 0.5 {
                    self.book_stack_lit(
                        f.point([x + room / 2.0, y0, 0.0]),
                        facing + FRAC_PI_2 + 0.15,
                        seed ^ (k as u32 * 31),
                        MeshLighting::LightMap,
                        0.85,
                    );
                } else {
                    let hgt = (pitch - 0.08).min(0.24);
                    self.vessel(
                        f.point([x + room / 2.0, y0, 0.0]),
                        Vec3::new(hgt * 0.5, hgt, hgt * 0.5),
                        hash(seed, 60 + k as u32) < 0.5,
                        MeshLighting::LightMap,
                    );
                }
            }
        }
        self.contacts.push(Contact {
            centre: p,
            half: [hw, hd],
            yaw: facing,
            margin: 0.08,
            strength: 0.6,
        });
    }

    pub(super) fn stool(&mut self, p: Vec3, facing: f32, s: Vec3) {
        let (step, size) = self.picker.variant("stool");
        let yaw = facing + step * 0.2;
        if self.photo
            && let Some(half) = self.model(
                "painted_wooden_stool",
                p,
                yaw,
                s.y * size,
                1.0,
                MeshLighting::Probes,
                &|_| true,
            )
        {
            self.contacts.push(Contact {
                centre: p,
                half,
                yaw,
                margin: 0.06,
                strength: 0.6,
            });
            return;
        }
        self.mark("stool", p, yaw, size);
        let f = Frame::yaw(p, yaw, 1.0);
        let oak = self.c.oak;
        self.wood_part(
            &f,
            oak,
            [0.0, s.y - 0.015, 0.0],
            [s.x / 2.0, 0.015, s.z / 2.0],
        );
        for x in [-1.0f32, 1.0] {
            self.wood_part(
                &f,
                oak,
                [x * (s.x / 2.0 - 0.02), (s.y - 0.03) / 2.0, 0.0],
                [0.015, (s.y - 0.03) / 2.0, s.z / 2.0 - 0.02],
            );
        }
    }
}
