// The small things that make a room look built and used: painted skirting boards, panel
// radiators under the windows, sockets and switches, recessed ceiling lights, and a smoke
// detector. All original, simple shapes.

import * as THREE from 'three';
import { RoundedBoxGeometry } from 'three/addons/geometries/RoundedBoxGeometry.js';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';

const clean = (g) => {
  const n = g.index ? g.toNonIndexed() : g;
  for (const k of Object.keys(n.attributes)) if (!['position', 'normal', 'uv'].includes(k)) n.deleteAttribute(k);
  return n;
};

// A painted skirting board, 11 cm high and 1.6 cm deep, along a wall from (x0, z0) to (x1, z1).
// `inward` is the direction into the room: [1, 0], [-1, 0], [0, 1], or [0, -1]. Built into a
// BoxBuilder of painted wood, so that it gets a light map and rounded edges.
export function skirting(builder, x0, z0, x1, z1, inward, y = 0) {
  const h = 0.11, d = 0.016;
  const [ix, iz] = inward;
  const a = [Math.min(x0, x1), y, Math.min(z0, z1)];
  const b = [Math.max(x0, x1), y + h, Math.max(z0, z1)];
  if (ix) { if (ix > 0) b[0] = a[0] + d; else a[0] = b[0] - d; }
  if (iz) { if (iz > 0) b[2] = a[2] + d; else a[2] = b[2] - d; }
  builder.addBox(a, b, { grain: ix ? 'z' : 'x' });
  // A small rounded top edge: a second, thinner step.
  const a2 = [...a], b2 = [...b];
  a2[1] = y + h; b2[1] = y + h + 0.012;
  if (ix) { if (ix > 0) b2[0] = a2[0] + d * 0.55; else a2[0] = b2[0] - d * 0.55; }
  if (iz) { if (iz > 0) b2[2] = a2[2] + d * 0.55; else a2[2] = b2[2] - d * 0.55; }
  builder.addBox(a2, b2, { grain: ix ? 'z' : 'x' });
}

// A white panel radiator of width w: vertical columns over a back panel, on two brackets, with a
// valve at one end. Faces +z at the origin, standing 12 cm above the floor; turn it with `rotY`.
export function radiator(mat, brass, w, { x, z, rotY = 0, y = 0.12, h = 0.5 }) {
  const parts = [];
  const back = new THREE.BoxGeometry(w, h, 0.02);
  back.translate(0, y + h / 2, 0.03);
  parts.push(clean(back));
  const n = Math.round(w / 0.05);
  for (let i = 0; i < n; i++) {
    const c = new RoundedBoxGeometry(0.036, h - 0.02, 0.05, 2, 0.012);
    c.translate(-w / 2 + (i + 0.5) * (w / n), y + h / 2, 0.065);
    parts.push(clean(c));
  }
  for (const s of [-1, 1]) {
    const pipe = new THREE.CylinderGeometry(0.009, 0.009, y + 0.02, 10);
    pipe.translate(s * (w / 2 - 0.05), (y + 0.02) / 2 - 0.01, 0.045);
    parts.push(clean(pipe));
  }
  const g = mergeGeometries(parts);
  const m = new THREE.Mesh(g, mat);
  const valve = new THREE.Mesh(new THREE.CylinderGeometry(0.018, 0.018, 0.05, 16), brass);
  valve.position.set(w / 2 + 0.03, y + 0.03, 0.05);
  const holder = new THREE.Group();
  holder.add(m, valve);
  holder.position.set(x, 0, z);
  holder.rotation.y = rotY;
  holder.traverse((o) => { if (o.isMesh) o.castShadow = o.receiveShadow = true; });
  return holder;
}

// A wall socket or a light switch: a white plate with a small rounded edge, on a wall that faces
// `rotY` (a plate faces +z at rotY = 0).
export function wallPlate(mat, dark, { x, y, z, rotY = 0, kind = 'socket' }) {
  const g = new THREE.Group();
  const plate = new THREE.Mesh(new RoundedBoxGeometry(0.08, 0.08, 0.012, 2, 0.004), mat);
  g.add(plate);
  if (kind === 'socket') {
    const hole = new THREE.Mesh(new THREE.CylinderGeometry(0.022, 0.022, 0.004, 24).rotateX(Math.PI / 2), dark);
    hole.position.z = 0.006;
    g.add(hole);
  } else {
    const rocker = new THREE.Mesh(new RoundedBoxGeometry(0.05, 0.05, 0.01, 2, 0.003), mat);
    rocker.position.z = 0.008;
    rocker.rotation.x = 0.06;
    g.add(rocker);
  }
  g.position.set(x, y, z);
  g.rotation.y = rotY;
  g.traverse((o) => { if (o.isMesh) o.castShadow = o.receiveShadow = true; });
  return g;
}

// A recessed ceiling light: a white ring and a lens, flush with a ceiling at height `y`. The lens
// glows at dusk (`glow`, a material that src/look.js lights).
export function downlight(mat, glow, { x, y, z }) {
  const g = new THREE.Group();
  const ring = new THREE.Mesh(new THREE.TorusGeometry(0.045, 0.008, 8, 32).rotateX(Math.PI / 2), mat);
  ring.position.y = y - 0.004;
  const lens = new THREE.Mesh(new THREE.CircleGeometry(0.04, 24).rotateX(Math.PI / 2), glow);
  lens.position.y = y - 0.002;
  g.add(ring, lens);
  g.position.set(x, 0, z);
  return g;
}

// A smoke detector on the ceiling at height `y`.
export function smokeDetector(mat, { x, y, z }) {
  const prof = [[0, 0], [0.055, 0], [0.058, -0.012], [0.05, -0.03], [0.03, -0.036], [0, -0.036]];
  const m = new THREE.Mesh(new THREE.LatheGeometry(prof.map(([r, h]) => new THREE.Vector2(r, h)), 32), mat);
  m.position.set(x, y, z);
  m.castShadow = m.receiveShadow = true;
  return m;
}
