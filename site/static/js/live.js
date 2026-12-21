// The live screens (site/templates/live.html). Each driver sets the state of one kind of screen
// from a progress t from 0 to 1: the numbers, the bars, the typed text, and the turn of a page.
// The window stays whole: no driver zooms or crops it. story.js drives the screens of the
// landing page with the scroll. A screen with data-loop runs on a clock while it is on screen;
// data-auto runs once after load. With reduced motion, each screen shows its last state.
window.ReadwynAccents = {"cobalt":{"light":{"accent":"#2f5bff","accent-hi":"#2449e0","accent-ink":"#2448d8","accent-wash":"#ebf0ff","accent-line":"#2f5bff","on-accent":"#ffffff"},"dark":{"accent":"#3b5fff","accent-hi":"#4f70ff","accent-ink":"#93a9ff","accent-wash":"#1a2550","accent-line":"#3b5fff","on-accent":"#ffffff"}},"mint":{"light":{"accent":"#2dd4bf","accent-hi":"#22c3ae","accent-ink":"#0f766e","accent-wash":"#e3f8f4","accent-line":"#0d9488","on-accent":"#042420"},"dark":{"accent":"#2dd4bf","accent-hi":"#5eead4","accent-ink":"#5eead4","accent-wash":"#0c2b29","accent-line":"#2dd4bf","on-accent":"#042420"}},"ember":{"light":{"accent":"#ff5a1f","accent-hi":"#f04e12","accent-ink":"#b93a0b","accent-wash":"#fff0e9","accent-line":"#f04e12","on-accent":"#0c0c0d"},"dark":{"accent":"#ff5a1f","accent-hi":"#ff7a47","accent-ink":"#ff9466","accent-wash":"#36190e","accent-line":"#ff5a1f","on-accent":"#0c0c0d"}},"lime":{"light":{"accent":"#c8ff00","accent-hi":"#b8ec00","accent-ink":"#4d6600","accent-wash":"#f4ffd6","accent-line":"#5f8f00","on-accent":"#0a0a0a"},"dark":{"accent":"#c8ff00","accent-hi":"#d6ff4d","accent-ink":"#d4ff4d","accent-wash":"#26300b","accent-line":"#c8ff00","on-accent":"#0a0a0a"}},"magenta":{"light":{"accent":"#ff2e88","accent-hi":"#f0157a","accent-ink":"#c4105e","accent-wash":"#ffe9f2","accent-line":"#ff2e88","on-accent":"#0a0a0a"},"dark":{"accent":"#ff2e88","accent-hi":"#ff5aa1","accent-ink":"#ff7ab3","accent-wash":"#3a1226","accent-line":"#ff2e88","on-accent":"#0a0a0a"}}};
// The five accents of tokens.json (crates/ryn-ui/assets/design/tokens.json), for the screen of Appearance.
window.ReadwynLive = (() => {
  const clamp = (v, a, b) => Math.min(Math.max(v, a), b);
  const seg = (t, a, b) => clamp((t - a) / (b - a), 0, 1);
  const out = (t) => 1 - Math.pow(1 - t, 3);
  const io = (t) => (t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2);
  const lerp = (a, b, t) => a + (b - a) * t;
  const fmt = (n) => n.toLocaleString("en-US");
  // The elements of a screen do not change, so each query is made once.
  const $ = (r, s) => {
    const m = r._m || (r._m = new Map());
    let el = m.get(s);
    if (el === undefined) { el = r.querySelector(s); m.set(s, el); }
    return el;
  };
  const $$ = (r, s) => [...r.querySelectorAll(s)];
  const set = (el, s) => { if (el && el.textContent !== s) el.textContent = s; };
  const flag = (el, c, on) => { if (el) el.classList.toggle(c, !!on); };
  // A style is written only when its value changes: each write makes the browser compute the
  // style of the element again in the next frame, and a value that passes down also the style
  // of each element inside it (docs/website/site.md, "Write only a change").
  const put = (el, k, v) => {
    const m = el._css || (el._css = {});
    if (m[k] !== v) { m[k] = v; el.style.setProperty(k, v); }
  };
  const html = (el, s) => { if (el._html !== s) { el._html = s; el.innerHTML = s; } };
  const TITLES = ["Middlemarch", "Moby-Dick", "The Odyssey", "Persuasion", "Jane Eyre", "Frankenstein", "Walden", "Pride and Prejudice", "Dracula", "Wuthering Heights", "Anna Karenina", "The Time Machine", "Emma", "Great Expectations"];
  const FORMATS = ["MOBI", "AZW3", "PDF", "MOBI", "AZW3", "PDF"];

  // As in the app, the search lists only the books that match. The books that stay slide to
  // their new places (first, last, invert, play). The window is scaled, so the moves are in its
  // own pixels.
  const filter = (r, typed, on) => {
    const tiles = $$(r, ".tile");
    const match = (el) => el.dataset.t.toLowerCase().includes(typed.toLowerCase());
    const key = on ? typed : "";
    if (r._q === key) return tiles;
    const before = new Map(tiles.filter((el) => !el.hidden).map((el) => [el, el.getBoundingClientRect()]));
    tiles.forEach((el) => { el.hidden = on && !match(el); });
    if (r._q !== undefined) {
      const inner = r.querySelector(".screen-in") || r.closest(".screen-in") || r;
      const sc = inner.getBoundingClientRect().width / inner.offsetWidth || 1;
      tiles.forEach((el) => {
        if (el.hidden) return;
        const a = before.get(el), b = el.getBoundingClientRect();
        if (!a) { el.animate([{ opacity: 0, transform: "scale(.92)" }, { opacity: 1, transform: "none" }], { duration: 420, easing: "cubic-bezier(.2,.7,.1,1)" }); return; }
        const dx = (a.left - b.left) / sc, dy = (a.top - b.top) / sc;
        if (dx || dy) el.animate([{ transform: `translate(${dx}px, ${dy}px)` }, { transform: "none" }], { duration: 560, easing: "cubic-bezier(.2,.7,.1,1)" });
      });
    }
    r._q = key;
    return tiles;
  };

  const D = {
    add(r, t) {
      // The files come over the window, drop, and arrive one by one.
      flag($(r, "[data-drop]"), "on", t > 0.04 && t < 0.24);
      const p = io(seg(t, 0.26, 0.88));
      const n = Math.max(1, Math.round(1206 * p));
      const done = t >= 0.9;
      const conv = !done && (Math.floor(n / 37) % 3 === 1);
      flag($(r, "[data-addt]"), "show", t > 0.24);
      flag($(r, "[data-addt]"), "done", done);
      set($(r, "[data-addl]"), done ? "Added 1,206 books to Home library." : conv ? `Converting book ${fmt(n)} of 1,206 to EPUB 3` : `Adding book ${fmt(n)} of 1,206`);
      put($(r, "[data-bar]"), "width", (p * 100).toFixed(2) + "%");
      set($(r, "[data-libsub]"), `${fmt(412 + (t > 0.24 ? Math.round(1206 * p) : 0))} books`);
      set($(r, "[data-libn]"), fmt(412 + (t > 0.24 ? Math.round(1206 * p) : 0)));
      $$(r, ".tile").forEach((el, i) => flag(el, "pend", t < 0.24 || p < (i + 0.6) / 11));
    },

    import(r, t) {
      const p = io(seg(t, 0.06, 0.9));
      const n = Math.round(1206 * p);
      const k = Math.floor(n / 41);
      const done = p >= 1;
      set($(r, "[data-head]"), done ? "Imported 1,206 books" : `Importing ${fmt(n)} of 1,206 books`);
      set($(r, "[data-now]"), done ? "· 3.4 GB, with covers, ratings, reviews, and Kobo data" : `· now: ${TITLES[k % TITLES.length]}, converting the ${FORMATS[k % FORMATS.length]} to EPUB 3`);
      set($(r, "[data-sub]"), done ? "Every book is in Calibre Library. The calibre folder is unchanged." : "Books show up below as they arrive. You can read and sync while the import runs.");
      $$(r, "[data-bar]").forEach((b) => put(b, "width", (p * 100).toFixed(2) + "%"));
      set($(r, "[data-pct]"), Math.round(p * 100) + "%");
      set($(r, "[data-left]"), done ? "Finished" : `About ${Math.max(1, Math.ceil(15 * (1 - p)))} min left`);
      set($(r, "[data-libsub]"), done ? "1,206 books" : `Importing · ${fmt(n)} of 1,206`);
      set($(r, "[data-libn]"), fmt(n));
      set($(r, "[data-stop]"), done ? "Done" : "Stop import");
      flag($(r, "[data-notice]"), "ok", done);
      $$(r, ".tile").forEach((el, i) => flag(el, "pend", p < (i + 0.6) / 11));
    },

    library(r, t) {
      $$(r, ".tile").forEach((el, i) => flag(el, "pend", t < 0.02 + i * 0.022));
      const q = "Austen";
      const k = Math.round(seg(t, 0.42, 0.6) * q.length);
      const typed = q.slice(0, k);
      set($(r, "[data-type]"), typed);
      flag($(r, "[data-field]"), "typing", t > 0.38 && t < 0.97);
      const tiles = filter(r, typed, k > 0);
      const hits = tiles.filter((el) => !el.hidden).length;
      tiles.forEach((el) => flag(el, "new", k === q.length && !el.hidden && t > 0.66));
      set($(r, "[data-alln]"), k ? String(hits) : "412");
    },

    read(r, t) {
      const f = io(seg(t, 0.12, 0.55));
      put($(r, ".leafx"), "--flip", f.toFixed(4));
      set($(r, "[data-pg]"), f > 0.5 ? "p. 197 of 880" : "p. 195 of 880");
      const w = (22 + f * 0.3).toFixed(2) + "%";
      put($(r, "[data-track]"), "width", w);
      put($(r, "[data-thumb]"), "left", w);
    },

    mark(r, t) {
      const s = io(seg(t, 0.06, 0.32));
      const sel = $(r, "[data-sel]");
      put(sel, "--s", s.toFixed(4));
      const hl = t > 0.5;
      flag(sel, "hl", hl);
      flag($(r, "[data-hp]"), "show", t > 0.32 && t < 0.56);
      flag($(r, "[data-hp] .dot"), "on", t > 0.44);
      flag($(r, "[data-nm]"), "show", t > 0.54);
      const nb = io(seg(t, 0.6, 0.78));
      put($(r, "[data-nb]"), "--nb", nb.toFixed(4));
      flag($(r, "[data-nb]"), "off", nb === 0);
      const added = t > 0.8;
      flag($(r, "[data-nbnew]"), "show", added);
      set($(r, "[data-nbc]"), added ? "Middlemarch · 15 highlights" : "Middlemarch · 14 highlights");
    },

    listen(r, t) {
      const words = r._words || (r._words = (() => {
        const p = $(r, "[data-say]");
        const ws = p.textContent.trim().split(/\s+/);
        p.textContent = "";
        return ws.map((w) => { const s = document.createElement("span"); s.textContent = w; p.append(s, " "); return s; });
      })());
      const i = Math.floor(seg(t, 0.03, 0.97) * (words.length - 1));
      words.forEach((w, j) => { flag(w, "mk-say", j === i); flag(w, "said", j < i); });
      set($(r, "[data-left]"), `${14 - Math.floor(seg(t, 0, 1) * 2.99)} min left in chapter`);
    },

    sync(r, t) {
      set($(r, "[data-conn]"), t < 0.1 ? "Connecting…" : "Connected over USB");
      const dirs = $$(r, "[data-dir]");
      const run = (d, a, b, n) => {
        const p = io(seg(t, a, b));
        const left = Math.round(n * (1 - p));
        put($(d, "[data-dbar]"), "width", (p * 100).toFixed(2) + "%");
        flag(d, "run", p > 0 && p < 1);
        flag(d, "done", p >= 1);
        html($(d, "[data-dc]"), p >= 1 ? "<b style=\"font-weight:600\">Up to date</b>" : `<b style="font-weight:600">${left} ${left === 1 ? "change" : "changes"}</b> <span class="muted">${p > 0 ? "applying" : "to review"}</span>`);
        set($(d, "[data-db]"), p >= 1 ? "Applied" : p > 0 ? "Applying…" : `Apply ${n} changes`);
      };
      run(dirs[0], 0.14, 0.5, 8);
      run(dirs[1], 0.5, 0.86, 5);
      const host = r.closest(".step-vis, .feat-media");
      if (host) put(host, "--sp", io(seg(t, 0.14, 0.86)).toFixed(4));
    },

    stats(r, t) {
      put($(r, ".live-chart"), "--g", io(seg(t, 0.04, 0.75)).toFixed(4));
      $$(r, "[data-cnt]").forEach((el) => {
        const v = Math.round(+el.dataset.cnt * out(seg(t, 0.1, 0.8)));
        const f = el.dataset.fmt;
        set(el, f === "hm" ? `${Math.floor(v / 60)} h ${v % 60} min` : f === "min" ? `${v} min` : f === "days" ? `${v} days` : f === "wpm" ? `${v} wpm` : String(v));
      });
    },

    formats(r, t) {
      const fd = io(seg(t, 0.05, 0.28));
      $$(r, "[data-f]").forEach((f, i) => {
        const d = io(seg(t, 0.05 + i * 0.04, 0.24 + i * 0.04));
        put(f, "--fd", d.toFixed(4));
        put(f, "--fo", (1 - seg(t, 0.28 + i * 0.03, 0.34 + i * 0.03)).toFixed(3));
      });
      flag($(r, "[data-drop]"), "hot", fd > 0.2 && t < 0.34);
      flag($(r, "[data-drop]"), "off", t > 0.36);
      $$(r, "[data-row]").forEach((row, i) => {
        flag(row, "pend", t < 0.36 + i * 0.03);
        const p = io(seg(t, 0.42 + i * 0.12, 0.62 + i * 0.12));
        put($(row, "[data-cb]"), "width", (p * 100).toFixed(1) + "%");
        flag(row, "done", p >= 1);
        set($(row, "[data-cs]"), p >= 1 ? "Converted · original kept" : p > 0 ? `Converting to EPUB 3 · ${Math.round(p * 100)}%` : "Waiting");
      });
      flag($(r, "[data-done]"), "show", t > 0.9);
    },

    comic(r, t) {
      const f = io(seg(t, 0.3, 0.75));
      put($(r, "[data-cleaf]"), "--flip", f.toFixed(4));
      flag($(r, "[data-rtl]"), "on", t > 0.1 && t < 0.85);
      set($(r, "[data-pg]"), f > 0.5 ? "Pages 14–15 of 28" : "Pages 12–13 of 28");
      const w = (46 + f * 7).toFixed(2) + "%";
      put($(r, "[data-track]"), "width", w);
      put($(r, "[data-thumb]"), "left", w);
    },

    lookup(r, t) {
      const pr = seg(t, 0.08, 0.3);
      const press = $(r, "[data-press]");
      put(press, "--pr", pr.toFixed(4));
      put(press, "--pv", t > 0.08 && t < 0.32 ? "1" : "0");
      flag($(r, "[data-look]"), "on", t > 0.2);
      flag($(r, "[data-lk]"), "show", t > 0.3);
      const saved = t > 0.66;
      flag($(r, "[data-save]"), "on", saved);
      set($(r, "[data-savet]"), saved ? "In My Words" : "Save to My Words");
      flag($(r, "[data-toast]"), "show", t > 0.68 && t < 0.95);
    },

    devices(r, t) {
      const code = "482917";
      const k = Math.round(seg(t, 0.06, 0.34) * 6);
      $$(r, "[data-d]").forEach((d, i) => { set(d, i < k ? code[i] : ""); flag(d, "f", i === k && t < 0.36); });
      flag($(r, "[data-devrow]"), "show", t > 0.4);
      const on = t > 0.6;
      flag($(r, "[data-sw]"), "off", !on);
      flag($(r, "[data-opds]"), "show", on);
      const addr = "http://192.168.1.20:8080/opds";
      set($(r, "[data-addr]"), addr.slice(0, Math.round(seg(t, 0.64, 0.86) * addr.length)));
    },

    linux(r, t) {
      $$(r, ".tile").forEach((el, i) => flag(el, "pend", t < 0.02 + i * 0.025));
      const u = io(seg(t, 0.45, 0.7));
      const c = $(r, "[data-upd]");
      if (c) put(c, "--u", u.toFixed(4));
    },

    accent(r, t) {
      const A = window.ReadwynAccents;
      const names = ["cobalt", "mint", "ember", "lime", "magenta"];
      const i = Math.min(Math.floor(t * 5), 4);
      const dark = t >= 0.5;
      const w = $(r, ".win");
      flag(w, "dark", dark); flag(w, "light", !dark);
      const v = A[names[i]][dark ? "dark" : "light"];
      for (const k in v) put(w, "--" + k, v[k]);
      $$(r, ".tile").forEach((el, j) => flag(el, "pend", t < 0.01 + j * 0.01));
      const host = r.closest(".feat");
      if (host) host.querySelectorAll("[data-sw-c]").forEach((li, j) => flag(li, "on", j === i));
    },
  };

  // The window of the story (site/templates/flow.html). P is the place of the story from
  // story.js: 0 at the middle of the first step, 5 at the middle of the last. Each step has its
  // part of P; the moves between the layers fall between two steps.
  const wrapWords = (el) => {
    const out = [];
    const walk = (n) => {
      [...n.childNodes].forEach((c) => {
        if (c.nodeType === 3) {
          const parts = c.textContent.split(/(\s+)/);
          const frag = document.createDocumentFragment();
          parts.forEach((w) => {
            if (!w) return;
            if (/^\s+$/.test(w)) { frag.append(w); return; }
            const s = document.createElement("span");
            s.textContent = w;
            frag.append(s);
            out.push(s);
          });
          c.replaceWith(frag);
        } else if (c.nodeType === 1) walk(c);
      });
    };
    walk(el);
    return out;
  };
  const local = (inner, el, k) => {
    const a = inner.getBoundingClientRect(), b = el.getBoundingClientRect();
    return { x: (b.left - a.left) / k, y: (b.top - a.top) / k, w: b.width / k, h: b.height / k };
  };
  const mix = (a, b, t) => ({ x: lerp(a.x, b.x, t), y: lerp(a.y, b.y, t), w: lerp(a.w, b.w, t), h: lerp(a.h, b.h, t) });
  const op = (el, v) => { if (el) put(el, "opacity", v.toFixed(3)); };

  // 5. Listen: the voice marks the words and the page turns. While the voice reads, the words
  // follow the audio and the page waits for the voice; else the scroll marks the words and
  // turns the page. The clock of the voice calls this part alone (listen, "flowtick").
  const say = (root, P) => {
    const au = root._audio;
    const playing = !!au && !au.paused;
    const lis = playing || (P > 3.66 && P < 4.55);
    [$(root, ".ly-rd-light"), $(root, ".ly-rd-dark")].forEach((r) => {
      flag(r, "listening", lis);
      const words = r._words || (r._words = wrapWords($(r, "[data-say]")));
      const i = playing ? au._word : P < 3.72 ? -1 : Math.floor(seg(P, 3.72, 4.26) * words.length);
      if (r._said !== i || r._lis !== lis) {
        r._said = i; r._lis = lis;
        words.forEach((w, j) => { flag(w, "mk-say", lis && j === i); flag(w, "said", lis && j < i); });
      }
      set($(r, "[data-left]"), `${14 - Math.floor(seg(P, 3.7, 4.4) * 2.99)} min left in chapter`);
      const f = playing ? 0 : io(seg(P, 4.3, 4.5));
      put($(r, ".leafx"), "--flip", f.toFixed(4));
      set($(r, "[data-pg]"), f > 0.5 ? "p. 197 of 880" : "p. 195 of 880");
      const w = (22 + f * 0.3).toFixed(2) + "%";
      put($(r, "[data-track]"), "width", w);
      put($(r, "[data-thumb]"), "left", w);
    });
  };

  // flow reads all places of the layout first, before it writes a style: a read after a write
  // makes the browser lay out the page again (docs/website/site.md, "Reads before writes").
  // story.js calls it before it moves the window, so the places are those of the last frame.
  const flow = (root, P) => {
    const inner = $(root, ".flow-screen .screen-in");
    const lib = $(root, ".ly-lib"), syn = $(root, ".ly-sync");
    const rdL = $(root, ".ly-rd-light"), rdD = $(root, ".ly-rd-dark");
    const readers = [rdL, rdD];
    const tiles = $$(lib, ".tile");
    const mmTile = tiles[0];
    const dirs = $$(syn, "[data-dir]");
    const book = $(root, "[data-book]"), chip = $(root, "[data-chip]");
    const devScr = $(root, ".flow-dev .ereader-screen");
    const devCv = $(root, ".flow-dev .er-cv");
    const fo = io(seg(P, 4.92, 5.12)), fi = io(seg(P, 5.12, 5.34));

    // The reads.
    const ghostOn = P > 1.2 && P < 1.95;
    let from, to;
    if (ghostOn) {
      const k = inner.getBoundingClientRect().width / 1040 || 1;
      from = local(inner, $(mmTile, ".cover"), k);
      to = local(inner, $(rdL, ".leafx"), k);
    }
    const bookOn = fo > 0 && fo < 1, chipOn = fi > 0.05 && fi < 0.95;
    let a0, a1, a2, a3, chipW = 0;
    if (bookOn || chipOn) {
      const stage = root.getBoundingClientRect();
      const at = (el) => { const r = el.getBoundingClientRect(); return { x: r.left - stage.left, y: r.top - stage.top, w: r.width, h: r.height }; };
      // The book lands on the cover of the e-reader, which is at 90 % of its size until the
      // book is on the device (story.css, .er-cv).
      if (bookOn) {
        a0 = at(dirs[0]);
        const r = at(devCv), k = devCv.closest(".has") ? 1 : 1 / 0.9;
        a1 = { x: r.x - (r.w * (k - 1)) / 2, y: r.y - (r.h * (k - 1)) / 2, w: r.w * k, h: r.h * k };
      }
      if (chipOn) { a2 = at(devScr); a3 = at(dirs[1]); chipW = chip.offsetWidth; }
    }

    // 1. Add: the files fall in, the drop card, the toast that counts.
    put($(root, ".flow-files"), "--f", io(seg(P, -0.5, -0.1)).toFixed(4));
    flag($(lib, "[data-drop]"), "on", P > -0.32 && P < 0.02);
    const p = io(seg(P, 0.02, 0.4));
    const n = Math.max(1, Math.round(1206 * p));
    const done = P >= 0.42;
    const conv = !done && Math.floor(n / 37) % 3 === 1;
    flag($(lib, "[data-addt]"), "show", P > 0.02 && P < 0.64);
    flag($(lib, "[data-addt]"), "done", done);
    set($(lib, "[data-addl]"), done ? "Added 1,206 books to Home library." : conv ? `Converting book ${fmt(n)} of 1,206 to EPUB 3` : `Adding book ${fmt(n)} of 1,206`);
    put($(lib, "[data-bar]"), "width", (p * 100).toFixed(2) + "%");
    const total = 412 + (P > 0.02 ? Math.round(1206 * p) : 0);
    set($(lib, "[data-libsub]"), `${fmt(total)} books`);
    set($(lib, "[data-libn]"), fmt(total));

    // 2. Find: four letters, and only Middlemarch stays.
    const q = "Midd";
    const kk = Math.round(seg(P, 0.72, 0.98) * q.length);
    const typed = q.slice(0, kk);
    set($(lib, "[data-type]"), typed);
    flag($(lib, "[data-field]"), "typing", P > 0.66 && P < 1.25);
    filter(lib, typed, kk > 0);
    tiles.forEach((el, i) => flag(el, "pend", P < 0.02 || p < (i + 0.6) / 11));
    set($(lib, "[data-alln]"), kk ? String(tiles.filter((el) => !el.hidden).length) : fmt(total));
    flag(mmTile, "new", P > 1.0 && P < 1.3);

    // Between 2 and 3: the cover lifts out of the grid and opens into the reader.
    const ghost = $(root, "[data-ghost]");
    const g1 = io(seg(P, 1.2, 1.55)), g2 = io(seg(P, 1.5, 1.84));
    if (ghostOn) {
      const b = mix(from, to, g1);
      put(ghost, "left", b.x + "px"); put(ghost, "top", b.y + "px");
      put(ghost, "width", b.w + "px"); put(ghost, "height", b.h + "px");
      put(ghost, "--open", g2.toFixed(4));
      put(ghost, "--lift", Math.sin(g1 * Math.PI).toFixed(4));
      op(ghost, 1 - seg(P, 1.84, 1.95));
    } else op(ghost, 0);
    op(lib, 1 - io(seg(P, 1.45, 1.7)));

    // 3. Read: notes on the page, one after another.
    $$(root, "[data-co]").forEach((c, i) => {
      const v = Math.min(io(seg(P, 1.9 + i * 0.05, 2.0 + i * 0.05)), 1 - io(seg(P, 2.36, 2.48)));
      put(c, "--c", v.toFixed(4));
    });

    // 4. Mark: the selection, the colours, the highlight, the Notebook.
    const tm = seg(P, 2.55, 3.4);
    readers.forEach((r) => {
      D.mark(r, tm);
      const nb = io(seg(tm, 0.6, 0.78)) * (1 - io(seg(P, 3.4, 3.58)));
      put($(r, "[data-nb]"), "--nb", nb.toFixed(4));
      flag($(r, "[data-nb]"), "off", nb === 0);
    });

    // 5. Listen: the night falls. The same night as the stage (story.js, --dk).
    const dk = out(clamp((0.62 - Math.abs(P - 4)) / 0.24, 0, 1));
    const rdIn = io(seg(P, 1.5, 1.75)) * (1 - seg(P, 4.72, 4.76));
    op(rdL, rdIn);
    // The dark reader holds until Sync takes the window, so the hand-over is not grey.
    op(rdD, P < 4 ? Math.min(dk, rdIn) : rdIn);
    say(root, P);

    // Between 5 and 6: the window steps aside for the e-reader, and opens Sync.
    const sw = io(seg(P, 4.5, 4.86));
    const win = $(root, ".flow-win");
    put(win, "--ws", (1 - 0.16 * sw).toFixed(4));
    put(win, "--wx", (-4 * sw).toFixed(3));
    op(syn, io(seg(P, 4.56, 4.72)));
    put($(root, ".flow-dev"), "--dv", io(seg(P, 4.58, 4.92)).toFixed(4));

    // 6. Sync: Middlemarch goes over, a highlight comes back.
    const dir = (d, v, a, b, c) => {
      put($(d, "[data-dbar]"), "width", (v * 100).toFixed(2) + "%");
      flag(d, "run", v > 0 && v < 1);
      flag(d, "done", v >= 1);
      html($(d, "[data-dc]"), v >= 1 ? `<b style="font-weight:600">${c}</b>` : `<b style="font-weight:600">${a}</b> <span class="muted">${v > 0 ? "applying" : b}</span>`);
    };
    dir(dirs[0], fo, "1 book", "to send", "Sent");
    set($(dirs[0], "[data-db]"), fo >= 1 ? "Sent" : fo > 0 ? "Sending…" : "Send");
    dir(dirs[1], fi, `${Math.round(8 * (1 - fi))} changes`, "to review", "Up to date");
    set($(dirs[1], "[data-db]"), fi >= 1 ? "Applied" : fi > 0 ? "Applying…" : "Apply 8 changes");

    if (bookOn) {
      const a = a0, b = a1;
      const s0 = { x: a.x + a.w * 0.15, y: a.y - a.h * 0.2, w: 54, h: 81 }, s1 = b;
      const m = mix(s0, s1, fo);
      put(book, "transform", `translate(${m.x}px, ${m.y - Math.sin(fo * Math.PI) * 60}px) rotate(${(1 - fo) * -8}deg)`);
      put(book, "width", m.w + "px"); put(book, "height", m.h + "px");
      op(book, 1);
    } else op(book, 0);
    flag($(root, ".flow-dev"), "has", fo >= 1);
    set($(root, "[data-erf]"), fo >= 1 ? "38% · Chapter XX" : "Not on the device");
    if (chipOn) {
      const a = a2, b = a3;
      const m = mix({ x: a.x + a.w * 0.5 - chipW, y: a.y + a.h * 0.5, w: 0, h: 0 }, { x: b.x + 20, y: b.y + b.h * 0.3, w: 0, h: 0 }, io(seg(fi, 0.05, 0.95)));
      put(chip, "transform", `translate(${m.x}px, ${m.y - Math.sin(fi * Math.PI) * 50}px)`);
      op(chip, Math.min(1, Math.sin(fi * Math.PI) * 3));
    } else op(chip, 0);
  };

  // Listen: the voice of the app reads the leaf of the story. The browser plays sound only
  // after a press, so the button starts it; the words follow the audio, as in the app: each
  // sentence has its time, and a word its share of the sentence by its letters. The page asks
  // for the audio only when the story comes near the step (fetch), so that the first press
  // plays at once and the first load of the page does not carry it.
  const listen = (root, btn, times) => {
    const au = new Audio();
    const src = btn.dataset;
    au.preload = "none";
    const url = au.canPlayType('audio/ogg; codecs="opus"') ? src.opus : src.m4a;
    au.src = url;
    root._audio = au;
    const words = () => $(root, ".ly-rd-light")._words || [];
    const plan = () => {
      const ws = words();
      let wi = 0;
      return times.map((s) => {
        const n = s.text.split(/\s+/).filter(Boolean).length;
        const mine = ws.slice(wi, wi + n);
        wi += n;
        const total = mine.reduce((a, w) => a + w.textContent.length + 1, 0);
        let acc = 0;
        const cuts = mine.map((w) => (acc += (w.textContent.length + 1) / total));
        return { s, from: wi - n, cuts };
      });
    };
    let pl = null;
    const tick = () => {
      if (au.paused) return;
      pl = pl || plan();
      const t = au.currentTime;
      let w = -1;
      for (const e of pl) {
        if (t < e.s.start) break;
        const part = (t - e.s.start) / Math.max(0.01, e.s.end - e.s.start);
        const j = e.cuts.findIndex((c) => part < c);
        w = e.from + (j < 0 ? e.cuts.length : j);
      }
      if (au._word !== w) { au._word = w; root.dispatchEvent(new Event("flowtick")); }
      requestAnimationFrame(tick);
    };
    const label = $(btn, "[data-lbl]");
    au.addEventListener("play", () => { btn.classList.add("on"); label.textContent = "Pause"; au._word = -1; requestAnimationFrame(tick); });
    const stop = () => { btn.classList.remove("on"); label.textContent = au.ended ? "Listen again" : "Listen to this page"; root.dispatchEvent(new Event("flowtick")); };
    au.addEventListener("pause", stop);
    au.addEventListener("ended", stop);
    btn.addEventListener("click", () => { if (au.paused) au.play().catch(stop); else au.pause(); });
    btn.hidden = false;
    let warm = false;
    au.warm = () => { if (warm) return; warm = true; au.preload = "auto"; fetch(url).catch(() => {}); };
    return au;
  };

  const drive = (el, t) => { const d = D[el.dataset.live]; if (d) d(el, clamp(t, 0, 1)); };
  const still = document.documentElement.classList.contains("still");
  const screens = [...document.querySelectorAll("[data-live]")];
  screens.forEach((el) => drive(el, still ? 1 : 0));

  if (!still) {
    // data-auto: once after load, over its seconds. data-loop: on a clock while on screen.
    const clocks = new Map();
    const tick = (now) => {
      let any = false;
      clocks.forEach((c, el) => {
        if (!c.on) return;
        any = true;
        if (c.t0 == null) c.t0 = now - c.at * c.dur;
        const e = (now - c.t0) / 1000;
        if (c.loop) {
          const span = c.dur + 1.8;
          const m = e % span;
          c.at = Math.min(m / c.dur, 1);
        } else {
          c.at = Math.min(e / c.dur, 1);
          if (c.at >= 1) c.on = false;
        }
        drive(el, c.at * c.max);
      });
      if (any) requestAnimationFrame(tick); else running = false;
    };
    let running = false;
    const kick = () => { if (!running) { running = true; requestAnimationFrame(tick); } };
    const vis = new IntersectionObserver((es) => {
      es.forEach((e) => {
        const c = clocks.get(e.target);
        if (!c) return;
        if (c.loop) { c.on = e.isIntersecting; c.t0 = null; }
        else if (e.isIntersecting && c.at < 1) { c.on = true; c.t0 = null; }
        else c.on = false;
      });
      kick();
    }, { threshold: 0.25 });
    screens.forEach((el) => {
      const loop = el.dataset.loop, auto = el.dataset.auto;
      if (!loop && !auto) return;
      clocks.set(el, { loop: !!loop, dur: +(loop || auto), max: +(el.dataset.max || 1), at: 0, on: false, t0: null });
      vis.observe(el);
    });
  }
  return { drive, flow, say, listen, put };
})();
