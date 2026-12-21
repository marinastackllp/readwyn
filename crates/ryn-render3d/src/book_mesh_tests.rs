use super::*;
use crate::{CoverMaterial, SpineStyle};

const SIZE: [f32; 3] = [32.0, 240.0, 160.0];

fn hardcover() -> u32 {
    SpineStyle {
        hardcover: true,
        material: CoverMaterial::Cloth,
        ..SpineStyle::default()
    }
    .bits()
}

fn shape(style: u32) -> BookShape {
    BookShape::of(style, SIZE.map(|v| v / 1000.0))
}

fn triangles(style: u32, k: f32) -> Vec<[[f32; 3]; 3]> {
    triangles_of(style, SIZE, k)
}

fn triangles_of(style: u32, size: [f32; 3], k: f32) -> Vec<[[f32; 3]; 3]> {
    let s = BookShape::of(style, size.map(|v| v / 1000.0));
    template()
        .chunks(3)
        .map(|t| [0, 1, 2].map(|i| t[i].position(size, &s, k)))
        .collect()
}

#[test]
fn the_open_book_comes_last() {
    let t = template();
    let open = &t[t.len() - OPEN_VERTICES..];
    assert!(open.iter().all(|v| v.part() >= part::LEAF));
    assert!(
        t[..t.len() - OPEN_VERTICES]
            .iter()
            .all(|v| v.part() < part::LEAF)
    );
}

#[test]
fn the_spine_comes_first_and_every_part_is_whole_triangles() {
    let t = template();
    assert_eq!(t.len() % 3, 0);
    assert!(t[..SPINE_VERTICES].iter().all(|v| v.part() == part::SPINE));
    assert!(t[SPINE_VERTICES..].iter().all(|v| v.part() != part::SPINE));
}

#[test]
fn the_mesh_stays_inside_the_box_of_the_book() {
    let flat_back = SpineStyle::from_bits(hardcover());
    let flat_back = SpineStyle {
        flat_back: true,
        ..flat_back
    }
    .bits();
    // A common book, thin books (2 mm and 0.8 mm), and shallow books (20 mm and 6 mm deep):
    // the limits of the corner and of the round keep the parts inside the box.
    for size in [
        SIZE,
        [2.0, 240.0, 160.0],
        [0.8, 240.0, 160.0],
        [32.0, 240.0, 20.0],
        [32.0, 240.0, 6.0],
    ] {
        for style in [0, hardcover(), flat_back] {
            for k in [0.0, 0.5, 1.0] {
                for p in triangles_of(style, size, k).iter().flatten() {
                    for a in 0..3 {
                        assert!(
                            p[a].abs() <= size[a] / 2.0 + 1e-3,
                            "{p:?} outside the box {size:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn without_detail_the_mesh_lies_on_the_faces_of_the_box() {
    for style in [0, hardcover()] {
        for t in triangles(style, 0.0) {
            let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
            if dot(n, n) < 1e-6 {
                continue;
            }
            let on_face = (0..3).any(|a| {
                t.iter().all(|p| (p[a] - SIZE[a] / 2.0).abs() < 1e-3)
                    || t.iter().all(|p| (p[a] + SIZE[a] / 2.0).abs() < 1e-3)
            });
            assert!(on_face, "{t:?} inside the box");
        }
    }
}

#[test]
fn the_boards_of_a_hardcover_overhang_the_page_block() {
    let s = shape(hardcover());
    assert_eq!(s.overhang, 3.0);
    let t = template();
    let pages_top = t
        .iter()
        .filter(|v| v.part() == part::PAGES && v.face & 7 == 4)
        .map(|v| v.position(SIZE, &s, 1.0)[1])
        .fold(f32::MIN, f32::max);
    let boards_top = t
        .iter()
        .filter(|v| v.part() == part::EDGE && v.face & 7 == 4)
        .map(|v| v.position(SIZE, &s, 1.0)[1])
        .fold(f32::MIN, f32::max);
    assert!((boards_top - SIZE[1] / 2.0).abs() < 1e-3);
    assert!((boards_top - pages_top - 3.0).abs() < 1e-3);
    assert_eq!(shape(0).overhang, 0.0);
}

#[test]
fn a_hardcover_spine_is_round_and_a_paperback_spine_flat_with_round_corners() {
    let spine_z = |style: u32, x: f32| {
        // The z of the outside of the spine at x (mm from the middle), on its outline.
        let s = shape(style);
        let points: Vec<[f32; 3]> = template()[..SPINE_VERTICES]
            .iter()
            .map(|v| v.position(SIZE, &s, 1.0))
            .filter(|p| p[1] > 0.0)
            .collect();
        points
            .iter()
            .min_by(|a, b| (a[0] - x).abs().total_cmp(&(b[0] - x).abs()))
            .unwrap()[2]
    };
    let hard = hardcover();
    let r = shape(hard).round;
    assert!(r > 3.0, "round {r}");
    assert!((spine_z(hard, 0.0) - SIZE[2] / 2.0).abs() < 1e-3);
    assert!(spine_z(hard, 0.0) - spine_z(hard, 13.0) > 1.5);
    assert!(spine_z(0, 0.0) - spine_z(0, 13.0) <= 0.6);
    assert!(spine_z(0, 0.0) - spine_z(0, 16.0) > 0.9);
}

#[test]
fn the_parts_of_a_thin_or_shallow_book_keep_their_limits() {
    let flat_back = SpineStyle {
        flat_back: true,
        ..SpineStyle::from_bits(hardcover())
    }
    .bits();
    // Thickness, height, depth in millimetres: a usual book, thin books, and shallow books.
    let sizes = [
        SIZE,
        [0.8, 240.0, 160.0],
        [2.0, 240.0, 160.0],
        [32.0, 240.0, 20.0],
        [32.0, 240.0, 6.0],
        [0.8, 240.0, 6.0],
    ];
    for style in [0, hardcover(), flat_back] {
        for size in sizes {
            let s = BookShape::of(style, size.map(|v| v / 1000.0));
            let (t, d) = (size[0], size[2]);
            let at = format!("style {style}, size {size:?}: {s:?}");
            assert!(s.boards <= t * 0.25 + 1e-6, "boards over t/4: {at}");
            assert!(s.corner <= t * 0.18 + 1e-6, "corner over 0.18 t: {at}");
            assert!(
                s.overhang <= d * 0.03 + 1e-6,
                "overhang over 3 % of d: {at}"
            );
            assert!(s.round <= d * 0.05 + 1e-6, "round over 5 % of d: {at}");
        }
    }
}
