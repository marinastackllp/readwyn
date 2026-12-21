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
