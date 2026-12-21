// A bay is one bookcase unit: 0.9 m wide, 2.2 m tall, with 7 shelves.
// Bay-local coordinates: x runs to the right as seen from the front, y up, z out of the front.
// The origin is the front-left-bottom corner; the body of the bay lies at z in [-depth, 0].

import * as THREE from 'three';
import { basis } from './geometry.js';
import { BAY, shelfY, SHELF_LENGTH } from './dims.js';

export { BAY, shelfY, SHELF_LENGTH };

const smooth = (a, b, x) => {
  const t = Math.min(1, Math.max(0, (x - a) / (b - a)));
  return t * t * (3 - 2 * t);
};

// The baked ambient occlusion inside a bay, from bay-local position and normal.
function bayAO(p, n) {
  const inside = p.x > BAY.side - 1e-4 && p.x < BAY.width - BAY.side + 1e-4 && p.z < 1e-4 && p.y > BAY.plinth - BAY.board - 1e-4;
  if (!inside) return 1;
  // Faces that look out of the bay (the front edges) are open.
  if (n.z > 0.5 && p.z > -0.005) return 1;
  const w = -p.z;
  let ao = 1 - 0.4 * smooth(0.0, 0.3, w);
  // Darker close to the shelf boards above and below.
  const rel = (p.y - BAY.plinth) / BAY.pitch;
  const below = (rel - Math.floor(rel)) * BAY.pitch;
  const above = BAY.pitch - BAY.board - below;
  if (Math.abs(n.y) < 0.5) {
    ao *= 1 - 0.32 * Math.exp(-Math.max(0, below) / 0.03);
    ao *= 1 - 0.22 * Math.exp(-Math.max(0, above) / 0.03);
  }
  // Darker close to the side panels.
  if (Math.abs(n.x) < 0.5) {
    const dx = Math.min(p.x - BAY.side, BAY.width - BAY.side - p.x);
    ao *= 1 - 0.25 * Math.exp(-Math.max(0, dx) / 0.035);
  }
  return Math.max(0.35, ao);
}

export class Bay {
  // `origin` is the front-left-bottom corner in world space. `right` and `normal` are unit
  // vectors: along the shelves, and out of the front.
  constructor(origin, right, normal, info = {}) {
    this.origin = origin.clone();
    this.right = right.clone().normalize();
    this.normal = normal.clone().normalize();
    this.matrix = basis(this.origin, this.right, this.normal);
    this.inverse = this.matrix.clone().invert();
    this.info = info;
    this.shelves = [];
    for (let i = 0; i < BAY.shelves; i++) {
      this.shelves.push({ bay: this, index: i, y: shelfY(i), length: SHELF_LENGTH, clear: (i === BAY.shelves - 1 ? BAY.height - BAY.board : shelfY(i + 1) - BAY.board) - shelfY(i) });
    }
    // The world box of the whole bay.
    const box = new THREE.Box3();
    for (const c of [[0, 0, 0], [BAY.width, BAY.height, -BAY.depth]]) box.expandByPoint(new THREE.Vector3(...c).applyMatrix4(this.matrix));
    this.box = box;
    this.centre = box.getCenter(new THREE.Vector3());
  }

  // A world point from bay-local coordinates.
  point(x, y, z) {
    return new THREE.Vector3(x, y, z).applyMatrix4(this.matrix);
  }

  // Adds the boards of the bay to a BoxBuilder of pale wood. Without `detail`, the boards are not
  // subdivided for the baked occlusion: the coarse bay of a distant room (src/hall.js).
  build(builder, { sides = [true, true], top = true, tint = 1, detail = true } = {}) {
    const m = this.matrix;
    const inv = this.inverse;
    const pl = new THREE.Vector3();
    const nl = new THREE.Vector3();
    const nInv = new THREE.Matrix3().getNormalMatrix(inv);
    const ao = (p, n) => {
      pl.copy(p).applyMatrix4(inv);
      nl.copy(n).applyMatrix3(nInv);
      return bayAO(pl, nl) * tint;
    };
    const sg = (seg) => (detail ? seg : [1, 1, 1]);
    const W = BAY.width, H = BAY.height, D = BAY.depth, S = BAY.side, B = BAY.board;
    if (sides[0]) builder.addBox([0, 0, -D], [S, H, 0], { grain: 'y', ao, seg: sg([1, 11, 2]), matrix: m });
    if (sides[1]) builder.addBox([W - S, 0, -D], [W, H, 0], { grain: 'y', ao, seg: sg([1, 11, 2]), matrix: m });
    if (top) builder.addBox([S, H - B, -D], [W - S, H, 0], { grain: 'x', ao, seg: sg([2, 1, 2]), matrix: m });
    // The plinth, set back a little.
    builder.addBox([S, 0, -D + BAY.back], [W - S, BAY.plinth - B, -0.025], { grain: 'x', matrix: m, tint: 0.8 * tint });
    for (let i = 0; i < BAY.shelves; i++) {
      const y = shelfY(i);
      builder.addBox([S, y - B, -D + BAY.back], [W - S, y, 0], { grain: 'x', ao, seg: sg([3, 1, 2]), matrix: m });
    }
    // 21 rows: three for each shelf space, so that rows fall close to the shelves. The coarse back
    // has one row for each shelf space.
    builder.addBox([S, BAY.plinth - B, -D], [W - S, H - B, -D + BAY.back], { grain: 'y', ao, seg: detail ? [3, 21, 1] : [1, 7, 1], matrix: m, skip: ['-z'] });
  }
}

// The real bay of a plan bay (src/plan.js), made once. A plan bay with its own shelves (the upper
// tier of the home library) keeps them.
export function realBay(pb, origin = pb.origin, right = pb.right, normal = pb.normal) {
  if (pb.real) return pb.real;
  const bay = new Bay(new THREE.Vector3(...origin), new THREE.Vector3(...right), new THREE.Vector3(...normal), pb.info);
  if (pb.shelves.length !== BAY.shelves || pb.shelves.some((s, i) => s.y !== bay.shelves[i].y)) {
    bay.shelves = pb.shelves.map((s) => ({ ...s, bay, length: SHELF_LENGTH }));
  }
  pb.real = bay;
  return bay;
}

// Moves the placements, labels, and bookends of a plan from its plan bays to the real bays.
export function bindPlan(...lists) {
  for (const list of lists) {
    for (const item of list ?? []) {
      const bay = item.shelf.bay.real ?? item.shelf.bay;
      item.shelf = bay.shelves[item.shelf.index];
      if ('bay' in item) item.bay = bay;
    }
  }
}
