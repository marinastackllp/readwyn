//! The geometry of the curl and the flip page turns.
//!
//! A turn moves one sheet of paper. The sheet is hinged at `x = 0` and is `width` wide.
//! At progress 0 it lies flat to the right of the hinge with its front up. At progress 1
//! it lies flat to the left of the hinge with its back up. In between:
//!
//! - [`CurlStyle::Roll`] (the curl): the sheet rolls over a cylinder whose axis is
//!   vertical.
//! - [`CurlStyle::Flip`] (the flip): the sheet turns on the hinge as a stiff card.
//!
//! GPUI draws no transformed images, so the frame is a list of [`Piece`]s: each piece is
//! a narrow band of the sheet that is drawn as a scaled, clipped image. The pieces come
//! with a light value from a simple light model, and with the shadows that the sheet
//! casts. Everything here is plain geometry, without GPUI types.

use std::f32::consts::PI;

use ryn_api::PageTurn;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurlStyle {
    Roll,
    Flip,
}

impl CurlStyle {
    pub fn of(kind: PageTurn) -> Option<CurlStyle> {
        match kind {
            PageTurn::Curl => Some(CurlStyle::Roll),
            PageTurn::Flip => Some(CurlStyle::Flip),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    /// The sheet columns of the band: the distance from the hinge, `u0 < u1`.
    pub u0: f32,
    pub u1: f32,
    /// The page rows of the band, before the perspective.
    pub y0: f32,
    pub y1: f32,
    /// Where `u0` and `u1` show on the screen, from the hinge. If the back of the sheet
    /// faces the viewer, `x1 < x0`.
    pub x0: f32,
    pub x1: f32,
    /// The vertical scale of the band about the middle of the page (the perspective).
    pub scale: f32,
    /// The height of the band above the page, for the drawing order.
    pub z: f32,
    pub back: bool,
    /// How much darker the band is than paper in full light, 0 to 1.
    pub shade: f32,
    /// How much light the band reflects toward the viewer, 0 to 1.
    pub gloss: f32,
}

/// A soft shadow: a band that is darkest at `x` and fades out over `width` (to the right
/// if `width > 0`, to the left if it is negative).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shadow {
    pub x: f32,
    pub width: f32,
    pub y0: f32,
    pub y1: f32,
    /// The opacity of black at `x`.
    pub alpha: f32,
    /// The drawing order: the shadow is drawn before the pieces above this height.
    pub z: f32,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SheetFrame {
    pub pieces: Vec<Piece>,
    pub shadows: Vec<Shadow>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    pub width: f32,
    pub height: f32,
    /// The x of the eye, from the hinge. Two pages have the eye over the hinge; one page
    /// has it over the middle of the page.
    pub eye_x: f32,
}

/// The light comes from the upper left, in front of the page: (x, z).
const LIGHT: (f32, f32) = (-0.35, 0.94);

/// A point of the sheet's profile: the sheet column, the place (x, z), and the angle of
/// the sheet there (0 is flat with the front up; PI is flat with the back up).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Sample {
    u: f32,
    x: f32,
    z: f32,
    angle: f32,
}

/// The profile of a sheet that lies flat to `fold`, rolls over a cylinder of radius `r`,
/// and lies flat on top of itself after that.
fn roll_profile(width: f32, fold: f32, r: f32) -> Vec<Sample> {
    let fold = fold.clamp(0.0, width);
    let mut out = vec![Sample {
        u: 0.0,
        x: 0.0,
        z: 0.0,
        angle: 0.0,
    }];
    if fold > 0.0 {
        out.push(Sample {
            u: fold,
            x: fold,
            z: 0.0,
            angle: 0.0,
        });
    }
    if r <= 0.01 {
        // A crease: the rest of the sheet lies flat on top, turned over.
        if fold < width {
            out.push(Sample {
                u: fold,
                x: fold,
                z: 0.0,
                angle: PI,
            });
            out.push(Sample {
                u: width,
                x: 2.0 * fold - width,
                z: 0.0,
                angle: PI,
            });
        }
        return out;
    }
    let arc = (width - fold).min(PI * r);
    let steps = 48;
    for i in 1..=steps {
        let phi = arc / r * i as f32 / steps as f32;
        out.push(Sample {
            u: fold + r * phi,
            x: fold + r * phi.sin(),
            z: r * (1.0 - phi.cos()),
            angle: phi,
        });
    }
    let end = fold + arc;
    if end < width {
        out.push(Sample {
            u: width,
            x: fold - (width - end),
            z: 2.0 * r,
            angle: PI,
        });
    }
    out
}

fn turn_profile(width: f32, angle: impl Fn(f32) -> f32) -> Vec<Sample> {
    let steps = 96;
    let du = width / steps as f32;
    let mut out = vec![Sample {
        u: 0.0,
        x: 0.0,
        z: 0.0,
        angle: angle(0.0),
    }];
    let (mut x, mut z) = (0.0, 0.0);
    for i in 1..=steps {
        // The angle in the middle of the step gives the step's direction.
        let mid = angle((i as f32 - 0.5) * du);
        x += du * mid.cos();
        z += du * mid.sin();
        out.push(Sample {
            u: i as f32 * du,
            x,
            z,
            angle: angle(i as f32 * du),
        });
    }
    out
}

/// The free edge of a rolled sheet at progress `p`: it moves at an even pace from the
/// right edge of the page to the left edge of the other page.
fn free_edge(width: f32, p: f32) -> f32 {
    width * (1.0 - 2.0 * p)
}

fn roll_radius(width: f32, p: f32) -> f32 {
    width * 0.12 * (PI * p).sin().max(0.0).sqrt()
}

fn roll_fold(width: f32, edge: f32, r: f32) -> f32 {
    // Flat to the fold, half a turn of the cylinder, and flat back to the edge.
    ((edge + width - PI * r) / 2.0).clamp(0.0, width)
}

/// The light of a band at `angle`: (shade, gloss). Paper is matte. It is lit by soft
/// room light and by a lamp at [`LIGHT`]; flat paper is the reference. A band that turns
/// away from the lamp gets darker, down to the room light alone. A band that turns
/// toward the lamp gets a little lighter.
fn light(angle: f32) -> (f32, f32) {
    const ROOM: f32 = 0.62;
    // The normal that faces the viewer.
    let (mut nx, mut nz) = (-angle.sin(), angle.cos());
    if nz < 0.0 {
        (nx, nz) = (-nx, -nz);
    }
    let lamp = |nx: f32, nz: f32| ROOM + (1.0 - ROOM) * (nx * LIGHT.0 + nz * LIGHT.1).max(0.0);
    let relative = lamp(nx, nz) / lamp(0.0, 1.0);
    let shade = (1.0 - relative).clamp(0.0, 0.38);
    let gloss = ((relative - 1.0) * 0.6).max(0.0);
    (shade, gloss)
}

/// The pieces between the samples of a profile, for the rows `y0..y1`.
///
/// GPUI puts each piece's picture on whole device pixels, so two neighbouring pieces
/// can be a fraction of a pixel apart, and print that crosses them looks broken. So
/// samples merge into one piece wherever one straight mapping fits them within a third
/// of a pixel, with the same light. Only a bent sheet is cut into narrow pieces.
fn pieces(samples: &[Sample], y0: f32, y1: f32, view: View, perspective: f32) -> Vec<Piece> {
    struct Point {
        u: f32,
        x: f32,
        k: f32,
        z: f32,
        angle: f32,
        shade: f32,
        gloss: f32,
    }
    let points: Vec<Point> = samples
        .iter()
        .map(|s| {
            let k = if perspective > 0.0 {
                perspective / (perspective - s.z).max(perspective * 0.2)
            } else {
                1.0
            };
            let (shade, gloss) = light(s.angle);
            Point {
                u: s.u,
                x: view.eye_x + (s.x - view.eye_x) * k,
                k,
                z: s.z,
                angle: s.angle,
                shade,
                gloss,
            }
        })
        .collect();
    let same_light = |a: &Point, b: &Point| {
        (a.shade - b.shade).abs() <= 0.012 && (a.gloss - b.gloss).abs() <= 0.012
    };
    let fits = |a: usize, b: usize| {
        let (pa, pb) = (&points[a], &points[b]);
        let span = pb.u - pa.u;
        if span <= 0.001 || (pb.k - pa.k).abs() * view.height / 4.0 > 0.5 || !same_light(pa, pb) {
            return false;
        }
        points[a + 1..b].iter().all(|m| {
            let t = (m.u - pa.u) / span;
            m.u - pa.u > 0.001
                && (m.x - (pa.x + (pb.x - pa.x) * t)).abs() <= 0.3
                && same_light(pa, m)
        })
    };
    let mut out = Vec::new();
    let mut a = 0;
    while a + 1 < points.len() {
        if points[a + 1].u - points[a].u <= 0.001 {
            a += 1;
            continue;
        }
        let mut b = a + 1;
        while b + 1 < points.len() && fits(a, b + 1) {
            b += 1;
        }
        let (pa, pb) = (&points[a], &points[b]);
        let angle = (pa.angle + pb.angle) / 2.0;
        out.push(Piece {
            u0: pa.u,
            u1: pb.u,
            y0,
            y1,
            x0: pa.x,
            x1: pb.x,
            scale: (pa.k + pb.k) / 2.0,
            z: (pa.z + pb.z) / 2.0 + if angle > PI / 2.0 { 0.01 } else { 0.0 },
            back: pb.x < pa.x || (pb.x == pa.x && angle > PI / 2.0),
            shade: (pa.shade + pb.shade) / 2.0,
            gloss: (pa.gloss + pb.gloss) / 2.0,
        });
        a = b;
    }
    out
}

/// The distance of the eye for a sheet `width` wide, at progress `p`. The perspective
/// fades in over the first and the last part of the turn: a sheet that has hardly
/// risen shows flat, and its print stays sharp.
fn eye_distance(width: f32, p: f32, distance: f32) -> f32 {
    let strength = ((PI * p).sin() / (PI * 0.15).sin()).min(1.0);
    if strength < 1e-3 {
        0.0
    } else {
        distance * width / strength
    }
}

pub fn frame(style: CurlStyle, p: f32, view: View) -> SheetFrame {
    let p = p.clamp(0.0, 1.0);
    let (w, h) = (view.width, view.height);
    let mut out = SheetFrame::default();
    let (samples, perspective) = match style {
        CurlStyle::Roll => {
            let edge = free_edge(w, p);
            let r = roll_radius(w, p);
            let fold = roll_fold(w, edge, r);
            roll_shadows(&mut out.shadows, w, p, fold, r, edge, 0.0, h);
            (roll_profile(w, fold, r), eye_distance(w, p, 6.0))
        }
        CurlStyle::Flip => {
            let theta = PI * p;
            flip_shadows(&mut out.shadows, w, h, theta);
            (turn_profile(w, |_| theta), eye_distance(w, p, 4.0))
        }
    };
    out.pieces = pieces(&samples, 0.0, h, view, perspective);
    out
}

#[allow(clippy::too_many_arguments)]
fn roll_shadows(
    shadows: &mut Vec<Shadow>,
    w: f32,
    p: f32,
    fold: f32,
    r: f32,
    edge: f32,
    y0: f32,
    y1: f32,
) {
    if fold >= w {
        return;
    }
    let lift = (PI * p).sin();
    // The rim of the roll (or the crease) shades the page that it uncovers.
    let rim = if fold + PI * r / 2.0 <= w {
        fold + r
    } else {
        fold + r * ((w - fold) / r).sin()
    };
    shadows.push(Shadow {
        x: rim,
        width: 18.0 + r * 1.2 + 30.0 * lift,
        y0,
        y1,
        alpha: 0.18 + 0.22 * lift,
        z: 0.0,
    });
    // The turned-over part shades what lies under its edge.
    if edge < fold {
        shadows.push(Shadow {
            x: edge,
            width: -(8.0 + 22.0 * lift),
            y0,
            y1,
            alpha: 0.10 + 0.16 * lift,
            z: 2.0 * r,
        });
    }
}

fn flip_shadows(shadows: &mut Vec<Shadow>, w: f32, h: f32, theta: f32) {
    let lift = theta.sin();
    if theta < PI / 2.0 {
        // Over the page that it uncovers: dark near the hinge, under the sheet.
        let reach = w * theta.cos();
        shadows.push(Shadow {
            x: reach,
            width: (w - reach).max(1.0) * 0.6 + 20.0,
            y0: 0.0,
            y1: h,
            alpha: 0.22 * lift,
            z: 0.0,
        });
    } else {
        // Over the page that it comes down on.
        let reach = w * theta.cos();
        shadows.push(Shadow {
            x: reach,
            width: -((w + reach).max(1.0) * 0.6 + 20.0),
            y0: 0.0,
            y1: h,
            alpha: 0.22 * lift,
            z: 0.0,
        });
    }
}

#[cfg(test)]
#[path = "curl_tests.rs"]
mod tests;
