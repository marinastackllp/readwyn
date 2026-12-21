// Draws the spines, the covers, and the labels on canvases.
// A spine canvas uses millimetres: the caller gives the pixel size, and the drawing keeps
// the glyphs in proportion on the physical spine, whatever the pixel aspect of the slot.

import { rngFor } from './rng.js';

export const FONTS = [
  { family: 'Literata', weight: 600 },
  { family: 'Cormorant Garamond', weight: 700 },
  { family: 'Libre Baskerville', weight: 700 },
  { family: 'Oswald', weight: 500 },
  { family: 'Geist', weight: 600 },
  { family: 'Playfair Display', weight: 700 },
  { family: 'Josefin Sans', weight: 600 },
  { family: 'DM Serif Display', weight: 400 },
];

export async function loadFonts() {
  await Promise.all(FONTS.map((f) => document.fonts.load(`${f.weight} 32px "${f.family}"`)));
  await document.fonts.load('500 32px "Geist"');
  await document.fonts.load('600 32px "Literata"');
  // The first use of a typeface on a canvas is slow (tens of milliseconds). Each face that a spine
  // can use is drawn once now, so that this cost does not fall into a frame later.
  const c = document.createElement('canvas');
  c.width = 256;
  c.height = 64;
  const ctx = c.getContext('2d', { willReadFrequently: true });
  const sample = 'The Quick Brown Fox · JUMPS 0123456789 – ’ & : ,';
  for (const [fi, f] of FONTS.entries()) {
    for (const weight of [f.weight, 500, 700]) {
      for (const size of [6, 14, 30]) {
        ctx.setTransform(2.6, 0, 0, 2.6, 0, 0);
        ctx.rotate(Math.PI / 2);
        ctx.font = fontCss(fi, size, weight);
        ctx.measureText(sample);
        ctx.fillText(sample, 0, 0);
      }
    }
  }
}

const fontCss = (fi, size, weightOverride) => {
  const f = FONTS[fi];
  return `${weightOverride ?? f.weight} ${size}px "${f.family}", Georgia, serif`;
};

// Returns the largest size in [min, max] that fits `text` into `len`, or min if none fits.
function fitSize(ctx, text, fi, len, max, min) {
  ctx.font = fontCss(fi, 100);
  const w100 = ctx.measureText(text).width;
  if (w100 <= 0) return max;
  return Math.max(min, Math.min(max, (len / w100) * 100));
}

function ellipsize(ctx, text, len) {
  if (ctx.measureText(text).width <= len) return text;
  let t = text;
  while (t.length > 1 && ctx.measureText(t + '…').width > len) t = t.slice(0, -1);
  return t.trimEnd() + '…';
}

// Splits a title into two balanced lines at a word boundary.
function twoLines(text) {
  const words = text.split(/\s+/);
  if (words.length < 2) return null;
  let best = null;
  for (let i = 1; i < words.length; i++) {
    const a = words.slice(0, i).join(' ');
    const b = words.slice(i).join(' ');
    const score = Math.max(a.length, b.length);
    if (!best || score < best.score) best = { a, b, score };
  }
  return [best.a, best.b];
}

// The regions of the spine that the procedural bands of the book shader cover, in mm from the top.
// These must agree with the band styles of books.js.
export function bandMargins(b, H) {
  switch (b.band) {
    case 1: return { top: 18, bottom: 18 };
    case 2: return { top: Math.min(34, H * 0.15) + 4, bottom: 10 };
    case 3: return { top: Math.min(24, H * 0.11) + 4, bottom: Math.min(24, H * 0.11) + 4 };
    case 4: return { top: 0.2 * H + 3, bottom: 0.16 * H };
    default: return { top: 9, bottom: 9 };
  }
}

function drawMark(ctx, b, W, y, size, colour) {
  const kind = rngFor(b.id, 'mark').int(0, 3);
  ctx.save();
  ctx.translate(W / 2, y);
  ctx.strokeStyle = colour;
  ctx.fillStyle = colour;
  ctx.lineWidth = Math.max(0.35, size * 0.09);
  ctx.globalAlpha = 0.85;
  const s = size / 2;
  ctx.beginPath();
  if (kind === 0) ctx.arc(0, 0, s, 0, Math.PI * 2);
  else if (kind === 1) { ctx.moveTo(0, -s); ctx.lineTo(s, 0); ctx.lineTo(0, s); ctx.lineTo(-s, 0); ctx.closePath(); }
  else if (kind === 2) ctx.rect(-s * 0.8, -s * 0.8, s * 1.6, s * 1.6);
  else { ctx.moveTo(-s, s * 0.7); ctx.lineTo(0, -s * 0.8); ctx.lineTo(s, s * 0.7); ctx.closePath(); }
  if (kind % 2 === 0) ctx.stroke(); else ctx.fill();
  ctx.restore();
}

// Draws the text of a spine on a transparent canvas. The colour of the spine and the bands come
// from the shader; this drawing adds the title, the author, the series number, and the imprint mark.
export function drawSpine(ctx, b, pw, ph) {
  const W = b.w * 1000;
  const H = b.h * 1000;
  ctx.save();
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.clearRect(0, 0, pw, ph);
  ctx.scale(pw / W, ph / H);
  const colour = b.text;
  ctx.fillStyle = colour;
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'left';
  const rng = rngFor(b.id, 'spine');
  const m = bandMargins(b, H);
  const title = b.caps ? b.spineTitle.toUpperCase() : b.spineTitle;
  const author = b.surname && rng.chance(0.5) ? (b.caps ? b.surname.toUpperCase() : b.surname) : (b.caps ? b.author.toUpperCase() : b.author);
  const manga = b.format === 'manga';

  let top = m.top;
  let bottom = H - m.bottom;
  // A horizontal volume number at the top: manga and numbered series.
  if (manga || (b.seriesIndex && rng.chance(0.6) && W >= 14)) {
    const size = Math.min(W * 0.55, manga ? 13 : 8);
    ctx.save();
    ctx.font = fontCss(manga ? 4 : b.font, size, manga ? 700 : undefined);
    ctx.textAlign = 'center';
    ctx.fillText(String(Math.round(b.seriesIndex ?? 1)), W / 2, top + size * 0.6);
    ctx.restore();
    top += size * 1.4;
  }
  // The imprint mark at the bottom.
  if (W >= 9 && H - m.bottom - top > 80) {
    const size = Math.min(W * 0.4, 6);
    drawMark(ctx, b, W, bottom - size * 0.8, size, colour);
    bottom -= size * 2;
  }

  const len = bottom - top;
  const vertical = (fn) => {
    ctx.save();
    ctx.translate(W / 2, 0);
    ctx.rotate(Math.PI / 2);
    fn();
    ctx.restore();
  };

  if (W < 13) {
    // A thin spine: one line with the title and the surname.
    const line = `${title}  ·  ${b.caps ? (b.surname || b.author).toUpperCase() : (b.surname || b.author)}`;
    const size = fitSize(ctx, line, b.font, len * 0.94, W * 0.6, W * 0.42);
    vertical(() => {
      ctx.font = fontCss(b.font, size);
      ctx.fillText(ellipsize(ctx, line, len * 0.94), top + len * 0.03, 0);
    });
  } else {
    const authorFirst = rng.chance(0.3);
    const authorSize = Math.min(W * 0.3, 5.2);
    ctx.font = fontCss(b.font, authorSize, 500);
    const authorLen = Math.min(ctx.measureText(author).width, len * 0.36);
    const gap = Math.max(6, len * 0.06);
    const titleLen = len - authorLen - gap;
    const maxSize = Math.min(W * 0.52, b.h > 0.22 ? 13 : 10.5);
    let size = fitSize(ctx, title, b.font, titleLen, maxSize, 4);
    let lines = [title];
    ctx.font = fontCss(b.font, size);
    if (ctx.measureText(title).width > titleLen && W >= 22) {
      const split = twoLines(title);
      if (split) {
        const longer = split[0].length > split[1].length ? split[0] : split[1];
        size = fitSize(ctx, longer, b.font, titleLen, Math.min(W * 0.3, maxSize), 4);
        lines = split;
      }
    }
    const titleStart = authorFirst ? top + authorLen + gap : top;
    const authorStart = authorFirst ? top : bottom - authorLen;
    vertical(() => {
      ctx.font = fontCss(b.font, size);
      const lh = size * 1.08;
      const texts = lines.map((line) => ellipsize(ctx, line, titleLen));
      const wText = Math.max(...texts.map((t) => ctx.measureText(t).width));
      // Moves a short title a little down from the top of its region.
      const x = titleStart + (authorFirst ? 0 : Math.max(0, (titleLen - wText) * 0.18));
      texts.forEach((text, i) => {
        const y = (i - (lines.length - 1) / 2) * lh;
        ctx.fillText(text, x, -y);
      });
      ctx.font = fontCss(b.font, authorSize, 500);
      ctx.globalAlpha = 0.9;
      ctx.fillText(ellipsize(ctx, author, authorLen + 0.5), authorStart, 0);
    });
  }
  ctx.restore();
}

function wrap(ctx, text, maxW) {
  const words = text.split(/\s+/);
  const lines = [];
  let line = '';
  for (const w of words) {
    const t = line ? line + ' ' + w : w;
    if (ctx.measureText(t).width > maxW && line) {
      lines.push(line);
      line = w;
    } else line = t;
  }
  if (line) lines.push(line);
  return lines;
}

// Draws a cover for a generated book, which has no cover image.
export function drawCover(b, width = 512) {
  const height = Math.round(width * (b.h / b.d));
  const c = document.createElement('canvas');
  c.width = width;
  c.height = height;
  const ctx = c.getContext('2d', { willReadFrequently: true });
  const rng = rngFor(b.id, 'cover');
  ctx.fillStyle = b.color;
  ctx.fillRect(0, 0, width, height);
  // A simple geometric motif in the accent colour.
  ctx.fillStyle = b.accent;
  ctx.strokeStyle = b.accent;
  const motif = rng.int(0, 3);
  ctx.globalAlpha = 0.9;
  if (motif === 0) {
    ctx.beginPath();
    ctx.arc(width * 0.5, height * 0.58, width * rng.range(0.22, 0.34), 0, Math.PI * 2);
    ctx.fill();
  } else if (motif === 1) {
    for (let i = 0; i < 7; i++) ctx.fillRect(0, height * (0.42 + i * 0.05), width, height * 0.018);
  } else if (motif === 2) {
    ctx.lineWidth = width * 0.012;
    for (let i = 0; i < 5; i++) {
      ctx.beginPath();
      ctx.arc(width * 0.5, height * 0.62, width * (0.08 + i * 0.07), Math.PI, 0);
      ctx.stroke();
    }
  } else {
    ctx.fillRect(width * 0.12, height * 0.38, width * 0.76, height * 0.36);
  }
  ctx.globalAlpha = 1;
  ctx.fillStyle = b.text;
  ctx.textAlign = 'center';
  ctx.textBaseline = 'alphabetic';
  const f = FONTS[b.font];
  let size = width * 0.105;
  ctx.font = `${f.weight} ${size}px "${f.family}"`;
  let lines = wrap(ctx, b.caps ? b.title.toUpperCase() : b.title, width * 0.8);
  while (lines.length > 4 && size > 20) {
    size *= 0.88;
    ctx.font = `${f.weight} ${size}px "${f.family}"`;
    lines = wrap(ctx, b.caps ? b.title.toUpperCase() : b.title, width * 0.8);
  }
  lines.forEach((l, i) => ctx.fillText(l, width / 2, height * 0.16 + size * (i + 0.6) * 1.1));
  ctx.font = `500 ${width * 0.05}px "${f.family}"`;
  ctx.fillText(b.author.toUpperCase(), width / 2, height * 0.92);
  return c;
}

// Draws text that is engraved into a brass plate: the label of a section and the sign of a room.
export function drawPlate(ctx, x, y, w, h, lines, opts = {}) {
  const g = ctx.createLinearGradient(x, y, x, y + h);
  g.addColorStop(0, opts.top ?? '#d8b66f');
  g.addColorStop(0.5, opts.mid ?? '#c29a52');
  g.addColorStop(1, opts.bottom ?? '#a98140');
  ctx.fillStyle = g;
  ctx.fillRect(x, y, w, h);
  // A thin bevel.
  ctx.strokeStyle = 'rgba(255,240,200,0.55)';
  ctx.lineWidth = Math.max(1, h * 0.03);
  ctx.strokeRect(x + ctx.lineWidth, y + ctx.lineWidth, w - 2 * ctx.lineWidth, h - 2 * ctx.lineWidth);
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  const sizes = opts.sizes ?? [h * 0.5];
  const total = sizes.reduce((s, v) => s + v * 1.15, 0);
  let cy = y + h / 2 - total / 2;
  lines.forEach((line, i) => {
    const size = sizes[i] ?? sizes[sizes.length - 1];
    ctx.font = `${i === 0 ? 600 : 500} ${size}px "${opts.family ?? 'Geist'}"`;
    let s = size;
    while (ctx.measureText(line).width > w * 0.9 && s > 6) {
      s *= 0.92;
      ctx.font = `${i === 0 ? 600 : 500} ${s}px "${opts.family ?? 'Geist'}"`;
    }
    const ty = cy + size * 0.575;
    // The engraving: a light edge below, a dark fill.
    ctx.fillStyle = 'rgba(255,236,190,0.6)';
    ctx.fillText(line, x + w / 2, ty + Math.max(1, size * 0.04));
    ctx.fillStyle = '#3a2a12';
    ctx.fillText(line, x + w / 2, ty);
    cy += size * 1.15;
  });
}
