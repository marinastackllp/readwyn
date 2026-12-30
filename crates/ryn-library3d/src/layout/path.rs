use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::movement::{EYE, Vec3, World};

const CELL: f64 = 0.1;
const MARGIN: f64 = 0.1;
/// The margin and the cell of each search. The last one finds the way between the ladder and the
/// side table of a home, which is 4 cm wider than the walker.
const SEARCHES: [(f64, f64); 3] = [(MARGIN, CELL), (0.02, CELL), (0.01, 0.02)];

pub(crate) fn clear(world: &World, x: f64, z: f64, floor_y: f64, margin: f64) -> bool {
    world.is_free(x, z, floor_y) && clear_around(world, x, z, floor_y, margin)
}

fn clear_around(world: &World, x: f64, z: f64, floor_y: f64, margin: f64) -> bool {
    margin == 0.0
        || [(margin, 0.0), (-margin, 0.0), (0.0, margin), (0.0, -margin)]
            .iter()
            .all(|(dx, dz)| world.is_free(x + dx, z + dz, floor_y))
}

pub(crate) fn leg_clear(world: &World, a: Vec3, b: Vec3, floor_y: f64, margin: f64) -> bool {
    let n = ((b - a).flat_length() / 0.05).ceil().max(1.0) as usize;
    (0..=n).all(|k| {
        let p = a.lerp(b, k as f64 / n as f64);
        clear(world, p.x, p.z, floor_y, margin)
    })
}

pub(crate) fn walk(
    world: &World,
    from: Vec3,
    to: Vec3,
    floor_y: f64,
    lo: Vec3,
    hi: Vec3,
) -> Vec<Vec3> {
    let at_eye = |p: Vec3| Vec3::new(p.x, floor_y + EYE, p.z);
    let (a, b) = (at_eye(from), at_eye(to));
    for (margin, cell) in SEARCHES {
        if leg_clear(world, a, b, floor_y, margin) {
            return vec![b];
        }
        if let Some(way) = search(world, (a, b), floor_y, (lo, hi), margin, cell) {
            return way;
        }
    }
    vec![b]
}

fn search(
    world: &World,
    (a, b): (Vec3, Vec3),
    floor_y: f64,
    (lo, hi): (Vec3, Vec3),
    margin: f64,
    cell: f64,
) -> Option<Vec<Vec3>> {
    let nx = ((hi.x - lo.x) / cell).ceil() as usize + 1;
    let nz = ((hi.z - lo.z) / cell).ceil() as usize + 1;
    let centre = |i: usize, k: usize| {
        Vec3::new(
            lo.x + i as f64 * cell,
            floor_y + EYE,
            lo.z + k as f64 * cell,
        )
    };
    let mut known: Vec<Option<bool>> = vec![None; nx * nz];
    let mut free = |c: usize| {
        *known[c].get_or_insert_with(|| {
            let p = centre(c % nx, c / nx);
            clear(world, p.x, p.z, floor_y, margin)
        })
    };
    let cell_of = |p: Vec3| {
        let i = ((p.x - lo.x) / cell).round().clamp(0.0, (nx - 1) as f64) as usize;
        let k = ((p.z - lo.z) / cell).round().clamp(0.0, (nz - 1) as f64) as usize;
        (i, k)
    };
    let mut nearest_free = |p: Vec3| -> Option<usize> {
        let (i0, k0) = cell_of(p);
        for r in 0..30i64 {
            let mut best: Option<(f64, usize)> = None;
            for di in -r..=r {
                for dk in -r..=r {
                    if di.abs() != r && dk.abs() != r {
                        continue;
                    }
                    let (i, k) = (i0 as i64 + di, k0 as i64 + dk);
                    if i < 0 || k < 0 || i >= nx as i64 || k >= nz as i64 {
                        continue;
                    }
                    let c = k as usize * nx + i as usize;
                    if free(c) {
                        let d = (centre(i as usize, k as usize) - p).flat_length();
                        if best.is_none_or(|(bd, _)| d < bd) {
                            best = Some((d, c));
                        }
                    }
                }
            }
            if let Some((_, c)) = best {
                return Some(c);
            }
        }
        None
    };
    let (start, goal) = (nearest_free(a)?, nearest_free(b)?);
    let h = |c: usize| {
        let (dx, dz) = (
            (c % nx) as f64 - (goal % nx) as f64,
            (c / nx) as f64 - (goal / nx) as f64,
        );
        (dx.hypot(dz) * 1000.0) as u64
    };
    let mut cost = vec![u64::MAX; nx * nz];
    let mut came = vec![usize::MAX; nx * nz];
    let mut open = BinaryHeap::new();
    cost[start] = 0;
    open.push(Reverse((h(start), start)));
    while let Some(Reverse((_, c))) = open.pop() {
        if c == goal {
            break;
        }
        let (i, k) = ((c % nx) as i64, (c / nx) as i64);
        for (di, dk, step) in [
            (1, 0, 1000),
            (-1, 0, 1000),
            (0, 1, 1000),
            (0, -1, 1000),
            (1, 1, 1414),
            (1, -1, 1414),
            (-1, 1, 1414),
            (-1, -1, 1414),
        ] {
            let (ni, nk) = (i + di, k + dk);
            if ni < 0 || nk < 0 || ni >= nx as i64 || nk >= nz as i64 {
                continue;
            }
            let n = nk as usize * nx + ni as usize;
            let c2 = cost[c] + step;
            if c2 < cost[n] && free(n) {
                cost[n] = c2;
                came[n] = c;
                open.push(Reverse((c2 + h(n), n)));
            }
        }
    }
    if came[goal] == usize::MAX && goal != start {
        return None;
    }
    let mut cells = vec![goal];
    let mut at = goal;
    while at != start {
        at = came[at];
        cells.push(at);
    }
    cells.reverse();
    let points: Vec<Vec3> = cells.iter().map(|&c| centre(c % nx, c / nx)).collect();
    let mut out = Vec::new();
    let mut here = a;
    let mut k = 0;
    while k < points.len() - 1 {
        let mut far = k + 1;
        for j in (k + 1..points.len()).rev() {
            if leg_clear(world, here, points[j], floor_y, margin) {
                far = j;
                break;
            }
        }
        if leg_clear(world, points[far], b, floor_y, margin) {
            out.push(points[far]);
            break;
        }
        out.push(points[far]);
        here = points[far];
        k = far;
    }
    out.push(b);
    // So that the curve of the glide keeps to the legs at the corners: nearer in a narrow way.
    let spacing = 5.0 * cell;
    let mut dense = Vec::new();
    let mut prev = a;
    for p in out {
        let n = ((p - prev).flat_length() / spacing).ceil().max(1.0) as usize;
        for k in 1..n {
            dense.push(prev.lerp(p, k as f64 / n as f64));
        }
        dense.push(p);
        prev = p;
    }
    Some(dense)
}

/// `levels`: 0 out of reach, 1 reached with little room, 2 reached with the room of the glides.
#[derive(Debug, Clone)]
pub(crate) struct Reach {
    lo: Vec3,
    nx: usize,
    nz: usize,
    levels: Vec<u8>,
}

impl Reach {
    pub fn new(world: &World, start: Vec3, floor_y: f64, lo: Vec3, hi: Vec3) -> Reach {
        let nx = ((hi.x - lo.x) / CELL).ceil() as usize + 1;
        let nz = ((hi.z - lo.z) / CELL).ceil() as usize + 1;
        let mut levels = vec![0u8; nx * nz];
        let mut free = vec![true; nx * nz];
        for (level, margin) in [(1u8, 0.0), (2u8, MARGIN)] {
            for (c, free) in free.iter_mut().enumerate() {
                let (x, z) = (lo.x + (c % nx) as f64 * CELL, lo.z + (c / nx) as f64 * CELL);
                *free = match level {
                    1 => world.is_free(x, z, floor_y),
                    _ => *free && clear_around(world, x, z, floor_y, margin),
                };
            }
            let i = ((start.x - lo.x) / CELL)
                .round()
                .clamp(0.0, (nx - 1) as f64) as usize;
            let k = ((start.z - lo.z) / CELL)
                .round()
                .clamp(0.0, (nz - 1) as f64) as usize;
            let mut stack = vec![k * nx + i];
            let mut seen = vec![false; nx * nz];
            while let Some(c) = stack.pop() {
                if seen[c] || !free[c] {
                    continue;
                }
                seen[c] = true;
                levels[c] = level;
                let (i, k) = (c % nx, c / nx);
                if i > 0 {
                    stack.push(c - 1);
                }
                if i + 1 < nx {
                    stack.push(c + 1);
                }
                if k > 0 {
                    stack.push(c - nx);
                }
                if k + 1 < nz {
                    stack.push(c + nx);
                }
            }
        }
        Reach { lo, nx, nz, levels }
    }

    pub fn level(&self, p: Vec3) -> u8 {
        let i = ((p.x - self.lo.x) / CELL).round();
        let k = ((p.z - self.lo.z) / CELL).round();
        if i < 0.0 || k < 0.0 || i >= self.nx as f64 || k >= self.nz as f64 {
            return 0;
        }
        self.levels[k as usize * self.nx + i as usize]
    }
}
