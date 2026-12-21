//! The modelled mesh of a near book (docs/engine/render3d.md, "The book mesh"): two boards that
//! overhang the page block, a spine that is round across (or flat with rounded corners),
//! and a page block set back between the boards. A box has perfectly flat faces and sharp
//! edges; a real book does not.
//!
//! - A thin or shallow book keeps its parts inside its box, so the layout, the culling,
//!   the shadow map, and the bake keep the box.
//! - The renderer chooses the level of detail for chunks of books (`LOD_CHUNK`). A moved
//!   book is always the mesh.
//! - The shadow pass and the depth pass of the screen-space occlusion draw the box.
//!
//! One template serves every book. A vertex of the template is a point of the box of the
//! book (`anchor`, from -0.5 to 0.5 on each axis) plus an offset in millimetres that is a
//! linear function of the shape of the book ([`BookShape`]). The vertex shader
//! (`book_vertex` in `shaders/scene.metal`) evaluates it with the size and the shape of each
//! book, and scales the offset by the level of detail: at 0 the mesh is the box. The shape
//! of a book follows from its style and its size; `book_shape` in the shader gives the same
//! values as [`BookShape::of`].

use crate::SpineStyle;

/// The shape of a book, in millimetres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BookShape {
    /// The thickness of a board (of the card of a paperback).
    pub boards: f32,
    /// How far the boards overhang the page block at the head, the tail, and the fore-edge.
    pub overhang: f32,
    /// How far the middle of the spine stands out of its edges: the round of the back.
    pub round: f32,
    /// The radius of the corners between the spine and the covers.
    pub corner: f32,
}

impl BookShape {
    /// The shape of a book of the style `style` (the bits of [`SpineStyle`]) and the size
    /// `size` (metres: thickness, height, depth).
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
        // Thin or shallow books: the parts must fit inside the box.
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

/// The parts of a book: what each triangle of the template is. The fragment shader shades
/// each part; 0 is a face of the plain box (a far book).
pub mod part {
    pub const BOX: u32 = 0;
    /// The outside of the spine, from corner to corner.
    pub const SPINE: u32 = 1;
    /// The head and the tail of the spine: the covering turned in over its lining.
    pub const CAP: u32 = 2;
    /// The lining of the spine behind the page block, with the headbands.
    pub const LINING: u32 = 3;
    /// The outside of a board: a cover.
    pub const COVER: u32 = 4;
    /// The head, the tail, and the fore-edge of a board.
    pub const EDGE: u32 = 5;
    /// The inside of a board, where the page block leaves it free.
    pub const INNER: u32 = 6;
    /// The head, the tail, and the fore-edge of the page block.
    pub const PAGES: u32 = 7;
    /// The top leaf of the page block on the back board: it shows when the board opens
    /// (docs/engine/render3d.md, "The open book"). Only a moved book draws it.
    pub const LEAF: u32 = 8;
    /// The leaves that the user has read, which turn with the front board: their last
    /// page (the left page of the open book).
    pub const READ_LEAF: u32 = 9;
    /// The head, the tail, and the fore-edge of the leaves read.
    pub const READ_PAGES: u32 = 10;
}

/// The vertices of the open book: the leaf and the leaves read. They come last in
/// [`template`], so that the books in their places draw the template without them.
pub const OPEN_VERTICES: usize = 30;

/// The size in millimetres (across, from the joint to the fore-edge; and high) of a leaf of
/// the page block under the front board of a book of the style `style` and the size `size`
/// (metres): the shape of a page of the open book (docs/engine/render3d.md, "The open book").
pub fn leaf_size(style: u32, size: [f32; 3]) -> [f32; 2] {
    let s = BookShape::of(style, size);
    [
        size[2] * 1000.0 - s.overhang - s.round - s.corner,
        size[1] * 1000.0 - 2.0 * s.overhang,
    ]
}

/// One vertex of the template, with the layout of `BookMeshVertex` in `shaders/common.h`.
/// The position in millimetres is `anchor × size + Σ coef[axis][i] × params[i]`, with the
/// params (boards, overhang, round, corner) of [`BookShape`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct BookMeshVertex {
    pub anchor: [f32; 3],
    /// The face of the box whose normal the triangle has (0 spine +z, 1 fore-edge -z, 2
    /// front cover +x, 3 back cover -x, 4 head +y, 5 tail -y), plus the part × 8.
    pub face: u32,
    pub x: [f32; 4],
    pub y: [f32; 4],
    pub z: [f32; 4],
}

impl BookMeshVertex {
    /// The position in millimetres from the centre of the box, for a book of `size_mm`
    /// with the shape `shape`, at the level of detail `k` (0: the box, 1: the full shape).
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
/// The vertices of the outside of the spine: they come first in [`template`], so that the
/// spine pipeline draws them alone.
pub const SPINE_VERTICES: usize = (ROUND_SEGMENTS + 2 * CORNER_SEGMENTS) * 6;

/// One coordinate: anchor × size + coef · params.
#[derive(Clone, Copy, Debug, Default)]
struct C {
    a: f32,
    c: [f32; 4],
}

impl C {
    fn new(a: f32, c: [f32; 4]) -> C {
        C { a, c }
    }
    fn at(a: f32) -> C {
        C { a, c: [0.0; 4] }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct P {
    x: C,
    y: C,
    z: C,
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

/// The points of the outline of the spine, from the back cover (-x) to the front cover
/// (+x), at the level of z: each the x and the z coordinate.
fn spine_outline() -> Vec<(C, C)> {
    let mut points = Vec::new();
    // The corner of the back cover: from the side (θ = 0) to the back (θ = 90°). The centre
    // of its circle is at (-(T/2 - k), D/2 - r - k).
    for i in 0..=CORNER_SEGMENTS {
        let t = (i as f32 / CORNER_SEGMENTS as f32) * std::f32::consts::FRAC_PI_2;
        let (s, c) = t.sin_cos();
        points.push((
            C::new(-0.5, coef(K, 1.0 - c)),
            C::new(0.5, add(coef(R, -1.0), coef(K, s - 1.0))),
        ));
    }
    // The round: x = s (T/2 - k), z = D/2 - r s².
    for j in 1..ROUND_SEGMENTS {
        let s = -1.0 + 2.0 * j as f32 / ROUND_SEGMENTS as f32;
        points.push((C::new(s * 0.5, coef(K, -s)), C::new(0.5, coef(R, -s * s))));
    }
    for i in (0..=CORNER_SEGMENTS).rev() {
        let t = (i as f32 / CORNER_SEGMENTS as f32) * std::f32::consts::FRAC_PI_2;
        let (s, c) = t.sin_cos();
        points.push((
            C::new(0.5, coef(K, c - 1.0)),
            C::new(0.5, add(coef(R, -1.0), coef(K, s - 1.0))),
        ));
    }
    points
}

/// The template of the book mesh: triangles as lists of vertices, the outside of the spine
/// first ([`SPINE_VERTICES`]).
pub fn template() -> Vec<BookMeshVertex> {
    let mut out = Vec::new();
    // Typical sizes and a typical shape, to orient the quads.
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
        // Counter-clockwise seen from the outside: the normal of (a, b, c) points along the
        // normal of the face.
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

    let half = |sign: f32| C::at(0.5 * sign);
    let top = C::at(0.5);
    let bottom = C::at(-0.5);
    let fore = C::at(-0.5);
    // The plane behind the round of the spine, where the boards and the page block end.
    let chord = C::new(0.5, [-1.0, 0.0, -1.0, -1.0]);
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
    // The head and the tail of the spine: from the chord to the outline.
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
    // The lining between the boards, behind the page block.
    let inner = |sign: f32| C::new(0.5 * sign, coef(B, -sign));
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
    // The boards and the joints beside the corners of the spine.
    let joint = C::new(0.5, [0.0, 0.0, -1.0, -1.0]);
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
        // The inside, where the page block leaves it free.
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
    let pages_top = C::new(0.5, coef(O, -1.0));
    let pages_bottom = C::new(-0.5, coef(O, 1.0));
    let pages_fore = C::new(-0.5, coef(O, 1.0));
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
    // The open book (docs/engine/render3d.md, "The open book"). The top leaf of the block: the
    // face of the page block under the front board, from the fore-edge to the joint, where
    // the board turns when the book opens. The shader moves it down to the split of the
    // block at the share read.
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
    // The leaves read, which turn with the board: their last page faces the rest of the
    // block, and their head, tail, and fore-edge. The shader moves the side at the back
    // board up to the split; with nothing read, they have no size.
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

/// The normals of the faces of the box, in the order of `face`.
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
