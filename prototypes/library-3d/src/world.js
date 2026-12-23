export const PLAYER = { radius: 0.28, height: 1.8, step: 0.36 };

const CELL = 2;
const cellKey = (ix, iz) => (ix + 32768) * 65536 + (iz + 32768);

export class World {
  constructor() {
    this.solids = [];
    this.grid = null;
  }

  // `ray: false` keeps a box out of picking, for example a bay, whose books are picked instead.
  box(min, max, { ray = true, name = '', wall = false } = {}) {
    return this.add({ min: xyz(min), max: xyz(max), ramp: null, ray, name, wall });
  }

  ramp(min, max, axis, dir, y0, y1, { name = '' } = {}) {
    return this.add({ min: xyz(min), max: xyz(max), ramp: { axis, dir, y0, y1 }, ray: true, name, wall: false });
  }

  add(s) {
    this.solids.push(s);
    this.grid = null;
    return s;
  }

  cells() {
    if (this.grid) return this.grid;
    const grid = new Map();
    for (const s of this.solids) {
      const x0 = Math.floor(s.min.x / CELL), x1 = Math.floor(s.max.x / CELL);
      const z0 = Math.floor(s.min.z / CELL), z1 = Math.floor(s.max.z / CELL);
      for (let ix = x0; ix <= x1; ix++) {
        for (let iz = z0; iz <= z1; iz++) {
          const k = cellKey(ix, iz);
          let list = grid.get(k);
          if (!list) grid.set(k, (list = []));
          list.push(s);
        }
      }
    }
    this.grid = grid;
    return grid;
  }

  near(x, z, r) {
    const grid = this.cells();
    const x0 = Math.floor((x - r) / CELL), x1 = Math.floor((x + r) / CELL);
    const z0 = Math.floor((z - r) / CELL), z1 = Math.floor((z + r) / CELL);
    if (x0 === x1 && z0 === z1) return grid.get(cellKey(x0, z0)) ?? [];
    const out = new Set();
    for (let ix = x0; ix <= x1; ix++) for (let iz = z0; iz <= z1; iz++) for (const s of grid.get(cellKey(ix, iz)) ?? []) out.add(s);
    return out;
  }

  topAt(s, x, z) {
    if (!s.ramp) return s.max.y;
    const { axis, dir, y0, y1 } = s.ramp;
    const v = axis === 'x' ? x : z;
    const lo = axis === 'x' ? s.min.x : s.min.z;
    const hi = axis === 'x' ? s.max.x : s.max.z;
    let t = Math.min(1, Math.max(0, (v - lo) / (hi - lo)));
    if (dir < 0) t = 1 - t;
    return y0 + (y1 - y0) * t;
  }

  // The feet stand on the point under the centre: a circle finds the top of a ramp's neighbour
  // before the ramp.
  groundAt(x, z, maxY, radius = 0) {
    let g = -Infinity;
    for (const s of this.near(x, z, radius)) {
      if (s.wall) continue;
      if (x + radius < s.min.x || x - radius > s.max.x || z + radius < s.min.z || z - radius > s.max.z) continue;
      const cx = Math.min(s.max.x, Math.max(s.min.x, x));
      const cz = Math.min(s.max.z, Math.max(s.min.z, z));
      const top = this.topAt(s, cx, cz);
      if (top <= maxY + 1e-4 && top > g) g = top;
    }
    return g;
  }

  blocks(s, cx, cz, feet, height = PLAYER.height, step = PLAYER.step) {
    if (s.min.y >= feet + height - 1e-4) return false;
    if (s.wall) return s.max.y > feet + 1e-3;
    return this.topAt(s, cx, cz) > feet + step;
  }

  contacts(x, z, feet, radius = PLAYER.radius, out = []) {
    out.length = 0;
    for (const s of this.near(x, z, radius)) {
      const cx = Math.min(s.max.x, Math.max(s.min.x, x));
      const cz = Math.min(s.max.z, Math.max(s.min.z, z));
      const dx = x - cx, dz = z - cz;
      const d2 = dx * dx + dz * dz;
      if (d2 >= radius * radius) continue;
      if (!this.blocks(s, cx, cz, feet)) continue;
      if (d2 > 1e-12) {
        const d = Math.sqrt(d2);
        out.push({ s, nx: dx / d, nz: dz / d, depth: radius - d });
      } else {
        const sides = [[x - s.min.x, -1, 0], [s.max.x - x, 1, 0], [z - s.min.z, 0, -1], [s.max.z - z, 0, 1]];
        sides.sort((a, b) => a[0] - b[0]);
        out.push({ s, nx: sides[0][1], nz: sides[0][2], depth: radius + sides[0][0] });
      }
    }
    return out;
  }

  penetration(x, z, feet, radius = PLAYER.radius) {
    let worst = 0;
    for (const c of this.contacts(x, z, feet, radius)) worst = Math.max(worst, c.depth);
    return worst;
  }

  blocked(x, z, feet, { radius = PLAYER.radius } = {}) {
    return this.contacts(x, z, feet, radius)[0]?.s ?? null;
  }

  raycast(ray, maxDistance = 20) {
    let best = Infinity;
    const o = ray.origin, d = ray.direction;
    for (const s of this.solids) {
      if (!s.ray || s.ramp) continue;
      let t0 = -Infinity, t1 = Infinity;
      for (const k of ['x', 'y', 'z']) {
        if (Math.abs(d[k]) < 1e-12) {
          if (o[k] < s.min[k] || o[k] > s.max[k]) { t0 = Infinity; break; }
          continue;
        }
        let a = (s.min[k] - o[k]) / d[k], b = (s.max[k] - o[k]) / d[k];
        if (a > b) [a, b] = [b, a];
        t0 = Math.max(t0, a);
        t1 = Math.min(t1, b);
        if (t0 > t1) break;
      }
      if (t0 > t1 || t1 < 0) continue;
      const t = t0 >= 0 ? t0 : t1;
      if (t < best && t <= maxDistance) best = t;
    }
    return best;
  }
}

function xyz(a) {
  return Array.isArray(a) ? { x: a[0], y: a[1], z: a[2] } : { x: a.x, y: a.y, z: a.z };
}
