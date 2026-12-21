use super::*;

#[test]
fn every_primitive_is_in_one_leaf_inside_the_bounds_of_its_nodes() {
    let boxes: Vec<Aabb> = (0..1000)
        .map(|i| {
            let c = Vec3::new(
                (i % 10) as f32,
                (i / 10 % 10) as f32,
                (i / 100) as f32 * 0.3,
            );
            Aabb {
                min: c,
                max: c + Vec3::new(0.2, 0.3, 0.1),
            }
        })
        .collect();
    let (nodes, order) = build(&boxes);
    let mut seen = vec![0; boxes.len()];
    let mut stack = vec![(0usize, Vec::<usize>::new())];
    while let Some((n, path)) = stack.pop() {
        let node = nodes[n];
        let mut path = path.clone();
        path.push(n);
        if node.count == 0 {
            stack.push((node.first as usize, path.clone()));
            stack.push((node.first as usize + 1, path));
            continue;
        }
        assert!(node.count as usize <= 16);
        for &p in &order[node.first as usize..(node.first + node.count) as usize] {
            seen[p as usize] += 1;
            for &a in &path {
                let b = &boxes[p as usize];
                assert!(b.min.x >= nodes[a].min[0] && b.max.x <= nodes[a].max[0]);
                assert!(b.min.y >= nodes[a].min[1] && b.max.y <= nodes[a].max[1]);
                assert!(b.min.z >= nodes[a].min[2] && b.max.z <= nodes[a].max[2]);
            }
        }
    }
    assert!(seen.iter().all(|&s| s == 1));

    let skip = skip_layout(&nodes);
    assert_eq!(skip.len(), nodes.len());
    let mut seen = vec![0; boxes.len()];
    let mut n = 0u32;
    while n != u32::MAX {
        let node = skip[n as usize];
        if node.leaf & LEAF != 0 {
            let first = node.leaf & 0x07ff_ffff;
            let count = (node.leaf >> 27 & 15) + 1;
            for &p in &order[first as usize..(first + count) as usize] {
                seen[p as usize] += 1;
            }
            n = node.skip;
        } else {
            n += 1;
        }
    }
    assert!(seen.iter().all(|&s| s == 1));
}
