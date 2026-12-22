use super::*;

fn plain() -> Mesh {
    Mesh {
        tints: Some(Vec::new()),
        edges: Some(Vec::new()),
        ..Mesh::default()
    }
}

#[test]
fn a_box_has_six_outward_faces_with_their_edges() {
    let mut m = plain();
    aabb(
        &mut m,
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(2.0, 1.0, 0.5),
        Uv::Metres {
            size: 1.0,
            offset: [0.0; 2],
        },
        [1.0; 3],
        true,
    );
    assert_eq!(m.positions.len(), 24);
    assert_eq!(m.indices.len(), 36);
    let centre = Vec3::new(1.0, 0.5, 0.25);
    for t in m.indices.chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(m.positions[i as usize]));
        let n = (b - a).cross(c - a);
        let mid = (a + b + c) * (1.0 / 3.0);
        assert!(n.dot(mid - centre) > 0.0, "a face turns inward");
        assert!(n.normalize().dot(Vec3::from(m.normals[t[0] as usize])) > 0.99);
    }
    for e in m.edges.as_ref().unwrap() {
        assert!(e[2] > 0.0 && e[3] > 0.0);
        assert!(e[0] <= e[2] + 1e-6 && e[1] <= e[3] + 1e-6);
    }
}

#[test]
fn the_grain_of_a_board_runs_along_its_length() {
    let mut m = plain();
    aabb(
        &mut m,
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.86, 0.02, 0.3),
        Uv::Wood {
            size: 1.0,
            grain: 0,
            offset: [0.0; 2],
        },
        [1.0; 3],
        false,
    );
    // On the top face (+y, the 5th face), v spans the length 0.86.
    let top: Vec<[f32; 2]> = (16..20).map(|i| m.uvs[i]).collect();
    let span_v = top.iter().map(|t| t[1]).fold(f32::MIN, f32::max)
        - top.iter().map(|t| t[1]).fold(f32::MAX, f32::min);
    assert!((span_v - 0.86).abs() < 1e-4, "{top:?}");
}

#[test]
fn a_lathe_turns_its_triangles_outward() {
    let mut m = plain();
    lathe(
        &mut m,
        &Frame::yaw(Vec3::new(0.0, 0.0, 0.0), 0.0, 1.0),
        &[(0.1, 0.0), (0.1, 0.5)],
        12,
        1.0,
        [1.0; 3],
    );
    for t in m.indices.chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(m.positions[i as usize]));
        let n = (b - a).cross(c - a);
        let mid = (a + b + c) * (1.0 / 3.0);
        let out = Vec3::new(mid.x, 0.0, mid.z);
        assert!(n.dot(out) > 0.0);
    }
}

#[test]
fn hashes_spread_over_zero_to_one() {
    let v: Vec<f32> = (0..1000).map(|i| hash(i, 7)).collect();
    assert!(v.iter().all(|x| (0.0..1.0).contains(x)));
    let mean = v.iter().sum::<f32>() / 1000.0;
    assert!((mean - 0.5).abs() < 0.05);
}

/// A box in front of a face cuts it, and the piece behind the box is left out: the edge of
/// a hidden piece drew a bright line in the plane of the wall. A box that meets the wall from
/// behind cuts only the back: its cut showed as a strip on the front.
#[test]
fn a_box_before_a_face_hides_a_piece_and_does_not_cut_the_other_side() {
    let uv = Uv::Metres {
        size: 1.0,
        offset: [0.0; 2],
    };
    // A wall of 4 × 3 m along x; a partition meets it on the side +z.
    let mut m = plain();
    aabb_cut(
        &mut m,
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(4.0, 3.0, 0.2),
        uv,
        [1.0; 3],
        true,
        Some(1),
        &[(Vec3::new(1.0, 0.0, 0.2), Vec3::new(1.2, 3.0, 5.0))],
    );
    let faces = |z: f32| -> Vec<(f32, f32)> {
        (m.positions.chunks_exact(4).zip(m.normals.chunks_exact(4)))
            .filter(|(p, n)| n[0][2].abs() > 0.9 && p[0][2] == z)
            .map(|(p, _)| {
                let x = |f: fn(f32, f32) -> f32, s: f32| p.iter().map(|p| p[0]).fold(s, f);
                (x(f32::min, f32::MAX), x(f32::max, f32::MIN))
            })
            .collect()
    };
    assert_eq!(faces(0.2), [(0.0, 1.0), (1.2, 4.0)]);
    assert_eq!(faces(0.0), [(0.0, 4.0)]);
}

/// The end of a shelf against the side of its bay is left out: nobody sees it, and it took a
/// chart of the light map. The front of the shelf and an end in the open stay.
#[test]
fn a_face_against_a_solid_box_is_left_out() {
    let shelf = (Vec3::new(0.02, 1.0, 0.0), Vec3::new(0.9, 1.02, 0.3));
    let side = (Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.02, 2.0, 0.3));
    let mut solids = Solids::default();
    solids.add(shelf.0, shelf.1);
    solids.add(side.0, side.1);
    let mut meshes = Meshes::default();
    let mesh = meshes.get(0, MeshLighting::LightMap, 24.0, false, shelf.0);
    aabb(mesh, shelf.0, shelf.1, Uv::Unit, [1.0; 3], true);
    meshes.drop_covered(&solids);
    let list = meshes.finish();
    let m = &list[0];
    assert_eq!(m.indices.len(), 5 * 6);
    assert_eq!(m.positions.len(), 5 * 4);
    assert_eq!(m.edges.as_ref().map(Vec::len), Some(5 * 4));
    assert!(m.normals.iter().all(|n| n[0] > -0.5), "{:?}", m.normals);
    assert!(m.indices.iter().all(|i| (*i as usize) < m.positions.len()));
}

/// The bands of a face share its corners with it: the face is one chart of the light map.
#[test]
fn a_banded_face_is_one_piece() {
    let mut m = plain();
    let (u, v) = (Vec3::new(0.03, 0.0, 0.0), Vec3::new(0.0, 0.2, 0.0));
    let gold = [2.0, 1.0, 0.5];
    banded(
        &mut m,
        Vec3::ZERO,
        u,
        v,
        [1.0; 3],
        &[(0.2, 0.21, gold), (0.8, 0.81, gold)],
    );
    let mesh = ryn_render3d::light::unwrap::UnwrapMesh {
        positions: &m.positions,
        indices: &m.indices,
        density: 48.0,
    };
    let charts = ryn_render3d::light::unwrap::unwrap(&[mesh], u64::MAX).chart_ids;
    assert!(charts.iter().all(|c| *c <= 1), "{charts:?}");
    let tints = m.tints.expect("tints");
    assert_eq!(tints.iter().filter(|t| **t == gold).count(), 8);
}

/// Each triangle of a bent board faces the way of its normals, outward, and the curve of its
/// long faces has no step of the normal: no flat pieces show in the back of a chair.
#[test]
fn a_bent_board_is_smooth_and_faces_outward() {
    let path: Vec<Vec3> = (0..=16)
        .map(|i| {
            let a = (i as f32 / 16.0 - 0.5) * 1.6;
            Vec3::new(a.sin() * 0.24, 0.86, -a.cos() * 0.16)
        })
        .collect();
    let mut m = plain();
    let up = Vec3::new(0.0, 1.0, 0.0);
    bent_board(&mut m, &path, up, [0.022, 0.014], 1.2, [0.0; 2], [1.0; 3]);
    assert_eq!(m.positions.len(), (4 * 17 + 4) * 2);
    let at = |list: &Vec<[f32; 3]>, i: u32| Vec3::from(list[i as usize]);
    for t in m.indices.chunks(3) {
        let [a, b, c] = [0, 1, 2].map(|k| at(&m.positions, t[k]));
        let face = (b - a).cross(c - a).normalize();
        let normals = [0, 1, 2].map(|k| at(&m.normals, t[k]));
        assert!(normals.iter().all(|n| n.dot(face) > 0.95), "{t:?}");
        assert!(normals[0].dot(normals[1]) > 0.98 && normals[0].dot(normals[2]) > 0.98);
        let nearest = (path.iter())
            .map(|p| (a - *p).length())
            .fold(f32::MAX, f32::min);
        assert!(nearest < 0.03, "{nearest}");
    }
}
