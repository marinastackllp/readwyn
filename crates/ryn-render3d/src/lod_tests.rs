use super::*;

fn sphere(
    c: [f32; 3],
    r: f32,
    rings: u32,
    segments: u32,
) -> (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<u32>) {
    let (mut p, mut n, mut ix) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..=rings {
        let theta = std::f32::consts::PI * i as f32 / rings as f32;
        for j in 0..=segments {
            let phi = std::f32::consts::TAU * j as f32 / segments as f32;
            let d = [
                theta.sin() * phi.cos(),
                theta.cos(),
                theta.sin() * phi.sin(),
            ];
            n.push(d);
            p.push([c[0] + r * d[0], c[1] + r * d[1], c[2] + r * d[2]]);
        }
    }
    for i in 0..rings {
        for j in 0..segments {
            let a = i * (segments + 1) + j;
            let b = a + segments + 1;
            ix.extend_from_slice(&[a, a + 1, b, b, a + 1, b + 1]);
        }
    }
    (p, n, ix)
}

#[test]
fn a_dense_mesh_keeps_a_part_of_its_triangles_on_its_own_vertices() {
    let (p, n, ix) = sphere([1.0, 2.0, 3.0], 0.2, 64, 128);
    let far = cluster(&p, &n, &ix, 0.04);
    assert!(far.len() * 10 < ix.len(), "{} of {}", far.len(), ix.len());
    assert!(far.len() >= 3 * 20, "{}", far.len());
    assert_eq!(far.len() % 3, 0);
    for t in far.chunks_exact(3) {
        assert!(t[0] != t[1] && t[1] != t[2] && t[0] != t[2]);
        assert!(t.iter().all(|&i| (i as usize) < p.len()));
    }
}

#[test]
fn a_mesh_coarser_than_the_cell_stays_as_it_is() {
    let (mut p, mut n, mut ix) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..11u32 {
        for j in 0..11u32 {
            p.push([0.005 + 0.1 * j as f32, 0.3, 0.005 + 0.1 * i as f32]);
            n.push([0.0, 1.0, 0.0]);
        }
    }
    for i in 0..10u32 {
        for j in 0..10u32 {
            let a = i * 11 + j;
            ix.extend_from_slice(&[a, a + 11, a + 1, a + 1, a + 11, a + 12]);
        }
    }
    assert_eq!(cluster(&p, &n, &ix, 0.01), ix);
}

#[test]
fn the_two_faces_of_a_thin_sheet_stay_apart() {
    let p = vec![
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, -0.001],
        [1.0, 0.0, -0.001],
        [1.0, 1.0, -0.001],
        [0.0, 1.0, -0.001],
    ];
    let n = [[0.0, 0.0, 1.0f32]; 4]
        .into_iter()
        .chain([[0.0, 0.0, -1.0f32]; 4])
        .collect::<Vec<_>>();
    let ix = vec![0, 1, 2, 0, 2, 3, 4, 6, 5, 4, 7, 6];
    assert_eq!(cluster(&p, &n, &ix, 0.1).len(), 12);
}
