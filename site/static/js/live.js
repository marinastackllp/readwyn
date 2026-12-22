// The live screens (site/templates/live.html). Each driver sets the state of one kind of screen
// from a progress t from 0 to 1: the numbers, the bars, the typed text, and the turn of a page.
// The window stays whole: no driver zooms or crops it. A screen with data-loop runs on a clock
// while it is on screen; data-auto runs once after load. With reduced motion, each screen shows its last state.
window.ReadwynAccents = {"cobalt":{"light":{"accent":"#2f5bff","accent-hi":"#2449e0","accent-ink":"#2448d8","accent-wash":"#ebf0ff","accent-line":"#2f5bff","on-accent":"#ffffff"},"dark":{"accent":"#3b5fff","accent-hi":"#4f70ff","accent-ink":"#93a9ff","accent-wash":"#1a2550","accent-line":"#3b5fff","on-accent":"#ffffff"}},"mint":{"light":{"accent":"#2dd4bf","accent-hi":"#22c3ae","accent-ink":"#0f766e","accent-wash":"#e3f8f4","accent-line":"#0d9488","on-accent":"#042420"},"dark":{"accent":"#2dd4bf","accent-hi":"#5eead4","accent-ink":"#5eead4","accent-wash":"#0c2b29","accent-line":"#2dd4bf","on-accent":"#042420"}},"ember":{"light":{"accent":"#ff5a1f","accent-hi":"#f04e12","accent-ink":"#b93a0b","accent-wash":"#fff0e9","accent-line":"#f04e12","on-accent":"#0c0c0d"},"dark":{"accent":"#ff5a1f","accent-hi":"#ff7a47","accent-ink":"#ff9466","accent-wash":"#36190e","accent-line":"#ff5a1f","on-accent":"#0c0c0d"}},"lime":{"light":{"accent":"#c8ff00","accent-hi":"#b8ec00","accent-ink":"#4d6600","accent-wash":"#f4ffd6","accent-line":"#5f8f00","on-accent":"#0a0a0a"},"dark":{"accent":"#c8ff00","accent-hi":"#d6ff4d","accent-ink":"#d4ff4d","accent-wash":"#26300b","accent-line":"#c8ff00","on-accent":"#0a0a0a"}},"magenta":{"light":{"accent":"#ff2e88","accent-hi":"#f0157a","accent-ink":"#c4105e","accent-wash":"#ffe9f2","accent-line":"#ff2e88","on-accent":"#0a0a0a"},"dark":{"accent":"#ff2e88","accent-hi":"#ff5aa1","accent-ink":"#ff7ab3","accent-wash":"#3a1226","accent-line":"#ff2e88","on-accent":"#0a0a0a"}}};
// The five accents of tokens.json (crates/ryn-ui/assets/design/tokens.json), for the screen of Appearance.
window.ReadwynLive = (() => {
  const clamp = (v, a, b) => Math.min(Math.max(v, a), b);
  const seg = (t, a, b) => clamp((t - a) / (b - a), 0, 1);
  const out = (t) => 1 - Math.pow(1 - t, 3);
  const io = (t) => (t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2);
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
  return { put };
})();
