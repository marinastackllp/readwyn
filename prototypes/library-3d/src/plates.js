// Brass plates in a few texture pages: the labels of the sections, the signs, and the
// directories. Each page is one mesh, so that hundreds of plates cost a few draw calls. A plate
// that the user can click gets an invisible proxy plane for picking.

import * as THREE from 'three';
import { drawPlate } from './spines.js';

const PAGE = 2048;
const PAD = 4;
const proxyMaterial = new THREE.MeshBasicMaterial({ visible: false });

export class PlateBatch {
  constructor() {
    this.items = [];
    this.proxies = [];
  }

  // Adds a plate of w × h metres at `position` ([x, y, z]), turned by `rotationY` (and tilted back
  // by `tilt`). It shows `lines` (with font `sizes` in pixels), or what `draw(ctx, x, y, pw, ph)`
  // draws. With `userData`, the plate gets a proxy plane for picking, which carries the userData.
  add({ w, h, ppm = 1400, lines = [], sizes = null, draw = null, position, rotationY = 0, tilt = 0, userData = null }) {
    let pw = Math.round(w * ppm), ph = Math.round(h * ppm);
    const k = Math.min(1, (PAGE - 2 * PAD) / pw, (PAGE - 2 * PAD) / ph);
    pw = Math.floor(pw * k);
    ph = Math.floor(ph * k);
    const matrix = new THREE.Matrix4().compose(
      new THREE.Vector3(...position),
      new THREE.Quaternion().setFromEuler(new THREE.Euler(-tilt, rotationY, 0, 'YXZ')),
      new THREE.Vector3(1, 1, 1));
    this.items.push({ w, h, pw, ph, lines, sizes, draw, matrix });
    if (userData) {
      const proxy = new THREE.Mesh(new THREE.PlaneGeometry(w, h), proxyMaterial);
      proxy.applyMatrix4(matrix);
      proxy.userData = userData;
      this.proxies.push(proxy);
      return proxy;
    }
    return null;
  }

  // Draws the plates into pages and returns a group with one mesh for each page, and the proxies.
  build() {
    const group = new THREE.Group();
    const pages = [];
    const newPage = () => {
      const canvas = document.createElement('canvas');
      canvas.width = canvas.height = PAGE;
      const page = { canvas, ctx: canvas.getContext('2d'), x: PAD, y: PAD, rowH: 0, quads: [] };
      pages.push(page);
      return page;
    };
    // Shelf packing, tallest plates first.
    const order = [...this.items].sort((a, b) => b.ph - a.ph);
    let page = null;
    for (const it of order) {
      if (!page) page = newPage();
      if (page.x + it.pw + PAD > PAGE) {
        page.x = PAD;
        page.y += page.rowH + PAD;
        page.rowH = 0;
      }
      if (page.y + it.ph + PAD > PAGE) {
        page = newPage();
      }
      const x = page.x, y = page.y;
      if (it.draw) it.draw(page.ctx, x, y, it.pw, it.ph);
      else drawPlate(page.ctx, x, y, it.pw, it.ph, it.lines, { sizes: it.sizes ?? [it.ph * 0.52] });
      page.quads.push({ it, u0: x / PAGE, u1: (x + it.pw) / PAGE, v0: 1 - (y + it.ph) / PAGE, v1: 1 - y / PAGE });
      page.x += it.pw + PAD;
      page.rowH = Math.max(page.rowH, it.ph);
    }
    const v = new THREE.Vector3();
    const n = new THREE.Vector3();
    for (const p of pages) {
      const pos = [], nor = [], uv = [], idx = [];
      for (const { it, u0, u1, v0, v1 } of p.quads) {
        const base = pos.length / 3;
        const nm = new THREE.Matrix3().getNormalMatrix(it.matrix);
        n.set(0, 0, 1).applyMatrix3(nm).normalize();
        for (const [cx, cy, cu, cv] of [[-1, -1, u0, v0], [1, -1, u1, v0], [1, 1, u1, v1], [-1, 1, u0, v1]]) {
          v.set((cx * it.w) / 2, (cy * it.h) / 2, 0).applyMatrix4(it.matrix);
          pos.push(v.x, v.y, v.z);
          nor.push(n.x, n.y, n.z);
          uv.push(cu, cv);
        }
        idx.push(base, base + 1, base + 2, base, base + 2, base + 3);
      }
      const g = new THREE.BufferGeometry();
      g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3));
      g.setAttribute('normal', new THREE.Float32BufferAttribute(nor, 3));
      g.setAttribute('uv', new THREE.Float32BufferAttribute(uv, 2));
      g.setIndex(idx);
      const tex = new THREE.CanvasTexture(p.canvas);
      tex.colorSpace = THREE.SRGBColorSpace;
      tex.anisotropy = 8;
      const mesh = new THREE.Mesh(g, new THREE.MeshStandardMaterial({ map: tex, metalness: 0.85, roughness: 0.38 }));
      mesh.receiveShadow = true;
      group.add(mesh);
    }
    for (const proxy of this.proxies) group.add(proxy);
    this.pages = pages.length;
    return group;
  }
}

// Draws a directory: a title, then columns of lines. `columns` is [{heading, lines: [{num, text}]}].
// Returns the rectangle of each line in plate units (0..1 from the top left), for picking.
export function directoryDrawer(title, columns) {
  const rects = [];
  const draw = (ctx, x, y, w, h) => {
    drawPlate(ctx, x, y, w, h, [], { sizes: [1] });
    // Inside the bevel of the plate, which is 3 % of its height wide.
    const pad = Math.max(w * 0.045, h * 0.075);
    const titleSize = Math.min(h * 0.055, w * 0.05);
    ctx.textBaseline = 'middle';
    ctx.textAlign = 'center';
    const engrave = (text, tx, ty, size, weight, align = 'left', maxW = Infinity) => {
      let s = size;
      ctx.font = `${weight} ${s}px "Geist"`;
      while (ctx.measureText(text).width > maxW && s > 6) {
        s *= 0.94;
        ctx.font = `${weight} ${s}px "Geist"`;
      }
      ctx.textAlign = align;
      ctx.fillStyle = 'rgba(255,236,190,0.6)';
      ctx.fillText(text, tx, ty + Math.max(1, s * 0.04));
      ctx.fillStyle = '#3a2a12';
      ctx.fillText(text, tx, ty);
    };
    engrave(title, x + w / 2, y + pad + titleSize * 0.6, titleSize, 600, 'center', w - 2 * pad);
    const top = y + pad + titleSize * 1.5;
    const colW = (w - 2 * pad) / columns.length;
    const rows = Math.max(...columns.map((c) => c.lines.length + 1.6));
    const lineH = Math.min((y + h - pad - top) / rows, titleSize * 0.8);
    const size = lineH * 0.66;
    rects.length = 0;
    columns.forEach((col, c) => {
      const cx = x + pad + c * colW;
      engrave(col.heading, cx, top + lineH * 0.6, size * 1.08, 600, 'left', colW - pad);
      // A thin engraved rule under the heading.
      ctx.fillStyle = 'rgba(58,42,18,0.55)';
      ctx.fillRect(cx, top + lineH * 1.15, colW - pad, Math.max(1, lineH * 0.03));
      col.lines.forEach((line, i) => {
        const ly = top + lineH * (i + 1.9);
        engrave(String(line.num), cx + size * 1.4, ly, size, 600, 'right');
        engrave(line.text, cx + size * 2.0, ly, size, 500, 'left', colW - pad - size * 2.2);
        rects.push({ x0: (cx - x) / w, x1: (cx + colW - x) / w, y0: (ly - lineH / 2 - y) / h, y1: (ly + lineH / 2 - y) / h, line });
      });
    });
  };
  // The line at a point of the plate: uv from three.js (v up).
  const lineAt = (uv) => {
    const px = uv.x, py = 1 - uv.y;
    return rects.find((r) => px >= r.x0 && px < r.x1 && py >= r.y0 && py < r.y1)?.line ?? null;
  };
  return { draw, lineAt };
}
