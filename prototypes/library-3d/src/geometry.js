// Builds merged geometry from boxes. Each box gets texture coordinates in metres, so that one
// texture keeps its scale on every board, and vertex colours that hold the baked ambient occlusion.

import * as THREE from 'three';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';

const AXES = ['x', 'y', 'z'];

// The faces of the baked light map (src/gi.js). While a scene is built with the bake on, `LM.faces`
// is a FaceRegistry: each face of each box gets a rectangle of the light map. A box that two
// builders add (the fine and the coarse level of detail of a room) shares its rectangles.
export const LM = { faces: null, lamps: null, glows: null, portals: null, boxes: null };
let builderIds = 0;

// Registers a window opening for the bake: the corner `p`, and the edges `u` and `v` (world space).
// The light of the sky comes in through these openings.
// The portal moves 1 cm outward along its normal (`out`, a unit vector), so that it never lies in
// the plane of a wall face: a sample inside a wall would otherwise see the sky.
export function addPortal(p, u, v, out = null) {
  if (out) p = p.map((c, i) => c + out[i] * 0.01);
  LM.portals?.push({ p, u, v });
}

export class FaceRegistry {
  constructor() {
    this.list = [];
    this.byKey = new Map();
  }

  // A planar face with the corners p00, p10, p01, p11 (world space, arrays of 3) and its normal.
  add(p00, p10, p01, p11, n) {
    const k = (p) => p.map((v) => Math.round(v * 2000)).join(',');
    const key = k(p00) + '|' + k(p10) + '|' + k(p01);
    let id = this.byKey.get(key);
    if (id === undefined) {
      id = this.list.length;
      this.list.push({ p00, p10, p01, p11, n });
      this.byKey.set(key, id);
    }
    return id;
  }
}

// A small hash of a box, for the placement of its texture and its tone: neighbouring boards get
// different values.
function boxHash(min, max, matrix) {
  let h = 2166136261;
  const e = matrix ? matrix.elements : null;
  for (const v of [...min, ...max, ...(e ? [e[12], e[13], e[14], e[0], e[2]] : [])]) {
    h ^= Math.round(v * 1000) & 0xffffffff;
    h = Math.imul(h, 16777619) >>> 0;
  }
  h ^= h >>> 13;
  h = Math.imul(h, 0x5bd1e995) >>> 0;
  return (h ^ (h >>> 15)) >>> 0;
}

export class BoxBuilder {
  constructor({ texMetres = 1 } = {}) {
    this.pos = [];
    this.nor = [];
    this.uv = [];
    this.col = [];
    this.idx = [];
    this.lmFace = [];
    this.lmST = [];
    this.edge = [];
    this.tanA = [];
    this.texMetres = texMetres;
    this.count = 0;
    this.id = ++builderIds;
    // The texture placement of each box: [u offset, v offset, tone, hash].
    this.placements = [];
  }

  // Adds an axis-aligned box from `min` to `max` (arrays of 3), then transforms it by `matrix`.
  // `grain` is the axis that the texture's u follows. `ao(worldPoint, worldNormal)` returns the
  // occlusion factor of a vertex. `seg` subdivides the faces so that the occlusion can vary.
  // `skip` lists faces to leave out, for example ['-y'].
  addBox(min, max, { grain = 'x', ao = null, seg = [1, 1, 1], matrix = null, uvOffset = null, skip = [], tint = 1 } = {}) {
    // Each box gets its own placement of the texture and a small change of tone, from a hash of its
    // corners, so that no two neighbouring boards look the same.
    const hash = boxHash(min, max, matrix);
    if (!uvOffset) uvOffset = [(hash & 1023) / 1023 * 7.31, ((hash >>> 10) & 1023) / 1023 * 5.17];
    const tone = LM.faces && this.texMetres === 1 ? 0.93 + ((hash >>> 20) & 255) / 255 * 0.12 : 1;
    this.placements.push([uvOffset[0], uvOffset[1], tone, hash]);
    // The world box and the texture placement of each box, for the realism checks (src/realism.js).
    if (LM.boxes) {
      let wmin = min, wmax = max;
      if (matrix) {
        const bb = new THREE.Box3(new THREE.Vector3(...min), new THREE.Vector3(...max)).applyMatrix4(matrix);
        wmin = bb.min.toArray();
        wmax = bb.max.toArray();
      }
      LM.boxes.push({ builder: this.id, min: wmin, max: wmax, uv: uvOffset });
    }
    const size = [max[0] - min[0], max[1] - min[1], max[2] - min[2]];
    const p = new THREE.Vector3();
    const n = new THREE.Vector3();
    const nm = matrix ? new THREE.Matrix3().getNormalMatrix(matrix) : null;
    for (let axis = 0; axis < 3; axis++) {
      for (const sign of [1, -1]) {
        if (skip.includes((sign > 0 ? '+' : '-') + AXES[axis])) continue;
        // The two tangent axes of this face.
        const a = (axis + 1) % 3, b = (axis + 2) % 3;
        const sa = seg[a], sb = seg[b];
        // The texture u follows the grain if the grain lies in this face.
        const uAxis = AXES[a] === grain ? a : AXES[b] === grain ? b : a;
        const vAxis = uAxis === a ? b : a;
        const base = this.count;
        // The light-map face: its three corners in world space.
        let faceId = -1;
        // The direction of axis a in world space, and the handedness of the face (src/look.js).
        const ta = new THREE.Vector3().setComponent(a, 1);
        if (matrix) ta.applyMatrix3(nm).normalize();
        if (LM.faces) {
          const corner = (ia, ib) => {
            const c = [0, 0, 0];
            c[axis] = sign > 0 ? max[axis] : min[axis];
            c[a] = ia ? max[a] : min[a];
            c[b] = ib ? max[b] : min[b];
            p.set(c[0], c[1], c[2]);
            if (matrix) p.applyMatrix4(matrix);
            return [p.x, p.y, p.z];
          };
          n.set(0, 0, 0);
          n.setComponent(axis, sign);
          if (matrix) n.applyMatrix3(nm).normalize();
          faceId = LM.faces.add(corner(0, 0), corner(1, 0), corner(0, 1), corner(1, 1), [n.x, n.y, n.z]);
        }
        for (let j = 0; j <= sb; j++) {
          for (let i = 0; i <= sa; i++) {
            const c = [0, 0, 0];
            c[axis] = sign > 0 ? max[axis] : min[axis];
            c[a] = min[a] + (size[a] * i) / sa;
            c[b] = min[b] + (size[b] * j) / sb;
            p.set(c[0], c[1], c[2]);
            n.set(0, 0, 0);
            n.setComponent(axis, sign);
            if (matrix) {
              p.applyMatrix4(matrix);
              n.applyMatrix3(nm).normalize();
            }
            this.pos.push(p.x, p.y, p.z);
            this.nor.push(n.x, n.y, n.z);
            this.uv.push(c[uAxis] / this.texMetres + uvOffset[0], c[vAxis] / this.texMetres + uvOffset[1]);
            // With the bake on, the light map holds the occlusion; the colour holds only the tone.
            const o = LM.faces ? tint * tone : (ao ? ao(p, n) : 1) * tint;
            this.col.push(o, o, o);
            this.lmFace.push(faceId);
            this.lmST.push(i / sa, j / sb);
            // Metres to the edges of the face along a and b, and the size of the face: the shader
            // rounds the edges with them.
            this.edge.push((size[a] * i) / sa, (size[b] * j) / sb, size[a], size[b]);
            this.tanA.push(ta.x, ta.y, ta.z, sign);
            this.count++;
          }
        }
        // Winding: counter-clockwise when seen from outside the face.
        const flip = sign < 0;
        for (let j = 0; j < sb; j++) {
          for (let i = 0; i < sa; i++) {
            const v00 = base + j * (sa + 1) + i;
            const v10 = v00 + 1;
            const v01 = v00 + sa + 1;
            const v11 = v01 + 1;
            if (!flip) this.idx.push(v00, v10, v11, v00, v11, v01);
            else this.idx.push(v00, v11, v10, v00, v01, v11);
          }
        }
      }
    }
  }

  build() {
    const g = new THREE.BufferGeometry();
    g.setAttribute('position', new THREE.Float32BufferAttribute(this.pos, 3));
    g.setAttribute('normal', new THREE.Float32BufferAttribute(this.nor, 3));
    g.setAttribute('uv', new THREE.Float32BufferAttribute(this.uv, 2));
    g.setAttribute('color', new THREE.Float32BufferAttribute(this.col, 3));
    if (LM.faces) {
      g.setAttribute('lmFace', new THREE.Float32BufferAttribute(this.lmFace, 1));
      g.setAttribute('lmST', new THREE.Float32BufferAttribute(this.lmST, 2));
      g.setAttribute('edge', new THREE.Float32BufferAttribute(this.edge, 4));
      g.setAttribute('tanA', new THREE.Float32BufferAttribute(this.tanA, 4));
    }
    g.setIndex(this.count > 65535 ? new THREE.Uint32BufferAttribute(this.idx, 1) : new THREE.Uint16BufferAttribute(this.idx, 1));
    g.computeBoundingSphere();
    g.computeBoundingBox();
    return g;
  }
}

// A basis matrix: local x along `right`, local y up, local z along `normal`, origin at `origin`.
export function basis(origin, right, normal) {
  const m = new THREE.Matrix4();
  const up = new THREE.Vector3().crossVectors(normal, right);
  m.makeBasis(right, up, normal);
  m.setPosition(origin);
  return m;
}

// Merges the meshes of a static group into one mesh for each material, in world space.
export function mergeByMaterial(root) {
  root.updateMatrixWorld(true);
  const byMat = new Map();
  root.traverse((o) => {
    if (!o.isMesh) return;
    const full = o.geometry.index ? o.geometry.toNonIndexed() : o.geometry.clone();
    for (const name of Object.keys(full.attributes)) if (!['position', 'normal', 'uv'].includes(name)) full.deleteAttribute(name);
    if (!full.attributes.uv) full.setAttribute('uv', new THREE.Float32BufferAttribute(new Float32Array(full.attributes.position.count * 2), 2));
    full.applyMatrix4(o.matrixWorld);
    // A mesh with several materials splits along its groups.
    const pieces = Array.isArray(o.material)
      ? (full.groups.length ? full.groups : [{ start: 0, count: full.attributes.position.count, materialIndex: 0 }]).map((gr) => {
        const sub = new THREE.BufferGeometry();
        for (const name of Object.keys(full.attributes)) {
          const a = full.attributes[name];
          sub.setAttribute(name, new THREE.BufferAttribute(a.array.slice(gr.start * a.itemSize, (gr.start + gr.count) * a.itemSize), a.itemSize));
        }
        return [o.material[gr.materialIndex], sub];
      })
      : [[o.material, full]];
    for (const [material, g] of pieces) {
      if (!material) continue;
      g.clearGroups();
      const key = material.uuid + (o.castShadow ? 'c' : '');
      if (!byMat.has(key)) byMat.set(key, { material, cast: o.castShadow, geos: [] });
      byMat.get(key).geos.push(g);
    }
  });
  const out = new THREE.Group();
  for (const { material, cast, geos } of byMat.values()) {
    const m = new THREE.Mesh(mergeGeometries(geos), material);
    m.castShadow = cast;
    m.receiveShadow = true;
    out.add(m);
  }
  return out;
}

// Adds a solid with eight corners to a BoxBuilder: a prism whose top or bottom can slope, for
// example the parapet of a stair. `c` lists the corners: the bottom face (y low) as
// [x0z0, x1z0, x1z1, x0z1], then the top face in the same order. The faces must be planar.
BoxBuilder.prototype.addHexa = function (c, { ao = null, texMetres = this.texMetres } = {}) {
  // Each face in counter-clockwise order seen from outside.
  const faces = [[0, 1, 2, 3], [4, 7, 6, 5], [0, 4, 5, 1], [1, 5, 6, 2], [2, 6, 7, 3], [3, 7, 4, 0]];
  const a = new THREE.Vector3(), b = new THREE.Vector3(), n = new THREE.Vector3(), p = new THREE.Vector3();
  for (const f of faces) {
    const q = f.map((i) => c[i]);
    a.set(q[1][0] - q[0][0], q[1][1] - q[0][1], q[1][2] - q[0][2]);
    b.set(q[2][0] - q[0][0], q[2][1] - q[0][1], q[2][2] - q[0][2]);
    n.crossVectors(a, b);
    if (n.lengthSq() < 1e-10) {
      a.set(q[2][0] - q[0][0], q[2][1] - q[0][1], q[2][2] - q[0][2]);
      b.set(q[3][0] - q[0][0], q[3][1] - q[0][1], q[3][2] - q[0][2]);
      n.crossVectors(a, b);
    }
    n.normalize();
    // The texture axes: the two world axes that lie most in the face.
    const ax = Math.abs(n.x), ay = Math.abs(n.y), az = Math.abs(n.z);
    const [ua, va] = ax >= ay && ax >= az ? [2, 1] : ay >= az ? [0, 2] : [0, 1];
    const base = this.count;
    // Corners 0, 1, 2, 3 run around the face: 0 is p00, 1 is p10, 3 is p01, 2 is p11.
    const faceId = LM.faces ? LM.faces.add(q[0], q[1], q[3], q[2], [n.x, n.y, n.z]) : -1;
    const st = [[0, 0], [1, 0], [1, 1], [0, 1]];
    const ea = new THREE.Vector3(q[1][0] - q[0][0], q[1][1] - q[0][1], q[1][2] - q[0][2]).normalize();
    const eb = new THREE.Vector3(q[3][0] - q[0][0], q[3][1] - q[0][1], q[3][2] - q[0][2]);
    const hand = Math.sign(new THREE.Vector3().crossVectors(n, ea).dot(eb)) || 1;
    const la = Math.hypot(q[1][0] - q[0][0], q[1][1] - q[0][1], q[1][2] - q[0][2]);
    const lb = Math.hypot(q[3][0] - q[0][0], q[3][1] - q[0][1], q[3][2] - q[0][2]);
    q.forEach((v, k) => {
      p.set(v[0], v[1], v[2]);
      this.pos.push(v[0], v[1], v[2]);
      this.nor.push(n.x, n.y, n.z);
      this.uv.push(v[ua] / texMetres, v[va] / texMetres);
      const o = LM.faces ? 1 : ao ? ao(p, n) : 1;
      this.col.push(o, o, o);
      this.lmFace.push(faceId);
      this.lmST.push(st[k][0], st[k][1]);
      this.edge.push(st[k][0] * la, st[k][1] * lb, la, lb);
      this.tanA.push(ea.x, ea.y, ea.z, hand);
      this.count++;
    });
    this.idx.push(base, base + 1, base + 2, base, base + 2, base + 3);
  }
};
