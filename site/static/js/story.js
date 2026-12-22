// The motion of the features page (site/static/css/story.css). The page works without this
// script. With reduced motion (the class "still"), only the top bar and the features navigation
// run.
(() => {
  const root = document.documentElement;
  const still = root.classList.contains("still");
  const clamp = (v, a, b) => Math.min(Math.max(v, a), b);
  const ease = (t) => 1 - Math.pow(1 - t, 3);
  const put = window.ReadwynLive ? window.ReadwynLive.put : (el, k, v) => el.style.setProperty(k, v);

  // The top bar gets a surface once the page scrolls.
  const bar = document.querySelector("[data-topbar]");
  const onBar = () => bar && bar.classList.toggle("scrolled", scrollY > 8);

  // Reveal on entry.
  const io = new IntersectionObserver((es) => {
    for (const e of es) if (e.isIntersecting) { e.target.classList.add("in"); io.unobserve(e.target); }
  }, { rootMargin: "0px 0px -10% 0px" });
  document.querySelectorAll(".rv").forEach((el) => io.observe(el));

  // The features navigation: the part on screen is the current one.
  const seg = document.querySelector("[data-seg]");
  if (seg) {
    const links = [...seg.querySelectorAll("a")];
    const pill = seg.querySelector(".seg-pill");
    const mark = (a) => {
      links.forEach((l) => l.classList.toggle("on", l === a));
      if (a && pill) { pill.style.setProperty("--x", a.offsetLeft + "px"); pill.style.setProperty("--w", a.offsetWidth + "px"); }
    };
    const parts = links.map((l) => document.querySelector(l.getAttribute("href")));
    const po = new IntersectionObserver(() => {
      let cur = links[0];
      parts.forEach((p, i) => { if (p && p.getBoundingClientRect().top < innerHeight * 0.45) cur = links[i]; });
      mark(cur);
    }, { threshold: [0, 0.2, 0.5, 0.8, 1], rootMargin: "-40% 0px -40% 0px" });
    parts.forEach((p) => p && po.observe(p));
    mark(links[0]);
    addEventListener("resize", () => mark(seg.querySelector("a.on")));
  }

  addEventListener("scroll", onBar, { passive: true });
  onBar();

  // The 3D library (the component library_still, site/templates/live.html): its section opens
  // from a card to the whole screen (--wo), the view moves in a little with the scroll (--wp),
  // and a caption shows over its part of the section. Each value goes on the element that uses
  // it, and while the view moves, it is a layer of its own ("wm"): the browser scales the
  // picture that it has and does not paint the photo again in each frame.
  if (!still) document.querySelectorAll("[data-walk]").forEach((sec) => {
    const caps = [...sec.querySelectorAll("[data-at]")].map((li) => [li, ...li.dataset.at.split(",").map(Number)]);
    const stick = sec.querySelector(".walk-stick"), view = sec.querySelector(".walk-v");
    let wmT = 0;
    const onScroll = () => {
      const r = sec.getBoundingClientRect(), vh = innerHeight;
      if (r.bottom < -vh || r.top > 2 * vh) return;
      const p = clamp(-r.top / (r.height - vh), 0, 1);
      const wo = ease(clamp((vh - r.top) / vh, 0, 1)).toFixed(4), wp = p.toFixed(4);
      if (view && (wo !== view.style.getPropertyValue("--wo") || wp !== view.style.getPropertyValue("--wp"))) {
        view.classList.add("wm");
        clearTimeout(wmT);
        wmT = setTimeout(() => view.classList.remove("wm"), 240);
      }
      if (stick) put(stick, "--wo", wo);
      if (view) { put(view, "--wo", wo); put(view, "--wp", wp); }
      caps.forEach(([li, a, b]) => { li.classList.toggle("on", p >= a && p < b); li.classList.toggle("past", p >= b); });
    };
    addEventListener("scroll", onScroll, { passive: true });
    addEventListener("resize", onScroll);
    onScroll();
  });
})();
