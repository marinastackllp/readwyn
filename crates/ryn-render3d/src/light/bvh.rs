//! The bounding-volume hierarchy that the light bake traces its rays through
//! (docs/engine/render3d.md, "The ray tracer"). The CPU builds it once with the surface-area
//! heuristic over binned centroids; the bake kernels walk it on the GPU.

use crate::math::{Aabb, Vec3};

/// A node of the GPU layout (`BvhNode` in `shaders/bake.metal`). `count` 0: an inner node
/// whose children are `first` and `first + 1`; otherwise a leaf of `count` primitives from
/// `first` on.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Node {
    pub min: [f32; 3],
    pub first: u32,
    pub max: [f32; 3],
    pub count: u32,
}

const BINS: usize = 12;
const LEAF_SIZE: usize = 4;

/// Builds the hierarchy over the primitive boxes. Returns the nodes (the root first) and
/// the order of the primitives in the leaves.
pub fn build(boxes: &[Aabb]) -> (Vec<Node>, Vec<u32>) {
    let mut order: Vec<u32> = (0..boxes.len() as u32).collect();
    let centers: Vec<Vec3> = boxes.iter().map(|b| b.center()).collect();
    let mut nodes = vec![Node::default()];
    if boxes.is_empty() {
        // One empty leaf: every ray misses.
        nodes[0] = Node {
            min: [1.0; 3],
            max: [-1.0; 3],
            first: 0,
            count: 0x8000_0000,
        };
        return (nodes, order);
    }
    // (node, start, end) of the primitives in `order`.
    let mut stack = vec![(0usize, 0usize, boxes.len())];
    while let Some((node, start, end)) = stack.pop() {
        let mut bounds = Aabb::EMPTY;
        let mut cbounds = Aabb::EMPTY;
        for &p in &order[start..end] {
            bounds.union(&boxes[p as usize]);
            cbounds.add_point(centers[p as usize]);
        }
        let leaf = |nodes: &mut Vec<Node>| {
            nodes[node] = Node {
                min: bounds.min.to_array(),
                max: bounds.max.to_array(),
                first: start as u32,
                count: (end - start) as u32,
            };
        };
        let n = end - start;
        if n <= LEAF_SIZE {
            leaf(&mut nodes);
            continue;
        }
        let ext = cbounds.max - cbounds.min;
        let mut best: Option<(f32, usize, usize)> = None;
        for axis in 0..3 {
            let lo = get(cbounds.min, axis);
            let size = get(ext, axis);
            if size <= 1e-9 {
                continue;
            }
            let mut bin_bounds = [Aabb::EMPTY; BINS];
            let mut bin_count = [0usize; BINS];
            for &p in &order[start..end] {
                let b = bin(get(centers[p as usize], axis), lo, size);
                bin_bounds[b].union(&boxes[p as usize]);
                bin_count[b] += 1;
            }
            let mut right_area = [0.0f32; BINS];
            let mut right_count = [0usize; BINS];
            let mut acc = Aabb::EMPTY;
            let mut cnt = 0;
            for i in (1..BINS).rev() {
                acc.union(&bin_bounds[i]);
                cnt += bin_count[i];
                right_area[i] = area(&acc);
                right_count[i] = cnt;
            }
            let mut acc = Aabb::EMPTY;
            let mut cnt = 0;
            for i in 0..BINS - 1 {
                acc.union(&bin_bounds[i]);
                cnt += bin_count[i];
                if cnt == 0 || right_count[i + 1] == 0 {
                    continue;
                }
                let cost = area(&acc) * cnt as f32 + right_area[i + 1] * right_count[i + 1] as f32;
                if best.is_none_or(|b| cost < b.0) {
                    best = Some((cost, axis, i + 1));
                }
            }
        }
        let split = match best {
            Some((cost, axis, split)) if cost < area(&bounds) * n as f32 || n > 16 => {
                let lo = get(cbounds.min, axis);
                let size = get(ext, axis);
                let mut i = start;
                let mut j = end;
                while i < j {
                    if bin(get(centers[order[i] as usize], axis), lo, size) < split {
                        i += 1;
                    } else {
                        j -= 1;
                        order.swap(i, j);
                    }
                }
                i
            }
            // All centroids at one point, or a leaf costs less: a leaf, or a median split
            // of a large group.
            _ if n <= 16 => {
                leaf(&mut nodes);
                continue;
            }
            _ => start + n / 2,
        };
        let left = nodes.len();
        nodes.push(Node::default());
        nodes.push(Node::default());
        nodes[node] = Node {
            min: bounds.min.to_array(),
            max: bounds.max.to_array(),
            first: left as u32,
            count: 0,
        };
        stack.push((left + 1, split, end));
        stack.push((left, start, split));
    }
    (nodes, order)
}

/// A node of the stackless layout that the GPU walks (`BvhNode` in `shaders/bake.metal`):
/// the nodes in depth-first order, so that the first child of an inner node is the next
/// node, and `skip` is the node after the subtree (`u32::MAX`: the end). A leaf has
/// `LEAF` set in `leaf`, its first primitive in the low 27 bits, and its count - 1 in bits
/// 27 to 30.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct SkipNode {
    pub min: [f32; 3],
    pub leaf: u32,
    pub max: [f32; 3],
    pub skip: u32,
}

pub const LEAF: u32 = 0x8000_0000;

pub fn skip_layout(nodes: &[Node]) -> Vec<SkipNode> {
    fn emit(nodes: &[Node], n: usize, out: &mut Vec<SkipNode>) {
        let i = out.len();
        let node = nodes[n];
        out.push(SkipNode {
            min: node.min,
            max: node.max,
            leaf: if node.count > 0 {
                LEAF | (node.count.clamp(1, 16) - 1) << 27 | node.first
            } else {
                0
            },
            skip: 0,
        });
        if node.count == 0 {
            emit(nodes, node.first as usize, out);
            emit(nodes, node.first as usize + 1, out);
        }
        out[i].skip = out.len() as u32;
    }
    let mut out = Vec::with_capacity(nodes.len());
    if !nodes.is_empty() {
        emit(nodes, 0, &mut out);
    }
    let end = out.len() as u32;
    for n in &mut out {
        if n.skip == end {
            n.skip = u32::MAX;
        }
    }
    out
}

fn get(v: Vec3, axis: usize) -> f32 {
    match axis {
        0 => v.x,
        1 => v.y,
        _ => v.z,
    }
}

fn bin(c: f32, lo: f32, size: f32) -> usize {
    (((c - lo) / size * BINS as f32) as usize).min(BINS - 1)
}

fn area(b: &Aabb) -> f32 {
    if b.is_empty() {
        return 0.0;
    }
    let e = b.max - b.min;
    e.x * e.y + e.y * e.z + e.z * e.x
}

#[cfg(test)]
#[path = "bvh_tests.rs"]
mod tests;
