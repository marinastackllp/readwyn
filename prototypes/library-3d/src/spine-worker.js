// Draws spines off the main thread. The page sends the fields of a book and the slot size; the
// worker answers with the RGBA pixels of the spine, so that drawing text never delays a frame.

import { drawSpine, FONTS } from './spines.js';

let canvas = null;
let ctx = null;
let ready = null;

// Loads the faces of the Google Fonts stylesheet that cover Latin text into the worker's font set.
async function loadFonts(cssUrl) {
  const css = await (await fetch(cssUrl)).text();
  const faces = [];
  for (const block of css.match(/@font-face\s*{[^}]*}/g) ?? []) {
    const family = /font-family:\s*'([^']+)'/.exec(block)?.[1];
    const weight = /font-weight:\s*([0-9 ]+);/.exec(block)?.[1]?.trim();
    const url = /src:\s*url\(([^)]+)\)/.exec(block)?.[1];
    const range = /unicode-range:\s*([^;]+);/.exec(block)?.[1];
    if (!family || !url) continue;
    if (range && !/U\+0000/i.test(range)) continue;
    const face = new FontFace(family, `url(${url})`, { weight: weight ?? '400', unicodeRange: range ?? 'U+0-10FFFF' });
    self.fonts.add(face);
    faces.push(face.load());
  }
  await Promise.all(faces);
  // The first use of a face is slow; draws each face once now.
  const warm = new OffscreenCanvas(64, 64).getContext('2d');
  for (const f of FONTS) {
    for (const w of [f.weight, 500, 700]) {
      warm.font = `${w} 20px "${f.family}"`;
      warm.fillText('The Quick Brown Fox · JUMPS 0123456789', 0, 20);
    }
  }
}

self.onmessage = async (e) => {
  const msg = e.data;
  if (msg.type === 'init') {
    canvas = new OffscreenCanvas(msg.w, msg.h);
    ctx = canvas.getContext('2d', { willReadFrequently: true });
    ready = loadFonts(msg.css).then(() => self.postMessage({ type: 'ready' }), (err) => self.postMessage({ type: 'error', message: String(err) }));
    return;
  }
  if (msg.type === 'draw') {
    await ready;
    const out = [];
    for (const job of msg.jobs) {
      drawSpine(ctx, job.book, canvas.width, canvas.height);
      const data = ctx.getImageData(0, 0, canvas.width, canvas.height).data;
      out.push({ id: job.id, data });
    }
    self.postMessage({ type: 'drawn', results: out }, out.map((r) => r.data.buffer));
  }
};
