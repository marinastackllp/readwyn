// The selected book slides out of the shelf and turns to show its cover. While it is out, the
// instance in the shelf is hidden and a separate mesh with real textures takes its place.

import * as THREE from 'three';
import { drawSpine, drawCover } from './spines.js';

const ease = (t) => 1 - (1 - t) ** 3;

function canvasTex(canvas) {
  const t = new THREE.CanvasTexture(canvas);
  t.colorSpace = THREE.SRGBColorSpace;
  t.anisotropy = 8;
  return t;
}

function makeModel(b) {
  const spine = document.createElement('canvas');
  // Small enough to draw and upload within one frame, sharp enough at 0.5 m.
  spine.width = 160;
  spine.height = Math.min(1280, Math.round(160 * Math.min(8, b.h / b.w)));
  // CPU-backed canvases upload to WebGL without a read-back from the GPU.
  const sctx = spine.getContext('2d', { willReadFrequently: true });
  sctx.fillStyle = b.color;
  sctx.fillRect(0, 0, spine.width, spine.height);
  const tmp = document.createElement('canvas');
  tmp.width = spine.width;
  tmp.height = spine.height;
  drawSpine(tmp.getContext('2d', { willReadFrequently: true }), b, tmp.width, tmp.height);
  sctx.drawImage(tmp, 0, 0);
  const cover = b.coverImage ?? drawCover(b, 384);
  const coverTex = canvasTex(cover instanceof HTMLImageElement ? (() => {
    const c = document.createElement('canvas');
    c.width = cover.naturalWidth;
    c.height = cover.naturalHeight;
    c.getContext('2d', { willReadFrequently: true }).drawImage(cover, 0, 0);
    return c;
  })() : cover);
  const rough = b.roughness ?? 0.6;
  const pages = new THREE.MeshStandardMaterial({ color: 0xe9e0cc, roughness: 0.92 });
  const mats = [
    new THREE.MeshStandardMaterial({ map: coverTex, roughness: rough }),
    new THREE.MeshStandardMaterial({ color: b.color, roughness: rough }),
    pages,
    pages,
    new THREE.MeshStandardMaterial({ map: canvasTex(spine), roughness: rough }),
    pages,
  ];
  const mesh = new THREE.Mesh(new THREE.BoxGeometry(b.w, b.h, b.d), mats);
  mesh.castShadow = true;
  return mesh;
}

export class Selection {
  constructor(scene, camera, panel) {
    this.scene = scene;
    this.camera = camera;
    this.panel = panel;
    this.active = null;
  }

  get busy() {
    return !!this.active;
  }

  // A mesh with the same kinds of materials as a selected book, for compiling them in advance.
  probeMesh() {
    const tex = new THREE.CanvasTexture(document.createElement('canvas'));
    tex.colorSpace = THREE.SRGBColorSpace;
    const pages = new THREE.MeshStandardMaterial({ color: 0xe9e0cc, roughness: 0.92 });
    const mats = [
      new THREE.MeshStandardMaterial({ map: tex, roughness: 0.6 }),
      new THREE.MeshStandardMaterial({ color: 0x777777, roughness: 0.6 }),
      pages, pages,
      new THREE.MeshStandardMaterial({ map: tex, roughness: 0.6 }),
      pages,
    ];
    const m = new THREE.Mesh(new THREE.BoxGeometry(0.01, 0.01, 0.01), mats);
    m.castShadow = true;
    m.position.copy(this.camera.position);
    return m;
  }

  start(ctx, index) {
    if (this.active) this.finish();
    const set = ctx.bookSet;
    const b = set.books[index];
    const p = set.placements[index];
    const mesh = makeModel(b);
    const m = set.matrices[index];
    const pos = new THREE.Vector3(), quat = new THREE.Quaternion(), scale = new THREE.Vector3();
    m.decompose(pos, quat, scale);
    mesh.position.copy(pos);
    mesh.quaternion.copy(quat);
    this.scene.add(mesh);
    set.setVisible(index, false);
    set.hidden = index;
    const out = pos.clone().addScaledVector(p.bay.normal, b.d * 0.7 + 0.03);
    this.active = { ctx, index, mesh, home: { pos: pos.clone(), quat: quat.clone() }, out, t: 0, phase: 'out', back: false };
    this.panel.show(b);
  }

  // The pose in front of the camera, with the cover toward the camera.
  viewPose() {
    const cam = this.camera;
    const fwd = new THREE.Vector3(0, 0, -1).applyQuaternion(cam.quaternion);
    const right = new THREE.Vector3(1, 0, 0).applyQuaternion(cam.quaternion);
    const pos = cam.position.clone().addScaledVector(fwd, 0.5).addScaledVector(right, -0.1);
    const x = cam.position.clone().sub(pos).normalize();
    const y = new THREE.Vector3(0, 1, 0).applyQuaternion(cam.quaternion);
    y.sub(x.clone().multiplyScalar(y.dot(x))).normalize();
    const z = new THREE.Vector3().crossVectors(x, y);
    const q = new THREE.Quaternion().setFromRotationMatrix(new THREE.Matrix4().makeBasis(x, y, z));
    // A slight turn, as if the book were held.
    q.multiply(new THREE.Quaternion().setFromEuler(new THREE.Euler(0.06, 0.18, 0.03)));
    return { pos, q };
  }

  release() {
    if (!this.active || this.active.back) return;
    const a = this.active;
    a.back = true;
    a.phase = 'return';
    a.t = 0;
    a.from = { pos: a.mesh.position.clone(), quat: a.mesh.quaternion.clone() };
    this.panel.hide();
  }

  finish() {
    const a = this.active;
    if (!a) return;
    this.scene.remove(a.mesh);
    a.mesh.geometry.dispose();
    for (const mm of a.mesh.material) {
      mm.map?.dispose();
      mm.dispose();
    }
    a.ctx.bookSet.hidden = undefined;
    a.ctx.bookSet.setVisible(a.index, true);
    this.active = null;
  }

  update(dt) {
    const a = this.active;
    if (!a) return;
    const m = a.mesh;
    if (a.phase === 'out') {
      a.t = Math.min(1, a.t + dt / 0.35);
      m.position.lerpVectors(a.home.pos, a.out, ease(a.t));
      if (a.t >= 1) { a.phase = 'turn'; a.t = 0; }
    } else if (a.phase === 'turn' || a.phase === 'held') {
      const pose = this.viewPose();
      if (a.phase === 'turn') {
        a.t = Math.min(1, a.t + dt / 0.6);
        const e = ease(a.t);
        m.position.lerpVectors(a.out, pose.pos, e);
        m.quaternion.slerpQuaternions(a.home.quat, pose.q, e);
        if (a.t >= 1) a.phase = 'held';
      } else {
        m.position.lerp(pose.pos, 1 - Math.exp(-dt * 12));
        m.quaternion.slerp(pose.q, 1 - Math.exp(-dt * 12));
      }
    } else if (a.phase === 'return') {
      a.t = Math.min(1, a.t + dt / 0.5);
      const e = ease(a.t);
      if (a.t < 0.6) {
        const k = e / ease(0.6);
        m.position.lerpVectors(a.from.pos, a.out, Math.min(1, k));
        m.quaternion.slerpQuaternions(a.from.quat, a.home.quat, Math.min(1, k));
      } else {
        const k = (a.t - 0.6) / 0.4;
        m.position.lerpVectors(a.out, a.home.pos, k);
        m.quaternion.copy(a.home.quat);
      }
      if (a.t >= 1) this.finish();
    }
  }
}
