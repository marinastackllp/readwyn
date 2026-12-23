//! A thin or shallow book keeps its parts inside its box: the layout, the culling, the shadow map,
//! and the bake use the box.

use crate::SpineStyle;

/// In millimetres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BookShape {
    pub boards: f32,
    pub overhang: f32,
    pub round: f32,
    pub corner: f32,
}

impl BookShape {
    /// `size` is in metres (thickness, height, depth). `book_shape` in the shaders gives the same
    /// values.
    pub fn of(style: u32, size: [f32; 3]) -> BookShape {
        let s = SpineStyle::from_bits(style);
        let t = size[0] * 1000.0;
        let d = size[2] * 1000.0;
        let shape = if s.hardcover && !s.flat_back {
            BookShape {
                boards: (t * 0.2).min(2.4),
                overhang: 3.0,
                round: (t * 0.11).clamp(0.6, 3.5),
                corner: 0.9,
            }
        } else if s.hardcover {
            BookShape {
                boards: (t * 0.2).min(2.4),
                overhang: 3.0,
                round: 0.3,
                corner: 1.6,
            }
        } else {
            BookShape {
                boards: 0.35,
                overhang: 0.0,
                round: (t * 0.02).min(0.5),
                corner: 1.2,
            }
        };
        let corner = shape.corner.min(t * 0.18);
        let round = shape.round.min(d * 0.05);
        BookShape {
            boards: shape.boards.min(t * 0.25),
            overhang: shape.overhang.min(d * 0.03),
            round,
            corner,
        }
    }

    fn params(&self) -> [f32; 4] {
        [self.boards, self.overhang, self.round, self.corner]
    }
}

pub mod part {
    pub const BOX: u32 = 0;
    pub const SPINE: u32 = 1;
    pub const CAP: u32 = 2;
    pub const LINING: u32 = 3;
    pub const COVER: u32 = 4;
    pub const EDGE: u32 = 5;
    pub const INNER: u32 = 6;
    pub const PAGES: u32 = 7;
    pub const LEAF: u32 = 8;
    pub const READ_LEAF: u32 = 9;
    pub const READ_PAGES: u32 = 10;
}

pub const OPEN_VERTICES: usize = 30;

pub fn leaf_size(style: u32, size: [f32; 3]) -> [f32; 2] {
    let s = BookShape::of(style, size);
    [
        size[2] * 1000.0 - s.overhang - s.round - s.corner,
        size[1] * 1000.0 - 2.0 * s.overhang,
    ]
}

/// The layout of `BookMeshVertex` in `shaders/common.h`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct BookMeshVertex {
    pub anchor: [f32; 3],
    /// 0 spine +z, 1 fore-edge -z, 2 front cover +x, 3 back cover -x, 4 head +y, 5 tail -y; plus
    /// the part × 8.
    pub face: u32,
    pub x: [f32; 4],
    pub y: [f32; 4],
    pub z: [f32; 4],
}

impl BookMeshVertex {
    pub fn position(&self, size_mm: [f32; 3], shape: &BookShape, k: f32) -> [f32; 3] {
        let p = shape.params();
        let dot = |c: &[f32; 4]| c.iter().zip(p).map(|(c, p)| c * p).sum::<f32>();
        [
            self.anchor[0] * size_mm[0] + k * dot(&self.x),
            self.anchor[1] * size_mm[1] + k * dot(&self.y),
            self.anchor[2] * size_mm[2] + k * dot(&self.z),
        ]
    }

    pub fn part(&self) -> u32 {
        self.face >> 3
    }
}

const ROUND_SEGMENTS: usize = 6;
const CORNER_SEGMENTS: usize = 3;
pub const SPINE_VERTICES: usize = (ROUND_SEGMENTS + 2 * CORNER_SEGMENTS) * 6;

#[derive(Clone, Copy, Debug, Default)]
struct Coord {
    a: f32,
    c: [f32; 4],
}

impl Coord {
    fn new(a: f32, c: [f32; 4]) -> Coord {
        Coord { a, c }
    }
    fn at(a: f32) -> Coord {
        Coord { a, c: [0.0; 4] }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct P {
    x: Coord,
    y: Coord,
    z: Coord,
}

const B: usize = 0;
const O: usize = 1;
const R: usize = 2;
const K: usize = 3;

fn coef(i: usize, v: f32) -> [f32; 4] {
    let mut c = [0.0; 4];
    c[i] = v;
    c
}

fn add(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

fn spine_outline() -> Vec<(Coord, Coord)> {
    let mut points = Vec::new();
    for i in 0..=CORNER_SEGMENTS {
        let t = (i as f32 / CORNER_SEGMENTS as f32) * std::f32::consts::FRAC_PI_2;
        let (s, c) = t.sin_cos();
        points.push((
            Coord::new(-0.5, coef(K, 1.0 - c)),
            Coord::new(0.5, add(coef(R, -1.0), coef(K, s - 1.0))),
        ));
    }
    for j in 1..ROUND_SEGMENTS {
        let s = -1.0 + 2.0 * j as f32 / ROUND_SEGMENTS as f32;
        points.push((
            Coord::new(s * 0.5, coef(K, -s)),
            Coord::new(0.5, coef(R, -s * s)),
        ));
    }
    for i in (0..=CORNER_SEGMENTS).rev() {
        let t = (i as f32 / CORNER_SEGMENTS as f32) * std::f32::consts::FRAC_PI_2;
        let (s, c) = t.sin_cos();
        points.push((
            Coord::new(0.5, coef(K, c - 1.0)),
            Coord::new(0.5, add(coef(R, -1.0), coef(K, s - 1.0))),
        ));
    }
    points
}

pub fn template() -> Vec<BookMeshVertex> {
    let mut out = Vec::new();
    let size = [30.0, 230.0, 150.0];
    let shape = BookShape {
        boards: 2.4,
        overhang: 3.0,
        round: 3.0,
        corner: 1.0,
    };
    let mut quad = |a: P, b: P, c: P, d: P, face: u32, part: u32| {
        let vertex = |p: P| BookMeshVertex {
            anchor: [p.x.a, p.y.a, p.z.a],
            face: face | part << 3,
            x: p.x.c,
            y: p.y.c,
            z: p.z.c,
        };
        let mut v = [vertex(a), vertex(b), vertex(c), vertex(d)];
        let pa = v[0].position(size, &shape, 1.0);
        let pb = v[1].position(size, &shape, 1.0);
        let pc = v[2].position(size, &shape, 1.0);
        let pd = v[3].position(size, &shape, 1.0);
        let n = cross(sub(pb, pa), sub(pc, pa));
        let n2 = cross(sub(pc, pa), sub(pd, pa));
        let want = FACE_NORMALS[face as usize];
        if dot(add3(n, n2), want) < 0.0 {
            v.swap(1, 3);
        }
        out.extend([v[0], v[1], v[2], v[0], v[2], v[3]]);
    };

    let half = |sign: f32| Coord::at(0.5 * sign);
    let top = Coord::at(0.5);
    let bottom = Coord::at(-0.5);
    let fore = Coord::at(-0.5);
    let chord = Coord::new(0.5, [-1.0, 0.0, -1.0, -1.0]);
    let outline = spine_outline();

    for w in outline.windows(2) {
        let (x0, z0) = w[0];
        let (x1, z1) = w[1];
        quad(
            P {
                x: x0,
                y: bottom,
                z: z0,
            },
            P {
                x: x1,
                y: bottom,
                z: z1,
            },
            P {
                x: x1,
                y: top,
                z: z1,
            },
            P {
                x: x0,
                y: top,
                z: z0,
            },
            0,
            part::SPINE,
        );
    }
    for (y, face) in [(top, 4), (bottom, 5)] {
        for w in outline.windows(2) {
            let (x0, z0) = w[0];
            let (x1, z1) = w[1];
            quad(
                P { x: x0, y, z: chord },
                P { x: x1, y, z: chord },
                P { x: x1, y, z: z1 },
                P { x: x0, y, z: z0 },
                face,
                part::CAP,
            );
        }
    }
    let inner = |sign: f32| Coord::new(0.5 * sign, coef(B, -sign));
    quad(
        P {
            x: inner(-1.0),
            y: bottom,
            z: chord,
        },
        P {
            x: inner(1.0),
            y: bottom,
            z: chord,
        },
        P {
            x: inner(1.0),
            y: top,
            z: chord,
        },
        P {
            x: inner(-1.0),
            y: top,
            z: chord,
        },
        1,
        part::LINING,
    );
    let joint = Coord::new(0.5, [0.0, 0.0, -1.0, -1.0]);
    for (sign, outer_face, inner_face) in [(1.0, 2, 3), (-1.0, 3, 2)] {
        let xo = half(sign);
        let xi = inner(sign);
        quad(
            P {
                x: xo,
                y: bottom,
                z: chord,
            },
            P {
                x: xo,
                y: bottom,
                z: joint,
            },
            P {
                x: xo,
                y: top,
                z: joint,
            },
            P {
                x: xo,
                y: top,
                z: chord,
            },
            outer_face,
            part::COVER,
        );
        quad(
            P {
                x: xo,
                y: bottom,
                z: fore,
            },
            P {
                x: xo,
                y: bottom,
                z: chord,
            },
            P {
                x: xo,
                y: top,
                z: chord,
            },
            P {
                x: xo,
                y: top,
                z: fore,
            },
            outer_face,
            part::COVER,
        );
        quad(
            P {
                x: xi,
                y: bottom,
                z: fore,
            },
            P {
                x: xi,
                y: bottom,
                z: chord,
            },
            P {
                x: xi,
                y: top,
                z: chord,
            },
            P {
                x: xi,
                y: top,
                z: fore,
            },
            inner_face,
            part::INNER,
        );
        for (y, face) in [(top, 4), (bottom, 5)] {
            quad(
                P { x: xi, y, z: fore },
                P { x: xo, y, z: fore },
                P { x: xo, y, z: chord },
                P { x: xi, y, z: chord },
                face,
                part::EDGE,
            );
        }
        quad(
            P {
                x: xi,
                y: bottom,
                z: fore,
            },
            P {
                x: xo,
                y: bottom,
                z: fore,
            },
            P {
                x: xo,
                y: top,
                z: fore,
            },
            P {
                x: xi,
                y: top,
                z: fore,
            },
            1,
            part::EDGE,
        );
    }
    let pages_top = Coord::new(0.5, coef(O, -1.0));
    let pages_bottom = Coord::new(-0.5, coef(O, 1.0));
    let pages_fore = Coord::new(-0.5, coef(O, 1.0));
    for (y, face) in [(pages_top, 4), (pages_bottom, 5)] {
        quad(
            P {
                x: inner(-1.0),
                y,
                z: pages_fore,
            },
            P {
                x: inner(1.0),
                y,
                z: pages_fore,
            },
            P {
                x: inner(1.0),
                y,
                z: chord,
            },
            P {
                x: inner(-1.0),
                y,
                z: chord,
            },
            face,
            part::PAGES,
        );
    }
    quad(
        P {
            x: inner(-1.0),
            y: pages_bottom,
            z: pages_fore,
        },
        P {
            x: inner(1.0),
            y: pages_bottom,
            z: pages_fore,
        },
        P {
            x: inner(1.0),
            y: pages_top,
            z: pages_fore,
        },
        P {
            x: inner(-1.0),
            y: pages_top,
            z: pages_fore,
        },
        1,
        part::PAGES,
    );
    quad(
        P {
            x: inner(1.0),
            y: pages_bottom,
            z: pages_fore,
        },
        P {
            x: inner(1.0),
            y: pages_bottom,
            z: joint,
        },
        P {
            x: inner(1.0),
            y: pages_top,
            z: joint,
        },
        P {
            x: inner(1.0),
            y: pages_top,
            z: pages_fore,
        },
        2,
        part::LEAF,
    );
    quad(
        P {
            x: inner(-1.0),
            y: pages_bottom,
            z: pages_fore,
        },
        P {
            x: inner(-1.0),
            y: pages_bottom,
            z: joint,
        },
        P {
            x: inner(-1.0),
            y: pages_top,
            z: joint,
        },
        P {
            x: inner(-1.0),
            y: pages_top,
            z: pages_fore,
        },
        3,
        part::READ_LEAF,
    );
    for (y, face) in [(pages_top, 4), (pages_bottom, 5)] {
        quad(
            P {
                x: inner(-1.0),
                y,
                z: pages_fore,
            },
            P {
                x: inner(1.0),
                y,
                z: pages_fore,
            },
            P {
                x: inner(1.0),
                y,
                z: chord,
            },
            P {
                x: inner(-1.0),
                y,
                z: chord,
            },
            face,
            part::READ_PAGES,
        );
    }
    quad(
        P {
            x: inner(-1.0),
            y: pages_bottom,
            z: pages_fore,
        },
        P {
            x: inner(1.0),
            y: pages_bottom,
            z: pages_fore,
        },
        P {
            x: inner(1.0),
            y: pages_top,
            z: pages_fore,
        },
        P {
            x: inner(-1.0),
            y: pages_top,
            z: pages_fore,
        },
        1,
        part::READ_PAGES,
    );
    out
}

pub const FACE_NORMALS: [[f32; 3]; 6] = [
    [0.0, 0.0, 1.0],
    [0.0, 0.0, -1.0],
    [1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, -1.0, 0.0],
];

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[cfg(test)]
#[path = "book_mesh_tests.rs"]
mod tests;
