use super::*;
use crate::Mesh;

fn unwrap_one(mesh: &Mesh, density: f32) -> Unwrapped {
    unwrap(
        &[UnwrapMesh {
            positions: &mesh.positions,
            indices: &mesh.indices,
            density,
        }],
        1 << 24,
    )
}

#[test]
fn each_face_of_a_box_is_one_chart_with_the_texels_of_its_size() {
    let mesh = Mesh::cuboid([0.0; 3], [1.0, 0.5, 0.25], 0);
    let u = unwrap_one(&mesh, 20.0);
    let charts: std::collections::BTreeSet<u32> =
        u.chart_ids.iter().copied().filter(|&c| c > 0).collect();
    assert_eq!(charts.len(), 6);
    // 1 × 0.5 m at 20 texels per metre: 21 × 11 centres; two such faces, and so on.
    let expected = 2 * (21 * 11) + 2 * (6 * 11) + 2 * (21 * 6);
    assert_eq!(u.texels.len(), expected);
    assert_eq!(u.meshes[0].remap.len(), mesh.positions.len());
    for uv in &u.meshes[0].uvs {
        assert!((0.0..=1.0).contains(&uv[0]) && (0.0..=1.0).contains(&uv[1]));
    }
    let mut seen = std::collections::HashSet::new();
    for t in &u.texels {
        assert!(seen.insert((t.x, t.y)));
    }
}

#[test]
fn the_top_of_a_box_gives_the_light_map_coordinates_of_its_points() {
    let mesh = Mesh::cuboid([0.3, 0.5, -0.2], [1.0, 0.5, 0.6], 0);
    let u = unwrap_one(&mesh, 20.0);
    assert_eq!(u.tops.len(), 1);
    let top = u.tops[0];
    assert!((top.y - 0.75).abs() < 1e-6);
    let near = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6;
    assert!(
        near(top.min, [-0.2, -0.5]) && near(top.max, [0.8, 0.1]),
        "{top:?}"
    );
    let m = &u.meshes[0];
    let mut corners = 0;
    for (k, &orig) in m.remap.iter().enumerate() {
        let p = mesh.positions[orig as usize];
        let up = mesh.normals[orig as usize][1] > 0.9;
        if !up {
            continue;
        }
        corners += 1;
        let at = |a: [f32; 3]| a[0] * p[0] + a[1] * p[2] + a[2];
        let (uu, vv) = (at(top.uv[0]), at(top.uv[1]));
        assert!((uu - m.uvs[k][0]).abs() < 1e-5 && (vv - m.uvs[k][1]).abs() < 1e-5);
    }
    assert_eq!(corners, 4);
    assert_eq!(top_under(&u.tops, [0.0, 0.78, 0.0], 0.1), Some(&top));
    assert_eq!(top_under(&u.tops, [0.0, 0.95, 0.0], 0.1), None);
    assert_eq!(top_under(&u.tops, [0.0, 0.7, 0.0], 0.1), None);
    assert_eq!(top_under(&u.tops, [1.0, 0.78, 0.0], 0.1), None);
}

#[test]
fn a_texel_point_lies_on_its_face_with_the_normal_of_the_face() {
    let mesh = Mesh::quad([0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 0.0, -1.0], 0);
    let u = unwrap_one(&mesh, 10.0);
    assert_eq!(u.texels.len(), 21 * 11);
    for t in &u.texels {
        assert_eq!(t.normal, [0.0, 1.0, 0.0]);
        assert!(t.position[1].abs() < 1e-6);
        assert!((0.0..=2.0).contains(&t.position[0]));
        assert!((-1.0..=0.0).contains(&t.position[2]));
    }
}

#[test]
fn a_shared_vertex_on_a_seam_splits() {
    // Two triangles that share an edge but face apart (90°): two charts.
    let mesh = Mesh {
        positions: vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, -1.0],
            [0.0, 1.0, 0.0],
        ],
        normals: vec![[0.0, 1.0, 0.0]; 4],
        indices: vec![0, 1, 2, 1, 0, 3],
        ..Mesh::default()
    };
    let u = unwrap_one(&mesh, 10.0);
    assert_eq!(u.meshes[0].remap.len(), 6);
    assert_eq!(u.meshes[0].indices.len(), 6);
}

#[test]
fn every_chart_gets_texels_however_small_it_is() {
    // A cube of 4 mm at 10 texels a metre: each face is far smaller than a texel.
    let mesh = Mesh::cuboid([0.0; 3], [0.004; 3], 0);
    let u = unwrap_one(&mesh, 10.0);
    let mut faces = std::collections::HashSet::new();
    for t in &u.texels {
        faces.insert(t.normal.map(|v| v.round() as i32));
    }
    assert_eq!(faces.len(), 6, "{:?}", u.texels);
}

#[test]
fn the_budget_scales_the_density_down() {
    let mesh = Mesh::quad([0.0; 3], [10.0, 0.0, 0.0], [0.0, 0.0, -10.0], 0);
    let u = unwrap(
        &[UnwrapMesh {
            positions: &mesh.positions,
            indices: &mesh.indices,
            density: 100.0,
        }],
        256 * 256,
    );
    assert!(u.scale < 0.3, "{}", u.scale);
    assert!(u.width as u64 * u.height as u64 <= 256 * 256);
}

/// The filter of the bake takes one step only in a chart that is not flat: with the wider
/// steps, a pot showed as a patchwork of flat facets.
#[test]
fn a_chart_of_a_round_side_is_marked_and_a_flat_chart_is_not() {
    let marked = |mesh: &Mesh| -> Vec<bool> {
        let u = unwrap_one(mesh, 50.0);
        let charts: std::collections::BTreeSet<u32> =
            u.chart_ids.iter().copied().filter(|&c| c > 0).collect();
        charts.iter().map(|c| c & CURVED != 0).collect()
    };
    assert_eq!(marked(&Mesh::cuboid([0.0; 3], [0.5; 3], 0)), [false; 6]);
    // The side of a pot of 24 faces, 15° apart.
    let mut pot = Mesh::default();
    let at = |k: u32, y: f32| {
        let (s, c) = (k as f32 * std::f32::consts::TAU / 24.0).sin_cos();
        [0.2 * s, y, 0.2 * c]
    };
    for k in 0..24 {
        let first = pot.positions.len() as u32;
        for p in [at(k, 0.0), at(k + 1, 0.0), at(k + 1, 0.3), at(k, 0.3)] {
            pot.positions.push(p);
            pot.normals.push([p[0] / 0.2, 0.0, p[2] / 0.2]);
        }
        pot.indices
            .extend([0, 1, 2, 0, 2, 3].map(|i: u32| first + i));
    }
    pot = weld(pot);
    let marks = marked(&pot);
    // One face can be left over: alone in its chart, it is flat.
    let flat = marks.iter().filter(|&&m| !m).count();
    assert!(marks.len() > 3 && flat <= 1, "{marks:?}");
}

/// `mesh` with one vertex for each position.
fn weld(mesh: Mesh) -> Mesh {
    let mut out = Mesh::default();
    for &i in &mesh.indices {
        let p = mesh.positions[i as usize];
        let near = |q: &[f32; 3]| (0..3).all(|k| (p[k] - q[k]).abs() < 1e-5);
        let at = out.positions.iter().position(near).unwrap_or_else(|| {
            out.positions.push(p);
            out.normals.push(mesh.normals[i as usize]);
            out.positions.len() - 1
        });
        out.indices.push(at as u32);
    }
    out
}
